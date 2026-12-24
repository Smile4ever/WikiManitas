//! Approving a proposal: the only place where an edit of a task is saved to the wiki.
use super::page::fetch;
use super::tasks::is_single;
use super::{set_status, settings_for_task};
use crate::db::db_error;
use crate::wiki::{Page, Storage, Wiki, SESSION_EXPIRED};
use crate::{state::AppState, Res};
use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, State};

/// Saves one page the user has looked at.
#[tauri::command]
pub async fn page_approve(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
    text: String,
    summary: String,
    minor: bool,
    computed: String,
) -> Res<String> {
    approve(&app, &state, id, text, summary, minor, computed).await
}

pub(super) async fn approve(
    app: &AppHandle,
    s: &AppState,
    id: i64,
    text: String,
    summary: String,
    minor: bool,
    computed: String,
) -> Res<String> {
    let p = fetch(s, id)?;
    let title = p.row.title.clone();
    let single = is_single(s, p.row.task_id)?;
    let i = settings_for_task(s, p.row.task_id)?;
    let i = if single { i.as_main_account() } else { i };
    if !i.testmode && !single {
        i.bot_allowed()?;
    }
    if text.trim().is_empty() || text == p.old {
        return Err("The new text is empty or the same as the old one.".into());
    }
    if summary.trim().is_empty() {
        return Err("Fill in an edit summary.".into());
    }
    // Claims the page in one step, so that a double click does not save twice.
    let n = s.db().0.execute("UPDATE page SET status='saving',dp='[]',draft='',adjusted=max(adjusted,?5),computed=CASE WHEN ?5=1 THEN ?6 ELSE computed END,updated=?2,summary=?3,minor=?4,changed=CURRENT_TIMESTAMP WHERE id=?1 AND status IN ('ready','trial')",
        params![id, text, summary.trim(), minor, text != computed, computed]).map_err(db_error)?;
    if n == 0 {
        return Err("This page has already been handled.".into());
    }
    if i.testmode {
        set_status(s, id, "trial", "")?;
        return Ok(format!("{title}: approved in test mode, not published."));
    }
    let r = skip_op(s, &i, id, &text, summary.trim(), minor).await;
    let out = match r {
        Ok(Storage::Succeeded(rev)) => {
            s.db().0.execute("UPDATE page SET status='published',reason='',new_revision=?2,changed=CURRENT_TIMESTAMP WHERE id=?1", params![id, rev]).map_err(db_error)?;
            Ok(format!("{title}: published."))
        }
        Ok(Storage::Conflict(m)) => {
            // The problem list itself must not go through the rules of the task.
            if p.row.is_list {
                s.db()
                    .0
                    .execute("DELETE FROM page WHERE id=?1", [id])
                    .map_err(db_error)?;
                let _ = app.emit("refreshed", ());
                return Err(format!(
                    "{title}: {m} Make the proposal for the problem list again."
                ));
            }
            // Never throw away your own text: compare it with the newest revision and let the user merge.
            if single {
                let now = Wiki::new(&i.api_url, &i.user)?
                    .pages(std::slice::from_ref(&title))
                    .await
                    .ok()
                    .and_then(|v| v.into_iter().next());
                // In different places: put both together, and let the user check it before it is published.
                if let Some((now, both)) = now
                    .as_ref()
                    .and_then(|(_, now)| {
                        Some((now, crate::merge::merge(&p.old, &text, &now.text)?))
                    })
                    .filter(|x| x.1 != x.0.text)
                {
                    s.db().0.execute("UPDATE page SET status='ready',old=?2,updated=?3,revision=?4,notes=?5,page_id=?6 WHERE id=?1", params![id, now.text, both, now.revision, json!([both_note(&now.author)]).to_string(), now.id]).map_err(db_error)?;
                    let _ = app.emit("refreshed", ());
                    return Err(format!("{title}: {m} Nothing was saved yet. Both edits are in your text now: check it and publish again."));
                }
                if let Some((_, now)) = now {
                    s.db().0.execute("UPDATE page SET status='ready',old=?2,revision=?3,notes=?4,page_id=?5 WHERE id=?1", params![id, now.text, now.revision,
                        json!([format!("{} edited this page in the meantime. The comparison now uses the newest revision: what is on the left and missing on the right will be lost unless you copy it.", if now.author.is_empty() { "Somebody" } else { &now.author })]).to_string(), now.id]).map_err(db_error)?;
                } else {
                    set_status(s, id, "ready", &m)?;
                }
                let _ = app.emit("refreshed", ());
                return Err(format!(
                    "{title}: {m} Nothing was saved; your text is kept."
                ));
            }
            // Have it computed again: the rules then work on the newest revision.
            set_status(s, id, "waiting", &m)?;
            Err(format!("{title}: {m} The page is back in the queue."))
        }
        Err(e) => {
            set_status(s, id, "ready", &e)?;
            Err(format!("{title}: {e}"))
        }
    };
    let _ = app.emit("refreshed", ());
    out
}

