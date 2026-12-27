//! The catalog: extensions on addons.mozilla.org and user scripts on greasyfork.org of which we know that they work here.
//! The list is fixed; the names, pictures and files come from those sites when you open it.
use super::manifest::{self, Manifest};
use super::{language, line, package, userscript, CHOSEN};
use crate::Res;
use base64::Engine;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::time::Duration;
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
#[tauri::command]
pub(crate) async fn extension_catalog() -> Res<Vec<Entry>> {
    let http = client()?;
    let scripts: Vec<_> = SCRIPTS
        .into_iter()
        .map(|s| {
            let http = http.clone();
            tokio::spawn(async move { script_entry(&http, s).await })
        })
        .collect();
    let mut tasks = vec![];
    for mut e in known(&http).await? {
        let http = http.clone();
        tasks.push(tokio::spawn(async move {
            (e.icon, e.picture) = tokio::join!(picture(&http, &e.icon), picture(&http, &e.picture));
            e
        }));
    }
    let mut all = vec![];
    for t in tasks {
        all.push(t.await.map_err(|e| e.to_string())?);
    }
    for s in scripts {
        all.extend(s.await.map_err(|e| e.to_string())?);
    }
    Ok(all)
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
        .into_iter()
        .find(|e| e.id == id)
        .ok_or("This extension is not in the catalog any more.")?;
    let url = there(&e.file, &site()).ok_or("Unreadable answer from addons.mozilla.org.")?;
    let (bytes, _) = get(&http, url, package::MOST_ZIPPED as usize).await?;
    let m = checked(&bytes, &e)?;
    keep(bytes);
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
