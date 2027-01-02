//! Extensions for a browser that work on pages: their scripts run in the previews of the app.
//!
//! Every document of such an extension is served here, on an address of its own, and runs in a frame with a sandbox: another
//! origin than the app, so it cannot reach into it, no internet and no way to Tauri. What it asks for goes to `src/webext.svelte.js` as a message, and that decides.
//! On Windows the scripts of Tauri itself also start in these frames, but its commands do not listen to a frame, and the policy
//! below blocks the other way in. On the other systems they are not there. The test `pages_extension` tries it.
//! Only the functions that the extensions in `docs/writing-extensions.md` use are there.
use super::manifest::{plain, Button, Manifest, Page, Part, Shortcut};
use super::{language, manifest, package, store};
use crate::state::AppState;
use crate::Res;
use base64::Engine;
use regex::Regex;
use serde_json::{json, Map, Value};
use std::sync::LazyLock;
use tauri::http::{header, Request, Response, StatusCode};
use tauri::{AppHandle, Manager, State};

/// `wmext://x7.localhost/options.html`, or `http://wmext.x7.localhost/options.html` on Windows.
pub const SCHEME: &str = "wmext";
/// The host of the frame around a preview. The other hosts are `x` and the number of an extension.
const SHELL: &str = "page";
/// The functions for extensions, in every document.
const API: &str = include_str!("web.js");
const SHELL_SCRIPT: &str = include_str!("shell.js");
const API_PATH: &str = "_wikimanitas.js";
/// What `window.top` is for a page of an extension: itself, or the page that it is in a frame of. Never the app.
const TOP: &str = "globalThis.wikimanitasTop = (() => { let w = window; while (w.parent !== top && w.parent !== w) w = w.parent; return w; })();";
/// A fieldset does not become narrower than what is in it, so a long choice in a list pushes it over the one beside it.
/// `:where` counts for nothing, so any rule of the extension itself wins.
const LAYOUT: &str =
    "<style>:where(fieldset, select) { min-width: 0; } :where(select) { max-width: 100%; }</style>";
/// What Firefox gives a page with `browser_style`, and extensions count on: see `look`.
const BOXES: &str = "<style>:where(body *) { box-sizing: border-box; }</style>";
const PANEL: &str = "<style>:where(html, body) { box-sizing: border-box; display: flex; flex-direction: column; margin: 0; padding: 0; } :where(html) { font: caption; }</style>";
/// Firefox makes the frame with the options as high as the page, so a page may switch off scrolling. Here the frame has a fixed height.
const SCROLLS: &str = "<style>html { overflow-y: auto !important; }</style>";
/// For `context-fill` in a picture, which only Firefox knows: a grey that can be seen on light and on dark.
const ICONS: &str = "#7a7f85";
const BACKGROUND_PATH: &str = "_background.html";
const CLEAR_PATH: &str = "_clear.html";
/// Empties what the pages of an extension kept in the webview, after it is removed. See `forget` in `src/webext.svelte.js`.
const CLEAR: &str = "(async () => { try { localStorage.clear(); for (const { name } of await indexedDB.databases()) await new Promise((done) => { const r = indexedDB.deleteDatabase(name); r.onsuccess = r.onerror = r.onblocked = done; }); } catch (e) { console.error(e); } top.postMessage({ wikimanitasCleared: location.hostname }, '*'); })();";

/// What a browser gives and this app can give too.
const GIVEN: [&str; 15] = [
    "userScripts",
    "storage",
    "scripting",
    "alarms",
    "tabs",
    "notifications",
    "activeTab",
    "contextMenus",
    "clipboardWrite",
    "cookies",
    "menus.overrideContext",
    "search",
    "sessions",
    "theme",
    "webNavigation",
];
/// What an extension may ask for, but does not get. The rest of it is still useful.
const MISSING: [&str; 11] = [
    "bookmarks",
    "downloads",
    "clipboardRead",
    "unlimitedStorage",
    "webRequest",
    "webRequestBlocking",
    "declarativeNetRequest",
    "declarativeNetRequestWithHostAccess",
    "sidePanel",
    "browserSettings",
    "contextualIdentities",
];
/// The sites of Wikimedia, and those where volunteers keep tools for them. Their answers may be read by any page on the
/// internet, so an extension does not ask for them. Here they are on the screen for installing, as the others are.
pub(super) const WIKIMEDIA: [&str; 15] = [
    "wikipedia.org",
    "wikidata.org",
    "wikimedia.org",
    "wiktionary.org",
    "wikisource.org",
    "wikiquote.org",
    "wikibooks.org",
    "wikinews.org",
    "wikiversity.org",
    "wikivoyage.org",
    "wikifunctions.org",
    "mediawiki.org",
    "wmcloud.org",
    "wmflabs.org",
    "toolforge.org",
];
/// The largest picture for a button.
const MOST_ICON: usize = 200 << 10;

