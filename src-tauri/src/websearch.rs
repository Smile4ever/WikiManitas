//! A list of pages from Google, Bing or DuckDuckGo. Search engines do not want programs to search by themselves,
//! so the user searches in a window of the app, and the app only reads the links on the page that is open there.
use crate::{state::AppState, workbench, Res};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use std::time::Duration;
use tauri::{AppHandle, Manager, State, WebviewWindow};
#[cfg(desktop)]
use tauri::{WebviewUrl, WebviewWindowBuilder};
use url::Url;

const WINDOW: &str = "websearch";
/// All links on the page, as full addresses.
const LINKS: &str = "[...document.querySelectorAll('a[href]')].map((a) => String(a.href))";

/// The address of a search on one wiki.
fn address(engine: &str, words: &str, host: &str) -> Res<Url> {
    let words = words.trim();
    if words.is_empty() {
        return Err("Enter a value first.".into());
    }
    // The screen tests search on a page of their own.
    let test = std::env::var("WIKIMANITAS_SEARCH").ok();
    let base = test.filter(|_| cfg!(debug_assertions));
    let base = base.as_deref().unwrap_or(match engine {
        "google" => "https://www.google.com/search",
        "bing" => "https://www.bing.com/search",
        _ => "https://duckduckgo.com/",
    });
    Url::parse_with_params(base, [("q", format!("{words} site:{host}"))])
        .map_err(|e| e.to_string().into())
}

/// Whether an address belongs to a search engine. Everything else opens in the ordinary browser.
fn is_engine(u: &Url) -> bool {
    lazy!(
        HOST,
        r"^(?:[a-z0-9-]+\.)*(?:google\.(?:com?\.)?[a-z]{2,3}|bing\.com|duckduckgo\.com)$"
    );
    let test = cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_SEARCH").is_some();
    u.as_str() == "about:blank"
        || (u.scheme() == "https" && u.host_str().is_some_and(|h| HOST.is_match(h)))
        || (test && u.host_str() == Some("127.0.0.1"))
}

/// Search engines often link to themselves first, with the real address inside.
fn real_address(link: &str) -> Option<Url> {
    let u = Url::parse(link).ok()?;
    if !is_engine(&u) {
        return Some(u);
    }
    let value = |key: &str| {
        u.query_pairs()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.into_owned())
    };
    let inside = match u.path() {
        // Google: /url?q=https://... or /url?url=https://...
        "/url" => value("q").or_else(|| value("url"))?,
        // DuckDuckGo: /l/?uddg=https://...
        "/l/" => value("uddg")?,
        // Bing: /ck/a?u=a1 and then the address in base64
        "/ck/a" => {
            let code = value("u")?;
            let bytes = URL_SAFE_NO_PAD.decode(code.strip_prefix("a1")?).ok()?;
            String::from_utf8(bytes).ok()?
        }
        _ => return None,
    };
    Url::parse(&inside).ok()
}

/// The titles of the pages of this wiki that the links lead to, each once.
fn titles(links: &[String], host: &str) -> Vec<String> {
    let mobile = host.replacen('.', ".m.", 1);
    let mut found: Vec<String> = vec![];
    for u in links.iter().filter_map(|l| real_address(l)) {
        if !u.host_str().is_some_and(|h| h == host || h == mobile)
            || !u.path().starts_with("/wiki/")
        {
            continue;
        }
        let page = format!("https://{host}{}", u.path());
        for title in workbench::list::titles_from(&page) {
            // Special pages cannot be edited.
            if !crate::scan::is_special(&title) && !found.contains(&title) {
                found.push(title);
            }
        }
    }
    found
}

