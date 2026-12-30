//! The catalog: extensions on addons.mozilla.org and user scripts on greasyfork.org of which we know that they work here.
//! The list is fixed; the names, pictures and files come from those sites when you open it.
use super::manifest::{self, Manifest};
use super::{language, line, package, store, userscript, CHOSEN, RUNNING};
use crate::{db::Db, state::AppState, Res};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::time::Duration;
use tauri::{AppHandle, Emitter, State};
use tokio::task::JoinSet;
use url::Url;

/// Only add one here after trying it: see "Extensions for pages" in `docs/writing-extensions.md`.
const KNOWN: [&str; 14] = [
    "middleclickonpageclosestab@hugsmile.eu",
    "doubleclickonpageclosestab@hugsmile.eu",
    "deletetabnorestart@hugsmile.eu",
    "multilinksplus@itsafeature.org",
    "@translatenow",
    "scrollkey@hugsmile.eu",
    "swift-bookmarks-for-diigo@itsafeature.org",
    "tabcenter-reborn@ariasuni",
    // Who Wrote That?
    "{7c53a467-2542-497a-86fb-59c2904a56d1}",
    "@wikipedia-peek",
    // Entity Explosion
    "{b2dbb4cf-7425-4790-8bc4-b1ccbc818118}",
    // Wikimedia Commons Search
    "upollo@junglenut.org",
    // Resurrect Pages
    "{0c8fbd76-bdeb-4c52-9b24-d587ce7b9dc3}",
    // Reverse Image Search
    "{0da2e603-21ba-4422-8049-b6d9e013ed84}",
];
const SITE: &str = "https://addons.mozilla.org";
/// User scripts: the id that `userscript.rs` gives them, their file, and their page.
const SCRIPTS: [(&str, &str, &str); 1] = [(
    "firepatrol.cc9a0d0a@userscript",
    "/scripts/8135/Firepatrol.user.js",
    "https://greasyfork.org/scripts/8135",
)];
const SCRIPT_SITE: &str = "https://update.greasyfork.org";
const MOST_PICTURE: usize = 300 << 10;
const MOST_ANSWER: usize = 2 << 20;

#[derive(Serialize, Debug, PartialEq)]
pub struct Entry {
    id: String,
    name: String,
    summary: String,
    author: String,
    version: String,
    users: u64,
    /// From 1 to 5; 0 when nobody gave one.
    rating: f64,
    /// Where it comes from, and its page there.
    site: &'static str,
    page: String,
    /// `data:` addresses, because the app itself loads nothing from other sites. Empty when there is none.
    icon: String,
    picture: String,
    #[serde(skip)]
    file: String,
    #[serde(skip)]
    hash: String,
}

/// The tests have a site of their own.
fn site_or(usual: &str) -> String {
    let own = std::env::var("WIKIMANITAS_ADDONS").ok();
    own.filter(|_| cfg!(debug_assertions))
        .unwrap_or(usual.into())
}
fn site() -> String {
    site_or(SITE)
}
/// Only files of the site itself.
fn there(url: &str, site: &str) -> Option<Url> {
    let (u, s) = (Url::parse(url).ok()?, Url::parse(site).ok()?);
    (u.origin() == s.origin()).then_some(u)
}
/// Mozilla gives a text in the language you ask, or in the one that the extension has.
fn text(v: &Value, language: &str, most: usize) -> String {
    let own = v["_default"].as_str().unwrap_or("en-US");
    let first = || v.as_object()?.values().find_map(Value::as_str);
    let s = v
        .as_str()
        .or_else(|| v[language].as_str())
        .or_else(|| v[own].as_str())
        .or_else(first);
    line(s.unwrap_or(""), most)
}
/// What the site knows about the extensions on our list, in the order of the list.
fn entries(v: &Value, language: &str, site: &str) -> Vec<Entry> {
    let all: Vec<&Value> = v["results"].as_array().into_iter().flatten().collect();
    let one = |id: &&str| {
        let a = all.iter().find(|a| a["guid"].as_str() == Some(id))?;
        let (version, s) = (&a["current_version"], |v: &Value| {
            v.as_str().unwrap_or("").to_string()
        });
        let file = there(version["file"]["url"].as_str()?, site)?;
        let authors = a["authors"].as_array().into_iter().flatten();
        let authors: Vec<&str> = authors.filter_map(|u| u["name"].as_str()).collect();
        Some(Entry {
            id: id.to_string(),
            name: text(&a["name"], language, 100),
            summary: text(&a["summary"], language, 300),
            author: line(&authors.join(", "), 100),
            version: line(&s(&version["version"]), 30),
            users: a["average_daily_users"].as_u64().unwrap_or(0),
            rating: a["ratings"]["average"].as_f64().unwrap_or(0.0),
            site: "addons.mozilla.org",
            page: there(a["url"].as_str().unwrap_or(""), site)
                .map(String::from)
                .unwrap_or_default(),
            icon: s(&a["icon_url"]),
            picture: s(&a["previews"][0]["thumbnail_url"]),
            file: file.into(),
            hash: s(&version["file"]["hash"]),
        })
    };
    KNOWN.iter().filter_map(one).collect()
}

