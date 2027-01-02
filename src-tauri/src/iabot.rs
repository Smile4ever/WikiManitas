//! Starts InternetArchiveBot in a tab. IABot only processes a single page through its website,
//! with a Wikimedia login; so the app fills in the titles and the user clicks.
use crate::{state::AppState, wiki::Wiki, Res};
use serde::{Deserialize, Serialize};
#[cfg(desktop)]
use tauri::{
    webview::{PageLoadEvent, WebviewBuilder},
    Emitter, Manager, Rect, WebviewUrl,
};
use tauri::{AppHandle, State};
use url::Url;

const KEY: &str = "iabot_base";

fn home() -> String {
    std::env::var("WIKIMANITAS_IABOT")
        .ok()
        .filter(|_| cfg!(debug_assertions))
        .unwrap_or_else(|| "https://iabot.wmcloud.org/index.php".into())
}

/// One page goes to the single-page form, several pages become a job in the queue.
pub fn address(base: &str, wiki: &str, titles: &[String]) -> Res<Url> {
    let mut u = Url::parse(base).map_err(|e| e.to_string())?;
    match titles {
        [] => return Err("Choose at least one page first.".into()),
        [one] => {
            u.query_pairs_mut()
                .append_pair("page", "runbotsingle")
                .append_pair("wiki", wiki)
                .append_pair("pagesearch", one);
        }
        _ => {
            u.query_pairs_mut()
                .append_pair("page", "runbotqueue")
                .append_pair("wiki", wiki);
        }
    }
    Ok(u)
}

/// Only IABot and Wikimedia open in the app; everything else goes to the normal browser.
pub fn mag(u: &Url, base: &str) -> bool {
    let home = Url::parse(base).ok();
    if home.is_some_and(|t| t.origin() == u.origin()) || u.as_str() == "about:blank" {
        return true;
    }
    u.scheme() == "https"
        && u.host_str().is_some_and(|h| {
            ["wikimedia.org", "wikipedia.org", "mediawiki.org"]
                .iter()
                .any(|d| h == *d || h.ends_with(&format!(".{d}")))
        })
}

fn asks(u: &Url, key: &str, value: &str) -> bool {
    u.query_pairs().any(|(k, v)| k == key && v == value)
}

fn key(settings: &crate::db::Settings) -> String {
    settings
        .other
        .as_ref()
        .map_or_else(|| KEY.to_string(), |a| format!("{KEY}:{}", a.host))
}

#[derive(Serialize, Deserialize)]
struct Base {
    title: String,
    rev: i64,
}
#[derive(Serialize)]
pub struct Edited {
    title: String,
    old: i64,
    updated: i64,
    user: String,
    summary: String,
}

const LABEL: &str = "iabot";

/// Puts the website in the window of the app, over the room that its tab leaves free.
#[cfg(desktop)]
fn put(window: &tauri::Window, u: Url, base: String, bounds: Rect) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let app = window.app_handle();
    let (app2, base2, label) = (app.clone(), base.clone(), window.label().to_string());
    // This webview is not in capabilities, so the website cannot run commands of the app.
    let site = WebviewBuilder::new(LABEL, WebviewUrl::External(u))
        .zoom_hotkeys_enabled(cfg!(windows))
        .on_navigation(move |u| {
            // Do not fill in again after submitting, or you would submit the same list twice by accident.
            if asks(u, "action", "submitbotjob") {
                app2.state::<AppState>().iabot.lock().unwrap_or_else(|e| e.into_inner()).clear();
            }
            if mag(u, &base) {
                return true;
            }
            if matches!(u.scheme(), "http" | "https") {
                let _ = app2.opener().open_url(u.as_str(), None::<&str>);
            }
            false
        })
        .on_new_window(crate::browser::from_site(app))
        .on_page_load(move |v, p| {
            // The tab shows where you log in.
            let _ = v.emit_to(label.as_str(), "iabot-at", p.url().host_str().unwrap_or(""));
            let own = Url::parse(&base2).is_ok_and(|b| b.origin() == p.url().origin());
            if matches!(p.event(), PageLoadEvent::Finished) && own && asks(p.url(), "page", "runbotqueue") && !p.url().query_pairs().any(|(k, _)| k == "action") {
                let t = v.state::<AppState>().iabot.lock().unwrap_or_else(|e| e.into_inner()).join("\n");
                if !t.is_empty() {
                    let _ = v.eval(format!("(()=>{{const t=document.querySelector('textarea[name=pagelist]');if(t&&!t.value.trim())t.value={}}})()", serde_json::json!(t)));
                }
            }
        });
    window
        .add_child(site, bounds.position, bounds.size)
        .map_err(|e| format!("IABot could not open: {e}"))?;
    Ok(())
}

