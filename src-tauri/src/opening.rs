//! Opens a page that the browser hands over, with an address such as wikimanitas://open?url=https%3A%2F%2F….
//!
//! Any website can use such an address, so it can only open a page in the editor. Nothing is saved.
//! The system starts the app with the address. If the app is open already, that new copy leaves the address
//! in the folder `open` next to the database, and stops. The open app looks there.
use crate::db::{wikihost, Settings};
use crate::error::Error;
use crate::{problemlist::title_on, state::AppState, Res};
use serde::Serialize;
use std::sync::Mutex;
use tauri::State;
use url::Url;

/// The addresses that the interface did not open yet.
#[derive(Default)]
pub struct Asked(Mutex<Vec<String>>);

pub fn is_link(s: &str) -> bool {
    s.get(..12)
        .is_some_and(|x| x.eq_ignore_ascii_case("wikimanitas:"))
}

fn value(u: &Url, key: &str) -> Option<String> {
    u.query_pairs()
        .find(|x| x.0 == key)
        .map(|x| x.1.into_owned())
}
/// The address of a web page in an address for the app.
fn address(link: &str) -> Option<Url> {
    let link = Url::parse(link).ok()?;
    // Some systems write wikimanitas:open?url=…
    if link.host_str().unwrap_or(link.path()) != "open" {
        return None;
    }
    let address = Url::parse(&value(&link, "url")?).ok()?;
    matches!(address.scheme(), "http" | "https").then_some(address)
}
fn title(address: &Url) -> Option<String> {
    let title = match address.path().strip_prefix("/wiki/") {
        Some(t) => {
            // A + is an ordinary character in a path.
            let pair = format!("t={}", t.replace('+', "%2B").replace('&', "%26"));
            let title = url::form_urlencoded::parse(pair.as_bytes()).next()?.1;
            title.into_owned()
        }
        None => value(address, "title")?,
    };
    let title = title_on(address.host_str().unwrap_or(""), &title);
    let odd = |c: char| c.is_control() || "#<>[]|{}\u{fffd}".contains(c);
    (!title.is_empty() && title.len() <= 255 && !title.contains(odd)).then_some(title)
}
/// The wiki and the title, or None if it is not a page of a wiki.
fn page(link: &str) -> Option<(String, String)> {
    let address = address(link)?;
    Some((wikihost(address.host_str()?)?, title(&address)?))
}
/// The number of an item on Wikidata.
fn item(link: &str) -> Option<String> {
    let address = address(link)?;
    let host = address.host_str()?;
    if !["www.wikidata.org", "m.wikidata.org", "wikidata.org"].contains(&host) {
        return None;
    }
    let title = title(&address)?;
    let id = title.strip_prefix("Special:EntityPage/").unwrap_or(&title);
    crate::wikidata::is_item(id).then(|| id.into())
}

#[derive(Serialize, Debug, PartialEq, Default)]
pub struct Opened {
    /// Empty for your home wiki.
    wiki: String,
    title: String,
    /// An item on Wikidata, instead of a page.
    item: String,
    error: String,
}
fn opened(link: &str, settings: &Settings) -> Opened {
    if let Some(item) = item(link) {
        return Opened {
            item,
            ..Default::default()
        };
    }
    let found = page(link)
        .ok_or(Error::from("This is not the address of a page on a wiki."))
        .and_then(|(host, title)| {
            if host == settings.host() || host == settings.real_host() {
                return Ok((String::new(), title));
            }
            settings.for_wiki(&host).map(|_| (host, title))
        });
    let ((wiki, title), error) = match found {
        Ok(p) => (p, String::new()),
        Err(e) => (Default::default(), e.to_string()),
    };
    Opened {
        wiki,
        title,
        error,
        ..Default::default()
    }
}