pub(super) fn both_note(author: &str) -> String {
    format!("{} edited this page in the meantime, in another place. Both edits are in your text now. Check it before you publish.", if author.is_empty() { "Somebody" } else { author })
}

/// Work on an older version: adds what others changed since, if that was in other places. Otherwise it stays as it is until you publish.
pub(super) fn catch_up(state: &AppState, id: i64, now: &Page) -> Res<()> {
    let db = state.db();
    let (rev, old, updated, draft): (Option<i64>, String, String, String) =
        db.0.query_row(
            "SELECT revision,old,updated,draft FROM page WHERE id=?1 AND status='ready'",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()
        .map_err(db_error)?
        .unwrap_or_default();
    if rev.is_none_or(|r| r == 0 || r >= now.revision) {
        return Ok(());
    }
    let mut d: Value = serde_json::from_str(&draft).unwrap_or(Value::Null);
    let mine = d["text"].as_str().unwrap_or(&updated).to_string();
    let Some(both) = crate::merge::merge(&old, &mine, &now.text).filter(|b| *b != now.text) else {
        return Ok(());
    };
    if d["text"].is_string() {
        d["text"] = both.into();
        db.0.execute(
            "UPDATE page SET old=?2,updated=?2,draft=?3,revision=?4,notes=?5 WHERE id=?1",
            params![
                id,
                now.text,
                d.to_string(),
                now.revision,
                json!([both_note(&now.author)]).to_string()
            ],
        )
        .map_err(db_error)?;
    } else {
        db.0.execute(
            "UPDATE page SET old=?2,updated=?3,revision=?4,notes=?5 WHERE id=?1",
            params![
                id,
                now.text,
                both,
                now.revision,
                json!([both_note(&now.author)]).to_string()
            ],
        )
        .map_err(db_error)?;
    }
    Ok(())
}

/// Creates a page that does not exist yet. If it exists by now, nothing happens.
pub(super) async fn make_new(
    state: &AppState,
    settings: &crate::db::Settings,
    id: i64,
    title: &str,
    text: &str,
    summary: &str,
) -> Res<Storage> {
    let mut r = state
        .logged_in(settings)
        .await?
        .make_page(title, text, summary, settings.botflag)
        .await;
    if matches!(&r, Err(e) if e == SESSION_EXPIRED) {
        state.session.lock().await.clear();
        r = state
            .logged_in(settings)
            .await?
            .make_page(title, text, summary, settings.botflag)
            .await;
    }
    let (pid, o) = r?;
    if matches!(o, Storage::Succeeded(_)) {
        state
            .db()
            .0
            .execute("UPDATE page SET page_id=?2 WHERE id=?1", params![id, pid])
            .map_err(db_error)?;
    }
    Ok(o)
}

pub(super) async fn skip_op(
    s: &AppState,
    i: &crate::db::Settings,
    id: i64,
    text: &str,
    summary: &str,
    minor: bool,
) -> Res<Storage> {
    let _slot = s.saving.lock().await;
    let (pid, rev, title): (i64, i64, String) = s
        .db()
        .0
        .query_row(
            "SELECT page_id,revision,title FROM page WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(db_error)?;
    s.verify_stopswitch(i, s.logged_in(i).await?.as_ref())
        .await?;
    s.wait_turn(i).await;
    if pid == 0 {
        return make_new(s, i, id, &title, text, summary).await;
    }
    let r = s
        .logged_in(i)
        .await?
        .edit_page(pid, rev, text, summary, minor, i.botflag)
        .await;
    if matches!(&r, Err(e) if e == SESSION_EXPIRED) {
        s.session.lock().await.clear();
        return s
            .logged_in(i)
            .await?
            .edit_page(pid, rev, text, summary, minor, i.botflag)
            .await;
    }
    r
}
