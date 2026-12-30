//! Telling the interface how far a long action is.
use serde::Serialize;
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
    if let Some(w) = crate::main_window(app).filter(|w| !w.is_focused().unwrap_or(true)) {
        let _ = w.request_user_attention(Some(tauri::UserAttentionType::Informational));
    }
}

/// The same as a notification of the system, with what came of it. Not when a window of the app is in front: there you see it already.
#[tauri::command]
pub(crate) fn notify(app: AppHandle, title: String, text: String) {
    #[cfg(mobile)]
    let _ = (app, title, text);
    #[cfg(desktop)]
    {
        use tauri_plugin_notification::NotificationExt;
        let front = crate::window::labels()
            .iter()
            .filter_map(|l| tauri::Manager::get_window(&app, l))
            .any(|w| w.is_focused().unwrap_or(false));
        if !front {
            // Without notifications on this computer, the line at the bottom of the window still says it.
            let _ = app.notification().builder().title(title).body(text).show();
        }
    }
}

pub(crate) fn report(app: &AppHandle, text: String, ready: usize, total: usize) {
    let _ = app.emit("progress", Progress { text, ready, total });
}
