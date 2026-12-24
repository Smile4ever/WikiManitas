//! Taking pages off a list, and putting back what was removed last.
use super::storage::clear;
use crate::db::db_error;
use crate::{state::AppState, Res};
use rusqlite::OptionalExtension;
use tauri::State;

/// Removes pages that have not been reviewed yet.
pub(super) fn remove_where(
    state: &AppState,
    id: i64,
    dropped: impl Fn(&str) -> bool,
) -> Res<usize> {
    remove_from(state, id, "'waiting','ready','skipped','error'", dropped)
}

pub fn remove_waiting(state: &AppState, id: i64, dropped: impl Fn(&str) -> bool) -> Res<usize> {
    remove_from(state, id, "'waiting'", dropped)
}

pub(super) fn remove_from(
    state: &AppState,
    id: i64,
    status: &str,
    dropped: impl Fn(&str) -> bool,
) -> Res<usize> {
    let mut db = state.db();
    let tx = db.0.transaction().map_err(db_error)?;
    let rows: Vec<(i64, String)> = {
        let mut q = tx
            .prepare(&format!(
                "SELECT id,title FROM page WHERE task_id=?1 AND status IN ({status})"
            ))
            .map_err(db_error)?;
        let r = q
            .query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db_error)?
            .collect::<Result<_, _>>()
            .map_err(db_error)?;
        r
    };
    let ids: Vec<i64> = rows
        .iter()
        .filter(|(_, t)| dropped(t))
        .map(|r| r.0)
        .collect();
    let n = take_out(&tx, &ids).map_err(db_error)?;
    tx.commit().map_err(db_error)?;
    Ok(n)
}

/// Holds what the last removal took out, with proposals and drafts, until the app closes.
pub(super) const REMOVED: &str =
    "CREATE TEMP TABLE IF NOT EXISTS removed AS SELECT * FROM page WHERE 0";

/// Deletes pages from a list, in such a way that `put_back` can undo it.
pub(super) fn take_out(c: &rusqlite::Connection, ids: &[i64]) -> rusqlite::Result<usize> {
    if ids.is_empty() {
        return Ok(0);
    }
    c.execute_batch(&format!("{REMOVED}; DELETE FROM temp.removed;"))?;
    move_out(c, ids)
}

pub(super) fn move_out(c: &rusqlite::Connection, ids: &[i64]) -> rusqlite::Result<usize> {
    let mut keep = c.prepare("INSERT INTO temp.removed SELECT * FROM page WHERE id=?1")?;
    let mut delete = c.prepare("DELETE FROM page WHERE id=?1")?;
    let mut n = 0;
    for id in ids {
        keep.execute([id])?;
        n += delete.execute([id])?;
    }
    Ok(n)
}

/// Puts the last removed pages of a task back. A page that is in the list again by now stays as it is.
pub(super) fn put_back(c: &rusqlite::Connection, task: i64) -> rusqlite::Result<usize> {
    c.execute_batch(REMOVED)?;
    // With the old number a page gets its old place; if that number is taken by now, it gets a new one.
    let mut n = c.execute(
        "INSERT OR IGNORE INTO page SELECT * FROM temp.removed WHERE task_id=?1",
        [task],
    )?;
    let columns: String = c.query_row(
        "SELECT group_concat(name) FROM pragma_table_info('page') WHERE name<>'id'",
        [],
        |r| r.get(0),
    )?;
    n += c.execute(&format!("INSERT OR IGNORE INTO page({columns}) SELECT {columns} FROM temp.removed WHERE task_id=?1 ORDER BY sequence,id"), [task])?;
    c.execute("DELETE FROM temp.removed WHERE task_id=?1", [task])?;
    Ok(n)
}

/// How many pages `list_restore` can put back in this task.
#[tauri::command]
pub fn list_removed(state: State<AppState>, id: i64) -> Res<i64> {
    let db = state.db();
    db.0.execute_batch(REMOVED).map_err(db_error)?;
    db.0.query_row(
        "SELECT count(*) FROM temp.removed WHERE task_id=?1",
        [id],
        |r| r.get(0),
    )
    .map_err(db_error)
}

/// Takes one page out of the list. Several in a row can be put back together.
#[tauri::command]
pub fn list_remove(state: State<AppState>, id: i64) -> Res<()> {
    clear(&state)?;
    remove_one(&state.db().0, id).map_err(db_error)
}

pub(super) fn remove_one(c: &rusqlite::Connection, id: i64) -> rusqlite::Result<()> {
    c.execute_batch(REMOVED)?;
    // What was removed from another task is no longer in view, so it does not count along.
    c.execute(
        "DELETE FROM temp.removed WHERE task_id<>(SELECT task_id FROM page WHERE id=?1)",
        [id],
    )?;
    c.execute("DELETE FROM temp.removed WHERE id=?1", [id])?;
    if c.query_row(
        "SELECT status IN ('waiting','ready','skipped','error') FROM page WHERE id=?1",
        [id],
        |r| r.get(0),
    )
    .optional()?
        == Some(true)
    {
        move_out(c, &[id])?;
    }
    Ok(())
}

#[tauri::command(async)]
pub fn list_restore(state: State<AppState>, id: i64) -> Res<String> {
    clear(&state)?;
    let mut db = state.db();
    let tx = db.0.transaction().map_err(db_error)?;
    let n = put_back(&tx, id).map_err(db_error)?;
    tx.commit().map_err(db_error)?;
    Ok(format!("{n} pages put back in the list."))
}
