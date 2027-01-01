//! Makes a footnote from only a web address, DOI, ISBN or PMID. Wikimedia's Citoid service looks up the source;
//! which template and parameters belong to it is something each wiki has laid down itself.
use crate::{
    customs, db::Settings, rules::samerefs, source, sources, state::AppState, templatehelp,
    wiki::Wiki, Res,
};
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::sync::LazyLock;
use tauri::State;
use url::Url;

const NOT_FOUND: &str = "No source was found for this. Check the number, or use the web address.";
/// The screen then asks for the title.
const NO_TITLE: &str = "The page could not be read. Enter the title yourself.";

#[derive(Serialize, Debug, PartialEq)]
pub struct Cited {
    /// What belongs between the ref tags.
    pub cite: String,
    /// Address of the source according to Citoid, sometimes different from the one asked for.
    pub url: String,
}
/// A footnote that already has this source. Positions count in UTF-16.
#[derive(Serialize, Debug, PartialEq)]
pub struct Known {
    pub name: String,
    /// The footnote has no name yet; it belongs here.
    pub at: Option<usize>,
}

/// Web address, or a number that Citoid knows.
fn wanted(what: &str) -> Option<(String, bool)> {
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(?:(?:doi:\s*|https?://(?:dx\.|www\.)?doi\.org/)?(10\.\d{4,9}/\S+)|(?:isbn(?:-1[03])?[:\s]*)?((?:97[89][- ]?)?(?:\d[- ]?){9}[\dx])|pmid[:\s]*(\d{1,9}))$").unwrap()
    });
    let what = what.trim();
    if let Some(c) = NUMBER.captures(what) {
        return Some((
            c.iter().skip(1).flatten().next()?.as_str().to_string(),
            false,
        ));
    }
    let full = if what.contains("://") {
        what.to_string()
    } else {
        format!("https://{what}")
    };
    let u = Url::parse(&full).ok()?;
    (matches!(u.scheme(), "http" | "https")
        && !full.contains(char::is_whitespace)
        && u.host_str().is_some_and(|h| h.contains('.')))
    .then_some((full, true))
}

/// The same address may be written with or without https, www and a final slash.
pub(crate) fn same(url: &str) -> String {
    let u = url.trim().split('#').next().unwrap_or("");
    let u = u.split_once("://").map_or(u, |x| x.1);
    let u = u.strip_prefix("www.").unwrap_or(u).trim_end_matches('/');
    // Capitals only make no difference in the name of the site.
    let (host, path) = u.split_at(u.find('/').unwrap_or(u.len()));
    host.to_lowercase() + path
}

lazy!(ADDRESS, r#"https?://[^\s|\]<>{}"]+"#);
/// A name for a footnote: the site of its first address, such as "bbc".
pub(crate) fn site_of(note: &str) -> Option<String> {
    let own = |m: &regex::Match| !crate::links::is_archive(m.as_str());
    let all = || ADDRESS.find_iter(note);
    let m = all().find(own).or_else(|| all().next())?;
    let u = Url::parse(m.as_str()).ok()?;
    let host = u.host_str()?.trim_start_matches("www.").to_string();
    // "en" and "news" in front of the name say little.
    let mut parts: Vec<&str> = host.split('.').collect();
    while parts.len() > 2
        && parts[1].len() > 2
        && !["com", "org", "net", "gov", "edu", "gob", "gouv"].contains(&parts[1])
        && (parts[0].len() < 3 || ["news", "web", "mobile", "edition"].contains(&parts[0]))
    {
        parts.remove(0);
    }
    Some(parts[0].to_string()).filter(|h| h.chars().any(char::is_alphabetic))
}

pub fn known(text: &str, what: &[String]) -> Option<Known> {
    static NOTE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?is)<ref\b([^>/]*(?:/[^>/]+)*)>(.*?)</ref\s*>").unwrap());
    static NAME: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)\bname\s*=\s*(?:"([^"]+)"|'([^']+)'|([^\s"'/>]+))"#).unwrap()
    });
    let what: Vec<String> = what
        .iter()
        .map(|w| same(w))
        .filter(|w| !w.is_empty())
        .collect();
    let c = NOTE.captures_iter(text).find(|c| {
        // Referring to a footnote in a group needs that group too, and it stands in another list.
        if c[1].to_lowercase().contains("group") {
            return false;
        }
        // Several addresses is a footnote about more than this source; an archived copy does not count.
        let all: Vec<String> = ADDRESS
            .find_iter(&c[2])
            .map(|m| m.as_str())
            .filter(|u| !crate::links::is_archive(u))
            .map(same)
            .collect();
        !all.is_empty() && all.iter().all(|u| what.contains(u))
    })?;
    if let Some(n) = NAME.captures(&c[1]) {
        let name = n.iter().skip(1).flatten().next()?.as_str().to_string();
        return Some(Known { name, at: None });
    }
    let host = site_of(&c[2]).unwrap_or("bron".into());
    let taken: Vec<String> = NAME
        .captures_iter(text)
        .filter_map(|n| {
            n.iter()
                .skip(1)
                .flatten()
                .next()
                .map(|m| m.as_str().to_lowercase())
        })
        .collect();
    let name = (1..)
        .map(|n| {
            if n == 1 {
                host.clone()
            } else {
                format!("{host}{n}")
            }
        })
        .find(|n| !taken.contains(n))?;
    Some(Known {
        name,
        at: Some(text[..c.get(0)?.start() + 4].encode_utf16().count()),
    })
}