fn client() -> Res<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .https_only(site() == SITE)
        .user_agent(concat!("WikiManitas/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| e.to_string())
}
/// The bytes at an address and what kind they are. Stops when there are more than expected.
async fn get(http: &reqwest::Client, url: Url, most: usize) -> Res<(Vec<u8>, String)> {
    let script = SCRIPT_SITE.ends_with(url.host_str().unwrap_or("-"));
    let name = if script {
        "greasyfork.org"
    } else {
        "addons.mozilla.org"
    };
    let gone = |_| format!("{name} cannot be reached.");
    let mut r = http.get(url).send().await.map_err(gone)?;
    if !r.status().is_success() {
        return Err(format!("{name} returned HTTP {}", r.status().as_u16()));
    }
    let kind = r.headers().get("content-type");
    let kind = kind.and_then(|k| k.to_str().ok()).unwrap_or("").to_string();
    let mut bytes = vec![];
    while let Some(c) = r.chunk().await.map_err(gone)? {
        bytes.extend_from_slice(&c);
        if bytes.len() > most {
            return Err("This extension is too large.".into());
        }
    }
    Ok((bytes, kind))
}
async fn known(http: &reqwest::Client) -> Res<Vec<Entry>> {
    let (site, language) = (site(), language());
    let mut u = Url::parse(&format!("{site}/api/v5/addons/search/")).map_err(|e| e.to_string())?;
    u.query_pairs_mut()
        .append_pair("guid", &KNOWN.join(","))
        .append_pair("lang", &language);
    let (bytes, _) = get(http, u, MOST_ANSWER).await?;
    let v =
        serde_json::from_slice(&bytes).map_err(|_| "Unreadable answer from addons.mozilla.org.")?;
    Ok(entries(&v, &language, &site))
}
/// A picture as a `data:` address. Without a picture the catalog works too.
async fn picture(http: &reqwest::Client, url: &str) -> String {
    let Some(u) = there(url, &site()) else {
        return String::new();
    };
    match get(http, u, MOST_PICTURE).await {
        Ok((b, kind)) if matches!(kind.as_str(), "image/png" | "image/jpeg" | "image/webp") => {
            let b = base64::engine::general_purpose::STANDARD.encode(b);
            format!("data:{kind};base64,{b}")
        }
        _ => String::new(),
    }
}
/// The file of a user script on our list, the package with what it needs, and what it says about itself.
async fn script(http: &reqwest::Client, id: &str, path: &str) -> Res<(Vec<u8>, Vec<u8>, Manifest)> {
    let url = Url::parse(&format!("{}{path}", site_or(SCRIPT_SITE))).map_err(|e| e.to_string())?;
    let (file, _) = get(http, url, MOST_ANSWER).await?;
    let bytes = userscript::complete(file.clone()).await?;
    let m = manifest::read(&package::read(&bytes)?, &language())?;
    if m.id != id {
        return Err(damaged());
    }
    Ok((file, bytes, m))
}
async fn script_entry(
    http: &reqwest::Client,
    (id, path, page): (&str, &str, &str),
) -> Option<Entry> {
    // Without this site the rest of the catalog still works.
    let (file, _, m) = script(http, id, path).await.ok()?;
    let header = userscript::header(&file)?;
    let icon = userscript::one(&header, "icon");
    let icon = Some(icon).filter(|i| i.starts_with("data:image/") && i.len() < MOST_PICTURE);
    Some(Entry {
        id: m.id,
        name: m.name,
        summary: m.description,
        author: m.author,
        version: m.version,
        users: 0,
        rating: 0.0,
        site: "greasyfork.org",
        page: page.into(),
        icon: icon.unwrap_or("").into(),
        picture: String::new(),
        file: String::new(),
        hash: String::new(),
    })
}
/// Everything in the catalog, with pictures. The event `catalog` says how many of them are ready.
#[tauri::command]
pub(crate) async fn extension_catalog(app: AppHandle) -> Res<Vec<Entry>> {
    let http = client()?;
    // Each with its place in the list, because they are not ready in that order.
    let mut tasks = JoinSet::new();
    for (i, s) in SCRIPTS.into_iter().enumerate() {
        let http = http.clone();
        tasks.spawn(async move { (KNOWN.len() + i, script_entry(&http, s).await) });
    }
    for (i, mut e) in known(&http).await?.into_iter().enumerate() {
        let http = http.clone();
        tasks.spawn(async move {
            (e.icon, e.picture) = tokio::join!(picture(&http, &e.icon), picture(&http, &e.picture));
            (i, Some(e))
        });
    }
    let (total, mut all) = (tasks.len(), vec![]);
    while let Some(t) = tasks.join_next().await {
        all.push(t.map_err(|e| e.to_string())?);
        let _ = app.emit("catalog", json!({"ready": all.len(), "total": total}));
    }
    all.sort_by_key(|(i, _)| *i);
    Ok(all.into_iter().filter_map(|(_, e)| e).collect())
}
fn damaged() -> String {
    "The download of this extension is not right. Try again.".into()
}
/// The file has to be the one that the site describes, and the extension the one we know.
fn checked(bytes: &[u8], e: &Entry) -> Res<Manifest> {
    let hash: String = Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if e.hash != format!("sha256:{hash}") {
        return Err(damaged());
    }
    let m = manifest::read(&package::read(bytes)?, &language())?;
    if m.id == e.id {
        Ok(m)
    } else {
        Err(damaged())
    }
}
/// Downloads an extension of the catalog and shows what it may do. `extension_install` installs it.
#[tauri::command]
pub(crate) async fn extension_download(id: String) -> Res<Manifest> {
    let http = client()?;
    let keep = |bytes| *CHOSEN.lock().unwrap_or_else(|e| e.into_inner()) = Some(bytes);
    if let Some((id, path, _)) = SCRIPTS.iter().find(|s| s.0 == id) {
        let (_, bytes, m) = script(&http, id, path).await?;
        keep(bytes);
        return Ok(m);
    }
    let all = known(&http).await?;
    let e = all
        .iter()
        .find(|e| e.id == id)
        .ok_or("This extension is not in the catalog any more.")?;
    let (bytes, m) = addon(&http, e).await?;
    keep(bytes);
    Ok(m)
}
/// The file of an extension at Mozilla, and what it says about itself.
async fn addon(http: &reqwest::Client, e: &Entry) -> Res<(Vec<u8>, Manifest)> {
    let url = there(&e.file, &site()).ok_or("Unreadable answer from addons.mozilla.org.")?;
    let (bytes, _) = get(http, url, package::MOST_ZIPPED as usize).await?;
    let m = checked(&bytes, e)?;
    Ok((bytes, m))
}

/// When the app looked for newer versions, and which of them wait for you.
const LOOKED: &str = "extensions_looked";
/// Seconds before it looks again: once a day, also when you start a bit earlier than yesterday.
const AGAIN: i64 = 20 * 3600;
/// A newer version that may do more than the one you agreed to.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Waiting {
    id: String,
    version: String,
}
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Looked {
    at: i64,
    waiting: Vec<Waiting>,
}
#[derive(Serialize)]
pub struct Updates {
    /// The names of what was updated just now.
    updated: Vec<String>,
    waiting: Vec<Waiting>,
}

