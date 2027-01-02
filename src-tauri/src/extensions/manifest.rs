//! Reading `manifest.json` of an extension, and deciding whether the app can use it.
use super::package::Files;
use crate::Res;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The version of the API. Goes up when something is removed or gets another meaning.
pub const API: i64 = 1;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Action {
    pub id: String,
    pub title: String,
}
/// Scripts for the pages that `matches` and `exclude` choose.
#[derive(Serialize, Clone, Debug, Default)]
pub struct Part {
    pub matches: Vec<String>,
    pub exclude: Vec<String>,
    /// `include_globs` and `exclude_globs`: also have to fit, or must not.
    pub globs: Vec<String>,
    pub exclude_globs: Vec<String>,
    pub css: Vec<String>,
    pub js: Vec<String>,
}
/// The button of an extension.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Button {
    pub title: String,
    /// The page that it opens, or empty.
    pub popup: String,
    /// A `data:` address, or empty.
    pub icon: String,
}
/// A shortcut, such as `Ctrl+Alt+D`, and what the extension calls it.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Shortcut {
    pub name: String,
    pub keys: String,
}
/// What an extension for a browser has: see `web.rs`.
#[derive(Serialize, Clone, Debug, Default)]
pub struct Page {
    /// Its number in the database, which is also in its address.
    pub slot: i64,
    pub content: Vec<Part>,
    /// Its page with settings.
    pub options: Option<String>,
    /// Those settings want a tab, instead of a window over the app.
    pub in_tab: bool,
    /// Its own page for the background. Most only have scripts.
    pub background: Option<String>,
    /// The scripts of the background are modules.
    #[serde(skip)]
    pub module: bool,
    pub action: Option<Button>,
    /// Its panel beside the page. `popup` is the page in it.
    pub sidebar: Option<Button>,
    /// That panel is a list of the tabs, so the app does not show its own beside it.
    pub lists_tabs: bool,
    pub shortcuts: Vec<Shortcut>,
    /// Addresses it may send something to and read from: what it asked for in `host_permissions`.
    pub net: Vec<String>,
    /// Addresses of pages it may put scripts in or see the address of.
    pub hosts: Vec<String>,
    /// Where the other files of a user script come from.
    pub sources: Vec<String>,
    /// Its scripts use `mw`, which MediaWiki gives to a page.
    pub mediawiki: bool,
    /// 2 or 3: a few functions differ.
    pub generation: i64,
    /// Made from a user script. Only those also work on the changes of the watchlist.
    pub userscript: bool,
}
#[derive(Serialize, Clone, Debug, Default)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    /// A `data:` address, or empty.
    pub icon: String,
    pub commands: Vec<Action>,
    pub checks: Vec<Action>,
    /// page.read, page.propose and storage.
    pub permissions: Vec<String>,
    /// Keys that a browser knows and this app does not use.
    pub ignored: Vec<String>,
    /// Only for an extension that works on pages.
    pub page: Option<Page>,
    #[serde(skip)]
    pub scripts: Vec<String>,
    #[serde(skip)]
    pub messages: Value,
}

/// An extension with one of these would not do what it promises.
const REFUSED: [&str; 4] = [
    "content_scripts",
    "web_accessible_resources",
    "externally_connectable",
    "declarative_net_request",
];
/// These also do something in an extension for pages.
const USED_ON_PAGES: [&str; 17] = [
    "commands",
    "sidebar_action",
    "side_panel",
    "resources",
    "sources",
    "content_scripts",
    "host_permissions",
    "options_ui",
    "options_page",
    "action",
    "browser_action",
    "applications",
    "web_accessible_resources",
    "optional_host_permissions",
    "optional_permissions",
    "short_name",
    "userscript",
];
const USED: [&str; 12] = [
    "manifest_version",
    "name",
    "version",
    "description",
    "browser_specific_settings",
    "background",
    "default_locale",
    "icons",
    "author",
    "homepage_url",
    "permissions",
    "wikimanitas",
];

