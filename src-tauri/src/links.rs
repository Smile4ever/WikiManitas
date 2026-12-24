//! Maintenance of dead links in {{Citeer web}}: check them and propose an archived version.
use crate::proposal::date_nl;
use crate::scan;
use crate::source;
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::LazyLock;
use std::time::Duration;
use url::Url;

static PLAIN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[(https?://[^\s\[\]<>|{}]+)([ \t][^\[\]\n]*)?\]").unwrap());
static REFURL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(<ref\b[^>/]*(?:/[^>/]+)*>\s*)(https?://[^\s\[\]<>|{}]+)(\s*</ref\s*>)")
        .unwrap()
});

static START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\{\{\s*(?:citeer|cite)[ _]web\s*\|").unwrap());

const ARCHIVES: [&str; 9] = [
    "web.archive.org",
    "archive.is",
    "archive.today",
    "archive.ph",
    "archive.li",
    "archive.md",
    "archive.fo",
    "archive.vn",
    "webcitation.org",
];
/// Whether an address itself is at a web archive.
pub fn is_archive(url: &str) -> bool {
    Url::parse(url).is_ok_and(|u| {
        u.host_str()
            .is_some_and(|h| ARCHIVES.contains(&h.trim_start_matches("www.")))
    })
}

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
    let mut templates: Vec<std::ops::Range<usize>> = vec![];
    // Only the outermost ones, so that they can be searched by position.
    for s in crate::templates::every(text) {
        if templates.last().is_none_or(|o| s.begin >= o.end) {
            templates.push(s.begin..s.end)
        }
    }
    let within = |at: usize| {
        templates
            .get(templates.partition_point(|s| s.end <= at))
            .is_some_and(|s| s.contains(&at))
    };
    let mut v: Vec<Sourcelink> = PLAIN
        .captures_iter(text)
        .map(|c| {
            let g = c.get(0).unwrap();
            Sourcelink {
                begin: g.start(),
                end: g.end(),
                url: c[1].into(),
                accessed: c.get(2).map_or("", |x| x.as_str()).into(),
                kind: Kind::Brackets,
            }
        })
        .chain(REFURL.captures_iter(text).map(|c| {
            let g = c.get(2).unwrap();
            Sourcelink {
                begin: g.start(),
                end: g.end(),
                url: g.as_str().into(),
                accessed: String::new(),
                kind: Kind::Address,
            }
        }))
        .filter(|l| !m[l.begin] && !within(l.begin) && !ARCHIVES.iter().any(|a| l.url.contains(a)))
        .collect();
    v.sort_by_key(|l| l.begin);
    v
}

/// A deep address that ends at the home page or an error page has usually disappeared.
pub(crate) fn silently_gone(from: &str, to: &str) -> bool {
    let (Ok(a), Ok(b)) = (Url::parse(from), Url::parse(to)) else {
        return false;
    };
    let deep = |u: &Url| {
        u.path()
            .trim_matches('/')
            .split('/')
            .filter(|s| !s.is_empty())
            .count()
    };
    // /nl or /home/ count as a home page too.
    let start = deep(&b) == 0
        || (deep(&b) == 1
            && [
                "nl",
                "en",
                "fr",
                "de",
                "be",
                "home",
                "index.html",
                "index.php",
                "nl-be",
                "nl-nl",
            ]
            .contains(&b.path().trim_matches('/').to_lowercase().as_str()));
    let was_deep = deep(&a) > 1 || (deep(&a) == 1 && !start_like(&a)) || a.query().is_some();
    let errorpage = b
        .path()
        .to_lowercase()
        .split(['/', '-', '_', '.'])
        .any(|s| s == "404" || s == "notfound")
        || b.path().to_lowercase().contains("not-found")
        || b.path().to_lowercase().contains("niet-gevonden");
    a != b && ((start && b.query().is_none() && was_deep) || (errorpage && a.path() != b.path()))
}
fn start_like(u: &Url) -> bool {
    ["nl", "en", "home", "index.html", "index.php"]
        .contains(&u.path().trim_matches('/').to_lowercase().as_str())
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
            (b'{', Some(b'{')) | (b'[', Some(b'[')) => {
                deep += 1;
                i += 1
            }
            (b'}', Some(b'}')) | (b']', Some(b']')) => {
                deep -= 1;
                i += 1
            }
            (b'|', _) if deep == 0 => {
                v.push(&s[l..i]);
                l = i + 1
            }
            _ => {}
        }
        i += 1;
    }
    v.push(&s[l..]);
    v.into_iter()
        .filter_map(|p| p.split_once('='))
        .map(|(k, w)| (k.trim().to_lowercase(), w.trim().to_string()))
        .collect()
}