/// The pages that the browser asked for since the last time.
#[tauri::command]
pub async fn pages_asked(state: State<'_, AppState>, asked: State<'_, Asked>) -> Res<Vec<Opened>> {
    let links = std::mem::take(&mut *asked.0.lock().unwrap_or_else(|e| e.into_inner()));
    // A wiki of Wikimedia that is new here is added first. A failure shows below, as an unknown wiki.
    for (host, _) in links.iter().filter_map(|l| page(l)) {
        if state.db().settings()?.for_wiki(&host).is_err() {
            let _ = crate::preferences::add_wiki(&state, &host).await;
        }
    }
    let settings = state.db().settings()?;
    Ok(links.iter().map(|l| opened(l, &settings)).collect())
}

#[cfg(desktop)]
pub use desktop::{ask, data_folder, handed_over, started};
#[cfg(desktop)]
mod desktop {
    use super::*;
    use std::fs::{self, File};
    use std::path::{Path, PathBuf};
    use std::time::Duration;
    use tauri::{AppHandle, Emitter, Manager};

    /// More at once is a mistake, or somebody who wants to be a nuisance.
    const MOST: usize = 10;

    fn links() -> Vec<String> {
        std::env::args().skip(1).filter(|a| is_link(a)).collect()
    }

    /// Tells the interface about new addresses, and brings the window to the front.
    pub fn ask(app: &AppHandle, links: Vec<String>) {
        if links.is_empty() {
            return;
        }
        {
            let asked = app.state::<Asked>();
            let mut list = asked.0.lock().unwrap_or_else(|e| e.into_inner());
            list.extend(links);
            list.truncate(MOST);
        }
        if let Some(w) = crate::main_window(app) {
            let _ = app.emit_to(w.label(), "asked", ());
            let _ = w.unminimize();
            let _ = w.set_focus();
        }
    }
    /// At the start of the app: the addresses it was started with, and from then on those of new copies.
    pub fn started(app: &AppHandle, data: &Path) {
        ask(app, links());
        watch(app.clone(), data.to_path_buf());
    }

    /// Whoever has this file locked, is the app that is open.
    fn lock(data: &Path) -> std::io::Result<Option<File>> {
        fs::create_dir_all(data)?;
        let f = File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(data.join("open.lock"))?;
        Ok(f.try_lock().is_ok().then_some(f))
    }

