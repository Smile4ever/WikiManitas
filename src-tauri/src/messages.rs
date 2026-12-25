//! New messages on the talk page of the user.
use crate::preferences::account;
use crate::state::AppState;
use crate::Res;
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
pub(crate) struct Message {
    pub(crate) title: String,
    pub(crate) who: String,
    pub(crate) what: String,
    /// Empty for the default wiki.
    pub(crate) wiki: String,
}

/// The first new message on the talk page of the account for edits by hand, on the wikis of the open tabs.
#[tauri::command]
pub(crate) async fn message(
    state: State<'_, AppState>,
    wikis: Vec<String>,
) -> Res<Option<Message>> {
    let mut failed = None;
    for wiki in &wikis {
        match on(&state, wiki).await {
            Ok(None) => {}
            Ok(found) => return Ok(found),
            // One wiki that is out of reach does not hide the messages of the others.
            Err(e) => failed = Some(e),
        }
    }
    failed.map_or(Ok(None), Err)
}

async fn on(state: &AppState, wiki: &str) -> Res<Option<Message>> {
    let settings = state.db().settings()?.for_wiki(wiki)?.as_main_account();
    if settings.user.trim().is_empty() {
        return Ok(None);
    }
    let there = state.logged_in(&settings).await?;
    if !there.has_message().await? {
        return Ok(None);
    }
    let title = format!("User talk:{}", account(&settings));
    let (_, who, what) = there.last_revision(&title).await?;
    Ok(Some(Message {
        title,
        who,
        what,
        wiki: settings.tab(),
    }))
}

#[tauri::command]
pub(crate) async fn message_read(state: State<'_, AppState>, wiki: String) -> Res<()> {
    let settings = state.db().settings()?.for_wiki(&wiki)?.as_main_account();
    state.logged_in(&settings).await?.message_read().await
}