pub fn locate(text: &str) -> Vec<Sourcelink> {
    let m = scan::edit_mask(text, false);
    let mut out = vec![];
    // Where each {{ is closed, in one pass: otherwise every one that is not closed costs the whole text.
    let (b, mut open, mut ends, mut i) = (text.as_bytes(), vec![], HashMap::new(), 0);
    while i + 1 < b.len() {
        match &b[i..i + 2] {
            b"{{" => {
                open.push(i);
                i += 2
            }
            b"}}" => {
                i += 2;
                if let Some(s) = open.pop() {
                    ends.insert(s, i);
                }
            }
            _ => i += 1,
        }
    }
    for g in START.find_iter(text).filter(|g| !m[g.start()]) {
        // With {{{ the first two count as the brackets.
        let Some(end) = ends
            .get(&g.start())
            .or_else(|| ends.get(&g.start().checked_sub(1)?))
            .copied()
        else {
            continue;
        };
        let p = parameters(&text[g.end()..end - 2]);
        let fetch = |names: &[&str]| {
            p.iter()
                .find(|(k, w)| names.contains(&k.as_str()) && !w.is_empty())
                .map(|x| x.1.clone())
        };
        let Some(url) = fetch(&["url"]).filter(|u| u.starts_with("http")) else {
            continue;
        };
        if fetch(&["archiefurl", "archief-url", "archiveurl", "archive-url"]).is_some()
            || is_archive(&url)
        {
            continue;
        }
        out.push(Sourcelink {
            begin: g.start(),
            end,
            url,
            accessed: fetch(&["bezochtdatum", "accessdate", "access-date"]).unwrap_or_default(),
            kind: Kind::Template,
        });
    }
    out
}

pub fn with_archive(template: &str, archive: &str, date: &str) -> String {
    // An empty archiefurl or a dodeurl=nee that is there already would make them double.
    let mut template = template.to_string();
    let own = crate::templates::every(&template)
        .into_iter()
        .find(|s| s.begin == 0);
    for p in own.iter().flat_map(|s| s.params.iter().rev()) {
        let name = p.name.to_lowercase().replace('-', "");
        if [
            "archiefurl",
            "archiveurl",
            "archiefdatum",
            "archivedate",
            "dodeurl",
            "deadurl",
        ]
        .contains(&name.as_str())
        {
            template.replace_range(p.begin - 1..p.end, "");
        }
    }
    let template = template.as_str();
    // Only its own brackets: the last value can end with a template as well.
    let inside = template.strip_suffix("}}").unwrap_or(template).trim_end();
    // A multi-line template keeps its layout.
    let s = if template.contains('\n') { "\n" } else { " " };
    let slot = if template.contains('\n') { "\n" } else { "" };
    let archive = archive.replace('|', "%7C");
    format!("{inside}{s}|archiefurl={archive}{s}|archiefdatum={date}{s}|dodeurl=ja{slot}}}}}")
}

