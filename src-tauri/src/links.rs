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
    let m = scan::edit_mask(text, false);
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
fn silently_gone(from: &str, to: &str) -> bool {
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

/// A domain that is for sale has often had other owners since. Only a version from around the access date is
/// certain enough; the newest one can be a parked page or a completely different site.
fn from_then(date: &str, year: Option<&str>) -> bool {
    static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d{4}").unwrap());
    let number = |s: &str| YEAR.find(s).and_then(|m| m.as_str().parse::<i32>().ok());
    matches!((number(date), year.and_then(number)), (Some(a), Some(b)) if (a - b).abs() <= 1)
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
    let m = scan::edit_mask(text, false);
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

pub fn with_archive(template: &str, archive: &str, date: &str) -> String {
    let inside = template.trim_end_matches('}').trim_end();
    // A multi-line template keeps its layout.
    let s = if template.contains('\n') { "\n" } else { " " };
    let slot = if template.contains('\n') { "\n" } else { "" };
    let archive = archive.replace('|', "%7C");
    format!("{inside}{s}|archiefurl={archive}{s}|archiefdatum={date}{s}|dodeurl=ja{slot}}}}}")
}

/// Ok(None) if there is no archived version, Err if the Internet Archive could not tell.
async fn archive(http: &reqwest::Client, url: &str, year: Option<&str>, infull: bool) -> Result<Option<(String, String)>, ()> {
    let base = if cfg!(debug_assertions) { std::env::var("WIKIMANITAS_ARCHIVE").ok() } else { None }.unwrap_or("https://archive.org/wayback/available".into());
    let mut q = vec![("url", url)];
    q.extend(year.map(|j| ("timestamp", j)));
    let r = http.get(base).query(&q).send().await.and_then(|r| r.error_for_status()).map_err(|_| ())?;
    snapshot(&r.json().await.map_err(|_| ())?, infull)
}
fn snapshot(v: &Value, infull: bool) -> Result<Option<(String, String)>, ()> {
    // During a failure it also answers with an empty list and an error.
    if !v["archived_snapshots"].is_object() || !v["error"].is_null() {
        return Err(());
    }
    Ok(closest(&v["archived_snapshots"]["closest"], infull))
}
fn closest(s: &Value, infull: bool) -> Option<(String, String)> {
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
    enum Result { Good, Repaired(String, String, bool), NoneArchive, NoAnswer, ForSale, Quiet }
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
            let (quiet, for_sale) = match source::condition(&l.url, local).await {
                Ok(c) if c.for_sale => (false, true),
                Ok(c) if matches!(c.status, 404 | 410) => (false, false),
                Ok(c) if c.status == 200 && silently_gone(&l.url, &c.to) => (true, false),
                Ok(_) => return (l, Result::Good),
                Err(_) => return (l, Result::Quiet),
            };
            let year = YEAR.find(&l.accessed).map(|m| m.as_str().to_string());
            // Same notation as the other date in the template; without an example the recommended YYYY-MM-DD.
            let infull = l.accessed.chars().any(char::is_alphabetic);
            if for_sale && year.is_none() {
                return (l, Result::ForSale);
            }
            let u = match archive(&http, &l.url, year.as_deref(), infull).await {
                Ok(Some((_, d))) if for_sale && !from_then(&d, year.as_deref()) => Result::ForSale,
                Ok(None) if for_sale => Result::ForSale,
                Err(()) => Result::NoAnswer,
                Ok(Some((a, d))) => Result::Repaired(a, d, quiet),
                // Without an archive, a silent redirect is too uncertain to report as dead.
                Ok(None) if quiet => Result::Good,
                Ok(None) => Result::NoneArchive,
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
                    Kind::Template => with_archive(old, &a, &d),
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
            Result::NoAnswer => notes.push(format!("The Internet Archive did not respond. Try this link again later: {}", l.url)),
            Result::ForSale => notes.push(format!("The domain is for sale. Look for an archived version from before that yourself: {}", l.url)),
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
        assert_eq!(with_archive("{{Citeer web|url=u}}", "https://w/1", "1 mei 2010"), "{{Citeer web|url=u |archiefurl=https://w/1 |archiefdatum=1 mei 2010 |dodeurl=ja}}");
    }
    #[test]
    fn plain_links() {
        let v = locate_plain("[http://a.be/x Titel 2009] <ref> http://b.be/y </ref> {{X|[http://c.be z]}} [[http://d.be]] http://e.be [https://web.archive.org/web/1/x y] <ref>Zie http://f.be</ref> <!-- [http://g.be] -->");
        assert_eq!(v.iter().map(|l| (l.url.as_str(), l.kind)).collect::<Vec<_>>(), [("http://a.be/x", Kind::Brackets), ("http://b.be/y", Kind::Address), ("http://d.be", Kind::Brackets)]);
    }
    #[test]
    fn archive_out_of_order() {
        use serde_json::json;
        assert_eq!(snapshot(&json!({"archived_snapshots": {}}), false), Ok(None));
        assert_eq!(snapshot(&json!({"archived_snapshots": {}, "error": {"code": "timeout"}}), false), Err(()));
        assert_eq!(snapshot(&json!({"message": "busy"}), false), Err(()));
        let v = json!({"archived_snapshots": {"closest": {"available": true, "status": "200", "timestamp": "20090601120000", "url": "http://w/1"}}});
        assert_eq!(snapshot(&v, false), Ok(Some(("https://w/1".into(), "2009-06-01".into()))));
    }
    #[test]
    fn version_from_then() {
        for (d, y, v) in [("1 juni 2009", Some("2009"), true), ("2010-01-03", Some("2009"), true), ("2023-08-16", Some("2009"), false), ("2023-08-16", None, false)] {
            assert_eq!(from_then(d, y), v, "{d} {y:?}");
        }
    }
    #[tokio::test]
    async fn reports_domain_for_sale() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let s = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", s.local_addr().unwrap());
        tokio::spawn(async move {
            while let Ok((mut c, _)) = s.accept().await {
                let _ = c.read(&mut [0; 2048]).await;
                let h = r#"<html><head><script>window.onload=function(){window.location.href="/lander"}</script></head></html>"#;
                let _ = c.write_all(format!("HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{h}", h.len()).as_bytes()).await;
            }
        });
        let t = format!("* [{url} Officiële website]");
        let (text, n, notes) = repair(&t, true, true, true).await;
        assert_eq!((text, n), (t, 0));
        assert_eq!(notes, [format!("The domain is for sale. Look for an archived version from before that yourself: {url}")]);
    }
    #[test]
    fn quiet_redirect() {
        for (a, b, v) in [
            ("http://a.be/nieuws/1", "https://www.a.be/", true), ("http://a.be/nieuws/1", "https://a.be/nl/", true), ("http://a.be/x?id=3", "https://a.be/404.html", true),
            ("http://a.be/", "https://www.a.be/", false), ("http://a.be/nl", "https://a.be/", false), ("http://a.be/nieuws/1", "https://a.be/nieuws/1-titel", false),
            ("http://a.be/x/404", "http://a.be/x/404", false), ("http://a.be/area-404-story", "https://a.be/area-404-story", false),
        ] {
            assert_eq!(silently_gone(a, b), v, "{a} {b}");
        }
    }
}
