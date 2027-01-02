//! One page on the review screen: reading it, notes, drafts and status.
use super::compute::{along_program, dry};
use super::groups::MATCHES;
use super::COLS;
use super::{row, settings_for_task, ListRow};
use crate::db::{db_error, Settings};
use crate::links;
use crate::rules::{self};
use crate::{quarry, state::AppState, wiki::Wiki, wikidata, Res};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use serde_json::{json, Value};
use tauri::{AppHandle, State};

#[derive(Serialize)]
pub struct Full {
    #[serde(flatten)]
    pub(super) row: ListRow,
    pub(super) old: String,
    pub(super) updated: String,
    /// Empty on the home wiki.
    wiki: String,
    dp: Value,
    notes: Vec<String>,
    pub(super) summary: String,
    pub(super) minor: bool,
    pub(super) new_revision: Option<i64>,
    /// Your own text that is not approved yet (JSON), or empty.
    drafttext: String,
    reject_reason: String,
}

/// What you decided about a link that is marked as dead while its site responds.
#[derive(Serialize)]
pub struct Settled {
    text: String,
    summary: String,
    note: Option<String>,
}
async fn settle(settings: &Settings, text: &str, url: &str, works: bool) -> Res<Settled> {
    let (text, note) = links::settle(&settings.real_host(), text, url, works).await?;
    let language = settings.wikilanguage();
    let summary = if works {
        links::unmarked(language).into()
    } else {
        rules::phrases::translate("archive link for 1 dead link", language)
    };
    Ok(Settled {
        text,
        summary,
        note,
    })
}
/// The same for a text that is open.
#[tauri::command]
pub async fn link_settle(
    state: State<'_, AppState>,
    wiki: String,
    text: String,
    url: String,
    works: bool,
) -> Res<Settled> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    settle(&settings, &text, &url, works).await
}
/// For a page that was skipped: it becomes a proposal, which you review like the others.
#[tauri::command]
pub async fn page_link_settle(
    state: State<'_, AppState>,
    id: i64,
    url: String,
    works: bool,
) -> Res<()> {
    let p = fetch(&state, id)?;
    let settings = settings_for_task(&state, p.row.task_id)?;
    let w = Wiki::new(&settings.api_url, &settings.user)?;
    let found = w.pages(std::slice::from_ref(&p.row.title)).await?;
    let now = found.into_iter().next().ok_or("Page does not exist")?.1;
    let new = settle(&settings, &now.text, &url, works).await?;
    // The message that this answers ends with the address.
    let mut notes = p.notes;
    notes.retain(|n| !n.ends_with(&format!(": {url}")));
    notes.extend(new.note);
    let n = state.db().0.execute(
        "UPDATE page SET status='ready',reason='',page_id=?2,revision=?3,old=?4,updated=?5,actions=?6,notes=?7,summary=?8,causes=?9,dp='[]',draft='',computed='',adjusted=0,reject_reason='',changed=CURRENT_TIMESTAMP WHERE id=?1 AND status='skipped'",
        params![id, now.id, now.revision, now.text, new.text, json!([new.summary]).to_string(), json!(notes).to_string(), new.summary, json!(["Dead links"]).to_string()],
    ).map_err(db_error)?;
    if n == 0 {
        return Err("This page is no longer in the list.".into());
    }
    Ok(())
}

/// Stores an unfinished edit; an empty text clears it.
#[tauri::command]
pub fn page_draft(state: State<AppState>, id: i64, draft: String) -> Res<()> {
    state
        .db()
        .0
        .execute(
            "UPDATE page SET draft=?2 WHERE id=?1 AND status IN ('ready','trial')",
            params![id, draft],
        )
        .map(|_| ())
        .map_err(db_error)
}

/// At most 500 pages, one status after the other; `find` looks through all of them, and `cause` keeps those that one part changed.
#[tauri::command]
pub fn pages(
    state: State<AppState>,
    id: i64,
    statuses: Vec<String>,
    find: Option<String>,
    cause: Option<String>,
) -> Res<Vec<ListRow>> {
    let db = state.db();
    let find = find.unwrap_or_default();
    let cause = cause.unwrap_or_default();
    let mut all = vec![];
    for status in statuses {
        let order = if matches!(
            status.as_str(),
            "published" | "trial" | "rejected" | "reverted"
        ) {
            "changed DESC,id DESC"
        } else {
            "sequence,id"
        };
        let mut q =
        db.0.prepare(&format!(
            "SELECT {COLS} FROM page WHERE task_id=?1 AND status=?2 AND {MATCHES} ORDER BY {order} LIMIT ?4"
        ))
        .map_err(db_error)?;
        let left = 500 - all.len() as i64;
        let r: Vec<ListRow> = q
            .query_map(params![id, status, find.trim(), left, cause], row)
            .map_err(db_error)?
            .collect::<Result<_, _>>()
            .map_err(db_error)?;
        all.extend(r);
    }
    Ok(all)
}

pub(super) fn fetch(state: &AppState, id: i64) -> Res<Full> {
    state.db().0.query_row(&format!("SELECT {COLS},old,updated,summary,minor,new_revision,reject_reason FROM page WHERE id=?1"), [id], |r| {
        let m: String = r.get(6)?;
        Ok(Full { wiki: String::new(), row: row(r)?, notes: serde_json::from_str(&m).unwrap_or_default(), dp: serde_json::from_str(&r.get::<_, String>(7)?).unwrap_or(json!([])), drafttext: r.get(8)?, old: r.get(11)?, updated: r.get(12)?, summary: r.get(13)?, minor: r.get(14)?, new_revision: r.get(15)?, reject_reason: r.get(16)? })
    }).optional().map_err(db_error)?.ok_or("This page is no longer in the list.".into())
}

