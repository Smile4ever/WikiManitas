//! The history of a page inside the app: which edits there were, and the text of each version.
use crate::{vandal::Edit, wiki::Wiki, AppState, Res};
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
    s: State<'_, AppState>,
    wiki: String,
    title: String,
    from: i64,
) -> Res<Edits> {
    let i = s.db().settings()?.for_wiki(&wiki)?;
    let mut edits = Wiki::new(&i.api_url, &i.user)?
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
pub async fn revision_text(s: State<'_, AppState>, wiki: String, rev: i64) -> Res<String> {
    let i = s.db().settings()?.for_wiki(&wiki)?;
    Wiki::new(&i.api_url, &i.user)?.revisiontext(rev).await
}
