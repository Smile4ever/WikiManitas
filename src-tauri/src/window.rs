//! The windows of the app. The first one is called "main"; the others show the same interface with tabs of their own.
//!
//! Every window tells here which pages and tasks it has open, so that a draft is never edited in two windows at the same time.
use crate::{browser, state::AppState, workbench::schedule, Res};
use std::sync::{
    atomic::{AtomicUsize, Ordering::SeqCst},
    Mutex, MutexGuard, OnceLock,
};
use tauri::{AppHandle, Emitter, Manager, State, Webview};

const FIRST: &str = "main";
const MORE: &str = "window-";

struct Open {
    label: String,
    /// The tabs, as JSON from the interface. Those of the first window are in the database.
    tabs: String,
    /// What those tabs have open, such as "page en.wikipedia.org Coffee".
    keys: Vec<String>,
}
/// The windows that are open; the one you used last comes first.
static OPEN: Mutex<Vec<Open>> = Mutex::new(Vec::new());
static APP: OnceLock<AppHandle> = OnceLock::new();

fn open() -> MutexGuard<'static, Vec<Open>> {
    OPEN.lock().unwrap_or_else(|e| e.into_inner())
}
/// Is this a window of the app itself, and not one with a website?
pub(crate) fn is_app(label: &str) -> bool {
    label == FIRST || label.starts_with(MORE)
}
pub(crate) fn several() -> bool {
    open().len() > 1
}
/// The names of the windows, the one you used last first.
pub(crate) fn labels() -> Vec<String> {
    open().iter().map(|w| w.label.clone()).collect()
}
fn to_front(list: &mut [Open], label: &str) {
    if let Some(n) = list.iter().position(|w| w.label == label) {
        list[..=n].rotate_right(1);
    }
}
/// The other window that has this open.
fn elsewhere(list: &[Open], key: &str, own: &str) -> Option<String> {
    list.iter()
        .find(|w| w.label != own && w.keys.iter().any(|k| k == key))
        .map(|w| w.label.clone())
}

fn build(app: &AppHandle, label: &str, tabs: String) -> tauri::Result<()> {
    let _ = APP.set(app.clone());
    let mut config = app.config().app.windows[0].clone();
    config.label = label.into();
    open().insert(
        0,
        Open {
            label: label.into(),
            tabs,
            keys: vec![],
        },
    );
    let made = tauri::WebviewWindowBuilder::from_config(app, &config).and_then(|w| {
        w.on_new_window(browser::from_app(app, label.into()))
            .build()
    });
    if made.is_err() {
        open().retain(|w| w.label != label);
    }
    made.map(|_| ())
}
/// The first window. Made here and not by the configuration, because only then it can get a function for new windows.
pub(crate) fn first(app: &AppHandle) -> tauri::Result<()> {
    build(app, FIRST, String::new())
}
pub(crate) fn happened(window: &tauri::Window, event: &tauri::WindowEvent) {
    match event {
        // With the last window the app ends, and with it the scheduled task. The window asks first.
        #[cfg(desktop)]
        tauri::WindowEvent::CloseRequested { api, .. }
            if is_app(window.label()) && !several() && schedule::runs_now() =>
        {
            api.prevent_close();
            let _ = window.unminimize();
            let _ = window.set_focus();
            let _ = window.emit_to(window.label(), "closing", ());
        }
        tauri::WindowEvent::Focused(true) => to_front(&mut open(), window.label()),
        tauri::WindowEvent::Destroyed => open().retain(|w| w.label != window.label()),
        _ => {}
    }
}
/// Tells the windows that something they share has changed. With one window there is nobody to tell.
pub(crate) fn tell(what: &'static str) {
    if !several() {
        return;
    }
    if let Some(app) = APP.get().cloned() {
        // Not here: whoever calls this can have the database locked.
        tauri::async_runtime::spawn(async move { app.emit(what, ()) });
    }
}

/// Opens another window with these tabs, or with only the start screen.
#[tauri::command]
pub(crate) async fn window_open(app: AppHandle, tabs: String) -> Res<()> {
    static NUMBER: AtomicUsize = AtomicUsize::new(1);
    if cfg!(mobile) {
        return Err("This does not work on this computer.".into());
    }
    let label = format!("{MORE}{}", NUMBER.fetch_add(1, SeqCst));
    build(&app, &label, tabs).map_err(|e| format!("The window could not open: {e}"))
}

/// Closes this window, also while a scheduled task runs: you were asked.
#[tauri::command]
pub(crate) fn window_close(window: tauri::Window) -> Res<()> {
    #[cfg(desktop)]
    window.destroy().map_err(|e| e.to_string())?;
    #[cfg(mobile)]
    let _ = window;
    Ok(())
}

/// What the tabs of this window have open.
#[tauri::command]
pub(crate) fn window_keys(webview: Webview, keys: Vec<String>) {
    if let Some(w) = open().iter_mut().find(|w| w.label == webview.label()) {
        w.keys = keys;
    }
}

/// Is this open in another window? Then that one comes in front, with the tab.
#[tauri::command]
pub(crate) fn window_find(app: AppHandle, webview: Webview, key: String) -> bool {
    let Some(label) = elsewhere(&open(), &key, webview.label()) else {
        return false;
    };
    let _ = app.emit_to(label.as_str(), "show-tab", key);
    #[cfg(desktop)]
    if let Some(w) = app.get_window(&label) {
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
    true
}

/// Open tabs, as JSON from the window. Only places, no page texts.
#[tauri::command]
pub(crate) fn tabs(webview: Webview, state: State<AppState>) -> Res<Option<String>> {
    if webview.label() == FIRST {
        return state.db().value("tabs");
    }
    let list = open();
    let own = list.iter().find(|w| w.label == webview.label());
    Ok(own.map(|w| w.tabs.clone()))
}

/// The tabs of the first window come back when the app starts. Another window only keeps them while it is open.
#[tauri::command]
pub(crate) fn tabs_save(webview: Webview, state: State<AppState>, tabs: String) -> Res<()> {
    if webview.label() == FIRST {
        return state.db().set_value("tabs", &tabs);
    }
    if let Some(w) = open().iter_mut().find(|w| w.label == webview.label()) {
        w.tabs = tabs;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn window(label: &str, keys: &[&str]) -> Open {
        Open {
            label: label.into(),
            tabs: String::new(),
            keys: keys.iter().map(|k| k.to_string()).collect(),
        }
    }
    #[test]
    fn a_page_is_found_in_another_window_only() {
        let list = [
            window("main", &["page a"]),
            window("window-1", &["page b", "settings"]),
        ];
        assert_eq!(
            elsewhere(&list, "page b", "main").as_deref(),
            Some("window-1")
        );
        assert_eq!(elsewhere(&list, "page a", "main"), None);
        assert_eq!(elsewhere(&list, "page c", "main"), None);
    }
    #[test]
    fn the_window_you_used_last_comes_first() {
        let mut list = ["main", "window-1", "window-2"].map(|l| window(l, &[]));
        to_front(&mut list, "window-2");
        to_front(&mut list, "quarry");
        assert_eq!(
            list.map(|w| w.label),
            ["window-2", "main", "window-1"].map(String::from)
        );
    }
    #[test]
    fn a_window_with_a_website_is_not_the_app() {
        assert!(is_app("main") && is_app("window-3"));
        assert!(!is_app("quarry") && !is_app("iabot"));
    }
}
