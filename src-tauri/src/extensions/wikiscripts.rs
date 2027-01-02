//! The scripts that you load on your own pages of a wiki, such as `User:You/common.js`, for the previews of the app.
//! What you choose becomes one extension for pages, so it can do what a user script can and no more: it never gets your login,
//! and `request` in webext.svelte.js lets no extension write to a wiki. The app fetches the scripts again by itself.
use super::package::{self, Files};
use super::{manifest, store, web, RUNNING};
use crate::db::{wikihost, Settings};
use crate::state::AppState;
use crate::Res;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicI64, Ordering::SeqCst};
use std::sync::LazyLock;
use tauri::State;
use url::Url;

/// The extension that they become. ExtensionSettings.svelte knows this name too.
pub const ID: &str = "wiki-account@wikimanitas";
const KEPT: &str = "wikiscripts";
const META: &str = "meta.wikimedia.org";
/// A script that loads another one that loads another one.
const DEEP: usize = 4;
const MOST_FILES: usize = 80;
const MOST: usize = 10 << 20;
/// Seconds between two looks for newer versions. It also looks each time that the app starts.
const AGAIN: i64 = 3600;
const RUNNER: &str = include_str!("wikiscripts.js");

/// What one script asks for with a fixed text.
#[derive(Clone, Debug, PartialEq)]
struct Load {
    /// As it is written there.
    name: String,
    url: Url,
    css: bool,
}
impl Load {
    /// The same script has the same key, however somebody writes its address.
    fn key(&self) -> String {
        let host = self.url.host_str().unwrap_or("");
        match self.title() {
            Some(t) => format!("{host}/{t}"),
            None => self.url.to_string(),
        }
    }
    fn title(&self) -> Option<String> {
        let found = self.url.query_pairs().find(|(k, _)| k == "title");
        found.map(|(_, t)| t.replace('_', " "))
    }
}
/// One of your pages with scripts.
struct Source {
    host: String,
    title: String,
    text: String,
}
impl Source {
    fn key(&self, what: &str) -> String {
        format!("{}/{} {what}", self.host, self.title)
    }
    fn own(&self) -> String {
        self.key("own")
    }
}
#[derive(Serialize, Debug)]
pub struct Script {
    key: String,
    /// Empty for what you wrote on the page itself.
    name: String,
    /// The wiki it is on, when that is another one.
    host: String,
    on: bool,
    problem: String,
}
#[derive(Serialize)]
pub struct Page {
    host: String,
    title: String,
    scripts: Vec<Script>,
}
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Kept {
    on: Vec<String>,
}

