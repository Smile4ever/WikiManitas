//! Telling the interface how far a long action is.
use serde::Serialize;
#[cfg(desktop)]
use tauri::Manager;
use tauri::{AppHandle, Emitter};

#[derive(Clone, Serialize)]
pub(crate) struct Progress {
    pub(crate) text: String,
    pub(crate) ready: usize,
    pub(crate) total: usize,
}

/// Something that took a while is finished: the button in the taskbar asks for attention if you are in another program.
pub(crate) fn finished(app: &AppHandle) {
    #[cfg(mobile)]
    let _ = app;
    #[cfg(desktop)]
    if let Some(w) = app
        .get_webview_window("main")
        .filter(|w| !w.is_focused().unwrap_or(true))
    {
        let _ = w.request_user_attention(Some(tauri::UserAttentionType::Informational));
    }
}

pub(crate) fn report(app: &AppHandle, text: String, ready: usize, total: usize) {
    let _ = app.emit("progress", Progress { text, ready, total });
}