/// Shows the website at this place in the window, in pixels of the screen, or hides it. Returns the site it is on.
/// Without `iabot_open` first, such as after a restart, it begins on the home page of IABot.
#[cfg(desktop)]
#[tauri::command]
pub async fn iabot_show(
    window: tauri::Window,
    state: State<'_, AppState>,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    visible: bool,
) -> Res<Option<String>> {
    let bounds = Rect {
        position: tauri::PhysicalPosition::new(x.round() as i32, y.round() as i32).into(),
        size: tauri::PhysicalSize::new(
            width.max(1.0).round() as u32,
            height.max(1.0).round() as u32,
        )
        .into(),
    };
    let Some(v) = window.app_handle().get_webview(LABEL) else {
        if visible {
            let base = home();
            let asked = state
                .iabot_to
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take();
            let u = asked.map_or_else(|| Url::parse(&base).map_err(|e| e.to_string()), Ok)?;
            put(&window, u, base, bounds)?;
        }
        return Ok(None);
    };
    // It is in a tab of another window.
    if v.window().label() != window.label() {
        return Ok(None);
    }
    if visible {
        v.set_bounds(bounds).map_err(|e| e.to_string())?;
        v.show().map_err(|e| e.to_string())?;
    } else {
        v.hide().map_err(|e| e.to_string())?;
    }
    Ok(v.url().ok().and_then(|u| u.host_str().map(String::from)))
}

/// The website, if it is in this window.
#[cfg(desktop)]
fn here(window: &tauri::Window) -> Option<tauri::Webview> {
    let v = window.app_handle().get_webview(LABEL)?;
    (v.window().label() == window.label()).then_some(v)
}

/// The buttons above the website.
#[cfg(desktop)]
#[tauri::command]
pub async fn iabot_do(window: tauri::Window, what: String) -> Res<()> {
    let Some(v) = here(&window) else {
        return Ok(());
    };
    match what.as_str() {
        "back" => v.eval("history.back()"),
        "reload" => v.reload(),
        "hide" => v.hide(),
        "browser" => {
            use tauri_plugin_opener::OpenerExt;
            let u = v.url().map_err(|e| e.to_string())?;
            return window
                .opener()
                .open_url(u.as_str(), None::<&str>)
                .map_err(|e| e.to_string().into());
        }
        _ => Ok(()),
    }
    .map_err(|e| e.to_string().into())
}

/// The tab was closed.
#[cfg(desktop)]
#[tauri::command]
pub async fn iabot_close(window: tauri::Window) -> Res<()> {
    here(&window).map_or(Ok(()), |v| v.close().map_err(|e| e.to_string().into()))
}