/// The texts of `_locales`: English or the default first, then what the language of the app has.
fn messages(m: &Map<String, Value>, files: &Files, language: &str) -> Map<String, Value> {
    let default = m
        .get("default_locale")
        .and_then(Value::as_str)
        .unwrap_or("");
    let mut all = Map::new();
    for l in [default, language].into_iter().filter(|l| !l.is_empty()) {
        let one = files
            .get(&format!("_locales/{l}/messages.json"))
            .and_then(|b| serde_json::from_slice::<Map<String, Value>>(plain(b)).ok());
        all.extend(
            one.into_iter()
                .flatten()
                .filter(|(_, v)| v["message"].is_string()),
        );
    }
    all
}
fn filled(s: &str, messages: &Map<String, Value>) -> String {
    let key = s.strip_prefix("__MSG_").and_then(|x| x.strip_suffix("__"));
    let text = key.and_then(|k| messages.iter().find(|(n, _)| n.eq_ignore_ascii_case(k)));
    let s = text.map_or(s, |(_, v)| v["message"].as_str().unwrap_or(s));
    super::line(s, 200)
}
fn actions(v: &Value, most: usize, messages: &Map<String, Value>) -> Res<Vec<Action>> {
    let wrong = || "The commands or checks in manifest.json are not right.".to_string();
    if v.is_null() {
        return Ok(vec![]);
    }
    let list: Vec<Action> = serde_json::from_value(v.clone()).map_err(|_| wrong())?;
    let id = |a: &Action| {
        !a.id.is_empty()
            && a.id.len() <= 40
            && a.id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    };
    let twice = (1..list.len()).any(|n| list[..n].iter().any(|a| a.id == list[n].id));
    if list.len() > most || twice || !list.iter().all(id) {
        return Err(wrong().into());
    }
    let list = list.into_iter().map(|a| Action {
        title: Some(filled(&a.title, messages))
            .filter(|t| !t.is_empty())
            .unwrap_or(a.id.clone()),
        id: a.id,
    });
    Ok(list.collect())
}
fn permissions(m: &Map<String, Value>, own: &Value) -> Res<Vec<String>> {
    let list = |v: &Value| -> Vec<String> {
        let all = v.as_array().into_iter().flatten();
        all.map(|x| x.as_str().map_or_else(|| x.to_string(), String::from))
            .collect()
    };
    let (browser, ours) = (
        list(m.get("permissions").unwrap_or(&Value::Null)),
        list(&own["permissions"]),
    );
    let bad = browser
        .iter()
        .filter(|p| *p != "storage")
        .chain(
            ours.iter()
                .filter(|p| !["page.read", "page.propose"].contains(&p.as_str())),
        )
        .next();
    if let Some(p) = bad {
        return Err(
            format!("This extension asks for '{p}', which WikiManitas does not give.").into(),
        );
    }
    let asked = |p: &&str| ours.iter().chain(&browser).any(|x| x == p);
    Ok(["page.read", "page.propose", "storage"]
        .iter()
        .filter(|p| asked(p))
        .map(|p| p.to_string())
        .collect())
}

/// A file from Windows can begin with an invisible mark.
pub fn plain(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes)
}