/// JavaScript without its comments. What is in a string or a regular expression is no comment.
fn without_comments(js: &str) -> String {
    let c: Vec<char> = js.chars().collect();
    let (mut out, mut i) = (String::with_capacity(js.len()), 0);
    // The last sign that is not a space: after these, a slash begins a regular expression.
    let mut last = '\n';
    while i < c.len() {
        let next = c.get(i + 1).copied().unwrap_or(' ');
        match c[i] {
            '/' if next == '/' => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            '/' if next == '*' => {
                i += 2;
                while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) {
                    i += 1;
                }
                i += 2;
                out.push(' ');
                continue;
            }
            q @ ('\'' | '"' | '`' | '/') if q != '/' || "\n(,=:[!&|?{};+".contains(last) => {
                let mut class = false;
                out.push(q);
                i += 1;
                while i < c.len() && (c[i] != q || class) {
                    // Only a template has more lines.
                    if c[i] == '\n' && q != '`' {
                        break;
                    }
                    if q == '/' {
                        class = (class || c[i] == '[') && c[i] != ']';
                    }
                    out.push(c[i]);
                    if c[i] == '\\' {
                        i += 1;
                        out.extend(c.get(i));
                    }
                    i += 1;
                }
                out.extend(c.get(i));
                last = q;
                i += 1;
                continue;
            }
            x => {
                out.push(x);
                if !x.is_whitespace() {
                    last = x;
                }
                i += 1;
            }
        }
    }
    out
}
/// A call that loads something, with the text between the brackets and what comes after it.
static CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?:\b(?P<page>importScript|importStylesheet)|\b(?P<uri>importScriptURI|importStylesheetURI)|\b(?:mw|mediaWiki)\s*\.\s*loader\s*\.\s*(?:load|getScript)|(?:\$|\bjQuery)\s*\.\s*getScript)\s*\(\s*(?:'(?P<a>(?:[^'\\\n]|\\.)*)'|"(?P<b>(?:[^"\\\n]|\\.)*)"|`(?P<c>[^`$\\]*)`)\s*(?P<end>\)|,\s*(?P<css>['"]text/css['"])?)"#,
    )
    .unwrap()
});
fn raw(host: &str, title: &str) -> Option<Url> {
    let mut u = Url::parse(&format!("https://{host}/w/index.php")).ok()?;
    u.query_pairs_mut()
        .append_pair("title", title)
        .append_pair("action", "raw");
    Some(u)
}
/// What a script loads. `host` is the wiki that an address without one is about.
fn loads(js: &str, host: &str) -> Vec<Load> {
    let js = without_comments(js);
    let mut all: Vec<Load> = vec![];
    for c in CALL.captures_iter(&js) {
        let text = ["a", "b", "c"].iter().find_map(|n| c.name(n));
        let text = text.map_or("", |m| m.as_str());
        let name = text.replace('\\', "");
        let url = if c.name("page").is_some() {
            raw(host, &name)
        } else if name.starts_with("//") {
            Url::parse(&format!("https:{name}")).ok()
        } else if name.starts_with('/') {
            Url::parse(&format!("https://{host}{name}")).ok()
        } else if name.starts_with("https://") || name.starts_with("http://") {
            Url::parse(&name.replacen("http://", "https://", 1)).ok()
        } else {
            // A module of MediaWiki, which its own loader gives.
            None
        };
        let Some(url) = url else { continue };
        let mut l = Load {
            name,
            url,
            css: false,
        };
        l.css = c.name("css").is_some()
            || c[0].starts_with("importStylesheet")
            || l.url.query().is_some_and(|q| q.contains("text/css"))
            || l.title().is_some_and(|t| t.ends_with(".css"));
        if !all.contains(&l) {
            all.push(l);
        }
    }
    all
}
/// Is there anything else in it than loading others?
fn has_own(js: &str) -> bool {
    let js = without_comments(js);
    CALL.replace_all(&js, "").contains(char::is_alphabetic)
}
fn on_wikimedia(u: &Url) -> bool {
    let host = u.host_str().unwrap_or("");
    let one = |site: &str| {
        let before = host.strip_suffix(site);
        before.is_some_and(|b| b.is_empty() || b.ends_with('.'))
    };
    u.scheme() == "https" && u.port().is_none() && web::WIKIMEDIA.iter().any(|s| one(s))
}

