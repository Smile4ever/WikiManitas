//! The windows of the app. The first one is called "main"; the others show the same interface with tabs of their own.
//!
//! Every window tells here which pages and tasks it has open, so that a draft is never edited in two windows at the same time.
use crate::{browser, running, state::AppState, Res};
use serde::Serialize;
use std::sync::{
    atomic::{AtomicUsize, Ordering::SeqCst},
    Mutex, MutexGuard, OnceLock,
};
#[cfg(desktop)]
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State, Webview};

const FIRST: &str = "main";
const MORE: &str = "window-";

struct Open {
    label: String,
    /// The tabs, as JSON from the interface. Those of the first window are in the database.
    tabs: String,
    /// What those tabs have open, such as "page en.wikipedia.org Coffee".
    keys: Vec<String>,
    /// It waits for the long job that it asked for.
    busy: bool,
    /// Since when it has not answered that it asks you about closing.
    #[cfg(desktop)]
    asked: Option<Instant>,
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
            busy: false,
            #[cfg(desktop)]
            asked: None,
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
/// What is lost when this window closes now.
fn lost(state: &AppState, label: &str) -> Vec<running::Work> {
    let busy = open().iter().any(|w| w.label == label && w.busy);
    running::lost(running::now(state), label, !several(), busy)
}
/// Whether the window may ask you first. A page that crashed cannot: when it did not answer the last time, it closes.
#[cfg(desktop)]
fn may_ask(asked: &mut Option<Instant>, now: Instant) -> bool {
    const ANSWER: Duration = Duration::from_secs(2);
    let since = *asked.get_or_insert(now);
    now.duration_since(since) < ANSWER
}
/// Has the window ask about what is lost. False if it can close right away.
#[cfg(desktop)]
fn asks(window: &tauri::Window) -> bool {
    let label = window.label();
    let Some(state) = window.try_state::<AppState>() else {
        return false;
    };
    if lost(&state, label).is_empty() {
        return false;
    }
    open()
        .iter_mut()
        .find(|w| w.label == label)
        .is_some_and(|w| may_ask(&mut w.asked, Instant::now()))
}
pub(crate) fn happened(window: &tauri::Window, event: &tauri::WindowEvent) {
    match event {
        // With the last window the app ends, and with it all work. Another window can wait for an answer. It asks first.
        #[cfg(desktop)]
        tauri::WindowEvent::CloseRequested { api, .. }
            if is_app(window.label()) && asks(window) =>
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
    build(&app, &label, tabs).map_err(|e| format!("The window could not open: {e}").into())
}

#[derive(Serialize)]
pub(crate) struct Lost {
    /// Closing this window ends the app.
    last: bool,
    work: Vec<Row>,
}
#[derive(Serialize)]
struct Row {
    kind: running::Kind,
    name: String,
}
/// What is lost when this window closes now, for the question about it. Asking for this shows that the page still works.
#[tauri::command(async)]
pub(crate) fn window_work(webview: Webview, state: State<AppState>) -> Lost {
    let work = lost(&state, webview.label());
    let work = if work.is_empty() {
        vec![]
    } else {
        let db = state.db();
        let row = |w: &running::Work| Row {
            kind: w.kind,
            name: running::name(&db, w),
        };
        work.iter().map(row).collect()
    };
    #[cfg(desktop)]
    if let Some(w) = open().iter_mut().find(|w| w.label == webview.label()) {
        w.asked = None;
    }
    Lost {
        last: !several(),
        work,
    }
}

/// Does this window wait for the long job?
#[tauri::command]
pub(crate) fn window_busy(webview: Webview, busy: bool) {
    if let Some(w) = open().iter_mut().find(|w| w.label == webview.label()) {
        w.busy = busy;
    }
}

/// Closes this window, also while something is running: you were asked.
#[tauri::command]
pub(crate) fn window_close(window: tauri::Window, state: State<AppState>) -> Res<()> {
    // Nobody waits for this any more, and only one long job can run at a time.
    if several() && running::only_for_window(&lost(&state, window.label())) {
        state.stop.store(true, SeqCst);
    }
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
            busy: false,
            asked: None,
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
    fn a_page_that_does_not_answer_can_always_close() {
        let (start, mut asked) = (Instant::now(), None);
        let after = |ms| start + Duration::from_millis(ms);
        assert!(may_ask(&mut asked, start));
        // A double click on the cross.
        assert!(may_ask(&mut asked, after(300)));
        assert!(!may_ask(&mut asked, after(2500)));
        // It answered, so the next time it asks again.
        asked = None;
        assert!(may_ask(&mut asked, after(9000)));
    }
    #[test]
    fn a_window_with_a_website_is_not_the_app() {
        assert!(is_app("main") && is_app("window-3"));
        assert!(!is_app("quarry") && !is_app("iabot"));
    }
}