fn strings(v: &Value) -> Vec<String> {
    let all = v.as_array().into_iter().flatten();
    all.filter_map(|x| x.as_str().map(String::from)).collect()
}
fn path(s: &str) -> String {
    s.trim_start_matches("./").trim_start_matches('/').into()
}
/// An address with wildcards, such as `*://*.wikipedia.org/*`, and not the name of a permission.
fn is_pattern(s: &str) -> bool {
    s == "<all_urls>" || s.contains("://")
}
fn key(m: &Map<String, Value>, k: &str) -> Value {
    m.get(k).cloned().unwrap_or_default()
}
/// Is this an extension for pages? It has scripts for them, or a button, menu or panel to start something with.
pub fn on_pages(m: &Map<String, Value>) -> bool {
    let menu = strings(&key(m, "permissions"));
    let menu = menu.iter().any(|p| p == "contextMenus" || p == "menus");
    key(m, "content_scripts")
        .as_array()
        .is_some_and(|c| !c.is_empty())
        || key(m, "action").is_object()
        || key(m, "browser_action").is_object()
        || key(m, "sidebar_action").is_object()
        || key(m, "side_panel").is_object()
        || (menu && key(m, "background").is_object())
}
/// The button, or the panel with `default_panel`.
fn button(
    m: &Map<String, Value>,
    files: &package::Files,
    kinds: &[&str],
    page: &str,
) -> Option<Button> {
    let a = kinds.iter().find_map(|k| m.get(*k))?;
    let popup = path(a[page].as_str().unwrap_or(""));
    Some(Button {
        title: a["default_title"].as_str().unwrap_or("").into(),
        popup: Some(popup)
            .filter(|p| files.contains_key(p))
            .unwrap_or_default(),
        icon: icon(files, &[&a["default_icon"], &key(m, "icons")]),
    })
}
/// The picture that is closest to 32 pixels from below or else the smallest larger one, as a `data:` address, or nothing.
pub fn icon(files: &package::Files, from: &[&Value]) -> String {
    let mut icons: Vec<(i64, String)> = vec![];
    for from in from {
        match from {
            Value::String(s) => icons.push((32, path(s))),
            Value::Object(o) => icons.extend(
                o.iter()
                    .filter_map(|(k, v)| Some((k.parse().ok()?, path(v.as_str()?)))),
            ),
            _ => {}
        }
    }
    icons.sort_by_key(|(size, _)| if *size >= 32 { *size } else { 10_000 - size });
    let picture = |name: &String| {
        let bytes = files.get(name).filter(|b| b.len() <= MOST_ICON)?;
        let k = kind(name);
        let b = base64::engine::general_purpose::STANDARD.encode(bytes);
        k.starts_with("image/")
            .then(|| format!("data:{k};base64,{b}"))
    };
    icons
        .iter()
        .find_map(|(_, n)| picture(n))
        .unwrap_or_default()
}
/// The shortcuts it suggests, for this kind of computer.
fn shortcuts(m: &Map<String, Value>) -> Vec<Shortcut> {
    let system = match std::env::consts::OS {
        "macos" => "mac",
        os => os,
    };
    let commands = key(m, "commands");
    let all = commands.as_object().into_iter().flatten();
    all.filter_map(|(name, c)| {
        let k = &c["suggested_key"];
        let keys = k[system].as_str().or_else(|| k["default"].as_str())?;
        Some(Shortcut {
            name: name.clone(),
            keys: keys.into(),
        })
    })
    .take(50)
    .collect()
}
/// The permissions it has here, and what does not work.
pub fn permissions(m: &Map<String, Value>) -> Res<(Vec<String>, Vec<String>)> {
    let (mut given, mut missing) = (vec![], vec![]);
    // Firefox only lets an extension ask for this one afterwards. Here everything is on the screen for installing.
    let later = strings(&key(m, "optional_permissions"));
    let later = later.into_iter().filter(|p| p == "userScripts");
    for p in strings(&key(m, "permissions")).into_iter().chain(later) {
        // Firefox has two names for this.
        let p = if p == "menus" {
            "contextMenus".into()
        } else {
            p
        };
        if given.contains(&p) {
            continue;
        } else if GIVEN.contains(&p.as_str()) {
            given.push(p);
        } else if MISSING.contains(&p.as_str()) {
            missing.push(p);
        } else if !is_pattern(&p) {
            return Err(
                format!("This extension asks for '{p}', which WikiManitas does not give.").into(),
            );
        }
    }
    Ok((given, missing))
}
/// The sites of Wikimedia that the scripts of an extension ask for something, as patterns.
fn wikimedia(scripts: &str, content: &[Part]) -> Vec<String> {
    let asks = ["fetch(", "XMLHttpRequest", ".ajax(", ".getJSON(", "mw.Api"];
    if !asks.iter().any(|a| scripts.contains(a)) {
        return vec![];
    }
    let on = |site: &str| {
        let on_page = |p: &String| {
            let host = p.split('/').nth(2).unwrap_or("");
            host == site || host.ends_with(&format!(".{site}"))
        };
        scripts.contains(site) || content.iter().any(|c| c.matches.iter().any(on_page))
    };
    let all = WIKIMEDIA.iter().filter(|s| on(s));
    all.map(|s| format!("https://*.{s}/*")).collect()
}
/// The parts of an extension for pages: which scripts go on which pages, and its page with settings.
pub fn page(m: &Map<String, Value>, files: &package::Files) -> Res<Page> {
    let missing = || "A script that manifest.json mentions is not in the extension.".to_string();
    let mut content = vec![];
    let mut net = strings(&key(m, "host_permissions"));
    net.extend(strings(&key(m, "permissions")));
    net.retain(|p| is_pattern(p));
    let mut hosts = net.clone();
    for part in key(m, "content_scripts").as_array().into_iter().flatten() {
        let js: Vec<String> = strings(&part["js"]).iter().map(|s| path(s)).collect();
        let css: Vec<String> = strings(&part["css"]).iter().map(|s| path(s)).collect();
        if !js.iter().chain(&css).all(|s| files.contains_key(s)) {
            return Err(missing().into());
        }
        let matches = strings(&part["matches"]);
        hosts.extend(matches.clone());
        content.push(Part {
            matches,
            globs: strings(&part["include_globs"]),
            exclude_globs: strings(&part["exclude_globs"]),
            css,
            exclude: strings(&part["exclude_matches"]),
            js,
        });
    }
    let scripts: String = files
        .iter()
        .filter(|(name, _)| kind(name).starts_with("text/javascript"))
        .map(|(_, b)| String::from_utf8_lossy(b))
        .collect::<Vec<_>>()
        .join("\n");
    if !net.iter().any(|p| p == "<all_urls>" || p.contains("://*/")) {
        for p in wikimedia(&scripts, &content) {
            if !net.contains(&p) {
                net.push(p);
            }
        }
    }
    let there = |v: &Value| {
        v.as_str()
            .map(path)
            .filter(|p| files.contains_key(p) && kind(p).starts_with("text/html"))
    };
    let options = there(&key(m, "options_ui")["page"]).or_else(|| there(&key(m, "options_page")));
    let background = key(m, "background");
    let sidebar = button(m, files, &["sidebar_action"], "default_panel")
        .filter(|s| !s.popup.is_empty())
        // The name in Chrome.
        .or_else(|| button(m, files, &["side_panel"], "default_path"))
        .filter(|s| !s.popup.is_empty());
    Ok(Page {
        slot: 0,
        content,
        options,
        in_tab: key(m, "options_ui")["open_in_tab"] == true,
        background: there(&background["page"]),
        module: background["type"] == "module",
        action: button(m, files, &["action", "browser_action"], "default_popup"),
        // Only a list of tabs has to know that one went to another place in the row.
        lists_tabs: sidebar.is_some() && scripts.contains("tabs.onMoved"),
        sidebar,
        shortcuts: shortcuts(m),
        net,
        hosts,
        mediawiki: ["config", "loader", "hook", "util", "Api", "msg"]
            .iter()
            .any(|k| scripts.contains(&format!("mw.{k}"))),
        sources: strings(&key(m, "sources")),
        generation: key(m, "manifest_version").as_i64().unwrap_or(3),
        userscript: m.contains_key("userscript"),
    })
}

