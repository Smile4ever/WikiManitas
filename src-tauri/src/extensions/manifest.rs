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
#[derive(Serialize, Clone, Debug, Default)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub commands: Vec<Action>,
    pub checks: Vec<Action>,
    /// page.read, page.propose and storage.
    pub permissions: Vec<String>,
    /// Keys that a browser knows and this app does not use.
    pub ignored: Vec<String>,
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
            .and_then(|b| serde_json::from_slice::<Map<String, Value>>(b).ok());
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
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(200)
        .collect()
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
        return Err(wrong());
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
        return Err(format!(
            "This extension asks for '{p}', which WikiManitas does not give."
        ));
    }
    let asked = |p: &&str| ours.iter().chain(&browser).any(|x| x == p);
    Ok(["page.read", "page.propose", "storage"]
        .iter()
        .filter(|p| asked(p))
        .map(|p| p.to_string())
        .collect())
}

pub fn read(files: &Files, language: &str) -> Res<Manifest> {
    let bytes = files
        .get("manifest.json")
        .filter(|b| b.len() <= 64 << 10)
        .ok_or("This is not an extension: there is no manifest.json in it.")?;
    // A file from Windows can begin with an invisible mark.
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let m: Map<String, Value> = serde_json::from_slice(bytes)
        .map_err(|e| format!("The file manifest.json is unreadable: {e}"))?;
    let own = m.get("wikimanitas").cloned().unwrap_or_default();
    if m.get("manifest_version") != Some(&3.into()) || !own.is_object() {
        return Err("This extension was not made for WikiManitas. Extensions for a browser do not work here.".into());
    }
    if let Some(k) = REFUSED.iter().find(|k| m.contains_key(**k)) {
        return Err(format!(
            "This extension asks for '{k}', which WikiManitas does not give."
        ));
    }
    match own["api"].as_i64() {
        Some(API) => {}
        Some(n) if n > API => {
            return Err("This extension needs a newer version of WikiManitas.".into())
        }
        _ => return Err("This extension was made for an older version of WikiManitas.".into()),
    }
    let id = m
        .get("browser_specific_settings")
        .map_or("", |b| b["gecko"]["id"].as_str().unwrap_or(""));
    if id.is_empty()
        || id.len() > 80
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._@".contains(&b))
    {
        return Err("The extension has no valid id in browser_specific_settings.gecko.id.".into());
    }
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
    if scripts.is_empty() || !scripts.iter().all(|s: &String| files.contains_key(s)) {
        return Err("A script that manifest.json mentions is not in the extension.".into());
    }
    let r = Manifest {
        id: id.into(),
        name: Some(text("name"))
            .filter(|n| !n.is_empty())
            .unwrap_or(id.into()),
        version: text("version"),
        description: text("description"),
        author: text("author"),
        commands: actions(&own["commands"], 10, &texts)?,
        checks: actions(&own["checks"], 5, &texts)?,
        permissions: permissions(&m, &own)?,
        ignored: m
            .keys()
            .filter(|k| !USED.contains(&k.as_str()))
            .cloned()
            .collect(),
        scripts,
        messages: Value::Object(texts),
    };
    if r.commands.is_empty() && r.checks.is_empty() {
        return Err("This extension has no commands and no checks.".into());
    }
    Ok(r)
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
    fn refuses_what_it_cannot_do() {
        for (path, value, said) in [
            ("/manifest_version", json!(2), "not made for"),
            ("/wikimanitas", json!(null), "not made for"),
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
