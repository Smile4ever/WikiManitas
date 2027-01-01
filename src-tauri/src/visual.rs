//! The visual editor of the wiki itself, in a window of its own, with the text from the app. What comes back goes in that text:
//! nothing is published from the window. `visual.js` runs in it.
use crate::{merge, Res};
use tauri::AppHandle;
#[cfg(desktop)]
use {crate::state::AppState, tauri::Manager, url::Url};

#[cfg(desktop)]
const WINDOW: &str = "visual";
#[cfg(desktop)]
const SCRIPT: &str = include_str!("visual.js");

/// The page in the wiki. Always in the same skin, because `visual.js` hides what is around the text.
#[cfg(desktop)]
fn address(api: &str, title: &str, language: &str) -> Res<Url> {
    let mut u =
        Url::parse(&api.replace("api.php", "index.php")).map_err(|_| "Invalid API address")?;
    u.query_pairs_mut()
        .append_pair("title", &title.replace(' ', "_"))
        .append_pair("redirect", "no")
        .append_pair("useskin", "vector-2022")
        .append_pair("uselang", language);
    Ok(u)
}

/// Whether the window may go to an address by itself. Once the editor is open, only the page may load again.
#[cfg(desktop)]
fn stays(to: &Url, home: &Url, open: bool) -> bool {
    to.as_str() == "about:blank" || to == home || (!open && crate::iabot::mag(to, home.as_str()))
}

/// What the window says about itself.
#[cfg(desktop)]
#[derive(serde::Deserialize)]
struct Told {
    state: String,
    text: Option<String>,
}

/// Opens the visual editor with this text, and waits until you are done there. `None`: you closed it without changes.
#[cfg(desktop)]
#[tauri::command]
pub(crate) async fn visual_edit(
    app: AppHandle,
    from: tauri::Window,
    state: tauri::State<'_, AppState>,
    wiki: Option<String>,
    title: String,
    text: String,
    language: String,
    label: String,
) -> Res<Option<String>> {
    use crate::websearch::ask;
    use std::sync::{
        atomic::{AtomicBool, Ordering::SeqCst},
        Arc,
    };
    use std::time::Duration;
    use tauri::{webview::PageLoadEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent};
    if app.get_webview_window(WINDOW).is_some() {
        return Err("The visual editor is still open for another page. Finish there first.".into());
    }
    let settings = state
        .db()
        .settings()?
        .for_wiki(wiki.as_deref().unwrap_or(""))?;
    let home = address(&settings.api_url, title.trim(), &language)?;
    let fill = serde_json::json!({ "text": text, "label": label });
    let open = Arc::new(AtomicBool::new(false));
    let (open2, home2, app2) = (open.clone(), home.clone(), app.clone());
    // This window is not in capabilities, so the website cannot run commands of the app.
    let window = WebviewWindowBuilder::new(&app, WINDOW, WebviewUrl::External(home.clone()))
        // The window of the app itself has the title of the page too; this one says on which site it is.
        .title(format!(
            "{} – {}",
            title.trim(),
            home.host_str().unwrap_or("")
        ))
        .inner_size(1150.0, 820.0)
        .zoom_hotkeys_enabled(cfg!(windows))
        .on_navigation(move |u| {
            let ok = stays(u, &home2, open2.load(SeqCst));
            if !ok && matches!(u.scheme(), "http" | "https") {
                use tauri_plugin_opener::OpenerExt;
                let _ = app2.opener().open_url(u.as_str(), None::<&str>);
            }
            ok
        })
        .on_page_load(move |w, p| {
            if matches!(p.event(), PageLoadEvent::Finished) && p.url().origin() == home.origin() {
                let _ = w.eval(format!("{SCRIPT}({fill})"));
            }
        })
        .build()
        .map_err(|e| format!("The visual editor could not open: {e}"))?;
    let _work = crate::running::beside(crate::running::Kind::Visual, from.label());
    let w = window.clone();
    window.on_window_event(move |e| {
        let WindowEvent::CloseRequested { api, .. } = e else {
            return;
        };
        // The editor asks first if there are changes. If it does not answer, the window just closes.
        api.prevent_close();
        let w = w.clone();
        tauri::async_runtime::spawn(async move {
            let script = "window.wikimanitas?.close() ?? false";
            if ask(&w, script, Duration::from_secs(3)).await.as_deref() != Some("true") {
                let _ = w.destroy();
            }
        });
    });
    let read = "(() => { const w = window.wikimanitas; return w ? { state: w.state, text: w.text } : null; })()";
    loop {
        tokio::time::sleep(Duration::from_millis(400)).await;
        // Without the window you came from there is nothing to bring the text back to.
        if app.get_window(from.label()).is_none() {
            let _ = window.destroy();
        }
        if app.get_webview_window(WINDOW).is_none() {
            return Ok(None);
        }
        // While a page is loading it may not answer.
        let answer = ask(&window, read, Duration::from_secs(5)).await;
        let Some(told) = answer.and_then(|j| serde_json::from_str::<Option<Told>>(&j).ok()?) else {
            continue;
        };
        let result = match told.state.as_str() {
            "done" => Ok(told.text),
            "closed" => Ok(None),
            "missing" => Err("The wiki does not offer its visual editor for this page.".into()),
            state => {
                open.store(state == "ready", SeqCst);
                continue;
            }
        };
        let _ = window.destroy();
        let _ = from.set_focus();
        return result;
    }
}
#[cfg(mobile)]
#[tauri::command]
pub(crate) async fn visual_edit(_app: AppHandle) -> Res<Option<String>> {
    Err("This does not work on this computer.".into())
}