pub fn read(files: &Files, language: &str) -> Res<Manifest> {
    let bytes = files
        .get("manifest.json")
        .filter(|b| b.len() <= 64 << 10)
        .ok_or("This is not an extension: there is no manifest.json in it.")?;
    let m: Map<String, Value> = serde_json::from_slice(plain(bytes))
        .map_err(|e| format!("The file manifest.json is unreadable: {e}"))?;
    let own = m.get("wikimanitas").cloned().unwrap_or_default();
    let pages = !m.contains_key("wikimanitas") && super::web::on_pages(&m);
    // Many extensions for Firefox are still Manifest V2. For the editor there never was one.
    let version = m.get("manifest_version").and_then(Value::as_i64);
    if !(version == Some(3) || (pages && version == Some(2))) || !(own.is_object() || pages) {
        return Err("This extension has nothing that works in WikiManitas.".into());
    }
    if let Some(k) = REFUSED.iter().find(|k| !pages && m.contains_key(**k)) {
        return Err(
            format!("This extension asks for '{k}', which WikiManitas does not give.").into(),
        );
    }
    match own["api"].as_i64() {
        _ if pages => {}
        Some(API) => {}
        Some(n) if n > API => {
            return Err("This extension needs a newer version of WikiManitas.".into())
        }
        _ => return Err("This extension was made for an older version of WikiManitas.".into()),
    }
    let id = id(&m, files, pages)?;
    let texts = messages(&m, files, language);
    let text = |k: &str| filled(m.get(k).and_then(Value::as_str).unwrap_or(""), &texts);
    let background = m.get("background").cloned().unwrap_or_default();
    let scripts: Vec<String> = match (&background["scripts"], &background["service_worker"]) {
        (Value::Array(a), _) => a
            .iter()
            .filter_map(|s| s.as_str().map(String::from))
            .collect(),
        (_, Value::String(s)) => vec![s.clone()],
        _ => vec![],
    };
    let scripts: Vec<String> = scripts
        .iter()
        .map(|s| s.trim_start_matches("./").trim_start_matches('/').into())
        .collect();
    if (scripts.is_empty() && !pages) || !scripts.iter().all(|s: &String| files.contains_key(s)) {
        return Err("A script that manifest.json mentions is not in the extension.".into());
    }
    let (permissions, missing) = if pages {
        super::web::permissions(&m)?
    } else {
        (permissions(&m, &own)?, vec![])
    };
    let r = Manifest {
        name: Some(text("name"))
            .filter(|n| !n.is_empty())
            .unwrap_or(id.clone()),
        id,
        version: text("version"),
        description: text("description"),
        author: text("author"),
        icon: super::web::icon(
            files,
            &[
                m.get("icons").unwrap_or(&Value::Null),
                &m.get("action")
                    .or_else(|| m.get("browser_action"))
                    .unwrap_or(&Value::Null)["default_icon"],
            ],
        ),
        commands: actions(&own["commands"], 10, &texts)?,
        checks: actions(&own["checks"], 5, &texts)?,
        permissions,
        ignored: m
            .keys()
            .filter(|k| !USED.contains(&k.as_str()))
            .filter(|k| !(pages && USED_ON_PAGES.contains(&k.as_str())))
            .cloned()
            .chain(missing)
            .collect(),
        page: if pages {
            let mut p = super::web::page(&m, files)?;
            for b in [&mut p.action, &mut p.sidebar].into_iter().flatten() {
                b.title = Some(filled(&b.title, &texts))
                    .filter(|t| !t.is_empty())
                    .unwrap_or_else(|| text("name"));
            }
            Some(p)
        } else {
            None
        },
        scripts,
        messages: Value::Object(texts),
    };
    if r.commands.is_empty() && r.checks.is_empty() && !pages {
        return Err("This extension has no commands and no checks.".into());
    }
    Ok(r)
}

