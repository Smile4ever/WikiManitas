//! A trial before saving automatically: some pages chosen at random, which the user reviews like any other proposal.
//! The task keeps with which edits the trial was made (`task.sample`), and each page that it is part of the trial (`page.sample`).
use super::queue::{propose_from, refuse};
use super::undone;
use crate::db::db_error;
use crate::rules::Task;
use crate::{state::AppState, Res};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, State};

/// How a trial went, or how far it is.
#[derive(Serialize, Default, Debug, PartialEq)]
pub struct Trial {
    /// Published, or approved in test mode, as it was calculated.
    right: usize,
    changed: usize,
    /// Rejected, or reverted afterwards.
    wrong: usize,
    /// Pages that still wait for the user.
    open: Vec<i64>,
    /// The edits of the task changed since, so it says nothing about them.
    old: bool,
}

/// Compared as tasks, because an older version stored fewer fields.
fn edits(config: &str) -> Option<Value> {
    let t: Task = serde_json::from_str(config).ok()?;
    serde_json::to_value(t.without_examples()).ok()
}

/// A new trial takes the place of the last one.
fn begin(c: &Connection, task: i64) -> Res<()> {
    c.execute(
        "UPDATE page SET sample=0 WHERE task_id=?1 AND sample<>0",
        [task],
    )
    .and_then(|_| c.execute("UPDATE task SET sample=config WHERE id=?1", [task]))
    .map(|_| ())
    .map_err(db_error)
}
pub(super) fn close(c: &Connection, task: i64) -> Res<()> {
    c.execute("UPDATE task SET sample='' WHERE id=?1", [task])
        .map(|_| ())
        .map_err(db_error)
}

