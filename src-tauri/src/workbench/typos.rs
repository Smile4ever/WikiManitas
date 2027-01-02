//! Spelling lists on the wiki (AutoWikiBrowser's RegExTypoFix).
use crate::db::db_error;
use crate::rules::{self, Rule};
use crate::wiki::Wiki;
use crate::{state::AppState, Res};
use rusqlite::{params, OptionalExtension};
use tauri::State;

/// Fetches a spelling list from a wiki page and stores it for all tasks that use it.
#[tauri::command]
pub async fn typo_load(state: State<'_, AppState>, wiki: String, title: String) -> Res<String> {
    if title.trim().is_empty() {
        return Err("Enter a title.".into());
    }
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    fetch_typos(&state, &settings, title.trim())
        .await
        .map(|(n, bad)| {
            format!(
                "{n} spelling rules loaded.{}",
                if bad > 0 {
                    format!(" {bad} rules are invalid and were skipped.")
                } else {
                    String::new()
                }
            )
        })
}

/// Name a spelling list is stored under; the same title on another wiki is another list.
pub(super) fn typokey(settings: &crate::db::Settings, title: &str) -> String {
    settings.other.as_ref().map_or_else(
        || title.trim().to_string(),
        |a| format!("{}|{}", a.host, title.trim()),
    )
}

pub(super) async fn fetch_typos(
    state: &AppState,
    settings: &crate::db::Settings,
    title: &str,
) -> Res<(usize, usize)> {
    let p = Wiki::new(&settings.api_url, &settings.user)?
        .pages(&[title.to_string()])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| format!("The page {title} does not exist."))?
        .1;
    let every = rules::importing::importfile(&p.text);
    let n = every.len();
    let good: Vec<Rule> = tokio::task::spawn_blocking(move || {
        every
            .into_iter()
            .filter(|r| rules::pattern::errors(r, 0).is_empty())
            .collect()
    })
    .await
    .map_err(|e| e.to_string())?;
    if good.is_empty() {
        return Err(format!("No <Typo> rules found on {title}.").into());
    }
    state
        .db()
        .0
        .execute(
            "INSERT OR REPLACE INTO typolist VALUES(?1,?2,?3,date('now','localtime'))",
            params![
                typokey(settings, title),
                serde_json::to_string(&good).map_err(db_error)?,
                good.len() as i64
            ],
        )
        .map_err(db_error)?;
    Ok((good.len(), n - good.len()))
}

#[tauri::command]
pub fn typo_info(
    state: State<AppState>,
    wiki: String,
    title: String,
) -> Res<Option<(i64, String)>> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    state
        .db()
        .0
        .query_row(
            "SELECT count,refreshed FROM typolist WHERE title=?1",
            [typokey(&settings, &title)],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(db_error)
}