/// Ok(None) if there is no archived version, Err if the Internet Archive could not tell.
pub(crate) async fn archive(
    http: &reqwest::Client,
    url: &str,
    year: Option<&str>,
    infull: bool,
) -> Result<Option<(String, String)>, ()> {
    let base = if cfg!(debug_assertions) {
        std::env::var("WIKIMANITAS_ARCHIVE").ok()
    } else {
        None
    }
    .unwrap_or("https://archive.org/wayback/available".into());
    let mut q = vec![("url", url)];
    q.extend(year.map(|j| ("timestamp", j)));
    let r = http
        .get(base)
        .query(&q)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|_| ())?;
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
    let ts = s["timestamp"]
        .as_str()
        .filter(|t| t.len() >= 8 && t.is_ascii())?;
    if s["available"] != true || s["status"].as_str() != Some("200") {
        return None;
    }
    let d = chrono::NaiveDate::parse_from_str(&ts[..8], "%Y%m%d").ok()?;
    Some((
        s["url"].as_str().map(|u| {
            u.strip_prefix("http://")
                .map_or(u.to_string(), |rest| format!("https://{rest}"))
        })?,
        if infull { date_nl(d) } else { d.to_string() },
    ))
}

/// Whether there really is a page at an address the AI gave. If the site refuses or does not answer, an archived copy is the proof.
async fn exists(http: &reqwest::Client, url: &str, local: bool) -> bool {
    match source::condition(url, local).await {
        Ok(c) if c.for_sale => false,
        Ok(c) if (200..300).contains(&c.status) => !silently_gone(url, &c.to),
        // These say something about the visitor or the moment, not about the page.
        Ok(c) if !matches!(c.status, 401 | 403 | 405 | 406 | 408 | 429 | 500..=599) => false,
        _ => matches!(archive(http, url, None, false).await, Ok(Some(_))),
    }
}
/// The addresses for which the app found no page.
pub async fn missing(urls: Vec<String>, local: bool) -> Vec<String> {
    let Ok(http) = reqwest::Client::builder()
        .timeout(Duration::from_secs(25))
        .user_agent("WikiManitas link maintenance (nlwiki)")
        .build()
    else {
        return urls;
    };
    let slot = std::sync::Arc::new(tokio::sync::Semaphore::new(6));
    let mut tasks = tokio::task::JoinSet::new();
    for url in urls.iter().cloned() {
        let (http, slot) = (http.clone(), slot.clone());
        tasks.spawn(async move {
            let _p = slot.acquire_owned().await;
            exists(&http, &url, local).await.then_some(url)
        });
    }
    let mut found = std::collections::HashSet::new();
    while let Some(r) = tasks.join_next().await {
        found.extend(r.ok().flatten());
    }
    urls.into_iter().filter(|u| !found.contains(u)).collect()
}

/// What came out of checking one link.
enum Found {
    Good,
    /// Address and date of the archived version, and whether the link redirects silently.
    Repaired(String, String, bool),
    NoneArchive,
    NoAnswer,
    ForSale,
    Quiet,
}
async fn check(http: &reqwest::Client, l: &Sourcelink, local: bool) -> Found {
    static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(?:19|20)\d\d\b").unwrap());
    // Other errors can be temporary or block bots; we only report those.
    let (quiet, for_sale) = match source::condition(&l.url, local).await {
        Ok(c) if c.for_sale => (false, true),
        Ok(c) if matches!(c.status, 404 | 410) => (false, false),
        Ok(c) if c.status == 200 && silently_gone(&l.url, &c.to) => (true, false),
        Ok(_) => return Found::Good,
        Err(_) => return Found::Quiet,
    };
    let year = YEAR.find(&l.accessed).map(|m| m.as_str().to_string());
    // Same notation as the other date in the template; without an example the recommended YYYY-MM-DD.
    let infull = l.accessed.chars().any(char::is_alphabetic);
    if for_sale && year.is_none() {
        return Found::ForSale;
    }
    match archive(http, &l.url, year.as_deref(), infull).await {
        Ok(Some((_, d))) if for_sale && !from_then(&d, year.as_deref()) => Found::ForSale,
        Ok(None) if for_sale => Found::ForSale,
        Err(()) => Found::NoAnswer,
        Ok(Some((a, d))) => Found::Repaired(a, d, quiet),
        // Without an archive, a silent redirect is too uncertain to report as dead.
        Ok(None) if quiet => Found::Good,
        Ok(None) => Found::NoneArchive,
    }
}
/// The link `old` with the archived version `a` of date `d`.
fn archived(l: &Sourcelink, old: &str, a: &str, d: &str) -> String {
    let safe = a
        .replace('|', "%7C")
        .replace('[', "%5B")
        .replace(']', "%5D");
    match l.kind {
        Kind::Template => with_archive(old, a, d),
        Kind::Brackets => format!("[{safe}{}", &old[1 + l.url.len()..]),
        Kind::Address => format!("[{safe} {}]", l.url),
    }
}

