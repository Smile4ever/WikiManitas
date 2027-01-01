//! Undoing edits that were published by a task.
use super::page::fetch;
use super::settings_for_task;
use super::tasks::is_single;
use crate::db::db_error;
use crate::wiki::{Storage, Wiki};
use crate::{progress::report, state::AppState, Res};
use rusqlite::params;
use std::sync::atomic::Ordering::SeqCst;
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
pub async fn page_revert(app: AppHandle, state: State<'_, AppState>, id: i64) -> Res<String> {
    let r = revert_page(&state, id).await;
    let _ = app.emit("refreshed", ());
    r
}

/// Reverts everything a task published, newest first, with the configured pause.
#[tauri::command]
pub async fn task_revert(app: AppHandle, state: State<'_, AppState>, id: i64) -> Res<String> {
    let _busy = state.start_on(id)?;
    if state.db().settings()?.testmode {
        return Err("First switch off test mode to revert edits.".into());
    }
    let row: Vec<(i64, String)> = {
        let db = state.db();
        let mut q = db.0.prepare("SELECT id,title FROM page WHERE task_id=?1 AND status='published' ORDER BY changed DESC,id DESC").map_err(db_error)?;
        let r = q
            .query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db_error)?
            .collect::<Result<_, _>>()
            .map_err(db_error)?;
        r
    };
    let (mut good, mut missed) = (0, vec![]);
    for (k, (pid, title)) in row.iter().enumerate() {
        if state.stop.load(SeqCst) {
            break;
        }
        report(&app, format!("Reverting {title}"), k, row.len());
        match revert_page(&state, *pid).await {
            Ok(_) => good += 1,
            Err(e) => missed.push(e),
        }
        // A failed login or lost connection affects the rest too.
        if missed.len() >= 5 && good == 0 {
            break;
        }
    }
    let _ = app.emit("refreshed", ());
    let base = format!("{good} of {} edits reverted.", row.len());
    if missed.is_empty() {
        Ok(base)
    } else {
        Err(format!(
            "{base} {} failed, for example: {}",
            missed.len(),
            missed[0]
        ))
    }
}

pub(super) async fn revert_page(state: &AppState, id: i64) -> Res<String> {
    let p = fetch(state, id)?;
    let pid: Option<i64> = state
        .db()
        .0
        .query_row("SELECT page_id FROM page WHERE id=?1", [id], |r| r.get(0))
        .map_err(db_error)?;
    if p.old.is_empty()
        && state
            .db()
            .0
            .query_row(
                "SELECT coalesce(revision,1)=0 FROM page WHERE id=?1",
                [id],
                |r| r.get::<_, bool>(0),
            )
            .map_err(db_error)?
    {
        return Err(format!(
            "{}: you cannot revert a new page. Request deletion on Wikipedia.",
            p.row.title
        ));
    }
    let (Some(pid), Some(rev), "published") = (
        pid,
        p.new_revision.filter(|r| *r > 0),
        p.row.status.as_str(),
    ) else {
        return Err("Only a published edit can be reverted.".into());
    };
    match crate::sentences::reverting(
        state,
        settings_for_task(state, p.row.task_id)?,
        pid,
        rev,
        &p.summary,
        is_single(state, p.row.task_id)?,
    )
    .await?
    {
        Storage::Succeeded(r) => {
            super::figures::reverted(&state.db(), p.row.task_id, rev);
            let host = settings_for_task(state, p.row.task_id)?.host();
            let _ = crate::sentences::reverted_with(&state.db(), id, &host);
            state.db().0.execute("UPDATE page SET status='reverted',new_revision=?2,changed=CURRENT_TIMESTAMP WHERE id=?1", params![id, r]).map_err(db_error)?;
            Ok(format!("{}: reverted.", p.row.title))
        }
        Storage::Conflict(m) => Err(format!("{}: {m}", p.row.title)),
    }
}

/// Which edits in the log were undone on the wiki itself, as (wiki, revision).
#[tauri::command]
pub async fn log_undone(
    state: State<'_, AppState>,
    rows: Vec<(String, i64)>,
) -> Res<Vec<(String, i64)>> {
    let mut per: std::collections::BTreeMap<String, Vec<i64>> = Default::default();
    for (wiki, rev) in rows {
        per.entry(wiki).or_default().push(rev);
    }
    let mut out = vec![];
    for (wiki, revs) in per {
        // A wiki that was removed from the list, or does not answer, says nothing about the others.
        let Ok(i) = state.db().settings().and_then(|i| i.for_wiki(&wiki)) else {
            continue;
        };
        if let Ok(undone) = Wiki::new(&i.api_url, &i.user)?.reverted(&revs).await {
            out.extend(undone.into_iter().map(|r| (wiki.clone(), r)));
        }
    }
    Ok(out)
}
