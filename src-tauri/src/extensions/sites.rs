//! Websites that an extension logs in at. You do that in a window of the app, and the extension then uses that login.
//!
//! Every extension has cookies of its own: in the window (a profile of the webview) and here, for its requests. They never
//! mix with those of the app, of IABot or of another extension, and a wiki never gets into them. `src/webext.svelte.js`
//! only calls this for an extension with the permission for it, and for an address that it may use.
use crate::preferences::keychain_set;
use crate::state::AppState;
use crate::Res;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::webview::Cookie as Given;
use tauri::{AppHandle, Emitter, Manager, State};
use url::Url;

/// The keychain of Windows holds 1280 signs in one place, so a list of cookies takes several.
const PIECE: usize = 1200;
const MOST_PIECES: usize = 20;
const MOST_COOKIES: usize = 300;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Cookie {
    name: String,
    value: String,
    /// Without a dot in front.
    domain: String,
    /// Not for the sites below `domain`.
    host_only: bool,
    path: String,
    secure: bool,
    http_only: bool,
    /// In seconds since 1970. Without it, the cookie is gone when the app closes.
    expires: Option<i64>,
    /// It comes from the window. Only then does it end when the window does not have it any more.
    #[serde(default)]
    seen: bool,
}
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Change {
    cookie: Cookie,
    removed: bool,
}

/// The cookies of each extension that was used since the app started.
static JARS: Mutex<Option<HashMap<String, Vec<Cookie>>>> = Mutex::new(None);

fn now() -> i64 {
    crate::days::seconds()
}
/// Somebody who is logged in at a wiki could publish in your name. That never goes to an extension.
fn is_wiki(host: &str) -> bool {
    const WIKIS: [&str; 12] = [
        "wikipedia.org",
        "wikimedia.org",
        "wikidata.org",
        "wiktionary.org",
        "wikibooks.org",
        "wikinews.org",
        "wikiquote.org",
        "wikisource.org",
        "wikiversity.org",
        "wikivoyage.org",
        "wikifunctions.org",
        "mediawiki.org",
    ];
    under(host, "wmcloud.org")
        || under(host, "toolforge.org")
        || WIKIS.iter().any(|w| under(host, w))
}
fn under(host: &str, domain: &str) -> bool {
    host == domain
        || host
            .strip_suffix(domain)
            .is_some_and(|rest| rest.ends_with('.'))
}
impl Cookie {
    fn fits(&self, u: &Url) -> bool {
        let host = u.host_str().unwrap_or("");
        let place = if self.host_only {
            host == self.domain
        } else {
            under(host, &self.domain)
        };
        let rest = u.path().strip_prefix(self.path.as_str());
        let path =
            rest.is_some_and(|r| r.is_empty() || r.starts_with('/') || self.path.ends_with('/'));
        place && path && (!self.secure || u.scheme() == "https")
    }
    fn same(&self, other: &Cookie) -> bool {
        (&self.name, &self.domain, &self.path) == (&other.name, &other.domain, &other.path)
    }
    fn ended(&self) -> bool {
        self.expires.is_some_and(|t| t <= now())
    }
}
/// A cookie as a site at `u` gives it. Nothing when the site may not set it.
fn given(c: &Given, u: &Url) -> Option<Cookie> {
    let host = u.host_str()?.to_lowercase();
    let domain = c.domain().unwrap_or("").to_lowercase();
    let own = domain.is_empty() || domain == host;
    // Without a dot it would be for a whole country, such as `be`.
    if is_wiki(&host) || !(own || (under(&host, &domain) && domain.contains('.'))) {
        return None;
    }
    let until = c.max_age().map(|a| now().saturating_add(a.whole_seconds()));
    Some(Cookie {
        name: c.name().into(),
        value: c.value().into(),
        host_only: domain.is_empty(),
        domain: if own { host } else { domain },
        path: Some(c.path().unwrap_or("/"))
            .filter(|p| p.starts_with('/'))
            .unwrap_or("/")
            .into(),
        secure: c.secure().unwrap_or(false),
        http_only: c.http_only().unwrap_or(false),
        expires: until.or_else(|| Some(c.expires_datetime()?.unix_timestamp())),
        seen: false,
    })
}
/// Puts cookies in the list and says what changed.
fn merge(jar: &mut Vec<Cookie>, new: Vec<Cookie>) -> Vec<Change> {
    let mut changes = vec![];
    for mut c in new {
        let there = jar.iter().position(|x| x.same(&c));
        let old = there.map(|n| jar.remove(n));
        if c.ended() {
            changes.extend(old.map(|cookie| Change {
                cookie,
                removed: true,
            }));
            continue;
        }
        c.seen |= old.as_ref().is_some_and(|o| o.seen);
        if old.as_ref() != Some(&c) {
            changes.push(Change {
                cookie: c.clone(),
                removed: false,
            });
        }
        jar.push(c);
    }
    let more = jar.len().saturating_sub(MOST_COOKIES);
    jar.drain(..more);
    changes
}
/// The line for a request to `u`. Longer paths come first, as in a browser.
fn line(jar: &[Cookie], u: &Url) -> String {
    let mut all: Vec<&Cookie> = jar.iter().filter(|c| c.fits(u) && !c.ended()).collect();
    all.sort_by_key(|c| std::cmp::Reverse(c.path.len()));
    let one = |c: &&Cookie| format!("{}={}", c.name, c.value);
    all.iter().map(one).collect::<Vec<_>>().join("; ")
}