/// Waiting pages at random, as in `waiting` of the queue. The list itself keeps its order.
pub(super) fn draw(
    c: &Connection,
    task: i64,
    count: usize,
) -> Res<Vec<(i64, String, String, String)>> {
    let mut q = c.prepare("SELECT id,title,problem_note,source_row FROM page WHERE task_id=?1 AND status='waiting' AND is_list=0 ORDER BY random() LIMIT ?2").map_err(db_error)?;
    let r = q
        .query_map(params![task, count as i64], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}
/// Of what was drawn, only the pages with a proposal are part of the trial.
pub(super) fn mark(c: &Connection, drawn: &[i64]) -> Res<()> {
    let mut q = c
        .prepare(
            "UPDATE page SET sample=1 WHERE id=?1 AND status NOT IN ('waiting','skipped','error')",
        )
        .map_err(db_error)?;
    for id in drawn {
        q.execute([id]).map_err(db_error)?;
    }
    Ok(())
}

/// None without a trial, or when nothing came of it.
pub(super) fn trial(c: &Connection, task: i64) -> Res<Option<Trial>> {
    let kept: Option<(String, String)> = c
        .query_row("SELECT sample,config FROM task WHERE id=?1", [task], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .optional()
        .map_err(db_error)?;
    let Some((then, now)) = kept.filter(|k| !k.0.is_empty()) else {
        return Ok(None);
    };
    let mut t = Trial {
        old: then != now && edits(&then) != edits(&now),
        ..Default::default()
    };
    let mut q = c
        .prepare("SELECT id,status,adjusted FROM page WHERE task_id=?1 AND sample=1 ORDER BY sequence,id")
        .map_err(db_error)?;
    let rows = q
        .query_map([task], |r| {
            Ok((r.get(0)?, r.get::<_, String>(1)?, r.get::<_, bool>(2)?))
        })
        .map_err(db_error)?;
    for row in rows {
        let (id, status, adjusted) = row.map_err(db_error)?;
        match status.as_str() {
            "published" | "trial" if adjusted => t.changed += 1,
            "published" | "trial" => t.right += 1,
            "rejected" | "reverted" => t.wrong += 1,
            "ready" | "saving" => t.open.push(id),
            // Back in the queue, for example because somebody edited the page in the meantime.
            _ => {}
        }
    }
    let any = t.right + t.changed + t.wrong + t.open.len() > 0;
    // Other edits put what was not reviewed yet back in the queue.
    Ok(Some(t).filter(|t| any || t.old))
}

/// Computes proposals for `target` pages chosen at random.
#[tauri::command]
pub async fn trial_start(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
    target: usize,
) -> Res<String> {
    let r = start(&app, &state, id, target).await;
    crate::progress::finished(&app);
    r
}
async fn start(app: &AppHandle, state: &AppState, id: i64, target: usize) -> Res<String> {
    let _busy = state.start_on(id)?;
    refuse(state, id, false)?;
    begin(&state.db().0, id)?;
    propose_from(app, state, id, target.clamp(1, 100), true).await
}

#[tauri::command]
pub fn trial_close(state: State<AppState>, id: i64) -> Res<()> {
    close(&state.db().0, id)
}

/// What the user must know before saving more pages automatically.
#[derive(Serialize)]
pub struct Checks {
    trial: Option<Trial>,
    undone: Vec<undone::Edit>,
}
#[tauri::command]
pub fn task_checks(state: State<AppState>, id: i64) -> Res<Checks> {
    let db = state.db();
    Ok(Checks {
        trial: trial(&db.0, id)?,
        undone: undone::stopping(&db.0, id)?,
    })
}

#[cfg(test)]
mod tests {
    use super::super::tasks::{make_task, store_task};
    use super::*;

    fn titles(c: &Connection, task: i64) -> String {
        c.prepare("SELECT title FROM page WHERE task_id=?1 ORDER BY sequence,id")
            .unwrap()
            .query_map([task], |r| r.get::<_, String>(0))
            .unwrap()
            .map(|x| x.unwrap())
            .collect()
    }
    #[test]
    fn a_trial_from_beginning_to_end() {
        let d = crate::db::Db::open(std::path::Path::new(":memory:")).unwrap();
        let c = &d.0;
        let t = make_task(&d, "", "T", None).unwrap();
        for x in ["A", "B", "C", "D", "E", "F", "G", "H"] {
            c.execute(
                "INSERT INTO page(task_id,title) VALUES(?1,?2)",
                [&t.to_string(), x],
            )
            .unwrap();
        }
        c.execute("UPDATE page SET status='ready' WHERE title='H'", [])
            .unwrap();
        assert_eq!(trial(c, t).unwrap(), None);
        begin(c, t).unwrap();
        // Nothing came of it yet.
        assert_eq!(trial(c, t).unwrap(), None);
        let drawn: Vec<i64> = draw(c, t, 5).unwrap().into_iter().map(|r| r.0).collect();
        // Five different waiting pages, and the list has kept its order.
        assert_eq!(
            drawn.iter().collect::<std::collections::HashSet<_>>().len(),
            5
        );
        assert!(!drawn.contains(&8));
        assert_eq!(titles(c, t), "ABCDEFGH");
        let set = |n: usize, more: &str| {
            c.execute(&format!("UPDATE page SET {more} WHERE id=?1"), [drawn[n]])
                .unwrap()
        };
        for n in 0..4 {
            set(n, "status='ready'");
        }
        set(4, "status='skipped'");
        mark(c, &drawn).unwrap();
        let mut open = drawn[..4].to_vec();
        open.sort();
        assert_eq!(trial(c, t).unwrap().unwrap().open, open);
        set(0, "status='published'");
        set(1, "status='trial',adjusted=1");
        set(2, "status='rejected'");
        set(3, "status='reverted'");
        let end = Trial {
            right: 1,
            changed: 1,
            wrong: 2,
            ..Default::default()
        };
        assert_eq!(trial(c, t).unwrap(), Some(end));
        // Another name changes nothing; other edits do.
        let mut config = super::super::tasks::starting(Task::default(), "en");
        store_task(c, t, "New name", &config, false).unwrap();
        assert!(!trial(c, t).unwrap().unwrap().old);
        // An example with a rule is no other edit, and leaves the proposals alone.
        config.rules = vec![Default::default()];
        store_task(c, t, "New name", &config, false).unwrap();
        begin(c, t).unwrap();
        c.execute("UPDATE page SET status='ready' WHERE id=?1", [drawn[4]])
            .unwrap();
        mark(c, &drawn).unwrap();
        config.rules[0].examples = vec![Default::default()];
        store_task(c, t, "New name", &config, false).unwrap();
        let now = trial(c, t).unwrap().unwrap();
        assert!(!now.old && now.open.contains(&drawn[4]));
        config.append = "x".into();
        store_task(c, t, "New name", &config, false).unwrap();
        assert!(trial(c, t).unwrap().unwrap().old);
        // A new trial starts from nothing.
        begin(c, t).unwrap();
        assert_eq!(trial(c, t).unwrap(), None);
        mark(c, &drawn[..1]).unwrap();
        assert_eq!(trial(c, t).unwrap().unwrap().right, 1);
        close(c, t).unwrap();
        assert_eq!(trial(c, t).unwrap(), None);
    }
}
