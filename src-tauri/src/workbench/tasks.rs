//! Tasks: listing, making, storing and removing them, and what can be learned from their results.
use super::single::single_id;
use crate::db::db_error;
use crate::rules::{self, Rule, Task};
use crate::{state::AppState, Res};
use rusqlite::params;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::Ordering::SeqCst;
use tauri::State;

#[derive(Serialize)]
pub struct TaskRow {
    pub(super) id: i64,
    pub(super) name: String,
    /// Empty on the home wiki.
    pub(super) wiki: String,
    pub(super) config: Task,
    /// Wiki page the list comes from, and optionally the heading.
    problemlist: String,
    problem_heading: String,
    pub(super) counts: HashMap<String, i64>,
    /// The first pages, to tell tasks with similar names apart.
    pub(super) first: Vec<String>,
}

#[tauri::command]
pub fn tasks(state: State<AppState>, wiki: String) -> Res<Vec<TaskRow>> {
    let db = state.db();
    let host = if wiki.is_empty() {
        db.settings()?.host()
    } else {
        wiki
    };
    task_rows(&db.0, Some(&host), "")
}
/// The tasks of every wiki, for the screen with all of them.
#[tauri::command]
pub fn task_list(state: State<AppState>) -> Res<Vec<TaskRow>> {
    let db = state.db();
    let home = db.settings()?.host();
    task_rows(&db.0, None, &home)
}

/// The tasks of one wiki, or of all of them. `home` is the wiki that needs no name.
pub(super) fn task_rows(
    c: &rusqlite::Connection,
    host: Option<&str>,
    home: &str,
) -> Res<Vec<TaskRow>> {
    let mut q = c.prepare("SELECT id,name,config,problemlist,problem_heading,wiki FROM task WHERE single=0 AND (?1 IS NULL OR wiki=?1) ORDER BY name COLLATE NOCASE, id").map_err(db_error)?;
    let rows: Vec<(i64, String, String, String, String, String)> = q
        .query_map([host], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
            ))
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error)?;
    let mut t = c
        .prepare("SELECT status,count(*) FROM page WHERE task_id=?1 GROUP BY status")
        .map_err(db_error)?;
    let mut p = c
        .prepare("SELECT title FROM page WHERE task_id=?1 ORDER BY sequence,id LIMIT 3")
        .map_err(db_error)?;
    rows.into_iter()
        .map(|(id, name, c, problemlist, problem_heading, wiki)| {
            let counts = t
                .query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))
                .map_err(db_error)?
                .collect::<Result<_, _>>()
                .map_err(db_error)?;
            let first = p
                .query_map([id], |r| r.get(0))
                .map_err(db_error)?
                .collect::<Result<_, _>>()
                .map_err(db_error)?;
            Ok(TaskRow {
                id,
                name,
                wiki: if wiki == home { String::new() } else { wiki },
                problemlist,
                problem_heading,
                config: serde_json::from_str(&c).unwrap_or_default(),
                counts,
                first,
            })
        })
        .collect()
}

/// The default list of templates to skip is English. Other wikis have other names for them.
pub(super) fn starting(mut t: Task, language: &str) -> Task {
    if t.skip_templates_over == Task::default().skip_templates_over {
        t.skip_templates_over = match language {
            "en" => return t,
            "nl" => ["Meebezig", "In gebruik", "Wiu", "Wiu2", "Nuweg"]
                .map(String::from)
                .to_vec(),
            _ => vec![],
        };
    }
    t
}

#[tauri::command]
pub fn task_new(
    state: State<AppState>,
    wiki: String,
    name: String,
    config: Option<Task>,
) -> Res<i64> {
    make_task(&state.db(), &wiki, &name, config)
}

pub(super) fn make_task(
    db: &crate::db::Db,
    wiki: &str,
    name: &str,
    config: Option<Task>,
) -> Res<i64> {
    let settings = db.settings()?.for_wiki(wiki)?;
    let config = starting(config.unwrap_or_default(), settings.wikilanguage());
    db.0.execute(
        "INSERT INTO task(name,config,wiki) VALUES(?1,?2,?3)",
        params![
            name.trim(),
            serde_json::to_string(&config).map_err(db_error)?,
            settings.host()
        ],
    )
    .map_err(db_error)?;
    Ok(db.0.last_insert_rowid())
}

pub(super) fn is_single(state: &AppState, task: i64) -> Res<bool> {
    state
        .db()
        .0
        .query_row("SELECT single=1 FROM task WHERE id=?1", [task], |r| {
            r.get(0)
        })
        .map_err(db_error)
}