/// The text at an address of Wikimedia, or nothing if there is no such page. An error is a connection that fails now.
async fn text(url: &Url) -> Res<Option<String>> {
    let gone = || format!("This script cannot be fetched: {url}");
    let mut u = url.clone();
    for _ in 0..5 {
        if !on_wikimedia(&u) {
            return Err(gone().into());
        }
        let (status, headers, bytes) =
            crate::source::request("GET", u.as_str(), vec![], vec![], false)
                .await
                .map_err(|_| gone())?;
        let to = headers.iter().find(|h| h.0 == "location");
        match (status, to) {
            (300..=399, Some((_, to))) => u = u.join(to).map_err(|_| gone())?,
            (200, _) => return Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
            (400 | 403 | 404 | 410, _) => return Ok(None),
            _ => break,
        }
    }
    Err(gone().into())
}
/// Your name on the wiki, without that of a bot password.
fn user(settings: &Settings) -> Res<String> {
    let login = settings.as_main_account().user;
    let name = login.split('@').next().unwrap_or("").trim();
    if name.is_empty() {
        return Err("Log in first: then the app knows whose scripts to look for.".into());
    }
    Ok(name.into())
}
/// Your pages with scripts on one wiki, in one request.
async fn pages_of(host: String, user: String) -> Res<Vec<Source>> {
    let titles: Vec<String> = match host.as_str() {
        META => vec!["global.js", "common.js"],
        _ => vec!["common.js", "vector.js", "vector-2022.js"],
    }
    .iter()
    .map(|p| format!("User:{user}/{p}"))
    .collect();
    let mut u = Url::parse(&format!("https://{host}/w/api.php")).map_err(|e| e.to_string())?;
    u.query_pairs_mut().extend_pairs([
        ("action", "query"),
        ("format", "json"),
        ("formatversion", "2"),
        ("prop", "revisions"),
        ("rvprop", "content"),
        ("rvslots", "main"),
        ("titles", &titles.join("|")),
    ]);
    let v: Value = serde_json::from_str(&text(&u).await?.unwrap_or_default())
        .map_err(|_| format!("Unreadable answer from {host}."))?;
    let all = v["query"]["pages"]
        .as_array()
        .ok_or_else(|| format!("Unreadable answer from {host}."))?;
    let one = |title: &String| {
        // The wiki gives its own name for "User:", but the name of the file stays.
        let end = &title[title.find(':')?..];
        let p = all
            .iter()
            .find(|p| p["title"].as_str().is_some_and(|t| t.ends_with(end)))?;
        let text = p["revisions"][0]["slots"]["main"]["content"].as_str()?;
        Some(Source {
            host: host.clone(),
            title: title.clone(),
            text: text.into(),
        })
    };
    Ok(titles.iter().filter_map(one).collect())
}
/// Your pages on your default wiki, on the wikis that you used and on Meta.
async fn sources(settings: &Settings) -> Res<Vec<Source>> {
    let user = user(settings)?;
    let home = Url::parse(&settings.api_url).ok();
    let home = home.and_then(|u| wikihost(u.host_str()?));
    let used = settings.wikis.iter().map(|w| w.host.clone());
    let mut hosts: Vec<String> = vec![];
    for h in home.into_iter().chain(used).chain([META.to_string()]) {
        if !hosts.contains(&h) {
            hosts.push(h);
        }
    }
    let tasks: Vec<_> = hosts
        .into_iter()
        .map(|h| tokio::spawn(pages_of(h, user.clone())))
        .collect();
    let mut all = vec![];
    for t in tasks {
        all.extend(t.await.map_err(|e| e.to_string())??);
    }
    Ok(all)
}
fn shown(all: &[Source], on: &[String]) -> Vec<Page> {
    let page = |s: &Source| {
        let one = |l: Load| {
            let key = s.key(&l.key());
            let host = l.url.host_str().unwrap_or("").to_string();
            Script {
                on: on.contains(&key),
                name: l
                    .title()
                    .unwrap_or_else(|| l.url.path().trim_start_matches('/').into()),
                host: Some(host).filter(|h| *h != s.host).unwrap_or_default(),
                problem: if on_wikimedia(&l.url) {
                    String::new()
                } else {
                    "Only scripts on the sites of Wikimedia can be used.".into()
                },
                key,
            }
        };
        let mut scripts: Vec<Script> = vec![];
        for l in loads(&s.text, &s.host).into_iter().filter(|l| !l.css) {
            let x = one(l);
            if !scripts.iter().any(|y| y.key == x.key) {
                scripts.push(x);
            }
        }
        if has_own(&s.text) {
            let key = s.own();
            scripts.push(Script {
                on: on.contains(&key),
                name: String::new(),
                host: String::new(),
                problem: String::new(),
                key,
            });
        }
        Page {
            host: s.host.clone(),
            title: s.title.clone(),
            scripts,
        }
    };
    all.iter()
        .map(page)
        .filter(|p| !p.scripts.is_empty())
        .collect()
}

