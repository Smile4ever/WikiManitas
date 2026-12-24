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
}

/// A new message on the talk page of the account for edits by hand, on the home wiki.
#[tauri::command]
pub(crate) async fn message(state: State<'_, AppState>) -> Res<Option<Message>> {
    let settings = state.db().settings()?.as_main_account();
    if settings.user.trim().is_empty() {
        return Ok(None);
    }
    let wiki = state.logged_in(&settings).await?;
    if !wiki.has_message().await? {
        return Ok(None);
    }
    let title = format!("User talk:{}", account(&settings));
    let (_, who, what) = wiki.last_revision(&title).await?;
    Ok(Some(Message { title, who, what }))
}

#[tauri::command]
pub(crate) async fn message_read(state: State<'_, AppState>) -> Res<()> {
    let settings = state.db().settings()?.as_main_account();
    state.logged_in(&settings).await?.message_read().await
}