fn place(id: &str, n: usize) -> String {
    format!("extension {id} {n}")
}
fn testing() -> bool {
    cfg!(test) || (cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some())
}
/// What the keychain has. Without a keychain you log in again after a restart.
fn kept(id: &str) -> Vec<Cookie> {
    if testing() {
        return vec![];
    }
    let all: String = (0..MOST_PIECES)
        .map(|n| crate::preferences::secret(&place(id, n)))
        .take_while(|s| !s.is_empty())
        .collect();
    let bytes = base64::engine::general_purpose::STANDARD.decode(all);
    bytes
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}
fn keep(id: &str, jar: &[Cookie]) {
    if testing() {
        return;
    }
    let stay: Vec<&Cookie> = jar.iter().filter(|c| c.expires.is_some()).collect();
    let text = serde_json::to_vec(&stay).unwrap_or_default();
    let text = base64::engine::general_purpose::STANDARD.encode(text);
    let pieces: Vec<&str> = text
        .as_bytes()
        .chunks(PIECE)
        .filter_map(|c| std::str::from_utf8(c).ok())
        .collect();
    let fits = !stay.is_empty() && pieces.len() <= MOST_PIECES;
    for n in 0..MOST_PIECES {
        let piece = pieces.get(n).filter(|_| fits).copied().unwrap_or("");
        // The first empty place is the end.
        if keychain_set(&place(id, n), piece).is_err() || piece.is_empty() {
            break;
        }
    }
}
/// Does something with the cookies of an extension.
fn with<T>(id: &str, f: impl FnOnce(&mut Vec<Cookie>) -> (T, Vec<Change>)) -> (T, Vec<Change>) {
    let mut all = JARS.lock().unwrap_or_else(|e| e.into_inner());
    let jar = all
        .get_or_insert_default()
        .entry(id.into())
        .or_insert_with(|| kept(id));
    let r = f(jar);
    if r.1.iter().any(|c| c.cookie.expires.is_some()) {
        keep(id, jar);
    }
    r
}
/// The extension hears what changed: `cookies.onChanged`.
fn tell(app: &AppHandle, id: &str, changes: &[Change]) {
    if !changes.is_empty() {
        let _ = app.emit_to(
            "main",
            "extension-cookies",
            json!({"id": id, "changes": changes}),
        );
    }
}
/// The cookies for a request, as one line. Empty without any.
pub fn before(id: &str, u: &Url) -> String {
    if is_wiki(u.host_str().unwrap_or("")) {
        return String::new();
    }
    with(id, |jar| (line(jar, u), vec![])).0
}
/// Keeps what the answer set, and takes those lines out: a page cannot read them either.
pub fn after(app: &AppHandle, id: &str, u: &Url, headers: &mut Vec<(String, String)>) {
    let new = headers
        .iter()
        .filter(|(k, _)| k == "set-cookie")
        .filter_map(|(_, v)| given(&Given::parse(v.clone()).ok()?, u))
        .collect();
    headers.retain(|(k, _)| k != "set-cookie");
    let ((), changes) = with(id, |jar| ((), merge(jar, new)));
    tell(app, id, &changes);
}
/// Takes over what the window has for the page it shows.
fn seen(jar: &mut Vec<Cookie>, u: &Url, all: Vec<Cookie>) -> Vec<Change> {
    let gone = |c: &Cookie| c.seen && c.fits(u) && !all.iter().any(|x| x.same(c));
    let mut changes: Vec<Change> = vec![];
    jar.retain(|c| {
        if gone(c) {
            changes.push(Change {
                cookie: c.clone(),
                removed: true,
            });
        }
        !gone(c)
    });
    changes.extend(merge(jar, all));
    changes
}