/// Returns the new text, the number of repaired links and notes.
pub async fn repair(
    text: &str,
    templates: bool,
    plain: bool,
    local: bool,
) -> (String, usize, Vec<String>) {
    const MAX: usize = 60;
    let mut every = if templates { locate(text) } else { vec![] };
    if plain {
        every.extend(locate_plain(text));
    }
    every.sort_by_key(|l| l.begin);
    let mut notes = vec![];
    if every.len() > MAX {
        notes.push(format!(
            "Only the first {MAX} of {} links were checked.",
            every.len()
        ));
    }
    let Ok(http) = reqwest::Client::builder()
        .timeout(Duration::from_secs(25))
        .user_agent("WikiManitas link maintenance (nlwiki)")
        .build()
    else {
        return (
            text.into(),
            0,
            vec!["The link check could not start.".into()],
        );
    };
    let mut tasks = tokio::task::JoinSet::new();
    let slot = std::sync::Arc::new(tokio::sync::Semaphore::new(6));
    for l in every.into_iter().take(MAX) {
        let (http, slot) = (http.clone(), slot.clone());
        tasks.spawn(async move {
            let _p = slot.acquire_owned().await;
            let found = check(&http, &l, local).await;
            (l, found)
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
            Found::Repaired(a, d, quiet) => {
                let updated = archived(&l, &text[l.begin..l.end], &a, &d);
                out.replace_range(l.begin..l.end, &updated);
                n += 1;
                if quiet {
                    notes.push(format!("Redirects to a home or error page; check whether the source is really gone: {}", l.url));
                }
            }
            Found::NoneArchive => notes.push(format!("Dead, without an archived version: {}", l.url)),
            Found::NoAnswer => notes.push(format!("The Internet Archive did not respond. Try this link again later: {}", l.url)),
            Found::ForSale => notes.push(format!("The domain is for sale. Look for an archived version from before that yourself: {}", l.url)),
            Found::Quiet => notes.push(format!("Not responding, not changed: {}", l.url)),
            Found::Good => {}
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
        assert_eq!(
            (v[0].url.as_str(), v[0].accessed.as_str()),
            ("http://x.be/{{a|b}}", "3 mei 2009")
        );
        assert_eq!(
            with_archive("{{Citeer web|url=u|titel={{x|T}}}}", "https://w/1", "1 mei 2010"),
            "{{Citeer web|url=u|titel={{x|T}} |archiefurl=https://w/1 |archiefdatum=1 mei 2010 |dodeurl=ja}}"
        );
        assert_eq!(
            with_archive(
                "{{Citeer web\n| url = u\n| archiefurl =\n| dodeurl = nee\n| titel = T\n}}",
                "https://w/1",
                "1 mei 2010"
            ),
            "{{Citeer web\n| url = u\n| titel = T\n|archiefurl=https://w/1\n|archiefdatum=1 mei 2010\n|dodeurl=ja\n}}"
        );
        assert_eq!(
            with_archive("{{Citeer web|url=u}}", "https://w/1", "1 mei 2010"),
            "{{Citeer web|url=u |archiefurl=https://w/1 |archiefdatum=1 mei 2010 |dodeurl=ja}}"
        );
    }
    #[test]
    fn plain_links() {
        let v = locate_plain("[http://a.be/x Titel 2009] <ref name=\"b/1\"> http://b.be/y </ref> {{X|[http://c.be z]}} [[http://d.be]] http://e.be [https://web.archive.org/web/1/x y] <ref>Zie http://f.be</ref> <!-- [http://g.be] -->");
        assert_eq!(
            v.iter()
                .map(|l| (l.url.as_str(), l.kind))
                .collect::<Vec<_>>(),
            [
                ("http://a.be/x", Kind::Brackets),
                ("http://b.be/y", Kind::Address),
                ("http://d.be", Kind::Brackets)
            ]
        );
    }
    #[test]
    fn archive_out_of_order() {
        use serde_json::json;
        assert_eq!(
            snapshot(&json!({"archived_snapshots": {}}), false),
            Ok(None)
        );
        assert_eq!(
            snapshot(
                &json!({"archived_snapshots": {}, "error": {"code": "timeout"}}),
                false
            ),
            Err(())
        );
        assert_eq!(snapshot(&json!({"message": "busy"}), false), Err(()));
        let v = json!({"archived_snapshots": {"closest": {"available": true, "status": "200", "timestamp": "20090601120000", "url": "http://w/1"}}});
        assert_eq!(
            snapshot(&v, false),
            Ok(Some(("https://w/1".into(), "2009-06-01".into())))
        );
    }
    #[tokio::test]
    async fn finds_addresses_without_a_page() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let s = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", s.local_addr().unwrap());
        tokio::spawn(async move {
            while let Ok((mut c, _)) = s.accept().await {
                let mut b = [0; 2048];
                let n = c.read(&mut b).await.unwrap_or(0);
                let path = String::from_utf8_lossy(&b[..n])
                    .split(' ')
                    .nth(1)
                    .unwrap_or("")
                    .to_string();
                let head = match path.as_str() {
                    "/nieuws/echt" | "/" => "200 OK",
                    "/nieuws/weg" => "302 Found\r\nlocation: /",
                    _ => "404 Not Found",
                };
                let _ = c.write_all(format!("HTTP/1.1 {head}\r\ncontent-type: text/html\r\ncontent-length: 2\r\nconnection: close\r\n\r\nok").as_bytes()).await;
            }
        });
        let u = |p: &str| format!("{base}{p}");
        assert_eq!(
            missing(
                vec![u("/nieuws/echt"), u("/nieuws/verzonnen"), u("/nieuws/weg")],
                true
            )
            .await,
            [u("/nieuws/verzonnen"), u("/nieuws/weg")]
        );
    }
    #[test]
    fn version_from_then() {
        for (d, y, v) in [
            ("1 juni 2009", Some("2009"), true),
            ("2010-01-03", Some("2009"), true),
            ("2023-08-16", Some("2009"), false),
            ("2023-08-16", None, false),
        ] {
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
            ("http://a.be/nieuws/1", "https://www.a.be/", true),
            ("http://a.be/nieuws/1", "https://a.be/nl/", true),
            ("http://a.be/x?id=3", "https://a.be/404.html", true),
            ("http://a.be/", "https://www.a.be/", false),
            ("http://a.be/nl", "https://a.be/", false),
            ("http://a.be/nieuws/1", "https://a.be/nieuws/1-titel", false),
            ("http://a.be/x/404", "http://a.be/x/404", false),
            (
                "http://a.be/area-404-story",
                "https://a.be/area-404-story",
                false,
            ),
        ] {
            assert_eq!(silently_gone(a, b), v, "{a} {b}");
        }
    }
}
