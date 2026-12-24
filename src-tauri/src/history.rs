//! The history of a page inside the app: which edits there were, and the text of each version.
use crate::{state::AppState, vandal::Edit, wiki::Wiki, Res};
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
pub struct Edits {
    pub edits: Vec<Edit>,
    /// The next older version, or null after the first version of the page.
    pub next: Option<i64>,
}

/// 49 edits, newest first; `from` is a revision, or 0 to begin at the newest.
#[tauri::command]
pub async fn page_history(
    state: State<'_, AppState>,
    wiki: String,
    title: String,
    from: i64,
) -> Res<Edits> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let mut edits = Wiki::new(&settings.api_url, &settings.user)?
        .edits_from(&title, from)
        .await?;
    // The size of an edit follows from the version before it, so the last one waits for the next request.
    let next = if edits.len() == 50 {
        edits.pop().map(|e| e.rev)
    } else {
        None
    };
    Ok(Edits { edits, next })
}

#[tauri::command]
pub async fn revision_text(state: State<'_, AppState>, wiki: String, rev: i64) -> Res<String> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    Wiki::new(&settings.api_url, &settings.user)?
        .revisiontext(rev)
        .await
}
