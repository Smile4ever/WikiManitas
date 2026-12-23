//! Maintenance of dead links in {{Citeer web}}: check them and propose an archived version.
use crate::source;
use crate::scan;
use crate::proposal::date_nl;
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;
use std::time::Duration;
use url::Url;

static PLAIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(https?://[^\s\[\]<>|{}]+)([ \t][^\[\]\n]*)?\]").unwrap());
static REFURL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(<ref[^>/]*>\s*)(https?://[^\s\[\]<>|{}]+)(\s*</ref\s*>)").unwrap());

static START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\{\{\s*(?:citeer|cite)[ _]web\s*\|").unwrap());

#[derive(Debug, PartialEq, Clone)]
pub struct Sourcelink {
    pub begin: usize,
    pub end: usize,
    pub url: String,
    pub accessed: String,
    pub kind: Kind,
}
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Kind {
    /// {{Citeer web}}
    Template,
    /// [https://... text]
    Brackets,
    /// A footnote with only an address
    Address,
}

/// Links outside templates: between square brackets, or as the only content of a footnote.
pub fn locate_plain(text: &str) -> Vec<Sourcelink> {
    let m = scan::mask_before_editing(text, false);
    let templates: Vec<_> = crate::templates::every(text).into_iter().map(|s| s.begin..s.end).collect();
    let mut v: Vec<Sourcelink> = PLAIN.captures_iter(text).map(|c| {
        let g = c.get(0).unwrap();
        Sourcelink { begin: g.start(), end: g.end(), url: c[1].into(), accessed: c.get(2).map_or("", |x| x.as_str()).into(), kind: Kind::Brackets }
    }).chain(REFURL.captures_iter(text).map(|c| {
        let g = c.get(2).unwrap();
        Sourcelink { begin: g.start(), end: g.end(), url: g.as_str().into(), accessed: String::new(), kind: Kind::Address }
    })).filter(|l| !m[l.begin] && !templates.iter().any(|s| s.contains(&l.begin)) && !["web.archive.org", "archive.is", "archive.today", "archive.ph"].iter().any(|a| l.url.contains(a))).collect();
    v.sort_by_key(|l| l.begin);
    v
}

/// A deep address that ends at the home page or an error page has usually disappeared.
fn quiet_vanished(from: &str, to: &str) -> bool {
    let (Ok(a), Ok(b)) = (Url::parse(from), Url::parse(to)) else { return false };
    let deep = |u: &Url| u.path().trim_matches('/').split('/').filter(|s| !s.is_empty()).count();
    // /nl or /home/ count as a home page too.
    let start = deep(&b) == 0 || (deep(&b) == 1 && ["nl", "en", "fr", "de", "be", "home", "index.html", "index.php", "nl-be", "nl-nl"].contains(&b.path().trim_matches('/').to_lowercase().as_str()));
    let was_deep = deep(&a) > 1 || (deep(&a) == 1 && !start_like(&a)) || a.query().is_some();
    let errorpage = b.path().to_lowercase().split(['/', '-', '_', '.']).any(|s| s == "404" || s == "notfound") || b.path().to_lowercase().contains("not-found") || b.path().to_lowercase().contains("niet-gevonden");
    a != b && ((start && b.query().is_none() && was_deep) || (errorpage && a.path() != b.path()))
}
fn start_like(u: &Url) -> bool {
    ["nl", "en", "home", "index.html", "index.php"].contains(&u.path().trim_matches('/').to_lowercase().as_str())
}

/// Parameters at the top level of one template.
fn parameters(s: &str) -> Vec<(String, String)> {
    let (mut deep, mut l, mut v) = (0i32, 0, vec![]);
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match (b[i], b.get(i + 1)) {
            (b'{', Some(b'{')) | (b'[', Some(b'[')) => { deep += 1; i += 1 }
            (b'}', Some(b'}')) | (b']', Some(b']')) => { deep -= 1; i += 1 }
            (b'|', _) if deep == 0 => { v.push(&s[l..i]); l = i + 1 }
            _ => {}
        }
        i += 1;
    }
    v.push(&s[l..]);
    v.into_iter().filter_map(|p| p.split_once('=')).map(|(k, w)| (k.trim().to_lowercase(), w.trim().to_string())).collect()
}

pub fn locate(text: &str) -> Vec<Sourcelink> {
    let m = scan::mask_before_editing(text, false);
    let mut out = vec![];
    for g in START.find_iter(text).filter(|g| !m[g.start()]) {
        let (b, mut deep, mut i) = (text.as_bytes(), 0, g.start());
        let end = loop {
            if i + 1 >= b.len() {
                break None;
            }
            match &b[i..i + 2] {
                b"{{" => { deep += 1; i += 2 }
                b"}}" => { deep -= 1; i += 2; if deep == 0 { break Some(i) } }
                _ => i += 1,
            }
        };
        let Some(end) = end else { continue };
        let p = parameters(&text[g.end()..end - 2]);
        let fetch = |names: &[&str]| p.iter().find(|(k, w)| names.contains(&k.as_str()) && !w.is_empty()).map(|x| x.1.clone());
        let Some(url) = fetch(&["url"]).filter(|u| u.starts_with("http")) else { continue };
        if fetch(&["archiefurl", "archiveurl", "archive-url"]).is_some() || url.contains("web.archive.org") {
            continue;
        }
        out.push(Sourcelink { begin: g.start(), end, url, accessed: fetch(&["bezochtdatum", "accessdate", "access-date"]).unwrap_or_default(), kind: Kind::Template });
    }
    out
}

pub fn along_archive(template: &str, archive: &str, date: &str) -> String {
    let inside = template.trim_end_matches('}').trim_end();
    // A multi-line template keeps its layout.
    let s = if template.contains('\n') { "\n" } else { " " };
    let slot = if template.contains('\n') { "\n" } else { "" };
    let archive = archive.replace('|', "%7C");
    format!("{inside}{s}|archiefurl={archive}{s}|archiefdatum={date}{s}|dodeurl=ja{slot}}}}}")
}

async fn archive(http: &reqwest::Client, url: &str, year: Option<&str>, infull: bool) -> Option<(String, String)> {
    let base = if cfg!(debug_assertions) { std::env::var("WIKIMANITAS_ARCHIVE").ok() } else { None }.unwrap_or("https://archive.org/wayback/available".into());
    let mut q = vec![("url", url)];
    q.extend(year.map(|j| ("timestamp", j)));
    let v: Value = http.get(base).query(&q).send().await.ok()?.json().await.ok()?;
    let s = &v["archived_snapshots"]["closest"];
    let ts = s["timestamp"].as_str().filter(|t| t.len() >= 8 && t.is_ascii())?;
    if s["available"] != true || s["status"].as_str() != Some("200") {
        return None;
    }
    let d = chrono::NaiveDate::parse_from_str(&ts[..8], "%Y%m%d").ok()?;
    Some((s["url"].as_str()?.replacen("http://", "https://", 1), if infull { date_nl(d) } else { d.to_string() }))
}

/// Returns the new text, the number of repaired links and notes.
pub async fn repair(text: &str, templates: bool, plain: bool, local: bool) -> (String, usize, Vec<String>) {
    const MAX: usize = 60;
    enum Result { Good, Repaired(String, String, bool), NoneArchive, Quiet }
    let mut every = if templates { locate(text) } else { vec![] };
    if plain {
        every.extend(locate_plain(text));
    }
    every.sort_by_key(|l| l.begin);
    let mut notes = vec![];
    if every.len() > MAX {
        notes.push(format!("Only the first {MAX} of {} links were checked.", every.len()));
    }
    let Ok(http) = reqwest::Client::builder().timeout(Duration::from_secs(25)).user_agent("WikiManitas link maintenance (nlwiki)").build() else {
        return (text.into(), 0, vec!["The link check could not start.".into()]);
    };
    static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(?:19|20)\d\d\b").unwrap());
    let mut tasks = tokio::task::JoinSet::new();
    let slot = std::sync::Arc::new(tokio::sync::Semaphore::new(6));
    for l in every.into_iter().take(MAX) {
        let (http, slot) = (http.clone(), slot.clone());
        tasks.spawn(async move {
            let _p = slot.acquire_owned().await;
            // Other errors can be temporary or block bots; we only report those.
            let quiet = match source::condition(&l.url, local).await {
                Ok((404 | 410, _)) => false,
                Ok((200, to)) if quiet_vanished(&l.url, &to) => true,
                Ok(_) => return (l, Result::Good),
                Err(_) => return (l, Result::Quiet),
            };
            let year = YEAR.find(&l.accessed).map(|m| m.as_str().to_string());
            // Same notation as the other date in the template; without an example the recommended YYYY-MM-DD.
            let infull = l.accessed.chars().any(char::is_alphabetic);
            let u = match archive(&http, &l.url, year.as_deref(), infull).await {
                Some((a, d)) => Result::Repaired(a, d, quiet),
                // Without an archive, a silent redirect is too uncertain to report as dead.
                None if quiet => Result::Good,
                None => Result::NoneArchive,
            };
            (l, u)
        });
    }
    let mut ready = vec![];
    while let Some(r) = tasks.join_next().await {
        ready.extend(r.ok());
    }
    ready.sort_by_key(|x| std::cmp::Reverse(x.0.begin));
    let (mut out, mut n) = (text.to_string(), 0);
    for (l, r) in ready {
        match r {
            Result::Repaired(a, d, quiet) => {
                let old = &text[l.begin..l.end];
                let safe = a.replace('|', "%7C").replace('[', "%5B").replace(']', "%5D");
                let updated = match l.kind {
                    Kind::Template => along_archive(old, &a, &d),
                    Kind::Brackets => format!("[{safe}{}", &old[1 + l.url.len()..]),
                    Kind::Address => format!("[{safe} {}]", l.url),
                };
                out.replace_range(l.begin..l.end, &updated);
                n += 1;
                if quiet {
                    notes.push(format!("Redirects to a home or error page; check whether the source is really gone: {}", l.url));
                }
            }
            Result::NoneArchive => notes.push(format!("Dead, without an archived version: {}", l.url)),
            Result::Quiet => notes.push(format!("Not responding, not changed: {}", l.url)),
            Result::Good => {}
        }
    }
    (out, n, notes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_and_fills_on() {
        let t = "a<ref>{{Citeer web |url=http://x.be/{{a|b}} |titel=[[A|B]] |bezochtdatum=3 mei 2009}}</ref> {{Citeer web|url=http://y.be|archiefurl=http://z}} <nowiki>{{Citeer web|url=http://n.be}}</nowiki> {{Citeer web|url=http://open";
        let v = locate(t);
        assert_eq!(v.len(), 1);
        assert_eq!((v[0].url.as_str(), v[0].accessed.as_str()), ("http://x.be/{{a|b}}", "3 mei 2009"));
        assert_eq!(along_archive("{{Citeer web|url=u}}", "https://w/1", "1 mei 2010"), "{{Citeer web|url=u |archiefurl=https://w/1 |archiefdatum=1 mei 2010 |dodeurl=ja}}");
    }
    #[test]
    fn plain_links() {
        let v = locate_plain("[http://a.be/x Titel 2009] <ref> http://b.be/y </ref> {{X|[http://c.be z]}} [[http://d.be]] http://e.be [https://web.archive.org/web/1/x y] <ref>Zie http://f.be</ref> <!-- [http://g.be] -->");
        assert_eq!(v.iter().map(|l| (l.url.as_str(), l.kind)).collect::<Vec<_>>(), [("http://a.be/x", Kind::Brackets), ("http://b.be/y", Kind::Address), ("http://d.be", Kind::Brackets)]);
    }
    #[test]
    fn quiet_redirect() {
        for (a, b, v) in [
            ("http://a.be/nieuws/1", "https://www.a.be/", true), ("http://a.be/nieuws/1", "https://a.be/nl/", true), ("http://a.be/x?id=3", "https://a.be/404.html", true),
            ("http://a.be/", "https://www.a.be/", false), ("http://a.be/nl", "https://a.be/", false), ("http://a.be/nieuws/1", "https://a.be/nieuws/1-titel", false),
            ("http://a.be/x/404", "http://a.be/x/404", false), ("http://a.be/area-404-story", "https://a.be/area-404-story", false),
        ] {
            assert_eq!(quiet_vanished(a, b), v, "{a} {b}");
        }
    }
}