/// Is version `a` newer than `b`? Extensions have any number of parts, such as 1.10 or 2026.1.2.3.
fn newer(a: &str, b: &str) -> bool {
    let parts = |v: &str| -> Vec<u64> {
        let all = v.split(|c: char| !c.is_ascii_digit());
        let mut all: Vec<u64> = all.filter_map(|n| n.parse().ok()).collect();
        while all.last() == Some(&0) {
            all.pop();
        }
        all
    };
    parts(a) > parts(b)
}
/// Whether a newer version may do something that was not in the list you agreed to.
fn asks_more(old: &Manifest, new: &Manifest) -> bool {
    let beyond = |old: &[String], new: &[String]| new.iter().any(|x| !old.contains(x));
    let (Some(o), Some(n)) = (&old.page, &new.page) else {
        return true;
    };
    let everywhere = |p: &String| p == "<all_urls>" || p.split('/').nth(2) == Some("*");
    beyond(&old.permissions, &new.permissions)
        || (beyond(&o.net, &n.net) && !o.net.iter().any(everywhere))
        || beyond(&o.sources, &n.sources)
        || (n.userscript && !o.userscript)
}
type Package = (Vec<u8>, Manifest);
/// Downloads the newer versions of these extensions: what you have, and what comes in its place.
async fn newest(mine: Vec<Package>) -> Res<Vec<(Package, Package)>> {
    let http = client()?;
    let mut fresh = vec![];
    let from_mozilla = |id: &str| KNOWN.contains(&id);
    let list = if mine.iter().any(|(_, m)| from_mozilla(&m.id)) {
        known(&http).await?
    } else {
        vec![]
    };
    let mut failed = None;
    for (old, m) in mine {
        // Only its own file says which version a user script has.
        let r = if let Some((id, path, _)) = SCRIPTS.iter().find(|s| s.0 == m.id) {
            script(&http, id, path).await.map(|(_, b, n)| (b, n))
        } else if let Some(e) = list
            .iter()
            .find(|e| e.id == m.id && newer(&e.version, &m.version))
        {
            addon(&http, e).await
        } else {
            continue;
        };
        match r {
            Ok(n) if newer(&n.1.version, &m.version) => fresh.push(((old, m), n)),
            Ok(_) => {}
            // The others can still be updated.
            Err(e) => failed = Some(e),
        }
    }
    match failed {
        Some(e) if fresh.is_empty() => Err(e),
        _ => Ok(fresh),
    }
}
/// Installs the newer versions that ask for nothing more. The others wait for you.
fn settle(db: &Db, fresh: Vec<(Package, Package)>) -> Res<Updates> {
    let mut out = Updates {
        updated: vec![],
        waiting: vec![],
    };
    for ((old, m), (bytes, n)) in fresh {
        if asks_more(&m, &n) {
            out.waiting.push(Waiting {
                id: n.id,
                version: n.version,
            });
        } else if store::renew(db, &n.id, &old, &bytes)? {
            out.updated.push(n.name);
        }
    }
    Ok(out)
}
/// Updates the extensions of the catalog once a day, if you did not switch that off. What may do more waits for you.
/// This runs beside your work: it is not a task that you see or stop.
#[tauri::command]
pub(crate) async fn extension_updates(state: State<'_, AppState>) -> Res<Updates> {
    static BUSY: AtomicBool = AtomicBool::new(false);
    let (on, before, mine) = {
        let db = state.db();
        let before = db.value(LOOKED)?.unwrap_or_default();
        let before: Looked = serde_json::from_str(&before).unwrap_or_default();
        let l = language();
        let in_catalog = |id: &str| KNOWN.contains(&id) || SCRIPTS.iter().any(|s| s.0 == id);
        let mine: Vec<Package> = store::all(&db)?
            .into_iter()
            .filter(|i| in_catalog(&i.id))
            .filter_map(|i| {
                let m = manifest::read(&package::read(&i.package).ok()?, &l).ok()?;
                Some((i.package, m))
            })
            .collect();
        (db.settings()?.extensions_update, before, mine)
    };
    let now = crate::days::seconds();
    let due = on && !mine.is_empty() && !(0..AGAIN).contains(&(now - before.at));
    if !due || BUSY.swap(true, SeqCst) {
        let mut waiting = before.waiting;
        let old = |w: &Waiting| {
            mine.iter()
                .any(|(_, m)| m.id == w.id && newer(&w.version, &m.version))
        };
        waiting.retain(|w| on && old(w));
        return Ok(Updates {
            updated: vec![],
            waiting,
        });
    }
    let r = newest(mine).await;
    BUSY.store(false, SeqCst);
    let _one = RUNNING.lock().await;
    let r = r.and_then(|fresh| settle(&state.db(), fresh));
    let looked = match &r {
        Ok(r) => Looked {
            at: now,
            waiting: r.waiting.clone(),
        },
        // The site or a file has a problem: again in an hour, not every time that the screen asks.
        Err(_) => Looked {
            at: now - AGAIN + 3600,
            waiting: before.waiting,
        },
    };
    let kept = serde_json::to_string(&looked).map_err(|e| e.to_string())?;
    state.db().set_value(LOOKED, &kept)?;
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn addon(id: &str, file: &str) -> Value {
        json!({"guid": id, "name": {"nl": null, "en-US": "Name", "_default": "en-US"}, "summary": {"nl": "Kort"},
            "authors": [{"name": "A"}, {"name": "B"}], "average_daily_users": 3, "ratings": {"average": 4.5}, "url": format!("{SITE}/x/"),
            "icon_url": "i", "previews": [], "current_version": {"version": "1.0", "file": {"url": file, "hash": "sha256:00"}}})
    }
    #[test]
    fn only_what_is_on_the_list_and_on_the_site() {
        let good = format!("{SITE}/f.xpi");
        let v = json!({"results": [addon(KNOWN[2], &good), addon("other@x", &good), addon(KNOWN[0], &good),
            addon(KNOWN[1], "https://example.org/f.xpi"), addon(KNOWN[3], "http://addons.mozilla.org/f.xpi")]});
        let all = entries(&v, "nl", SITE);
        assert_eq!(
            all.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(),
            [KNOWN[0], KNOWN[2]]
        );
        let e = &all[0];
        assert_eq!(
            (e.name.as_str(), e.summary.as_str(), e.author.as_str()),
            ("Name", "Kort", "A, B")
        );
        assert!(e.picture.is_empty());
        assert!(entries(&json!({}), "nl", SITE).is_empty());
    }
    #[test]
    fn versions_of_extensions() {
        assert!(newer("1.10", "1.9") && newer("2", "1.9.9") && newer("1.0.1", "1.0"));
        assert!(!newer("1.0", "1") && !newer("1.9", "1.10") && !newer("", "1.0"));
    }
    #[test]
    fn more_rights_wait_for_you() {
        let of = |permissions: &[&str], net: &[&str]| {
            let own = |l: &[&str]| l.iter().map(|x| x.to_string()).collect::<Vec<_>>();
            Manifest {
                permissions: own(permissions),
                page: Some(manifest::Page {
                    net: own(net),
                    ..Default::default()
                }),
                ..Default::default()
            }
        };
        let old = of(&["tabs", "storage"], &["https://a.org/*"]);
        assert!(!asks_more(&old, &old));
        // Less is fine too.
        assert!(!asks_more(&old, &of(&["tabs"], &[])));
        assert!(asks_more(&old, &of(&["tabs", "cookies"], &[])));
        assert!(asks_more(&old, &of(&["tabs"], &["https://b.org/*"])));
        assert!(asks_more(&old, &of(&["tabs"], &["<all_urls>"])));
        for all in ["<all_urls>", "*://*/*"] {
            assert!(!asks_more(&of(&[], &[all]), &of(&[], &["https://b.org/*"])));
        }
        let mut other = old.clone();
        other.page.as_mut().unwrap().sources = vec!["https://c.org/x.js".into()];
        assert!(asks_more(&old, &other) && !asks_more(&other, &old));
        // One for the editor has to start first, so that one is never replaced by itself.
        assert!(asks_more(&Manifest::default(), &Manifest::default()));
    }
    #[test]
    fn installs_what_asks_nothing_more() {
        let one = |id: &str, version: &str, net: &[&str]| -> Package {
            let m = Manifest {
                id: id.into(),
                name: format!("Name of {id}"),
                version: version.into(),
                page: Some(manifest::Page {
                    net: net.iter().map(|x| x.to_string()).collect(),
                    ..Default::default()
                }),
                ..Default::default()
            };
            (format!("{id} {version}").into_bytes(), m)
        };
        let db = Db::open(std::path::Path::new(":memory:")).unwrap();
        for id in ["a@x", "b@x"] {
            store::install(&db, id, &one(id, "1", &[]).0).unwrap();
        }
        let r = settle(
            &db,
            vec![
                (one("a@x", "1", &[]), one("a@x", "2", &[])),
                (one("b@x", "1", &[]), one("b@x", "2", &["https://c.org/*"])),
                // Removed while it was downloaded.
                (one("c@x", "1", &[]), one("c@x", "2", &[])),
            ],
        )
        .unwrap();
        assert_eq!(r.updated, ["Name of a@x"]);
        assert_eq!(r.waiting.len(), 1);
        assert_eq!(
            (r.waiting[0].id.as_str(), r.waiting[0].version.as_str()),
            ("b@x", "2")
        );
        let kept = store::all(&db).unwrap();
        assert_eq!(kept.len(), 2);
        assert_eq!(
            (kept[0].package.as_slice(), kept[1].package.as_slice()),
            (&b"a@x 2"[..], &b"b@x 1"[..])
        );
    }
    /// Downloads real extensions, and pretends that you have an older version: `cargo test --lib updates_live -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "reads addons.mozilla.org and greasyfork.org"]
    async fn updates_live() {
        let http = client().unwrap();
        let all = known(&http).await.unwrap();
        let mut now = vec![];
        for e in all.iter().take(2) {
            now.push(super::addon(&http, e).await.unwrap());
        }
        let (_, bytes, m) = script(&http, SCRIPTS[0].0, SCRIPTS[0].1).await.unwrap();
        now.push((bytes, m));
        assert!(newest(now.clone()).await.unwrap().is_empty());
        let db = Db::open(std::path::Path::new(":memory:")).unwrap();
        let mut older = now;
        for (bytes, m) in &mut older {
            m.version = "0.0.1".into();
            store::install(&db, &m.id, bytes).unwrap();
        }
        // The last one had fewer rights before.
        let rights = &mut older[2].1;
        rights.permissions.clear();
        rights.page.as_mut().unwrap().userscript = false;
        let r = settle(&db, newest(older).await.unwrap()).unwrap();
        println!("updated {:?}, waiting {:?}", r.updated, r.waiting);
        assert_eq!((r.updated.len(), r.waiting.len()), (2, 1));
    }
    #[test]
    fn another_file_is_refused() {
        let v = json!({"results": [addon(KNOWN[0], &format!("{SITE}/f"))]});
        let mut e = entries(&v, "en", SITE).remove(0);
        assert!(checked(b"x", &e).unwrap_err().contains("not right"));
        // The right hash, but another extension.
        let f = manifest::tests::files(&manifest::tests::example());
        let zip = package::tests::zipped(
            &f.iter()
                .map(|(k, v)| (k.as_str(), v.as_slice()))
                .collect::<Vec<_>>(),
        );
        let hash: String = Sha256::digest(&zip)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        e.hash = format!("sha256:{hash}");
        assert!(checked(&zip, &e).unwrap_err().contains("not right"));
        e.id = "units@example.org".into();
        assert!(checked(&zip, &e).is_ok());
    }
}