#[tauri::command]
pub async fn iabot_open(
    app: AppHandle,
    state: State<'_, AppState>,
    wiki: String,
    text: String,
    browser: bool,
) -> Res<String> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    if settings.testmode {
        return Err("IABot saves to Wikipedia itself, without a proposal. First switch off test mode in Settings.".into());
    }
    let mut titles = crate::workbench::list::titles_from(&text);
    let mut seen = std::collections::HashSet::new();
    titles.retain(|t| seen.insert(t.clone()));
    if titles.len() > 5000 {
        return Err(
            "IABot accepts at most 5000 pages per job, and 500 if you have fewer than 1000 edits."
                .into(),
        );
    }
    let base = home();
    let u = address(&base, &settings.site(), &titles)?;
    let revs = Wiki::new(&settings.api_url, &settings.user)?
        .revisions(&titles)
        .await?;
    let missing: Vec<&str> = titles
        .iter()
        .filter(|t| !revs.contains_key(*t))
        .map(String::as_str)
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "These pages do not exist: {}.",
            missing
                .iter()
                .take(10)
                .copied()
                .collect::<Vec<_>>()
                .join(", ")
        )
        .into());
    }
    let start: Vec<Base> = titles
        .iter()
        .map(|t| Base {
            title: t.clone(),
            rev: revs[t].0,
        })
        .collect();
    state.db().set_value(
        &key(&settings),
        &serde_json::to_string(&start).map_err(|e| e.to_string())?,
    )?;
    // Android has one webview.
    if browser || cfg!(mobile) {
        use tauri_plugin_opener::OpenerExt;
        app.opener()
            .open_url(u.as_str(), None::<&str>)
            .map_err(|e| e.to_string())?;
        return Ok(if titles.len() > 1 {
            "IABot is open in your browser. Paste the titles in the text field there.".into()
        } else {
            "IABot is open in your browser. Start the analysis there.".into()
        });
    }
    *state.iabot.lock().unwrap_or_else(|e| e.into_inner()) =
        if titles.len() > 1 { titles } else { vec![] };
    // The screen opens the tab, and that shows it.
    #[cfg(desktop)]
    match app.get_webview(LABEL) {
        Some(v) => v.navigate(u).map_err(|e| e.to_string())?,
        None => *state.iabot_to.lock().unwrap_or_else(|e| e.into_inner()) = Some(u),
    }
    Ok(String::new())
}

/// Which pages changed since IABot was started?
#[tauri::command]
pub async fn iabot_check(state: State<'_, AppState>, wiki: String) -> Res<Vec<Edited>> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let start: Vec<Base> = state
        .db()
        .value(&key(&settings))?
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    if start.is_empty() {
        return Err("You have not started IABot from this app yet.".into());
    }
    let titles: Vec<String> = start.iter().map(|b| b.title.clone()).collect();
    let now = Wiki::new(&settings.api_url, &settings.user)?
        .revisions(&titles)
        .await?;
    Ok(start
        .into_iter()
        .filter_map(|b| {
            let (rev, who, what) = now.get(&b.title)?.clone();
            (rev != b.rev).then_some(Edited {
                title: b.title,
                old: b.rev,
                updated: rev,
                user: who,
                summary: what,
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    const B: &str = "https://iabot.wmcloud.org/index.php";
    #[test]
    fn addresses() {
        assert_eq!(
            address(B, "nlwiki", &["A&B c".into()]).unwrap().as_str(),
            "https://iabot.wmcloud.org/index.php?page=runbotsingle&wiki=nlwiki&pagesearch=A%26B+c"
        );
        assert!(address(B, "nlwiki", &["A".into(), "B".into()])
            .unwrap()
            .as_str()
            .ends_with("?page=runbotqueue&wiki=nlwiki"));
        assert!(address(B, "nlwiki", &[]).is_err());
        for (host, site) in [
            ("de.wikipedia.org", "dewiki"),
            ("zh-yue.wikipedia.org", "zh_yuewiki"),
            ("commons.wikimedia.org", "commonswiki"),
            ("fr.wiktionary.org", "frwiktionary"),
        ] {
            let other = crate::db::WikiChoice {
                host: host.into(),
                ..Default::default()
            };
            let settings = crate::db::Settings {
                other: Some(other),
                ..Default::default()
            };
            assert_eq!(settings.site(), site);
        }
    }
    #[test]
    fn navigation() {
        let m = |u: &str| mag(&Url::parse(u).unwrap(), B);
        assert!(
            m("https://iabot.wmcloud.org/x")
                && m("https://auth.wikimedia.org/nlwiki")
                && m("https://nl.wikipedia.org/wiki/X")
        );
        assert!(
            !m("https://wikimedia.org.voorbeeld.be/")
                && !m("https://nepwikipedia.org/")
                && !m("http://nl.wikipedia.org/")
                && !m("https://web.archive.org/")
        );
    }
}