/// Puts the window in front again.
#[tauri::command]
pub(crate) fn visual_show(app: AppHandle) {
    #[cfg(desktop)]
    if let Some(w) = app.get_webview_window(WINDOW) {
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
    #[cfg(mobile)]
    let _ = app;
}

/// The text from the visual editor, together with what you changed in the app in the meantime. `None`: both changed the same place.
#[tauri::command]
pub(crate) fn visual_merge(before: String, now: String, visual: String) -> Option<String> {
    merge::merge(&before, &now, &visual)
}

#[cfg(all(test, desktop))]
mod tests {
    use super::*;

    #[test]
    fn the_address_has_the_title() {
        let u = address(
            "https://en.wikipedia.org/w/api.php",
            "Salt & pepper shakers",
            "nl",
        );
        assert_eq!(
            u.unwrap().as_str(),
            "https://en.wikipedia.org/w/index.php?title=Salt_%26_pepper_shakers&redirect=no&useskin=vector-2022&uselang=nl"
        );
    }
    #[test]
    fn an_open_editor_stays_where_it_is() {
        let u = |s: &str| Url::parse(s).unwrap();
        let home = address("https://en.wikipedia.org/w/api.php", "Coffee", "en").unwrap();
        for open in [false, true] {
            assert!(stays(&home, &home, open) && stays(&u("about:blank"), &home, open));
            assert!(!stays(&u("https://example.org/"), &home, open));
        }
        // The wiki may look elsewhere first whether you are logged in.
        let login = u("https://auth.wikimedia.org/enwiki/wiki/Special:CentralLogin");
        assert!(stays(&login, &home, false) && !stays(&login, &home, true));
        assert!(!stays(&u("https://en.wikipedia.org/wiki/Tea"), &home, true));
    }
    #[test]
    fn typing_in_the_app_goes_along() {
        let m =
            |now: &str, v: &str| visual_merge("One.\nTwo.\nThree.".into(), now.into(), v.into());
        assert_eq!(
            m("One!\nTwo.\nThree.", "One.\nTwo.\nThree!").as_deref(),
            Some("One!\nTwo.\nThree!")
        );
        assert_eq!(m("One.\nTwo!\nThree.", "One.\nTwo?\nThree."), None);
    }
}