    /// The folder of the database, before Tauri can say it.
    pub fn data_folder(identifier: &str) -> Option<PathBuf> {
        match std::env::var_os("WIKIMANITAS_DATA") {
            Some(p) => Some(PathBuf::from(p)),
            None => dirs::data_dir().map(|d| d.join(identifier)),
        }
    }
    /// Gives the addresses this copy was started with to the app that is open. False if there is none.
    pub fn handed_over(identifier: &str) -> bool {
        let links = links();
        let Some(data) = data_folder(identifier).filter(|_| !links.is_empty()) else {
            return false;
        };
        if !matches!(lock(&data), Ok(None)) {
            return false;
        }
        // Windows only lets the program that you just started bring a window to the front.
        #[cfg(windows)]
        {
            #[link(name = "user32")]
            extern "system" {
                fn AllowSetForegroundWindow(process: u32) -> i32;
            }
            unsafe { AllowSetForegroundWindow(u32::MAX) };
        }
        leave(&data.join("open"), &links).is_ok()
    }
    pub(super) fn leave(folder: &Path, links: &[String]) -> std::io::Result<()> {
        fs::create_dir_all(folder)?;
        let name = format!("{}", std::process::id());
        // Under its real name only when it is complete.
        let part = folder.join(format!("{name}.part"));
        fs::write(&part, links.join("\n"))?;
        fs::rename(part, folder.join(format!("{name}.txt")))
    }
    /// Reads and removes what other copies left.
    pub(super) fn collect(folder: &Path) -> Vec<String> {
        let mut found = vec![];
        for f in fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = f.path();
            if path.extension().is_none_or(|x| x != "txt") {
                continue;
            }
            // Left behind when the app had just been closed: nobody expects that page any more.
            let old = f
                .metadata()
                .and_then(|m| m.modified())
                .is_ok_and(|t| t.elapsed().is_ok_and(|t| t > Duration::from_secs(60)));
            let text = fs::read_to_string(&path).unwrap_or_default();
            if fs::remove_file(&path).is_ok() && !old {
                found.extend(text.lines().filter(|l| is_link(l)).map(String::from));
            }
        }
        found.truncate(MOST);
        found
    }
    fn watch(app: AppHandle, data: PathBuf) {
        std::thread::spawn(move || {
            // With two windows open, one looks. When that one closes, the other takes over.
            let _lock = loop {
                match lock(&data) {
                    Ok(Some(f)) => break f,
                    _ => std::thread::sleep(Duration::from_secs(2)),
                }
            };
            loop {
                ask(&app, collect(&data.join("open")));
                std::thread::sleep(Duration::from_millis(400));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn link(address: &str) -> String {
        let q = url::form_urlencoded::byte_serialize(address.as_bytes()).collect::<String>();
        format!("wikimanitas://open?url={q}")
    }
    #[test]
    fn only_pages_of_wikis() {
        let p = |a: &str| page(&link(a)).map(|(h, t)| format!("{h} {t}"));
        for (address, wanted) in [
            (
                "https://nl.wikipedia.org/wiki/Gent",
                "nl.wikipedia.org Gent",
            ),
            (
                "https://nl.wiktionary.org/wiki/fiets",
                "nl.wiktionary.org fiets",
            ),
            (
                "https://en.m.wikipedia.org/wiki/caf%C3%A9_%26_C%2B%2B?a=b#x",
                "en.wikipedia.org Café & C++",
            ),
            ("https://en.wikipedia.org/wiki/A+B", "en.wikipedia.org A+B"),
            (
                "https://commons.wikimedia.org/w/index.php?title=File:A.jpg&action=edit",
                "commons.wikimedia.org File:A.jpg",
            ),
        ] {
            assert_eq!(p(address).as_deref(), Some(wanted), "{address}");
        }
        for address in [
            "https://example.org/wiki/Gent",
            "https://www.wikidata.org/wiki/Q42",
            "https://nl.wikipedia.org.example.org/wiki/Gent",
            "https://nl.wikipedia.org/",
            "https://nl.wikipedia.org/wiki/",
            "https://nl.wikipedia.org/wiki/A%5D%5D%7B%7Bx",
            "https://nl.wikipedia.org/wiki/A%0AB",
            "file:///wiki/Gent",
            "javascript:alert(1)",
            "",
        ] {
            assert_eq!(p(address), None, "{address}");
        }
        let q = |a: &str| item(&link(a));
        for a in [
            "wiki/Q42",
            "wiki/q42#P31",
            "wiki/Special:EntityPage/Q42",
            "w/index.php?title=Q42",
        ] {
            assert_eq!(
                q(&format!("https://www.wikidata.org/{a}")).as_deref(),
                Some("Q42")
            );
        }
        assert_eq!(q("https://www.wikidata.org/wiki/Property:P31"), None);
        assert_eq!(q("https://nl.wikipedia.org/wiki/Q42"), None);
        let gent = link("https://nl.wikipedia.org/wiki/Gent");
        assert!(page(&gent.replace("://open", ":open")).is_some());
        assert!(page(&gent.replace("open", "delete")).is_none());
        assert!(is_link(&gent) && is_link("WikiManitas://x") && !is_link("--task"));
        assert!(!is_link("wikimanitas") && !is_link("wikimanitaé:"));
    }
    #[cfg(desktop)]
    #[test]
    fn a_new_copy_hands_over() {
        let folder = std::env::temp_dir().join(format!("wm-open-{}", std::process::id()));
        let links = vec!["wikimanitas://open?url=a".to_string(), "--task".into()];
        desktop::leave(&folder, &links).unwrap();
        assert_eq!(desktop::collect(&folder), &links[..1]);
        assert!(desktop::collect(&folder).is_empty());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