/// Saves the task and puts computed proposals back, because they are no longer right.
/// While a task runs, its own edits stay as they are. Its name, and every other task, can change.
#[tauri::command]
pub fn task_save(state: State<AppState>, id: i64, name: String, config: Task) -> Res<Vec<String>> {
    let mut errors: Vec<String> = config
        .rules
        .iter()
        .flat_map(|r| rules::pattern::errors(r, 0))
        .collect();
    if let Err(e) = rules::skip::skip(&config, "Preview", "x") {
        errors.push(e);
    }
    let running = state.working.load(SeqCst) == id;
    store_task(&state.db().0, id, &name, &config, running)?;
    Ok(errors)
}

pub(super) fn store_task(
    c: &rusqlite::Connection,
    id: i64,
    name: &str,
    config: &Task,
    running: bool,
) -> Res<()> {
    let updated = serde_json::to_string(config).map_err(db_error)?;
    let old: String = c
        .query_row("SELECT config FROM task WHERE id=?1", [id], |r| r.get(0))
        .map_err(db_error)?;
    // Compared as tasks: a task stored by an older version lacks newer fields, and renaming it must not undo the calculation.
    let old = serde_json::from_str::<Task>(&old)
        .ok()
        .and_then(|t| serde_json::to_value(t.without_examples()).ok());
    let other = old != serde_json::to_value(config.clone().without_examples()).ok();
    if other && running {
        return Err("Wait until the running task is finished, or stop it first.".into());
    }
    c.execute(
        "UPDATE task SET name=?2,config=?3 WHERE id=?1",
        params![
            id,
            if name.trim().is_empty() {
                "Unnamed"
            } else {
                name.trim()
            },
            updated
        ],
    )
    .map_err(db_error)?;
    if other {
        c.execute("UPDATE page SET status='waiting',reason='' WHERE task_id=?1 AND draft='' AND is_list=0 AND status IN ('ready','skipped','error')", [id]).map_err(db_error)?;
    }
    Ok(())
}

/// Deletes a task for good. What was published stays in the log and can still be reverted; the task behind it is then only hidden (single=2).
pub(crate) fn remove_task(c: &rusqlite::Connection, id: i64) -> rusqlite::Result<()> {
    c.execute(
        "DELETE FROM page WHERE task_id=?1 AND status NOT IN ('published','saving','reverted')",
        [id],
    )?;
    c.execute(
        "UPDATE task SET single=2 WHERE id=?1 AND single IN (0,3)",
        [id],
    )?;
    c.execute("DELETE FROM task WHERE id=?1 AND single=2 AND NOT EXISTS (SELECT 1 FROM page WHERE task_id=?1)", [id])?;
    Ok(())
}

/// The task is hidden (single=3), and its schedule is paused.
pub(crate) fn to_trash(c: &rusqlite::Connection, id: i64) -> Res<()> {
    let n = c
        .execute("UPDATE task SET single=3 WHERE id=?1 AND single=0", [id])
        .map_err(db_error)?;
    if n == 0 {
        return Ok(());
    }
    super::schedule::pause(c, id)?;
    crate::trash::put(c, "task", id)
}

#[tauri::command(async)]
pub fn task_delete(state: State<AppState>, id: i64) -> Res<()> {
    state.free(id)?;
    to_trash(&state.db().0, id)
}

/// The standard corrections that suit a wiki.
#[tauri::command]
pub fn fixes(state: State<AppState>, wiki: String) -> Res<Vec<Value>> {
    let host = state.db().settings()?.for_wiki(&wiki)?.real_host();
    Ok(rules::fixes::FIXES
        .iter()
        .filter(|x| crate::customs::suits(x.id, &host))
        .map(|x| json!({"id": x.id, "name": x.name, "cosmetic": x.cosmetic}))
        .collect())
}

/// A task of WikiManitas (JSON), an AWB settings file or a list of <Typo> rules.
#[tauri::command]
pub fn importfile(text: String) -> Res<Value> {
    if let Ok(v) = serde_json::from_str::<Value>(&text) {
        if let Some((name, set)) = super::rulesets::from_file(&v) {
            return Ok(json!({"name": name, "set": set}));
        }
        let mut t: Task = serde_json::from_value(v["config"].clone())
            .map_err(|_| "This JSON file is not a WikiManitas task.")?;
        // A file from somebody else must never be able to start a program here.
        let program = !std::mem::take(&mut t.program).trim().is_empty();
        t.program_args.clear();
        t.module_on = false;
        let module = !t.module.trim().is_empty();
        return Ok(json!({"name": v["name"], "config": t, "program": program, "module": module}));
    }
    if let Some(i) = crate::awb::import(&text) {
        return Ok(json!({"awb": i}));
    }
    let r: Vec<Rule> = rules::importing::importfile(&text);
    // Advanced AWB rules have another format; leaving them out silently would mislead.
    let missing = text.contains("<ruletype_>")
        || text.contains("xsi:type=\"Rule\"")
        || text.contains("InTemplateRule")
        || text.contains("TemplateParamRule");
    if r.is_empty() {
        return Err("No rules found. Use a WikiManitas task, an AWB settings file or a list of <Typo> rules.".into());
    }
    Ok(json!({"rules": r, "advanced": missing}))
}