/// What a user script asked for with `@resource`: its kind and bytes, by name.
fn resources(own: &Value, files: &package::Files) -> Value {
    let one = |(name, r): (&String, &Value)| {
        let bytes = files.get(r["file"].as_str()?)?;
        let body = base64::engine::general_purpose::STANDARD.encode(bytes);
        Some((name.clone(), json!({"kind": r["kind"], "body": body})))
    };
    let all = own["resources"].as_object().into_iter().flatten();
    Value::Object(all.filter_map(one).collect())
}
/// What stands in front of the scripts of an extension: its manifest and texts, and the functions.
/// Only a user script gets what it stored right away, and only between its own code: other extensions cannot ask for this.
fn api(m: &Manifest, files: &package::Files, stored: Option<&Value>) -> String {
    let own: Value = serde_json::from_slice(plain(&files["manifest.json"])).unwrap_or_default();
    let slot = m.page.as_ref().map_or(0, |p| p.slot);
    let given = json!({"slot": slot, "id": m.id, "manifest": own, "messages": m.messages, "language": Some(language()).filter(|l| !l.is_empty()).unwrap_or_else(|| "en".into()), "app": env!("CARGO_PKG_VERSION"),
        "stored": stored.map(|s| &s["local"]), "resources": stored.map(|_| resources(&own, files))});
    // A line separator is allowed in JSON, and in JavaScript since 2019.
    format!("({API})({given})")
}
fn text(files: &package::Files, name: &str) -> String {
    String::from_utf8_lossy(plain(&files[name])).into_owned()
}
/// A browser does not let anything replace `document.location`, and that is the address of the frame here.
/// `window.location` is the one on the wiki.
pub(super) fn on_wiki(code: &str) -> String {
    const FROM: &str = "document.location";
    let part = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    let mut out = String::with_capacity(code.len());
    let mut rest = code;
    while let Some(at) = rest.find(FROM) {
        let (before, after) = (&rest[..at], &rest[at + FROM.len()..]);
        out.push_str(before);
        let last = before.chars().next_back();
        out.push_str(match last {
            _ if after.starts_with(part) => FROM,
            Some(c) if part(c) => FROM,
            Some('.') => "location",
            _ => "window.location",
        });
        rest = after;
    }
    out.push_str(rest);
    // Only one that is called right away: `valueOf: function () { return this }` means something else.
    let own = CALLED.replace_all(&out, "${1}return globalThis${2}");
    WRITTEN
        .replace_all(&own, "(function(){return globalThis})")
        .into_owned()
}
/// Older ways to ask for the global object. They give the real window of the frame, that has no internet, and not the
/// world of the extension.
static CALLED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(\bfunction\s*\(\s*\)\s*\{\s*)return\s+this(\s*;?\s*\}\s*(?:\)\s*)?\(\s*\))")
        .unwrap()
});
static WRITTEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\bFunction\(\s*["']return this;?["']\s*\)"#).unwrap());
/// The scripts for a page, in a world of their own: what one extension calls `browser` is not what another one sees.
/// The file must not begin with "use strict", because `with` does not work then.
/// All scripts of one extension on a page share that world. `api` is only called for the first one.
fn content(m: &Manifest, files: &package::Files, n: usize, stored: &Value) -> Option<String> {
    let part = m.page.as_ref()?.content.get(n)?;
    let code: Vec<String> = part.js.iter().map(|f| on_wiki(&text(files, f))).collect();
    let stored = m
        .page
        .as_ref()
        .is_some_and(|p| p.userscript)
        .then_some(stored);
    Some(within(m, files, &code.join("\n;\n"), stored))
}
fn within(m: &Manifest, files: &package::Files, code: &str, stored: Option<&Value>) -> String {
    let (slot, api) = (m.page.as_ref().map_or(0, |p| p.slot), api(m, files, stored));
    format!("wikimanitasWorld({slot}, () => {api}, function (world, made, share) {{ with (world) with (made) {{ (function () {{{}\n{code}\n}}).call(world); }} }});\n", super::names::shared(code))
}
fn background(m: &Manifest) -> String {
    let module = if m.page.as_ref().is_some_and(|p| p.module) {
        " type=\"module\""
    } else {
        ""
    };
    let one = |s: &String| {
        let name = s.replace('&', "&amp;").replace('"', "&quot;");
        format!("<script{module} src=\"/{name}\"></script>")
    };
    let scripts: String = m.scripts.iter().map(one).collect();
    format!("<!doctype html><meta charset=\"utf-8\"><script src=\"/{API_PATH}\"></script>{scripts}")
}
/// Some scripts only start when `window.top` is the window itself, and a browser does not let anybody change what that is.
/// So a script of a page of an extension reads `wikimanitasTop` instead: see `TOP`.
fn with_top(code: &str) -> String {
    const ASKED: &str = "window.top";
    let part = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    let mut out = String::with_capacity(code.len());
    let mut rest = code;
    while let Some(at) = rest.find(ASKED) {
        let (before, after) = (&rest[..at], &rest[at + ASKED.len()..]);
        out.push_str(before);
        // Not `my.window.top` or `window.topic`.
        let whole = !out.ends_with(|c| part(c) || c == '.') && !after.starts_with(part);
        out.push_str(if whole { "wikimanitasTop" } else { ASKED });
        rest = after;
    }
    out + rest
}
/// The styles that Firefox gives this page. `browser_style` is on in version 2 of the manifest, unless it says otherwise.
fn look(own: &Value, page: &Page, name: &str) -> String {
    let firefox = ["browser_specific_settings", "applications"]
        .iter()
        .any(|k| own[*k]["gecko"].is_object());
    let styled = |part: &str| {
        let asked = own[part]["browser_style"].as_bool();
        own[part].is_object() && asked.unwrap_or(firefox && own["manifest_version"] == 2)
    };
    let panel = page.sidebar.as_ref().is_some_and(|s| s.popup == name) && styled("sidebar_action");
    let options = page.options.as_deref() == Some(name) && !page.in_tab;
    let mut css = String::new();
    if panel || (options && styled("options_ui")) {
        css += BOXES;
    }
    if panel {
        css += PANEL;
    }
    if options {
        css += SCROLLS;
    }
    css
}
/// A picture with the colours of Firefox for icons has no colour at all in another browser.
fn with_colours(svg: &str) -> String {
    svg.replace("context-fill-opacity", "1")
        .replace("context-stroke-opacity", "1")
        .replace("context-fill", ICONS)
        .replace("context-stroke", ICONS)
}
/// The functions have to be there before the first script of the page.
fn with_api(html: &str, look: &str) -> String {
    let script = format!("<script src=\"/{API_PATH}\"></script>{LAYOUT}{look}");
    let low = html.to_ascii_lowercase();
    let after = |tag: &str| {
        let from = low.find(tag)?;
        Some(from + low[from..].find('>')? + 1)
    };
    let at = ["<head>", "<head ", "<html", "<!doctype"]
        .iter()
        .find_map(|t| after(t))
        .unwrap_or(0);
    format!("{}{script}{}", &html[..at], &html[at..])
}

fn kind(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("") {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}
/// Where the pages of an extension may show pictures from: the sites that it may use anyway.
fn pictures(net: &[String]) -> String {
    let one = |p: &String| {
        let host = p.split("://").nth(1).and_then(|r| r.split('/').next());
        let host = host.filter(|h| *h != "*" && p != "<all_urls>");
        let Some(host) = host else {
            return " https:".to_string();
        };
        // It becomes a part of the policy.
        let fine = |b: u8| b.is_ascii_alphanumeric() || b".-*:".contains(&b);
        if !host.bytes().all(fine) {
            return String::new();
        }
        let whole = host.strip_prefix("*.").map(|h| format!(" https://{h}"));
        format!(" https://{host}{}", whole.unwrap_or_default())
    };
    net.iter().map(one).collect()
}
/// The sandbox is also in the answer itself, so that it holds however the document is opened. `allow-same-origin` leaves a
/// document its own address, which is not the one of the app: so it can keep a database. `connect-src` only has the files of
/// extensions themselves: a document reaches nothing else. Requests to the internet go through the app, which looks at the permissions. `slots` are the extensions whose files the document may use: on a page all of them, elsewhere its own.
/// `blob:` and `eval` are for a function that an extension puts in a page with `scripting`, and for the loader of MediaWiki.
/// Text of the wiki cannot make such an address, and a script in it does not run: there is no `unsafe-inline` for scripts.
/// The wikis only give the scripts of MediaWiki itself, for extensions that use `mw`: see `begin` in shell.js.
/// A script of an extension can show one of its own pages in the page: `frame-src`.
fn policy(shell: bool, slots: &[i64], pictures: &str) -> String {
    let own: String = slots
        .iter()
        .map(|n| format!(" wmext://x{n}.localhost http://wmext.x{n}.localhost"))
        .collect();
    let frames = if own.is_empty() { " 'none'" } else { &own };
    if shell {
        let loaders: String = WIKIMEDIA
            .iter()
            .filter(|s| s.starts_with("wiki") || s.starts_with("media"))
            .map(|s| format!(" https://{s}/w/load.php https://*.{s}/w/load.php"))
            .collect();
        format!("sandbox allow-scripts allow-same-origin allow-forms allow-modals; default-src 'none'; script-src 'self' wmext: blob: 'unsafe-eval'{own}{loaders}; style-src 'unsafe-inline'{own}; img-src data: https://wikimedia.org https://*.wikimedia.org http://commons.wikimedia.org https://*.wikipedia.org{own}; font-src data:{own}; connect-src data: blob:{own}; frame-src{frames}; media-src https://upload.wikimedia.org; form-action 'none'")
    } else {
        format!("sandbox allow-scripts allow-same-origin allow-forms allow-modals; default-src 'none'; script-src 'self' wmext:; style-src 'self' wmext: 'unsafe-inline'; img-src 'self' wmext: data: blob:{pictures}; font-src 'self' wmext: data:; connect-src data: blob:{own}; frame-src 'self' blob:{own}; form-action 'none'; base-uri 'none'")
    }
}
fn number(s: &str) -> Option<i64> {
    s.strip_prefix('x')?.parse().ok()
}
/// Finds a document: the bytes, the kind and where its pictures may come from. `fetch` gives the package of an extension that is switched on.
fn find(
    host: &str,
    path: &str,
    fetch: impl Fn(i64) -> Option<(Vec<u8>, String)>,
) -> Option<(Vec<u8>, &'static str, String)> {
    let plain_one = |bytes: Vec<u8>, kind| Some((bytes, kind, String::new()));
    let open = |slot: i64| {
        let (package, stored) = fetch(slot)?;
        let files = package::read(&package).ok()?;
        let mut m = manifest::read(&files, &language()).ok()?;
        m.page.as_mut()?.slot = slot;
        Some((m, files, stored))
    };
    if host == SHELL {
        if path.is_empty() {
            let html = "<!doctype html><html><head><meta charset=\"utf-8\"><script src=\"/shell.js\"></script></head><body></body></html>";
            return plain_one(html.into(), kind("html"));
        }
        if path == "shell.js" {
            return plain_one(SHELL_SCRIPT.into(), kind("js"));
        }
        // "x7/a/b.js": one file of extension 7, for `scripting`. "x7/" only makes its world.
        if let Some((slot, name)) = path.split_once('/') {
            let (m, files, _) = open(number(slot)?)?;
            let code = match name {
                "" => String::new(),
                _ => on_wiki(&String::from_utf8_lossy(plain(files.get(name)?))),
            };
            return plain_one(within(&m, &files, &code, None).into(), kind("js"));
        }
        // "x7-0.js": the first group of scripts of extension 7, all in one. For user scripts; of others the app asks each file.
        let (slot, n) = path.strip_suffix(".js")?.split_once('-')?;
        let (m, files, stored) = open(number(slot)?)?;
        let stored = serde_json::from_str(&stored).unwrap_or_default();
        let code = content(&m, &files, n.parse().ok()?, &stored)?;
        return plain_one(code.into(), kind("js"));
    }
    let slot = number(host)?;
    // Also when the extension is gone: that is when it is needed.
    if path == CLEAR_PATH {
        return plain_one(b"<script src=\"/_clear.js\"></script>".into(), kind("html"));
    }
    if path == "_clear.js" {
        return plain_one(CLEAR.into(), kind("js"));
    }
    let (m, files, _) = open(slot)?;
    let pictures = pictures(&m.page.as_ref()?.net);
    match path {
        API_PATH => plain_one(
            format!(
                "{TOP}\nglobalThis.browser = globalThis.chrome = {};",
                api(&m, &files, None)
            )
            .into(),
            kind("js"),
        ),
        BACKGROUND_PATH => plain_one(background(&m).into(), kind("html")),
        _ => {
            let bytes = files.get(path)?;
            let k = kind(path);
            if k.starts_with("text/html") {
                let own: Value =
                    serde_json::from_slice(plain(&files["manifest.json"])).unwrap_or_default();
                let look = look(&own, m.page.as_ref()?, path);
                let html = with_api(&String::from_utf8_lossy(plain(bytes)), &look);
                return Some((html.into(), k, pictures));
            }
            if k.starts_with("text/javascript") {
                if let Ok(code) = std::str::from_utf8(bytes) {
                    return plain_one(with_top(code).into(), k);
                }
            }
            if k.starts_with("image/svg") {
                if let Ok(svg) = std::str::from_utf8(bytes) {
                    return plain_one(with_colours(svg).into(), k);
                }
            }
            plain_one(bytes.clone(), k)
        }
    }
}
/// Answers a frame. Only what is switched on has an address.
pub fn serve(app: &AppHandle, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let host = request.uri().host().unwrap_or("");
    let host = host.strip_suffix(".localhost").unwrap_or(host);
    let path = request.uri().path().trim_start_matches('/');
    let path = percent_encoding::percent_decode_str(path).decode_utf8_lossy();
    let found = find(host, &path, |slot| {
        store::by_slot(&app.state::<AppState>().db(), slot)
            .ok()
            .flatten()
    });
    let slots = match number(host) {
        Some(own) => vec![own],
        None => store::slots(&app.state::<AppState>().db()).unwrap_or_default(),
    };
    let status = if found.is_some() {
        StatusCode::OK
    } else {
        StatusCode::NOT_FOUND
    };
    let (bytes, kind, pictures) = found.unwrap_or((vec![], "text/plain", String::new()));
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, kind)
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::REFERRER_POLICY, "no-referrer")
        .header(
            header::CONTENT_SECURITY_POLICY,
            policy(host == SHELL, &slots, &pictures),
        )
        // For `fetch(getURL(...))` by a script in a page.
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(bytes)
        .unwrap_or_default()
}

/// One request for an extension. `src/webext.svelte.js` has checked that it may go to this address; here only the local network is refused.
/// With `jar`, the id of the extension, its own cookies go along: see `sites.rs`. The body goes in and out as base64. Gives `{ status, headers, body }`.
#[tauri::command]
pub(crate) async fn extension_fetch(
    app: AppHandle,
    method: String,
    url: String,
    mut headers: Vec<(String, String)>,
    body: String,
    jar: Option<String>,
) -> Res<Value> {
    let coder = base64::engine::general_purpose::STANDARD;
    let body = coder.decode(body).map_err(|e| e.to_string())?;
    let local = cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some();
    let site = url::Url::parse(&url).map_err(|_| "Invalid address")?;
    if let Some(id) = &jar {
        let id = id.clone();
        let at = site.clone();
        // The first time, this asks the keychain.
        let line = tauri::async_runtime::spawn_blocking(move || super::sites::before(&id, &at));
        let line = line.await.map_err(|e| e.to_string())?;
        headers.retain(|(k, _)| !k.eq_ignore_ascii_case("cookie"));
        if !line.is_empty() {
            headers.push(("cookie".into(), line));
        }
    }
    let (status, mut headers, body) =
        crate::source::request(&method, &url, headers, body, local).await?;
    if let Some(id) = &jar {
        super::sites::after(&app, id, &site, &mut headers);
    }
    Ok(json!({"status": status, "headers": headers, "body": coder.encode(body)}))
}
/// What an extension for pages stored: `{ version, local, sync }`.
#[tauri::command]
pub(crate) fn extension_stored(state: State<AppState>, id: String) -> Res<Value> {
    Ok(store::fetch(&state.db(), &id)?.1)
}
#[tauri::command]
pub(crate) fn extension_store(state: State<AppState>, id: String, data: Value) -> Res<()> {
    if data.to_string().len() > store::MOST_STORED {
        return Err(format!("{id} wants to remember more than 1 MB.").into());
    }
    store::keep(&state.db(), &id, &data)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close_tab() -> Value {
        json!({"manifest_version": 3, "name": "Close", "version": "2.0", "background": {"scripts": ["background.js"]},
            "content_scripts": [{"matches": ["<all_urls>"], "js": ["/a.js", "b/b.js"], "css": []}], "options_ui": {"page": "options.html"},
            "host_permissions": ["<all_urls>"], "permissions": ["storage", "tabs", "bookmarks", "*://*/*"],
            "browser_specific_settings": {"gecko": {"id": "close@example.org"}}})
    }
    fn files(m: &Value) -> package::Files {
        let one = |n: &str, s: &str| (n.to_string(), s.as_bytes().to_vec());
        package::Files::from([
            one("manifest.json", &m.to_string()),
            one("background.js", "1"),
            one("a.js", "var a = 1"),
            one("b/b.js", "(a)"),
            one(
                "options.html",
                "<!DOCTYPE html><HTML><Head lang=x><script src=o.js></script>",
            ),
        ])
    }
    #[test]
    fn reads_an_extension_for_pages() {
        let m = manifest::read(&files(&close_tab()), "en").unwrap();
        let p = m.page.unwrap();
        assert_eq!(p.content[0].js, ["a.js", "b/b.js"]);
        assert_eq!(p.options.as_deref(), Some("options.html"));
        assert_eq!(m.permissions, ["storage", "tabs"]);
        assert!(m.ignored.contains(&"bookmarks".to_string()));
    }
    #[test]
    fn refuses_what_it_cannot_do() {
        for (path, value, said) in [
            ("/permissions", json!(["proxy"]), "'proxy'"),
            (
                "/permissions",
                json!(["nativeMessaging"]),
                "'nativeMessaging'",
            ),
            ("/content_scripts/0/js", json!(["../x.js"]), "A script"),
            ("/background/scripts", json!(["x.js"]), "A script"),
            ("/content_scripts/0/css", json!(["x.css"]), "A script"),
            ("/content_scripts", json!([]), "nothing that works"),
            ("/manifest_version", json!(1), "nothing that works"),
        ] {
            let mut m = close_tab();
            *m.pointer_mut(path).unwrap() = value;
            let e = manifest::read(&files(&m), "en").unwrap_err();
            assert!(e.contains(said), "{path}: {e}");
        }
    }
    #[test]
    fn serves_only_what_is_there() {
        let f = files(&close_tab());
        let zip = package::tests::zipped(
            &f.iter()
                .map(|(k, v)| (k.as_str(), v.as_slice()))
                .collect::<Vec<_>>(),
        );
        let get = |host: &str, path: &str| {
            find(host, path, |n| {
                (n == 7).then(|| (zip.clone(), r#"{"local":{"secret":1}}"#.into()))
            })
            .map(|(b, _, _)| String::from_utf8(b).unwrap())
        };
        let options = get("x7", "options.html").unwrap();
        let start = "<!DOCTYPE html><HTML><Head lang=x><script src=\"/_wikimanitas.js\"></script>";
        assert!(options.starts_with(&format!("{start}{LAYOUT}{SCROLLS}<script src=o.js>")));
        assert!(get("x7", "_background.html")
            .unwrap()
            .ends_with("<script src=\"/background.js\"></script>"));
        assert!(get("x7", API_PATH).unwrap().contains("\"slot\":7"));
        // Two files in a row stay two statements.
        assert!(get("page", "x7-0.js")
            .unwrap()
            .contains("var a = 1\n;\n(a)"));
        assert!(get("page", "").is_some() && get("page", "shell.js").is_some());
        assert!(get("page", "x7/b/b.js").unwrap().contains("\n(a)\n"));
        assert!(get("page", "x7/")
            .unwrap()
            .starts_with("wikimanitasWorld(7, "));
        // What it stored is only for user scripts.
        assert!(!get("page", "x7-0.js").unwrap().contains("secret"));
        for (host, path) in [
            ("page", "x7/no.js"),
            ("page", "x8/a.js"),
            ("page", "x7-1.js"),
            ("page", "x8-0.js"),
            ("page", "manifest.json"),
            ("x8", "options.html"),
            ("x7", "../a.js"),
            ("x7", ""),
            ("", ""),
        ] {
            assert!(get(host, path).is_none(), "{host}/{path}");
        }
        assert!(get("x8", "_clear.html").is_some() && get("page", "_clear.html").is_none());
        for shell in [true, false] {
            let p = policy(shell, &[7], "");
            assert!(
                p.contains("connect-src data: blob: wmext://x7.localhost")
                    && !p.contains("https:;")
            );
        }
        assert!(policy(true, &[], "").contains("frame-src 'none'"));
    }
    #[test]
    fn a_page_is_its_own_top() {
        assert_eq!(
            with_top("if (window.top !== window || é) return; window.top"),
            "if (wikimanitasTop !== window || é) return; wikimanitasTop"
        );
        for same in ["my.window.top", "window.topic", "mywindow.top", "a.top"] {
            assert_eq!(with_top(same), same);
        }
    }
    #[test]
    fn a_script_on_a_page_sees_the_address_of_the_wiki() {
        assert_eq!(
            on_wiki("let location = document.location; é.document.location.href + window.document.location"),
            "let location = window.location; é.location.href + window.location"
        );
        assert_eq!(
            on_wiki("(function() { return this; })() || function(){return this}() || new Function('return this')()"),
            "(function() { return globalThis; })() || function(){return globalThis}() || new (function(){return globalThis})()"
        );
        for same in [
            "mydocument.location",
            "document.locations",
            "x.valueOf = function () { return this; }; (y)()",
            "myFunction('return this')",
        ] {
            assert_eq!(on_wiki(same), same);
        }
    }
    #[test]
    fn scripts_for_wikipedia() {
        let page = |script: &str, matches: &str| {
            let mut m = close_tab();
            let o = m.as_object_mut().unwrap();
            o.insert("permissions".into(), json!(["storage"]));
            o.insert("host_permissions".into(), json!([]));
            o.insert(
                "content_scripts".into(),
                json!([{"matches": [matches], "js": ["a.js"]}]),
            );
            let mut f = files(&m);
            f.insert("a.js".into(), script.as_bytes().to_vec());
            manifest::read(&f, "en").unwrap().page.unwrap()
        };
        let p = page(
            "fetch('https://www.wikidata.org/w/api.php'); mw.config.get('wgTitle')",
            "https://en.wikipedia.org/*",
        );
        assert!(p.mediawiki);
        assert!(p.net.contains(&"https://*.wikidata.org/*".to_string()));
        assert!(p.net.contains(&"https://*.wikipedia.org/*".to_string()));
        assert!(!p.net.contains(&"https://*.wikibooks.org/*".to_string()));
        // It asks nothing, and does not run on a wiki.
        let p = page("1", "https://example.org/*");
        assert!(!p.mediawiki && !p.net.iter().any(|n| n.contains("wiki")));
        assert!(policy(true, &[7], "").contains("https://*.wikipedia.org/w/load.php"));
        assert!(!policy(false, &[7], "").contains("load.php"));
    }
    #[test]
    fn pictures_come_from_its_own_sites() {
        let p = |s: &str| pictures(&[s.to_string()]);
        assert_eq!(p("<all_urls>"), " https:");
        assert_eq!(p("*://*/*"), " https:");
        assert_eq!(
            p("https://*.diigo.com/*"),
            " https://*.diigo.com https://diigo.com"
        );
        assert_eq!(p("https://a.org; script-src */x"), "");
    }
    #[test]
    fn a_panel_and_shortcuts() {
        let mut m = close_tab();
        let o = m.as_object_mut().unwrap();
        o.remove("content_scripts");
        o.insert(
            "sidebar_action".into(),
            json!({"default_panel": "options.html", "default_title": "Panel"}),
        );
        o.insert(
            "options_ui".into(),
            json!({"page": "options.html", "open_in_tab": true}),
        );
        o.insert(
            "commands".into(),
            json!({"go": {"suggested_key": {"default": "Ctrl+Alt+D"}}, "none": {}}),
        );
        let mut with_tabs = files(&m);
        with_tabs.insert(
            "tabs.js".into(),
            "browser.tabs.onMoved.addListener(draw)".into(),
        );
        let page = |f| manifest::read(f, "en").unwrap().page.unwrap();
        assert!(page(&with_tabs).lists_tabs);
        // Without a panel there is nothing in the place of the tabs.
        let mut bare = files(&close_tab());
        bare.insert(
            "tabs.js".into(),
            "browser.tabs.onMoved.addListener(draw)".into(),
        );
        assert!(!page(&bare).lists_tabs);
        let m = manifest::read(&files(&m), "en").unwrap();
        let p = m.page.unwrap();
        assert!(p.in_tab && p.action.is_none() && !p.lists_tabs);
        assert_eq!(p.sidebar.unwrap().popup, "options.html");
        assert_eq!(p.shortcuts.len(), 1);
        assert_eq!(p.shortcuts[0].keys, "Ctrl+Alt+D");
        assert!(!m.ignored.contains(&"sidebar_action".to_string()));
    }
    #[test]
    fn looks_as_in_firefox() {
        let mut own = close_tab();
        own["manifest_version"] = json!(2);
        own["sidebar_action"] = json!({"default_panel": "options.html"});
        let seen = |own: &Value| {
            let page = manifest::read(&files(own), "en").unwrap().page.unwrap();
            look(own, &page, "options.html")
        };
        assert_eq!(seen(&own), format!("{BOXES}{PANEL}{SCROLLS}"));
        own["sidebar_action"]["browser_style"] = json!(false);
        assert_eq!(seen(&own), format!("{BOXES}{SCROLLS}"));
        // In a tab a page scrolls as it wants.
        own["options_ui"] =
            json!({"page": "options.html", "open_in_tab": true, "browser_style": false});
        assert_eq!(seen(&own), "");
        assert_eq!(
            with_colours(r#"<path fill="context-fill" fill-opacity="context-fill-opacity"/>"#),
            format!(r#"<path fill="{ICONS}" fill-opacity="1"/>"#)
        );
    }
    #[test]
    fn a_button_without_scripts_for_pages() {
        let mut m = close_tab();
        let o = m.as_object_mut().unwrap();
        o.remove("content_scripts");
        o.remove("browser_specific_settings");
        o.remove("host_permissions");
        o.insert("manifest_version".into(), json!(2));
        o.insert(
            "applications".into(),
            json!({"gecko": {"id": "old@example.org"}}),
        );
        o.insert(
            "browser_action".into(),
            json!({"default_popup": "/options.html", "default_icon": {"16": "s.png", "48": "l.png", "128": "h.png"}}),
        );
        o.insert(
            "permissions".into(),
            json!(["menus", "contextMenus", "*://*.wikipedia.org/*"]),
        );
        let mut f = files(&m);
        f.insert("l.png".into(), b"large".to_vec());
        let m = manifest::read(&f, "en").unwrap();
        assert_eq!(m.id, "old@example.org");
        assert_eq!(m.permissions, ["contextMenus"]);
        assert!(m.ignored.is_empty(), "{:?}", m.ignored);
        let p = m.page.unwrap();
        assert_eq!(p.hosts, ["*://*.wikipedia.org/*"]);
        let b = p.action.unwrap();
        assert_eq!(
            (b.title.as_str(), b.popup.as_str(), b.icon.as_str()),
            ("Close", "options.html", "data:image/png;base64,bGFyZ2U=")
        );
    }
}