fn field(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("{{", "")
        .replace("}}", "")
        .replace('|', "{{!}}")
        .replace('<', "&lt;")
}
fn address(s: &str) -> String {
    [
        ('|', "%7C"),
        ('[', "%5B"),
        (']', "%5D"),
        ('{', "%7B"),
        ('}', "%7D"),
        ('<', "%3C"),
        ('>', "%3E"),
        ('"', "%22"),
        (' ', "%20"),
    ]
    .iter()
    .fold(s.trim().into(), |u: String, (c, s)| u.replace(*c, s))
}

/// Library catalogues use three letters.
const THREE_LETTERS: [(&str, &str); 10] = [
    ("eng", "en"),
    ("dut", "nl"),
    ("nld", "nl"),
    ("fre", "fr"),
    ("fra", "fr"),
    ("ger", "de"),
    ("deu", "de"),
    ("spa", "es"),
    ("ita", "it"),
    ("por", "pt"),
];
/// The code of a language, or empty if it is the language of the wiki.
fn language_code(v: &str, language: &str) -> String {
    let short = v.split(['-', '_']).next().unwrap_or("").to_lowercase();
    let short = THREE_LETTERS
        .iter()
        .find(|x| x.0 == short)
        .map_or(short, |x| x.1.into());
    if short == language {
        String::new()
    } else if (2..=3).contains(&short.len()) {
        short
    } else {
        field(v)
    }
}
/// First and last name.
fn person(p: &Value) -> String {
    [&p[0], &p[1]]
        .iter()
        .filter_map(|x| x.as_str())
        .map(field)
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
/// Fills in the template as the `maps` of its documentation prescribe.
fn values(found: &Map<String, Value>, doc: &Value, language: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = vec![];
    let Some(map) = doc["maps"]["citoid"].as_object() else {
        return out;
    };
    let mut put = |name: &str, value: String| {
        if !name.is_empty() && !value.is_empty() && !out.iter().any(|(n, _)| n == name) {
            out.push((name.into(), value));
        }
    };
    for (key, to) in map {
        let Some(v) = found.get(key) else { continue };
        match (v, to) {
            (Value::String(v), Value::String(to)) => put(
                to,
                match key.as_str() {
                    "url" | "archiveUrl" => address(v),
                    "language" => language_code(v, language),
                    _ => field(v),
                },
            ),
            // Numbers, of which a source can have several.
            (Value::Array(v), Value::String(to)) if v.iter().all(Value::is_string) => put(
                to,
                v.first()
                    .and_then(Value::as_str)
                    .map(field)
                    .unwrap_or_default(),
            ),
            (Value::Array(v), Value::Array(to)) => {
                for (x, to) in v.iter().zip(to) {
                    match (x, to) {
                        (Value::String(x), Value::String(to)) => put(to, field(x)),
                        (Value::Array(_), Value::String(to)) => put(to, person(x)),
                        (Value::Array(x), Value::Array(to)) => {
                            // An organisation has only a last name.
                            for (x, to) in x.iter().zip(to) {
                                put(to.as_str().unwrap_or(""), field(x.as_str().unwrap_or("")));
                            }
                        }
                        _ => {}
                    }
                }
                // Authors the template has no numbered parameters for.
                if key == "author" && v.len() > to.len() {
                    if let Some(rest) = map
                        .get("contributor")
                        .or(map.get("contributors"))
                        .and_then(Value::as_str)
                    {
                        put(
                            rest,
                            v[to.len()..]
                                .iter()
                                .map(person)
                                .filter(|p| !p.is_empty())
                                .collect::<Vec<_>>()
                                .join(", "),
                        );
                    }
                }
            }
            _ => {}
        }
    }
    // Without an address there was nothing to visit.
    if map
        .get("url")
        .is_some_and(|u| !out.iter().any(|(n, _)| u == n))
    {
        out.retain(|(n, _)| map.get("accessDate").is_none_or(|a| a != n));
    }
    let order: Vec<&str> = doc["paramOrder"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    out.sort_by_key(|(n, _)| order.iter().position(|o| o == n).unwrap_or(usize::MAX));
    out
}

/// For a wiki without suitable templates.
fn without_template(found: &Map<String, Value>) -> String {
    let g = |k: &str| {
        found
            .get(k)
            .and_then(Value::as_str)
            .map(field)
            .unwrap_or_default()
    };
    let title = g("title").replace('[', "&#91;").replace(']', "&#93;");
    let url = address(&g("url"));
    let first = if url.is_empty() {
        format!("''{title}''")
    } else {
        format!("[{url} {title}]")
    };
    let from = [g("publicationTitle"), g("websiteTitle"), g("publisher")]
        .into_iter()
        .find(|x| !x.is_empty())
        .unwrap_or_default();
    [first, from, g("date")]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// For a wiki that does not tell which parameters belong to a source: its template for web pages.
fn undocumented(found: &Map<String, Value>, host: &str) -> Option<String> {
    let has_address = found.get("url").and_then(Value::as_str) != Some("");
    if !has_address || !found.contains_key("url") || !customs::is_wikipedia(host) {
        return None;
    }
    let language = customs::language(host);
    let (name, doc) = sources::web(language)?;
    Some(templatehelp::build(
        "",
        name,
        &values(found, &doc, language),
        false,
    ))
}

async fn make(settings: &Settings, what: &str, title: &str) -> Res<Cited> {
    let (what, web) = wanted(what).ok_or("Give a web address, DOI, ISBN or PMID.")?;
    if web
        && Url::parse(&what).is_ok_and(|u| {
            u.host_str()
                .is_some_and(|h| h == "wikipedia.org" || h.ends_with(".wikipedia.org"))
        })
    {
        return Err(source::NONE_SOURCE.into());
    }
    let wiki = Wiki::new(&settings.api_url, &settings.user)?;
    let (found, map) = tokio::join!(
        wiki.citoid(&what, settings.wikilanguage()),
        wiki.templatecode("MediaWiki:Citoid-template-type-map.json")
    );
    let has_title = |f: &Map<String, Value>| {
        f.get("title")
            .and_then(Value::as_str)
            .is_some_and(|t| !t.trim().is_empty())
    };
    let mut found = match found {
        Some(f) if has_title(&f) || !title.trim().is_empty() => f,
        _ if !web => return Err(NOT_FOUND.into()),
        _ => {
            // Some sites refuse Wikimedia, but not this app.
            let local = cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some();
            let own = if title.trim().is_empty() {
                source::fetch(&what, local)
                    .await
                    .map(|h| source::readable(&h).0)
                    .unwrap_or_default()
            } else {
                title.to_string()
            };
            if own.trim().is_empty() {
                return Err(NO_TITLE.into());
            }
            json!({"itemType": "webpage", "title": own, "url": what})
                .as_object()
                .cloned()
                .unwrap_or_default()
        }
    };
    if !title.trim().is_empty() {
        found.insert("title".into(), title.trim().into());
    }
    found.insert("accessDate".into(), crate::days::today().to_string().into());
    let url = found
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or(if web { &what } else { "" })
        .to_string();
    let map: Value = map
        .ok()
        .flatten()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let kind = found
        .get("itemType")
        .and_then(Value::as_str)
        .unwrap_or("webpage");
    if let Some(name) = [&map[kind], &map["_default"], &map["webpage"]]
        .into_iter()
        .find_map(Value::as_str)
    {
        let v = wiki
            .query(&[
                ("action", "templatedata"),
                ("titles", &format!("Template:{name}")),
                ("redirects", "1"),
            ])
            .await?;
        let doc = v["pages"]
            .as_object()
            .and_then(|o| o.values().next())
            .cloned()
            .unwrap_or_default();
        let filled = values(&found, &doc, settings.wikilanguage());
        if !filled.is_empty() {
            return Ok(Cited {
                cite: templatehelp::build("", name, &filled, false),
                url,
            });
        }
    }
    if let Some(cite) = undocumented(&found, &settings.real_host()) {
        return Ok(Cited { cite, url });
    }
    Ok(Cited {
        cite: without_template(&found),
        url,
    })
}

#[tauri::command]
pub async fn cite(
    state: State<'_, AppState>,
    wiki: String,
    what: String,
    title: String,
) -> Res<Cited> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    make(&settings, &what, &title).await
}
#[tauri::command]
pub fn cite_known(text: String, what: Vec<String>) -> Option<Known> {
    known(&text, &what)
}

#[derive(Serialize)]
pub struct Merged {
    /// Empty if there is nothing to merge.
    text: String,
    summary: String,
    substantive: bool,
    /// Footnotes that become a short reference.
    merged: usize,
}
/// The text with footnotes that say the same merged into one. The user looks at it first.
#[tauri::command]
pub fn cite_merge(state: State<'_, AppState>, wiki: String, text: String) -> Res<Merged> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let language = settings.wikilanguage();
    let word = if language == "nl" { "bron" } else { "source" };
    let out = samerefs::merge(&text, word);
    let same = out == text;
    Ok(Merged {
        merged: samerefs::merged(&text, &out),
        summary: crate::rules::phrases::translate("merged duplicate references", language),
        substantive: true,
        text: if same { String::new() } else { out },
    })
}

/// An external link in the running text, such as "a [https://… conversation] with". That belongs in a footnote.
struct Outside {
    /// From the bracket up to and including the punctuation mark after it.
    range: std::ops::Range<usize>,
    url: String,
    /// What stays in the text: the words of the link and the punctuation mark.
    kept: String,
}
fn outside(t: &str) -> Vec<Outside> {
    static LINK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"\[(https?://[^\s\[\]<>{}|"]+)(?:[ \t]+([^\[\]\n]*))?\]([.,;:!?]?)"#).unwrap()
    });
    // Lists of links and sources have their own chapters.
    const ASIDE: [&str; 22] = [
        "extern",
        "link",
        "bron",
        "source",
        "referen",
        "noten",
        "notes",
        "note",
        "literat",
        "weblink",
        "einzelnachw",
        "bibliogr",
        "enlace",
        "esterni",
        "fuentes",
        "fontes",
        "przypis",
        "ссылки",
        "примечан",
        "外部",
        "脚注",
        "مراجع",
    ];
    let (m, code) = (crate::scan::mask(t), crate::scan::edit_mask(t, false));
    let (mut v, mut pos, mut aside) = (vec![], 0, false);
    for line in t.split_inclusive('\n') {
        let from = pos;
        pos += line.len();
        if line.starts_with("==") {
            let low = line.to_lowercase();
            aside = ASIDE.iter().any(|a| low.contains(a));
        }
        if aside || line.starts_with(['=', '*', '#', ':', ';', '|', '!', '{', ' ']) {
            continue;
        }
        for c in LINK.captures_iter(line) {
            let g = c.get(0).unwrap();
            let at = from + g.start();
            let own = Url::parse(&c[1]).ok().and_then(|u| {
                let h = u.host_str()?.to_string();
                Some(
                    [
                        "wikipedia.org",
                        "wikimedia.org",
                        "wikidata.org",
                        "wiktionary.org",
                    ]
                    .iter()
                    .any(|w| h.ends_with(w)),
                )
            });
            // A line with nothing but the link is a list of links too.
            if own != Some(false) || m[at] || code[at] || line.trim() == g.as_str() {
                continue;
            }
            let label = c.get(2).map_or("", |l| l.as_str().trim());
            let gap = if label.is_empty() {
                let before = &line[..g.start()];
                before.len() - before.trim_end().len()
            } else {
                0
            };
            v.push(Outside {
                range: at - gap..from + g.end(),
                url: c[1].into(),
                kept: format!("{label}{}", &c[3]),
            });
        }
    }
    v
}
fn outside_to_notes(t: &str, notes: &std::collections::HashMap<String, String>) -> String {
    let (mut out, mut pos) = (String::new(), 0);
    for x in outside(t) {
        let Some(note) = notes.get(&x.url) else {
            continue;
        };
        out += &t[pos..x.range.start];
        out += &format!("{}<ref>{note}</ref>", x.kept);
        pos = x.range.end;
    }
    out + &t[pos..]
}
/// The addresses of the external links in the running text, each once.
#[tauri::command]
pub fn outside_links(text: String) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for x in outside(&text) {
        if !v.contains(&x.url) {
            v.push(x.url);
        }
    }
    v
}
/// Turns those links into footnotes. `notes` has the citation for each address.
#[tauri::command]
pub fn outside_notes(
    state: State<'_, AppState>,
    wiki: String,
    text: String,
    notes: std::collections::HashMap<String, String>,
) -> Res<Value> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let summary = crate::rules::phrases::translate("fixed external links", settings.wikilanguage());
    let text = outside_to_notes(&text, &notes);
    Ok(json!({"text": text, "summary": summary, "substantive": true}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_link_in_a_sentence_becomes_a_footnote() {
        let t = "Hij had in 1994 een [https://a.be/x gesprek] met Han, zie [https://b.be/y].\n{{X|[https://c.be c]}}<ref>[https://d.be d]</ref>\n* [https://e.be e]\n[https://f.be f]\nZie [https://nl.wikipedia.org/wiki/A a].\n== Externe links ==\nDe [https://g.be site].";
        assert_eq!(
            outside_links(t.into()),
            ["https://a.be/x", "https://b.be/y"]
        );
        let notes = [("https://a.be/x", "A"), ("https://b.be/y", "B")];
        let notes = notes.map(|(a, b)| (a.to_string(), b.to_string())).into();
        let new = outside_to_notes(t, &notes);
        assert!(
            new.starts_with(
                "Hij had in 1994 een gesprek<ref>A</ref> met Han, zie.<ref>B</ref>\n{{X|"
            ),
            "{new}"
        );
        assert!(new.ends_with("De [https://g.be site]."));
        assert_eq!(outside_to_notes(t, &Default::default()), t);
    }
    #[test]
    fn a_footnote_in_a_group_is_not_used_again() {
        let what = ["https://a.be/x".to_string()];
        assert!(known("a<ref name=\"n\">https://a.be/x</ref>", &what).is_some());
        assert!(known("a<ref group=\"n\" name=\"n\">https://a.be/x</ref>", &what).is_none());
    }

    #[test]
    fn a_web_page_on_every_wiki() {
        let found = json!({"title": "T", "url": "https://x.be/a", "websiteTitle": "X", "date": "2026-01-02", "accessDate": "2026-12-24", "language": "en", "author": [["Jan", "Jans"]]});
        let f = |l: &str| undocumented(found.as_object().unwrap(), &format!("{l}.wikipedia.org"));
        for (l, start, visit) in [
            (
                "de",
                "{{Internetquelle |url=https://x.be/a |titel=T |autor=Jan Jans |werk=X",
                "|abruf=2026-12-24",
            ),
            (
                "fr",
                "{{Lien web |url=https://x.be/a |titre=T |prénom1=Jan |nom1=Jans |site=X",
                "|consulté le=2026-12-24",
            ),
            (
                "es",
                "{{Cita web |url=https://x.be/a |título=T |nombre=Jan |apellidos=Jans",
                "|fechaacceso=2026-12-24",
            ),
            (
                "it",
                "{{Cita web |url=https://x.be/a |titolo=T |autore=Jan Jans |sito=X",
                "|accesso=2026-12-24",
            ),
            (
                "pt",
                "{{Citar web |url=https://x.be/a |título=T |primeiro=Jan |ultimo=Jans",
                "|acessodata=2026-12-24",
            ),
            (
                "pl",
                "{{Cytuj |url=https://x.be/a |tytuł=T |autor=Jan Jans |opublikowany=X",
                "|data dostępu=2026-12-24",
            ),
            (
                "sv",
                "{{Webbref |url=https://x.be/a |titel=T |förnamn=Jan |efternamn=Jans",
                "|hämtdatum=2026-12-24",
            ),
            (
                "ru",
                "{{cite web |url=https://x.be/a |title=T |first=Jan |last=Jans",
                "|lang=en",
            ),
            (
                "ja",
                "{{Cite web |url=https://x.be/a |title=T",
                "|access-date=2026-12-24",
            ),
            (
                "ar",
                "{{استشهاد بويب |مسار=https://x.be/a |عنوان=T",
                "|تاريخ الوصول=2026-12-24",
            ),
            (
                "id",
                "{{Cite web |url=https://x.be/a |title=T",
                "|access-date=2026-12-24",
            ),
        ] {
            let c = f(l).unwrap();
            assert!(c.starts_with(start) && c.contains(visit), "{l}: {c}");
        }
        // The Dutch Wikipedia documents its templates, and of others nothing is known.
        assert_eq!((f("nl"), f("fi")), (None, None));
    }

    #[test]
    fn what_can_be_looked_up() {
        for (a, b) in [
            ("www.x.be/a", Some(("https://www.x.be/a", true))),
            ("https://x.be/a b", None),
            ("doi:10.1000/ab(1)", Some(("10.1000/ab(1)", false))),
            ("https://doi.org/10.1000/x", Some(("10.1000/x", false))),
            ("ISBN 978-90-284-2697-9", Some(("978-90-284-2697-9", false))),
            ("902842697X", Some(("902842697X", false))),
            ("PMID 123", Some(("123", false))),
            ("word", None),
            ("ftp://x.be", None),
            ("", None),
        ] {
            assert_eq!(wanted(a), b.map(|(x, y)| (x.to_string(), y)), "{a}");
        }
    }

    #[test]
    fn an_existing_footnote_is_found() {
        let t = "é𝄞 a<ref name=\"stad\">{{Citeer web|url=http://www.stad.be/a/|titel=T}}</ref> b<ref>[https://x.be/1 X]</ref> c<ref name=x group=g/> d<ref>https://y.be/1 en https://y.be/2</ref>";
        let k = |u: &str| known(t, &[u.to_string()]);
        assert_eq!(
            k("https://stad.be/a#deel"),
            Some(Known {
                name: "stad".into(),
                at: None
            })
        );
        let x = k("https://x.be/1").unwrap();
        // "x" is already a name.
        assert_eq!(x.name, "x2");
        let units: Vec<u16> = t.encode_utf16().collect();
        assert!(String::from_utf16(&units[x.at.unwrap()..])
            .unwrap()
            .starts_with(">[https://x.be/1"));
        assert_eq!(
            (k("https://x.be/12"), k("https://y.be/1"), k("")),
            (None, None, None)
        );
    }

    #[test]
    fn the_template_follows_the_documentation() {
        let doc = json!({"paramOrder": ["achternaam", "voornaam", "titel", "url", "werk", "datum", "bezochtdatum", "taal", "medeauteurs", "isbn"], "maps": {"citoid": {"title": "titel", "url": "url", "publicationTitle": "werk", "websiteTitle": "werk", "date": "datum", "accessDate": "bezochtdatum", "language": "taal", "contributors": "medeauteurs", "ISBN": ["isbn"], "author": [["voornaam", "achternaam"]]}}});
        let f = |v: Value| {
            values(v.as_object().unwrap(), &doc, "nl")
                .into_iter()
                .map(|(a, b)| format!("{a}={b}"))
                .collect::<Vec<_>>()
                .join(";")
        };
        assert_eq!(f(json!({"title": "A | B\n{{x}} <i>", "url": "https://x.be/a|b", "websiteTitle": "X", "date": "2026-01-02", "accessDate": "2026-12-24", "language": "en-US", "author": [["Jan", "Jans"], ["Piet", "Piets"], ["", "Org"]]})),
            "achternaam=Jans;voornaam=Jan;titel=A {{!}} B x &lt;i>;url=https://x.be/a%7Cb;werk=X;datum=2026-01-02;bezochtdatum=2026-12-24;taal=en;medeauteurs=Piet Piets, Org");
        // A book was not visited, and the language of the wiki itself says nothing.
        assert_eq!(
            f(
                json!({"title": "Boek", "accessDate": "2026-12-24", "language": "dut", "ISBN": ["978-1", "2"]})
            ),
            "titel=Boek;isbn=978-1"
        );
        assert_eq!(
            without_template(
                json!({"title": "A [b]", "url": "https://x.be/", "publisher": "X"})
                    .as_object()
                    .unwrap()
            ),
            "[https://x.be/ A &#91;b&#93;], X"
        );
    }
}