/// What an extension may know about its cookies: all, or those for one address.
#[tauri::command(async)]
pub(crate) fn extension_cookies(id: String, url: Option<String>) -> Res<Vec<Cookie>> {
    let u = url
        .map(|u| Url::parse(&u).map_err(|_| "Invalid address"))
        .transpose()?;
    let fits = |c: &&Cookie| !c.ended() && u.as_ref().is_none_or(|u| c.fits(u));
    Ok(with(&id, |jar| {
        (jar.iter().filter(fits).cloned().collect(), vec![])
    })
    .0)
}
/// Sets a cookie, or removes it without a value.
#[tauri::command(async)]
pub(crate) fn extension_cookie_set(
    app: AppHandle,
    id: String,
    url: String,
    name: String,
    value: Option<String>,
    expires: Option<i64>,
) -> Res<Option<Cookie>> {
    let u = Url::parse(&url).map_err(|_| "Invalid address")?;
    let wrong = |s: &str| s.bytes().any(|b| b < 32 || b == b';' || b == 127);
    if name.contains('=') || wrong(&name) || value.as_deref().is_some_and(wrong) {
        return Err("This is not a cookie".into());
    }
    let (cookie, changes) = with(&id, |jar| {
        let old = jar.iter().find(|c| c.name == name && c.fits(&u)).cloned();
        let mut c = old.or_else(|| given(&Given::new(name.clone(), ""), &u));
        if let Some(c) = &mut c {
            c.expires = if value.is_none() { Some(0) } else { expires };
            c.value = value.unwrap_or_default();
        }
        let changes = merge(jar, c.clone().into_iter().collect());
        (c, changes)
    });
    tell(&app, &id, &changes);
    Ok(cookie)
}

