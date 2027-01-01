//! Tasks with a page list, rules and a queue: the part that replaces AutoWikiBrowser.
//! Pages are computed in advance; saving only happens per page, after a click by the user.
pub mod address;
pub mod ai;
pub mod approve;
pub mod compute;
pub mod export;
pub mod figures;
pub mod groups;
pub mod list;
pub mod log;
pub mod page;
pub mod past;
pub mod problems;
pub mod queue;
pub mod removed;
pub mod revert;
pub mod rulesets;
pub mod sample;
pub mod schedule;
pub mod single;
pub mod software;
pub mod storage;
pub mod tasks;
#[cfg(test)]
mod tests;
pub mod typos;
pub mod undone;
use crate::db::db_error;
use crate::rules::{self, Task};
use crate::{customs, state::AppState, Res};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize, Clone)]
pub struct ListRow {
    id: i64,
    task_id: i64,
    title: String,
    status: String,
    reason: String,
    actions: Vec<String>,
    warn: bool,
    dp_count: usize,
    draft: bool,
    /// What the problem list says about this page.
    problem_note: String,
    is_list: bool,
}

fn task(s: &AppState, id: i64) -> Res<Task> {
    let c: String = s
        .db()
        .0
        .query_row("SELECT config FROM task WHERE id=?1", [id], |r| r.get(0))
        .map_err(db_error)?;
    Ok(serde_json::from_str(&c).unwrap_or_default())
}

/// The settings for the wiki a task belongs to.
pub fn settings_for_task(s: &AppState, task: i64) -> Res<crate::db::Settings> {
    let db = s.db();
    let wiki: String =
        db.0.query_row("SELECT wiki FROM task WHERE id=?1", [task], |r| r.get(0))
            .optional()
            .map_err(db_error)?
            .ok_or("This task no longer exists.")?;
    db.settings()?.for_wiki(&wiki)
}

/// For work at a set time: it always says that a bot did it, and never goes without the emergency stop.
fn unattended(s: crate::db::Settings) -> crate::db::Settings {
    crate::db::Settings {
        botflag: true,
        stopswitch: true,
        ..s
    }
}

/// The task with the names of the wiki, and without corrections that do not suit it.
pub fn fitting(mut t: Task, i: &crate::db::Settings) -> Task {
    t.host = i.real_host().to_string();
    t.fixes.retain(|x| customs::suits(x, &t.host));
    if let Some(a) = &i.other {
        t.spaces = Some(rules::Spaces::new(&a.cat, &a.file));
    }
    // There, "gent" and "Gent" are two different pages.
    if t.host.ends_with("wiktionary.org") {
        t.fixes
            .retain(|x| !["cat_space", "self_links", "links"].contains(&x.as_str()));
    }
    t
}

fn set_status(s: &AppState, id: i64, status: &str, reason: &str) -> Res<()> {
    s.db()
        .0
        .execute(
            "UPDATE page SET status=?2,reason=?3,changed=CURRENT_TIMESTAMP WHERE id=?1",
            params![id, status, reason],
        )
        .map_err(db_error)?;
    Ok(())
}

const COLS: &str = "id,task_id,title,status,reason,actions,notes,dp,draft,problem_note,is_list";

fn row(r: &rusqlite::Row) -> rusqlite::Result<ListRow> {
    let a: String = r.get(5)?;
    let m: String = r.get(6)?;
    Ok(ListRow {
        id: r.get(0)?,
        task_id: r.get(1)?,
        title: r.get(2)?,
        status: r.get(3)?,
        reason: r.get(4)?,
        actions: serde_json::from_str(&a).unwrap_or_default(),
        warn: m != "[]",
        dp_count: serde_json::from_str::<Vec<Value>>(&r.get::<_, String>(7)?)
            .map_or(0, |v| v.len()),
        draft: !r.get::<_, String>(8)?.is_empty(),
        problem_note: r.get(9)?,
        is_list: r.get(10)?,
    })
}