fn id(m: &Map<String, Value>, files: &Files, pages: bool) -> Res<String> {
    let own = m
        .get("browser_specific_settings")
        .or_else(|| m.get("applications").filter(|_| pages))
        .map_or("", |b| b["gecko"]["id"].as_str().unwrap_or(""));
    let id = if own.is_empty() && pages {
        signed_id(files)
    } else {
        own.to_string()
    };
    let fine = |b: u8| b.is_ascii_alphanumeric() || b"-._@{}".contains(&b);
    if id.is_empty() || id.len() > 80 || !id.bytes().all(fine) {
        return Err("The extension has no valid id in browser_specific_settings.gecko.id.".into());
    }
    Ok(id)
}
/// Older extensions have no id of their own: Mozilla gave them one, that is only in the signature. Nothing is checked with
/// it: an id in the manifest is not checked either.
fn signed_id(files: &Files) -> String {
    let signature = files.get("META-INF/mozilla.rsa").map_or(&[][..], |b| b);
    let fine = |w: &&[u8]| {
        let hex = |b: &u8| b.is_ascii_hexdigit() || *b == b'-';
        w[0] == b'{' && w[37] == b'}' && w[1..37].iter().all(hex)
    };
    let found = signature.windows(38).find(fine).unwrap_or_default();
    String::from_utf8_lossy(found).into_owned()
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use serde_json::json;

    pub fn example() -> Value {
        json!({"manifest_version": 3, "name": "__MSG_name__", "version": "1.0", "default_locale": "en",
            "browser_specific_settings": {"gecko": {"id": "units@example.org"}}, "background": {"scripts": ["background.js"]},
            "permissions": ["storage"], "minimum_chrome_version": "100",
            "wikimanitas": {"api": 1, "permissions": ["page.propose", "page.read"], "commands": [{"id": "space", "title": "Space before units"}]}})
    }
    pub fn files(manifest: &Value) -> Files {
        let one = |s: &str| s.as_bytes().to_vec();
        Files::from([
            ("manifest.json".into(), one(&manifest.to_string())),
            ("background.js".into(), one("1")),
            (
                "_locales/en/messages.json".into(),
                one(r#"{"name": {"message": "Units"}}"#),
            ),
            (
                "_locales/nl/messages.json".into(),
                one(r#"{"Name": {"message": "Eenheden"}}"#),
            ),
        ])
    }
    #[test]
    fn reads_the_example() {
        let m = read(&files(&example()), "fr").unwrap();
        assert_eq!(
            (m.name.as_str(), m.commands.len(), m.ignored),
            ("Units", 1, vec!["minimum_chrome_version".to_string()])
        );
        assert_eq!(m.permissions, ["page.read", "page.propose", "storage"]);
    }
    #[test]
    fn ids_as_mozilla_gives_them() {
        let id = "{0c8fbd76-bdeb-4c52-9b24-d587ce7b9dc3}";
        let mut m = json!({"manifest_version": 2, "name": "x", "version": "1", "permissions": ["menus"], "background": {"scripts": ["background.js"]},
            "applications": {"gecko": {"id": id}}});
        assert_eq!(read(&files(&m), "en").unwrap().id, id);
        m.as_object_mut().unwrap().remove("applications");
        assert!(read(&files(&m), "en").is_err());
        let mut signed = files(&m);
        signed.insert(
            "META-INF/mozilla.rsa".into(),
            format!("..{{x}}{id}..").into(),
        );
        assert_eq!(read(&signed, "en").unwrap().id, id);
    }
    #[test]
    fn refuses_what_it_cannot_do() {
        for (path, value, said) in [
            ("/manifest_version", json!(2), "nothing that works"),
            ("/wikimanitas", json!(null), "nothing that works"),
            ("/wikimanitas/api", json!(2), "newer version"),
            ("/permissions", json!(["storage", "tabs"]), "'tabs'"),
            (
                "/wikimanitas/permissions",
                json!(["page.publish"]),
                "'page.publish'",
            ),
            (
                "/browser_specific_settings/gecko/id",
                json!("../x"),
                "no valid id",
            ),
            ("/background/scripts", json!(["../../x.js"]), "A script"),
            ("/wikimanitas/commands", json!([]), "no commands"),
            (
                "/wikimanitas/commands",
                json!([{"id": "a b", "title": "x"}]),
                "not right",
            ),
            (
                "/wikimanitas/commands",
                json!([{"id": "a", "title": "x"}, {"id": "a", "title": "y"}]),
                "not right",
            ),
        ] {
            let mut m = example();
            *m.pointer_mut(path).unwrap() = value;
            let e = read(&files(&m), "en").unwrap_err();
            assert!(e.contains(said), "{path}: {e}");
        }
        let mut m = example();
        m["content_scripts"] = json!([]);
        assert!(read(&files(&m), "en")
            .unwrap_err()
            .contains("content_scripts"));
        assert!(read(&Files::new(), "en").is_err());
    }
}