#[derive(Serialize, Default)]
pub struct InsightRow {
    name: String,
    good: usize,
    adjusted: usize,
    rejected: usize,
    reverted: usize,
}

#[derive(Serialize, Default)]
pub struct Insight {
    rows: Vec<InsightRow>,
    rejections: Vec<(String, String)>,
}

impl Insight {
    /// Per review: causes, status, adjusted, title and reason for rejecting.
    pub fn out(it: impl Iterator<Item = (Vec<String>, String, bool, String, String)>) -> Self {
        let mut v = Self::default();
        for (causes, status, adjusted, title, reason) in it {
            for o in causes {
                let k = v.rows.iter().position(|r| r.name == o).unwrap_or_else(|| {
                    v.rows.push(InsightRow {
                        name: o,
                        ..Default::default()
                    });
                    v.rows.len() - 1
                });
                let r = &mut v.rows[k];
                match status.as_str() {
                    "rejected" => r.rejected += 1,
                    "reverted" => r.reverted += 1,
                    _ if adjusted => r.adjusted += 1,
                    _ => r.good += 1,
                }
            }
            if status == "rejected" && !reason.is_empty() && v.rejections.len() < 20 {
                v.rejections.push((title, reason));
            }
        }
        let bad = |r: &InsightRow| r.rejected + r.reverted + r.adjusted;
        v.rows.sort_by(|a, b| {
            bad(b)
                .cmp(&bad(a))
                .then(b.good.cmp(&a.good))
                .then(a.name.cmp(&b.name))
        });
        v
    }
}

#[tauri::command]
pub fn task_insight(state: State<AppState>, id: i64) -> Res<Insight> {
    let db = state.db();
    let mut q = db.0.prepare("SELECT causes,status,adjusted,title,reject_reason FROM page WHERE task_id=?1 AND status IN ('trial','published','rejected','reverted') ORDER BY changed DESC").map_err(db_error)?;
    let r = q
        .query_map([id], |r| {
            Ok((
                serde_json::from_str(&r.get::<_, String>(0)?).unwrap_or_default(),
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
            ))
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    Ok(Insight::out(r.into_iter()))
}

/// What is waiting on each screen, for the start screen.
#[tauri::command]
pub fn overview(state: State<AppState>, wiki: String) -> Res<Value> {
    let host = if wiki.is_empty() {
        state.db().settings()?.host()
    } else {
        wiki
    };
    let single = single_id(&state, &host)?.unwrap_or(-1);
    let db = state.db();
    let n = |q: &str| {
        db.0.query_row(q, [&host], |r| r.get::<_, i64>(0))
            .map_err(db_error)
    };
    let drafts = {
        let mut q = db.0.prepare("SELECT title,draft||char(10)||updated FROM page WHERE task_id=?1 AND status IN ('ready','trial') AND (draft<>'' OR updated<>old) ORDER BY changed DESC LIMIT 20").map_err(db_error)?;
        let r = q
            .query_map([single], |r| {
                let mark = crate::db::mark(&r.get::<_, String>(1)?);
                Ok((r.get::<_, String>(0)?, mark))
            })
            .map_err(db_error)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_error)?;
        r
    };
    Ok(json!({
        "workbench": db.0.query_row("SELECT count(*) FROM page WHERE status='ready' AND task_id IN (SELECT id FROM task WHERE single=0 AND wiki=?1)", [&host], |r| r.get::<_, i64>(0)).map_err(db_error)?,
        "sentences": n("SELECT count(*) FROM item WHERE status IN ('proposal','doubt') AND wiki=?1")?,
        "single": drafts.iter().map(|d| &d.0).collect::<Vec<_>>(),
        // Changes with the text.
        "marks": drafts.iter().map(|d| &d.1).collect::<Vec<_>>(),
        "translations": n("SELECT (SELECT count(*) FROM article WHERE placed='{}' AND wiki=?1 AND id NOT IN (SELECT item FROM trash WHERE kind='article'))+(SELECT count(*) FROM translation WHERE placed='{}' AND article IS NULL AND wiki=?1 AND id NOT IN (SELECT item FROM trash WHERE kind='translation'))")?,
        "iabot": db.value("iabot_base")?.is_some(),
    }))
}
