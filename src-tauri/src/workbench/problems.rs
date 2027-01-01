//! Problem lists on the wiki: loading their points into a task, and ticking off what is done.
use super::list::{add_titles_to, combine, titles_from};
use super::settings_for_task;
use super::storage::clear;
use crate::db::db_error;
use crate::rules::{self};
use crate::wiki::Wiki;
use crate::{problemlist, quarry, state::AppState, Res};
use rusqlite::params;
use serde_json::json;
use tauri::State;

/// Reads a problem list: adds new pages, updates details, removes points that vanished.
#[tauri::command]
pub async fn problemlist_load(
    state: State<'_, AppState>,
    id: i64,
    title: String,
    heading: String,
    mode: String,
) -> Res<String> {
    let _busy = state.start_on(id)?;
    Ok(load(&state, id, title, heading, mode).await?.0)
}

/// The caller holds the running task. Also returns how many days old a result of Quarry is; zero for a page of the wiki.
pub(super) async fn load(
    state: &AppState,
    id: i64,
    title: String,
    heading: String,
    mode: String,
) -> Res<(String, i64)> {
    let settings = settings_for_task(state, id)?;
    let wiki = Wiki::new(&settings.api_url, &settings.user)?;
    if let Some(b) = quarry::Source::parse(&title) {
        // For Quarry the heading is the column with the page.
        let (rows, lost, days) = b.fetch(&wiki, &settings, heading.trim()).await?;
        let lost = if lost > 0 {
            format!(" {lost} rows without a usable page were left out.")
        } else {
            String::new()
        };
        if mode != "add" {
            let titles = rows.into_iter().map(|r| r.title).collect::<Vec<_>>();
            return Ok((combine(state, id, &titles, &mode)? + &lost, days));
        }
        let points = rows
            .into_iter()
            .map(|r| {
                (
                    r.title,
                    r.note,
                    serde_json::to_string(&r.values).unwrap_or_default(),
                )
            })
            .collect();
        let said = set_points(state, id, &b.to_string(), heading.trim(), points)?;
        return Ok((said + &lost, days));
    }
    let title = titles_from(&title)
        .into_iter()
        .next()
        .ok_or("Enter the title or address of a wiki page.")?;
    let p = wiki
        .pages(std::slice::from_ref(&title))
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| format!("The page {title} does not exist."))?
        .1;
    let points = problemlist::read(&p.text, &heading)?
        .into_iter()
        .map(|p| (p.title, p.problem, String::new()))
        .collect();
    Ok((set_points(state, id, &p.title, heading.trim(), points)?, 0))
}

/// Brings the task in line with the list: adds new points, removes vanished points that were not handled yet.
pub(super) fn set_points(
    state: &AppState,
    id: i64,
    source: &str,
    heading: &str,
    points: Vec<(String, String, String)>,
) -> Res<String> {
    let updated = add_titles_to(
        state,
        id,
        &points.iter().map(|p| p.0.clone()).collect::<Vec<_>>(),
    )?;
    let mut db = state.db();
    let tx = db.0.transaction().map_err(db_error)?;
    tx.execute(
        "UPDATE task SET problemlist=?2,problem_heading=?3 WHERE id=?1",
        params![id, source, heading],
    )
    .map_err(db_error)?;
    // from_list=2 is temporary: seen in this version of the list.
    for (title, problem, row) in &points {
        tx.execute("UPDATE page SET problem_note=?3,source_row=?4,from_list=2 WHERE task_id=?1 AND title=?2", params![id, title, problem, row]).map_err(db_error)?;
    }
    let dropped = tx.execute("DELETE FROM page WHERE task_id=?1 AND from_list=1 AND status IN ('waiting','skipped','error')", [id]).map_err(db_error)?;
    tx.execute(
        "UPDATE page SET from_list=1 WHERE task_id=?1 AND from_list=2",
        [id],
    )
    .map_err(db_error)?;
    tx.commit().map_err(db_error)?;
    Ok(format!(
        "{} pages on the problem list, {updated} new in the task.{}",
        points.len(),
        if dropped > 0 {
            format!(" {dropped} are no longer on it and have been removed.")
        } else {
            String::new()
        }
    ))
}

/// Prepares a proposal to take published pages off the problem list. Approving is up to the user.
#[tauri::command]
pub async fn problemlist_finish(state: State<'_, AppState>, id: i64, strike: bool) -> Res<String> {
    clear(&state)?;
    let settings = settings_for_task(&state, id)?;
    let (title, heading): (String, String) = state
        .db()
        .0
        .query_row(
            "SELECT problemlist,problem_heading FROM task WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(db_error)?;
    if title.starts_with("quarry:") {
        return Err("A Quarry result cannot be ticked off. Run the query there again.".into());
    }
    let ready: std::collections::HashSet<String> = {
        let db = state.db();
        let mut q = db
            .0
            .prepare("SELECT title FROM page WHERE task_id=?1 AND status='published' AND is_list=0")
            .map_err(db_error)?;
        let r = q
            .query_map([id], |r| r.get(0))
            .map_err(db_error)?
            .collect::<Result<_, _>>()
            .map_err(db_error)?;
        r
    };
    let p = Wiki::new(&settings.api_url, &settings.user)?
        .pages(std::slice::from_ref(&title))
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| format!("The page {title} does not exist."))?
        .1;
    let (updated, n, over) =
        problemlist::finish(&p.text, &heading, &|t| ready.contains(t), strike)?;
    if n == 0 {
        return Err(if over > 0 {
            "The app cannot strike through table rows and points with sub-lines. Choose removing."
                .into()
        } else {
            "No published pages of this task are on the list any more.".into()
        });
    }
    let what = format!(
        "{n} done {} {}",
        if n == 1 { "page" } else { "pages" },
        if strike {
            "struck through"
        } else {
            "removed from the list"
        }
    );
    let summary = rules::phrases::translate(&what, settings.wikilanguage());
    let mut notes = rules::summary::notes(&p.text, &updated);
    if over > 0 {
        notes.push(format!(
            "{over} table rows or points with sub-lines were not struck through."
        ));
    }
    let k = state.db().0.execute(
        "INSERT INTO page(task_id,title,status,page_id,revision,old,updated,actions,notes,summary,is_list) VALUES(?1,?2,'ready',?3,?4,?5,?6,?7,?8,?9,1)
         ON CONFLICT(task_id,title) DO UPDATE SET status='ready',reason='',page_id=?3,revision=?4,old=?5,updated=?6,actions=?7,notes=?8,summary=?9,is_list=1,draft='',dp='[]',causes='[]',adjusted=0,new_revision=NULL,reject_reason='' WHERE status<>'saving'",
        params![id, p.title, p.id, p.revision, p.text, updated, json!([what]).to_string(), json!(notes).to_string(), summary]).map_err(db_error)?;
    if k == 0 {
        return Err("The problem list is being saved; try again in a moment.".into());
    }
    Ok(format!("{what}: the proposal is ready under Review."))
}