/// The scripts for the pages of one wiki, or with `global.js` of all of them.
#[derive(Default, Serialize)]
struct Bundle {
    files: Vec<Value>,
    names: BTreeMap<String, usize>,
    pages: Vec<Value>,
    start: Vec<usize>,
    #[serde(skip)]
    keys: HashMap<String, usize>,
    #[serde(skip)]
    size: usize,
}
impl Bundle {
    /// Adds a script and what it loads itself. Gives its number, or nothing if it is not there; with `must` that is an error.
    async fn add(&mut self, first: Load, host: &str, must: bool) -> Res<Option<usize>> {
        let (mut todo, mut number) = (vec![(first, 0)], None);
        while let Some((l, deep)) = todo.pop() {
            let key = l.key();
            let n = match self.keys.get(&key) {
                Some(n) => *n,
                None => {
                    if !on_wikimedia(&l.url) || self.files.len() >= MOST_FILES {
                        continue;
                    }
                    // Without a connection all stays as it was, and not half of it.
                    let code = match text(&l.url).await? {
                        Some(t) => t,
                        // What you choose now has to be there. Something that it loads can be gone for years.
                        None if must && deep == 0 => {
                            return Err(format!("This script cannot be fetched: {}", l.url).into())
                        }
                        None => continue,
                    };
                    self.size += code.len();
                    if self.size > MOST {
                        return Err("This extension is too large.".into());
                    }
                    if !l.css && deep < DEEP {
                        todo.extend(loads(&code, host).into_iter().map(|l| (l, deep + 1)));
                    }
                    let code = if l.css { code } else { web::on_wiki(&code) };
                    self.files
                        .push(json!({"key": key, "css": l.css, "text": code}));
                    self.keys.insert(key, self.files.len() - 1);
                    self.files.len() - 1
                }
            };
            self.names.insert(l.name, n);
            number = number.or(Some(n));
        }
        Ok(number)
    }
}
/// The package with what you chose, or nothing if none of it is on your pages any more. With `must`, all of it has to be there.
async fn made(all: &[Source], on: &[String], must: bool) -> Res<Option<Vec<u8>>> {
    let mut bundles: BTreeMap<String, Bundle> = BTreeMap::new();
    for s in all {
        let chosen: Vec<Load> = loads(&s.text, &s.host)
            .into_iter()
            .filter(|l| !l.css && on_wikimedia(&l.url) && on.contains(&s.key(&l.key())))
            .collect();
        let own = on.contains(&s.own());
        if chosen.is_empty() && !own {
            continue;
        }
        let global = s.host == META && s.title.ends_with("/global.js");
        let b = bundles
            .entry(if global {
                String::new()
            } else {
                s.host.clone()
            })
            .or_default();
        let mut numbers = vec![];
        for l in chosen {
            numbers.extend(b.add(l, &s.host, must).await?);
        }
        if own {
            // Its layout belongs to its own code.
            for l in loads(&s.text, &s.host).into_iter().filter(|l| l.css) {
                b.add(l, &s.host, false).await?;
            }
            b.pages
                .push(json!({"key": format!("{}/{}", s.host, s.title), "text": web::on_wiki(&s.text), "loads": numbers}));
        } else {
            b.start.extend(numbers);
        }
    }
    if bundles.is_empty() {
        return Ok(None);
    }
    package::write(&files(&bundles)?).map(Some)
}
fn files(bundles: &BTreeMap<String, Bundle>) -> Res<Files> {
    let (mut all, mut parts) = (Files::new(), vec![]);
    let mut hash = Sha256::new();
    for (host, b) in bundles {
        let given = serde_json::to_string(b).map_err(|e| e.to_string())?;
        let code = format!("{RUNNER}({given});");
        hash.update(host);
        hash.update(&code);
        let (name, matches) = if host.is_empty() {
            let wikis = web::WIKIMEDIA.iter().filter(|s| s.contains("wik"));
            (
                "global.js".to_string(),
                wikis.map(|s| format!("https://*.{s}/*")).collect(),
            )
        } else {
            (format!("{host}.js"), vec![format!("https://{host}/*")])
        };
        parts.push(json!({"matches": matches, "js": [&name]}));
        all.insert(name, code.into_bytes());
    }
    let version: String = hash.finalize()[..6]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let net: Vec<String> = web::WIKIMEDIA
        .iter()
        .map(|s| format!("https://*.{s}/*"))
        .collect();
    let m = json!({
        "manifest_version": 3,
        "name": "Wikipedia account",
        "version": version,
        "browser_specific_settings": {"gecko": {"id": ID}},
        "content_scripts": parts,
        "host_permissions": net,
        // Runs as a user script, with the internet of an extension.
        "userscript": ["internet"],
    });
    all.insert("manifest.json".into(), m.to_string().into());
    Ok(all)
}
fn version(package: &[u8]) -> Option<String> {
    let m = manifest::read(&package::read(package).ok()?, "en").ok()?;
    Some(m.version)
}

