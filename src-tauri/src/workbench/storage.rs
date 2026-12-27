//! How much room old results take, and clearing them out.
use super::single::single_id;
use crate::db::db_error;
use crate::{state::AppState, Res};
use std::sync::atomic::Ordering::SeqCst;
use tauri::State;

pub fn clear(state: &AppState) -> Res<()> {
    if state.busy.load(SeqCst) {
        Err("Wait until the running task is finished, or stop it first.".into())
    } else {
        Ok(())
    }
}

/// Size of the database in bytes, and how many handled pages still keep full texts.
#[tauri::command]
pub fn storage(state: State<AppState>) -> Res<(i64, i64)> {
    let db = state.db();
    let g =
        db.0.query_row(
            "SELECT page_count*page_size FROM pragma_page_count(),pragma_page_size()",
            [],
            |r| r.get(0),
        )
        .map_err(db_error)?;
    let n =
        db.0.query_row(
            &format!("SELECT count(*) FROM page WHERE {OLD} AND old<>''"),
            [],
            |r| r.get(0),
        )
        .map_err(db_error)?;
    Ok((g, n))
}

/// Only what is older than 30 days; the AI learns from more recent reviews.
pub(super) const OLD: &str =
    "status IN ('published','reverted','rejected') AND changed<datetime('now','-30 days')";

/// Clears full page texts of old, handled pages. The log and reverting keep working.
#[tauri::command(async)]
pub fn storage_cleanup(state: State<AppState>) -> Res<String> {
    clear(&state)?;
    let db = state.db();
    let n =
        db.0.execute(
            &format!(
                "UPDATE page SET old='',updated='',computed='',draft='' WHERE {OLD} AND old<>''"
            ),
            [],
        )
        .map_err(db_error)?;
    db.0.execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")
        .map_err(db_error)?;
    Ok(format!("Texts of {n} pages cleared."))
}

/// Summaries you used yourself for single pages, most recent first.
#[tauri::command]
pub fn summaries(state: State<AppState>, wiki: String) -> Res<Vec<String>> {
    let host = if wiki.is_empty() {
        state.db().settings()?.host()
    } else {
        wiki
    };
    let single = single_id(&state, &host)?.unwrap_or(-1);
    let db = state.db();
    let mut q = db.0.prepare("SELECT trim(replace(replace(replace(summary,'(AI-voorstel, nagekeken door mens)',''),'(AI-assisted, reviewed by a human)',''),' #AI','')) AS s FROM page WHERE task_id=?1 AND status IN ('published','trial') AND s<>'' GROUP BY s ORDER BY max(changed) DESC LIMIT 15").map_err(db_error)?;
    let r = q
        .query_map([single], |r| r.get(0))
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}