#[tauri::command]
pub fn page(state: State<AppState>, id: i64) -> Res<Full> {
    let mut p = fetch(&state, id)?;
    // A removed wiki must not prevent reading; saving it does.
    let (wiki, here) = {
        let db = state.db();
        (
            db.0.query_row("SELECT wiki FROM task WHERE id=?1", [p.row.task_id], |r| {
                r.get::<_, String>(0)
            })
            .map_err(db_error)?,
            db.settings()?.host(),
        )
    };
    p.wiki = if wiki == here { String::new() } else { wiki };
    Ok(p)
}

#[tauri::command]
pub fn page_notes(state: State<AppState>, id: i64, text: String) -> Res<Vec<String>> {
    Ok(rules::summary::notes_by_hand(
        &fetch(&state, id)?.old,
        &text,
    ))
}

/// The rules of the task once more, on the text as you changed it.
#[tauri::command]
pub async fn page_rules(state: State<'_, AppState>, id: i64, text: String) -> Res<String> {
    let p = fetch(&state, id)?;
    let (mut t, typos) = dry(&state, p.row.task_id)?;
    // Without the data of this page, the rules would put their placeholders in the text.
    if quarry::used(&t) {
        let row: String = state
            .db()
            .0
            .query_row("SELECT source_row FROM page WHERE id=?1", [id], |r| {
                r.get(0)
            })
            .map_err(db_error)?;
        t = quarry::task_along(&t, &row);
    }
    if wikidata::used(&t) {
        let settings = settings_for_task(&state, p.row.task_id)?;
        let wiki = Wiki::new(&settings.api_url, &settings.user)?;
        let title = &p.row.title;
        let items =
            wikidata::items(&settings, &wiki, std::slice::from_ref(title), || false).await?;
        t = wikidata::task_along(&t, items.get(title));
    }
    if crate::classes::used(&t) {
        let settings = settings_for_task(&state, p.row.task_id)?;
        let wiki = Wiki::new(&settings.api_url, &settings.user)?;
        let title = &p.row.title;
        let subjects = crate::classes::subjects(&wiki, std::slice::from_ref(title)).await?;
        let class = crate::classes::find(&wiki, &t, &text, subjects.get(title)).await?;
        t = crate::classes::task_along(&t, &class);
    }
    match along_program(&t, &p.row.title, &text, &typos).await? {
        Ok(u) => Ok(u.text),
        Err(why) => Err(why.into()),
    }
}

/// Reject, put a rejected proposal back, or put back in the queue.
#[tauri::command]
pub fn page_status(state: State<AppState>, id: i64, status: String, reason: String) -> Res<()> {
    if status == "ready" {
        // Undoes a rejection: the proposal is still there.
        let n = state.db().0.execute("UPDATE page SET status='ready',reject_reason='',changed=CURRENT_TIMESTAMP WHERE id=?1 AND status='rejected' AND updated<>'' AND updated<>old", [id]).map_err(db_error)?;
        return if n == 0 {
            Err("This page has already been handled.".into())
        } else {
            Ok(())
        };
    }
    if !matches!(status.as_str(), "rejected" | "waiting") {
        return Err("Unknown status".into());
    }
    if status == "waiting" && state.db().0.execute("DELETE FROM page WHERE id=?1 AND is_list=1 AND status NOT IN ('published','saving','reverted')", [id]).map_err(db_error)? > 0 {
        return Ok(());
    }
    let n = state.db().0.execute("UPDATE page SET status=?2,reason='',reject_reason=?3,changed=CURRENT_TIMESTAMP WHERE id=?1 AND status NOT IN ('published','saving','reverted')", params![id, status, reason.trim().chars().take(300).collect::<String>()]).map_err(db_error)?;
    if n == 0 {
        Err("This page has already been handled.".into())
    } else {
        Ok(())
    }
}

#[tauri::command]
pub fn open_page(app: AppHandle, state: State<AppState>, id: i64, what: String) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let p = fetch(&state, id)?;
    let settings = settings_for_task(&state, p.row.task_id)?;
    let mut u = url::Url::parse(&settings.api_url.replace("api.php", "index.php"))
        .map_err(|_| "Invalid API address")?;
    match (what.as_str(), p.new_revision) {
        ("edit", Some(r)) => {
            u = crate::browser::diff_address(u.as_str(), &p.row.title, r, None)?;
        }
        // The logs of the wiki: moves, deletions and protections.
        ("logs", _) => {
            u.query_pairs_mut()
                .append_pair("title", "Special:Log")
                .append_pair("page", &p.row.title);
        }
        ("links", _) => {
            u.query_pairs_mut()
                .append_pair("title", &format!("Special:WhatLinksHere/{}", p.row.title));
        }
        ("history", _) => {
            u.query_pairs_mut()
                .append_pair("title", &p.row.title)
                .append_pair("action", "history");
        }
        _ => {
            u.query_pairs_mut().append_pair("title", &p.row.title);
        }
    }
    app.opener()
        .open_url(u.as_str(), None::<&str>)
        .map_err(|e| e.to_string().into())
}