/// The pages with your scripts, and which of those scripts you chose.
#[tauri::command]
pub(crate) async fn wikiscripts(state: State<'_, AppState>) -> Res<Vec<Page>> {
    let (settings, kept) = about(&state)?;
    Ok(shown(&sources(&settings).await?, &kept.on))
}
fn about(state: &AppState) -> Res<(Settings, Kept)> {
    let db = state.db();
    // After a backup from somebody else it is switched off: then nothing is chosen until you do that again.
    let used = store::all(&db)?.iter().any(|i| i.id == ID && i.on);
    let kept = db.value(KEPT)?.filter(|_| used).unwrap_or_default();
    Ok((
        db.settings()?,
        serde_json::from_str(&kept).unwrap_or_default(),
    ))
}
/// Uses these scripts from now on, and no others.
#[tauri::command]
pub(crate) async fn wikiscripts_choose(state: State<'_, AppState>, on: Vec<String>) -> Res<()> {
    let _one = RUNNING.lock().await;
    let (settings, _) = about(&state)?;
    let package = if on.is_empty() {
        None
    } else {
        made(&sources(&settings).await?, &on, true).await?
    };
    let db = state.db();
    match package {
        Some(p) => store::install(&db, ID, &p)?,
        None => store::remove(&db, ID)?,
    }
    let kept = serde_json::to_string(&Kept { on }).map_err(|e| e.to_string())?;
    db.set_value(KEPT, &kept)
}
/// Fetches what you chose again. Says whether something changed.
#[tauri::command]
pub(crate) async fn wikiscripts_update(state: State<'_, AppState>) -> Res<bool> {
    static LOOKED: AtomicI64 = AtomicI64::new(0);
    let now = crate::days::seconds();
    let (settings, kept) = about(&state)?;
    if kept.on.is_empty() || (0..AGAIN).contains(&(now - LOOKED.load(SeqCst))) {
        return Ok(false);
    }
    let _one = RUNNING.lock().await;
    LOOKED.store(now, SeqCst);
    // Without a connection, what you have stays.
    let package = made(&sources(&settings).await?, &kept.on, false).await?;
    let db = state.db();
    let old = store::all(&db)?.into_iter().find(|i| i.id == ID);
    match (old, package) {
        (Some(o), Some(p)) if version(&o.package) != version(&p) => {
            store::renew(&db, ID, &o.package, &p)
        }
        (Some(_), None) => store::remove(&db, ID).map(|()| true),
        _ => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"// importScript('User:Old/gone.js');
/* mw.loader.load('//en.wikipedia.org/w/index.php?title=User:Old/b.js&action=raw'); */
importScript('User:Jan/links.js'); // http://example.org
importScript("Gebruiker:Jan/links.js");
mw.loader.load( '//en.wikipedia.org/w/index.php?title=User:Ann/peek_it.js&action=raw&ctype=text/javascript' );
mw.loader.load("/w/index.php?title=MediaWiki:Look.css&action=raw&ctype=text/css", 'text/css');
mw.loader.load('ext.gadget.Twinkle');
importScript('User:Jan/' + skin + '.js');
$.getScript('https://example.org/x.js');
var s = "importScript is /* a word */", r = /['"]/;
mw.loader.getScript(`https://meta.wikimedia.org/w/index.php?title=User:Ann/meta.js&action=raw`);"#;

    fn source(text: &str) -> Source {
        Source {
            host: "nl.wikipedia.org".into(),
            title: "User:Jan/common.js".into(),
            text: text.into(),
        }
    }
    #[test]
    fn finds_what_a_page_loads() {
        let keys: Vec<String> = loads(PAGE, "nl.wikipedia.org")
            .iter()
            .map(Load::key)
            .collect();
        assert_eq!(
            keys,
            [
                "nl.wikipedia.org/User:Jan/links.js",
                "nl.wikipedia.org/Gebruiker:Jan/links.js",
                "en.wikipedia.org/User:Ann/peek it.js",
                "nl.wikipedia.org/MediaWiki:Look.css",
                "https://example.org/x.js",
                "meta.wikimedia.org/User:Ann/meta.js"
            ]
        );
    }
    #[test]
    fn shows_scripts_and_not_their_layout() {
        let on = ["nl.wikipedia.org/User:Jan/common.js own".to_string()];
        let p = shown(&[source(PAGE)], &on).remove(0);
        assert_eq!(p.scripts.len(), 6);
        assert!(p.scripts[0].problem.is_empty() && p.scripts[0].host.is_empty());
        assert_eq!(p.scripts[2].host, "en.wikipedia.org");
        assert!(p.scripts[3].problem.contains("Wikimedia"));
        // Its own code, which is the only one that is on.
        assert!(p.scripts[5].name.is_empty());
        let chosen: Vec<bool> = p.scripts.iter().map(|s| s.on).collect();
        assert_eq!(chosen, [false, false, false, false, false, true]);
        // Only loading others is no code of its own.
        assert!(!has_own("// x\nimportScript('User:Jan/links.js');\n"));
        assert!(shown(&[source("/* nothing */")], &[]).is_empty());
    }
    #[test]
    fn only_wikimedia() {
        let on = |s: &str| on_wikimedia(&Url::parse(s).unwrap());
        assert!(on("https://nl.wikipedia.org/x") && on("https://a.toolforge.org/b.js"));
        assert!(!on("https://evilwikipedia.org/x") && !on("http://nl.wikipedia.org/x"));
        assert!(!on("https://wikipedia.org.evil.example/") && !on("https://nl.wikipedia.org:8/"));
    }
    #[tokio::test]
    async fn becomes_an_extension_that_cannot_log_in() {
        let s = [source("window.a = document.location.href;")];
        let p = made(&s, &[s[0].own()], true).await.unwrap().unwrap();
        let m = manifest::read(&package::read(&p).unwrap(), "en").unwrap();
        assert_eq!(m.id, ID);
        assert!(m.permissions.is_empty());
        let page = m.page.unwrap();
        assert!(page.userscript && page.mediawiki);
        assert_eq!(page.content[0].matches, ["https://nl.wikipedia.org/*"]);
        assert!(page.net.iter().all(|n| n != "<all_urls>"));
        // The same scripts are the same version.
        let again = made(&s, &[s[0].own()], true).await.unwrap().unwrap();
        assert_eq!(version(&p), version(&again));
        let other = [source("window.a = 2;")];
        let other = made(&other, &[s[0].own()], true).await.unwrap().unwrap();
        assert_ne!(version(&p), version(&other));
        // Nothing of what you chose is there any more.
        assert!(made(&s, &["gone".into()], true).await.unwrap().is_none());
    }
    /// With `LIVE_SCRIPT=en.wikipedia.org/User:Somebody/script.js`; writes the package to `LIVE_OUT`.
    #[tokio::test]
    #[ignore]
    async fn live_script() {
        let script = std::env::var("LIVE_SCRIPT").unwrap();
        let (host, title) = script.split_once('/').unwrap();
        let code =
            format!("mw.loader.load('//{host}/w/index.php?title={title}&action=raw&ctype=text/javascript');");
        let s = Source {
            host: host.into(),
            ..source(&code)
        };
        let key = s.key(&loads(&code, host)[0].key());
        let p = made(&[s], &[key], true).await.unwrap().unwrap();
        let f = package::read(&p).unwrap();
        for (name, b) in &f {
            println!("{name}: {} bytes", b.len());
        }
        if let Ok(out) = std::env::var("LIVE_OUT") {
            std::fs::write(out, &f[&format!("{host}.js")]).unwrap();
        }
    }
}