/// Opens the search in a window of its own.
#[tauri::command]
pub async fn websearch_open(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
    engine: String,
    words: String,
) -> Res<String> {
    const OPEN: &str = "The search is open in a separate window. Add the pages from there.";
    let settings = workbench::settings_for_task(&state, id)?;
    let u = address(&engine, &words, &settings.real_host())?;
    if let Some(window) = app.get_webview_window(WINDOW) {
        window.navigate(u).map_err(|e| e.to_string())?;
        let _ = window.set_focus();
        return Ok(OPEN.into());
    }
    #[cfg(mobile)]
    return Err("This does not work on this computer.".into());
    #[cfg(desktop)]
    {
        let app2 = app.clone();
        // This window is not in capabilities, so the website cannot run commands of the app.
        WebviewWindowBuilder::new(&app, WINDOW, WebviewUrl::External(u))
            .title("WikiManitas")
            .inner_size(1000.0, 760.0)
            .zoom_hotkeys_enabled(cfg!(windows))
            .on_new_window(crate::browser::from_site(&app))
            .on_navigation(move |u| {
                if is_engine(u) {
                    return true;
                }
                if matches!(u.scheme(), "http" | "https") {
                    use tauri_plugin_opener::OpenerExt;
                    let _ = app2.opener().open_url(u.as_str(), None::<&str>);
                }
                false
            })
            .on_page_load(|window, page| {
                // The title bar shows on which site you are.
                let _ = window.set_title(page.url().host_str().unwrap_or("WikiManitas"));
            })
            .build()
            .map_err(|e| e.to_string())?;
        Ok(OPEN.into())
    }
}

/// What a script gives in the page of a window, as JSON.
pub(crate) async fn ask(window: &WebviewWindow, script: &str, wait: Duration) -> Option<String> {
    let (send, receive) = tokio::sync::oneshot::channel();
    // The window may answer more than once as far as the compiler knows; only the first answer counts.
    let send = std::sync::Mutex::new(Some(send));
    window
        .eval_with_callback(script, move |json| {
            if let Some(send) = send.lock().unwrap_or_else(|e| e.into_inner()).take() {
                let _ = send.send(json);
            }
        })
        .ok()?;
    tokio::time::timeout(wait, receive).await.ok()?.ok()
}

/// Adds the pages on the open page of results to the list of a task.
#[tauri::command]
pub async fn websearch_take(app: AppHandle, state: State<'_, AppState>, id: i64) -> Res<String> {
    let window = app
        .get_webview_window(WINDOW)
        .ok_or("Search first: the window with the results is not open.")?;
    let host = workbench::settings_for_task(&state, id)?.real_host();
    let json = ask(&window, LINKS, Duration::from_secs(10))
        .await
        .ok_or("The window with the results does not answer. Search again.")?;
    let links: Vec<String> = serde_json::from_str(&json).unwrap_or_default();
    let titles = titles(&links, &host);
    if titles.is_empty() {
        return Err(format!("There are no links to pages on {host} in the window.").into());
    }
    workbench::list::combine(&state, id, &titles, "add")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn searches_one_wiki() {
        let u = address("bing", " oude brug ", "nl.wikipedia.org").unwrap();
        assert_eq!(
            u.as_str(),
            "https://www.bing.com/search?q=oude+brug+site%3Anl.wikipedia.org"
        );
        assert!(address("google", "  ", "nl.wikipedia.org").is_err());
    }

    #[test]
    fn only_search_engines_open_in_the_window() {
        let ok = |s: &str| is_engine(&Url::parse(s).unwrap());
        assert!(ok("https://www.google.com/search?q=x") && ok("https://consent.google.co.uk/x"));
        assert!(ok("https://duckduckgo.com/?q=x") && ok("https://www.bing.com/"));
        assert!(!ok("https://google.com.example.org/") && !ok("https://notgoogle.com/"));
        assert!(!ok("http://www.google.com/") && !ok("https://nl.wikipedia.org/wiki/Gent"));
    }

    #[test]
    fn titles_from_results() {
        let bing = format!(
            "https://www.bing.com/ck/a?p=1&u=a1{}&ntb=1",
            URL_SAFE_NO_PAD.encode("https://nl.wikipedia.org/wiki/Brugge")
        );
        let links: Vec<String> = [
            "https://nl.wikipedia.org/wiki/Caf%C3%A9_X#:~:text=x",
            "https://nl.m.wikipedia.org/wiki/Caf%C3%A9_X",
            "https://www.google.com/url?q=https://nl.wikipedia.org/wiki/Gent&sa=U",
            "https://duckduckgo.com/l/?uddg=https%3A%2F%2Fnl.wikipedia.org%2Fwiki%2FAalst&rut=1",
            &bing,
            "https://nl.wikipedia.org/wiki/Speciaal:Zoeken",
            "https://en.wikipedia.org/wiki/Ghent",
            "https://www.google.com/preferences",
            "javascript:void(0)",
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(
            titles(&links, "nl.wikipedia.org"),
            ["Café X", "Gent", "Aalst", "Brugge"]
        );
    }
}