fn label(slot: i64) -> String {
    format!("site-{slot}")
}
#[cfg(any(windows, target_os = "macos"))]
fn profile(slot: i64) -> [u8; 16] {
    let mut p = *b"wmext\0\0\0\0\0\0\0\0\0\0\0";
    p[8..].copy_from_slice(&slot.to_be_bytes());
    p
}
/// Opens a website in the window of an extension, to log in there. The title of the window says where you are.
#[cfg(desktop)]
#[tauri::command]
pub(crate) async fn extension_site(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    url: String,
) -> Res<()> {
    use tauri::{webview::PageLoadEvent, WebviewUrl, WebviewWindowBuilder};
    let u = Url::parse(&url).map_err(|_| "Invalid address")?;
    if u.scheme() != "https" || is_wiki(u.host_str().unwrap_or("")) {
        return Err("Invalid address".into());
    }
    let slot = super::store::slot(&id);
    super::store::fetch(&state.db(), &id)?;
    if let Some(w) = app.get_webview_window(&label(slot)) {
        w.navigate(u).map_err(|e| e.to_string())?;
        let _ = w.set_focus();
        return Ok(());
    }
    let (id2, id3, app2) = (id.clone(), id.clone(), app.clone());
    // This window is not in capabilities, so the website cannot run commands of the app.
    let w = WebviewWindowBuilder::new(&app, label(slot), WebviewUrl::External(u))
        .title("WikiManitas")
        .inner_size(1000.0, 760.0)
        .zoom_hotkeys_enabled(cfg!(windows))
        // A login can go through another site, but a wiki has no place here.
        .on_navigation(|u| {
            matches!(u.scheme(), "https" | "about") && !is_wiki(u.host_str().unwrap_or(""))
        })
        .on_page_load(move |w, p| {
            let u = p.url().clone();
            let host = u.host_str().unwrap_or("").to_string();
            let _ = w.set_title(&format!("{host} – WikiManitas"));
            if !matches!(p.event(), PageLoadEvent::Finished) || host.is_empty() {
                return;
            }
            let (app, id) = (w.app_handle().clone(), id2.clone());
            // Reading cookies inside this event would block the window.
            std::thread::spawn(move || {
                let Ok(all) = w.cookies_for_url(u.clone()) else {
                    return;
                };
                let all = all.iter().filter_map(|c| {
                    let own = c.domain().is_none_or(|d| d == host);
                    let c = given(c, &u)?;
                    Some(Cookie {
                        host_only: own,
                        seen: true,
                        ..c
                    })
                });
                let all = all.collect();
                let ((), changes) = with(&id, |jar| ((), seen(jar, &u, all)));
                tell(&app, &id, &changes);
                let _ = app.emit_to(
                    "main",
                    "extension-site",
                    json!({"id": id, "url": u.as_str()}),
                );
            });
        });
    #[cfg(any(windows, target_os = "macos"))]
    let w = w.profile_identifier(profile(slot));
    #[cfg(target_os = "linux")]
    let w = w.data_directory(folder(&app, slot)?);
    let w = w
        .build()
        .map_err(|e| format!("The website could not open: {e}"))?;
    w.on_window_event(move |e| {
        if matches!(e, tauri::WindowEvent::Destroyed) {
            let _ = app2.emit_to("main", "extension-site", json!({"id": id3, "url": null}));
        }
    });
    Ok(())
}
#[cfg(mobile)]
#[tauri::command]
pub(crate) async fn extension_site(
    _app: AppHandle,
    _state: State<'_, AppState>,
    _id: String,
    _url: String,
) -> Res<()> {
    Err("This does not work on this computer.".into())
}
#[cfg(target_os = "linux")]
fn folder(app: &AppHandle, slot: i64) -> Res<std::path::PathBuf> {
    let map = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(map.join("extension-sites").join(slot.to_string()))
}
#[tauri::command]
pub(crate) async fn extension_site_close(app: AppHandle, id: String) -> Res<()> {
    app.get_webview_window(&label(super::store::slot(&id)))
        .map_or(Ok(()), |w| w.close().map_err(|e| e.to_string().into()))
}
/// The extension is removed: its logins too.
pub(super) async fn forget(app: &AppHandle, id: &str) {
    let slot = super::store::slot(id);
    let open = app.get_webview_window(&label(slot));
    #[cfg(any(windows, target_os = "macos"))]
    let tries = if open.is_some() { 6 } else { 1 };
    #[cfg(desktop)]
    if let Some(w) = open {
        let _ = w.destroy();
    }
    if let Some(all) = JARS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        all.remove(id);
    }
    if !testing() {
        for n in 0..MOST_PIECES {
            let _ = keychain_set(&place(id, n), "");
        }
    }
    #[cfg(any(windows, target_os = "macos"))]
    for _ in 0..tries {
        // The window lets go of its files a moment after it closes.
        if app.remove_profile(profile(slot)).await.is_ok() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(400)).await;
    }
    #[cfg(target_os = "linux")]
    if let Ok(f) = folder(app, slot) {
        let _ = std::fs::remove_dir_all(f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn u(s: &str) -> Url {
        Url::parse(s).unwrap()
    }
    fn set(s: &str, at: &str) -> Option<Cookie> {
        given(&Given::parse(s.to_string()).unwrap(), &u(at))
    }
    #[test]
    fn cookies_go_only_where_they_belong() {
        let at = "https://www.diigo.com/sign-in";
        let mut jar = vec![];
        let new = [
            "login=a; domain=.diigo.com; path=/; secure",
            "own=b",
            "deep=c; path=/user",
        ];
        merge(&mut jar, new.iter().filter_map(|s| set(s, at)).collect());
        let line = |s: &str| line(&jar, &u(s));
        assert_eq!(line("https://toolbar3.diigo.com/x"), "login=a");
        assert_eq!(
            line("https://www.diigo.com/user/me"),
            "deep=c; login=a; own=b"
        );
        assert_eq!(line("https://www.diigo.com/users"), "login=a; own=b");
        assert_eq!(line("http://www.diigo.com/"), "own=b");
        assert_eq!(line("https://evildiigo.com/"), "");
        // Not for another site, a whole country or a wiki.
        assert!(set("a=1; domain=example.org", at).is_none());
        assert!(set("a=1; domain=com", at).is_none());
        assert!(set("a=1", "https://en.wikipedia.org/").is_none());
        assert_eq!(before("x@y", &u("https://auth.wikimedia.org/")), "");
    }
    #[test]
    fn says_what_changed() {
        let at = "https://www.diigo.com/";
        let one = |s: &str| vec![set(s, at).unwrap()];
        let mut jar = vec![];
        let n = |c: Vec<Change>| c.iter().map(|c| c.removed).collect::<Vec<_>>();
        assert_eq!(n(merge(&mut jar, one("a=1; max-age=60"))), [false]);
        assert_eq!(n(merge(&mut jar, one("a=2; max-age=60"))), [false]);
        assert_eq!(jar.len(), 1);
        assert_eq!(n(merge(&mut jar, one("a=; max-age=0"))), [true]);
        assert!(jar.is_empty() && merge(&mut jar, one("a=; max-age=0")).is_empty());
        // What only a request set stays when the window does not have it.
        merge(&mut jar, one("request=1"));
        let mut c = set("window=1", at).unwrap();
        c.seen = true;
        assert_eq!(n(seen(&mut jar, &u(at), vec![c])), [false]);
        assert_eq!(n(seen(&mut jar, &u(at), vec![])), [true]);
        assert_eq!(line(&jar, &u(at)), "request=1");
    }
}
