//! Maintenance of dead links, in citation templates and outside them: check them and propose an archived version.
//! Which templates and parameters a wiki has for that is in `sources.rs`.
use crate::sources::{self, fold, Dead, Plain, Spelling, Style};
use crate::{customs, scan, source, templates, wikidate};
use jiff::civil::Date;
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::LazyLock;
use std::time::Duration;
use url::Url;

static PLAIN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[(https?://[^\s\[\]<>|{}]+)([ \t][^\[\]\n]*)?\]").unwrap());
static REFURL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(<ref\b[^>/]*(?:/[^>/]+)*>\s*)(https?://[^\s\[\]<>|{}]+)(\s*</ref\s*>)")
        .unwrap()
});

/// The beginning of any template with parameters.
static START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{\{\s*([^{}|\n<>\[\]]{2,60}?)\s*\|").unwrap());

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

/// Archives that the app does not use itself, but that articles link to.
const MORE_ARCHIVES: [&str; 8] = [
    "wayback.archive.org",
    "liveweb.archive.org",
    "wayback.archive-it.org",
    "archive.wikiwix.com",
    "arquivo.pt",
    "webarchive.loc.gov",
    "webarchive.nationalarchives.gov.uk",
    "perma.cc",
];
/// Where the addresses at a web archive stand, with the original address that is often in them.
pub fn archive_links(text: &str) -> Vec<Range<usize>> {
    lazy!(ADDRESS, r"(?i)(?:https?:)?//[^\s\[\]|<>{}]+");
    ADDRESS
        .find_iter(text)
        .filter(|x| {
            let whole = format!(
                "https:{}",
                &x.as_str()[x.as_str().find("//").unwrap_or(0)..]
            );
            is_archive(&whole)
                || Url::parse(&whole).is_ok_and(|u| {
                    u.host_str()
                        .is_some_and(|h| MORE_ARCHIVES.contains(&h.trim_start_matches("www.")))
                })
        })
        .map(|x| x.range())
        .collect()
}

#[derive(Clone)]
pub struct Sourcelink {
    pub begin: usize,
    pub end: usize,
    /// The link with the template that marks it as dead, if there is one.
    pub whole: Range<usize>,
    /// The kind of citation template.
    style: Option<&'static Style>,
    pub url: String,
    pub accessed: String,
    pub kind: Kind,
}
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Kind {
    /// A citation template, such as {{Citeer web}}
    Template,
    /// [https://... text]
    Brackets,
    /// A footnote with only an address
    Address,
}

/// The link at `at` together with a template that marks it as dead: {{Enlace roto|1=[link]}} or [link] {{dead link}}.
fn with_marker(
    text: &str,
    all: &[templates::Template],
    at: Range<usize>,
    url: &str,
) -> Range<usize> {
    let named =
        |s: &templates::Template| customs::DEAD_LINK.contains(&s.name.to_lowercase().as_str());
    let value = |p: &templates::Param| text[p.after_is.unwrap_or(p.begin)..p.end].trim();
    let around = all[..all.partition_point(|s| s.begin < at.start)]
        .iter()
        .rfind(|s| s.end >= at.end && named(s));
    if let Some(s) = around {
        let first = s.params.iter().find(|p| p.name == "1");
        if first
            .is_some_and(|p| p.begin <= at.start && p.end >= at.end && value(p).len() == at.len())
        {
            return s.begin..s.end;
        }
    }
    let rest = &text[at.end..];
    let next = at.end + rest.len() - rest.trim_start_matches([' ', '\u{a0}']).len();
    let behind = all
        .get(all.partition_point(|s| s.begin < next))
        .filter(|s| s.begin == next && named(s))
        // With an address of its own it can belong to another link.
        .filter(|s| s.params.iter().all(|p| p.name != "url" || value(p) == url));
    behind.map_or(at.clone(), |s| at.start..s.end)
}
/// Whether an archived version stands right behind a link.
fn archived_already(rest: &str) -> bool {
    lazy!(
        NEXT,
        r"^[\s(]{0,4}(?:\{\{\s*([^{}|\n]{2,40}?)\s*[|}]|\[(https?://[^\s\[\]]+))"
    );
    NEXT.captures(rest).is_some_and(|c| {
        c.get(1).is_some_and(|n| {
            customs::ARCHIVED_LINK.contains(&n.as_str().replace('_', " ").to_lowercase().as_str())
        }) || c.get(2).is_some_and(|u| is_archive(u.as_str()))
    })
}

/// Links outside templates: between square brackets, or as the only content of a footnote.
pub fn locate_plain(text: &str, host: &str) -> Vec<Sourcelink> {
    let m = scan::edit_mask(text, false);
    let all = templates::every(text);
    let dutch = customs::language(host) == "nl";
    let mut templates: Vec<Range<usize>> = vec![];
    // Only the outermost ones, so that they can be searched by position. {{Appendix}} and the like
    // hold ordinary text with sources, so they do not count, but the templates in them do.
    for s in &all {
        let name = s.name.replace('_', " ").to_lowercase();
        if customs::FOOTNOTE_LIST.contains(&name.as_str()) {
            continue;
        }
        if templates.last().is_none_or(|o| s.begin >= o.end) {
            templates.push(s.begin..s.end)
        }
    }
    let within = |at: usize| {
        templates
            .get(templates.partition_point(|s| s.end <= at))
            .is_some_and(|s| s.contains(&at))
    };
    let citation = |s: &templates::Template| {
        let name = s.name.replace('_', " ").to_lowercase();
        let mut styles = sources::styles(host).iter();
        styles.any(|x| x.templates.contains(&name.as_str()))
    };
    // Inside another template, such as an infobox, a link is ordinary text too if it is marked as dead,
    // or if it stands in a footnote of its own. Not in a citation template: that is repaired as a whole.
    let apart = |l: &Sourcelink| {
        let Some(outer) = templates.get(templates.partition_point(|s| s.end <= l.begin)) else {
            return true;
        };
        let around = all[all.partition_point(|s| s.begin < outer.start)
            ..all.partition_point(|s| s.begin < l.whole.start)]
            .iter()
            .filter(|s| s.end >= l.whole.end);
        let (mut inner, mut cited) = (outer.start, false);
        for s in around {
            inner = s.begin;
            cited |= citation(s);
        }
        let before = &text[inner..l.begin];
        let footnote = before
            .rfind("<ref")
            .is_some_and(|i| !before[i..].contains("</ref"));
        !cited && (l.whole != (l.begin..l.end) || footnote)
    };
    let mut v: Vec<Sourcelink> = PLAIN
        .captures_iter(text)
        .map(|c| {
            let g = c.get(0).unwrap();
            Sourcelink {
                begin: g.start(),
                end: g.end(),
                whole: g.range(),
                style: None,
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
                whole: g.range(),
                style: None,
                url: g.as_str().into(),
                accessed: String::new(),
                kind: Kind::Address,
            }
        }))
        .filter(|l| !m[l.begin] && !ARCHIVES.iter().any(|a| l.url.contains(a)))
        .filter_map(|mut l| {
            l.whole = with_marker(text, &all, l.begin..l.end, &l.url);
            let free = !within(l.begin)
                || (l.whole.start < l.begin && templates.contains(&l.whole))
                || apart(&l);
            // The Dutch Wikipedia puts the archive in place of the address.
            (free && (dutch || !archived_already(&text[l.end..]))).then_some(l)
        })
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
/// The words in a piece of an address: nokia-150 is "nokia" and "150".
fn words(s: &str) -> std::collections::HashSet<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !["html", "htm", "php", "asp", "aspx"].contains(w))
        .map(String::from)
        .collect()
}
/// Whether a redirect leads to a page about something else: most words from the end of the old address are not in the new one.
/// A page that only moved usually keeps them.
fn elsewhere(from: &str, to: &str) -> bool {
    let (Ok(a), Ok(b)) = (Url::parse(from), Url::parse(to)) else {
        return false;
    };
    let end = a.path().trim_end_matches('/').rsplit('/').next();
    let old = words(end.unwrap_or(""));
    let new = words(&format!("{} {}", b.path(), b.query().unwrap_or("")));
    // A page to log in or to accept cookies says nothing about the page behind it.
    let gate = [
        "login", "signin", "sso", "auth", "consent", "cookie", "cookies", "captcha",
    ];
    a.path() != b.path()
        && !old.is_empty()
        && !gate.iter().any(|w| new.contains(*w))
        && old.intersection(&new).count() * 2 <= old.len()
}
/// The same site, with or without a subdomain such as www. A service such as doi.org always leads to another one.
fn same_site(from: &str, to: &str) -> bool {
    let site = |u: &str| {
        let u = Url::parse(u).ok()?;
        let mut parts = u.host_str()?.rsplit('.');
        Some((parts.next()?.to_string(), parts.next()?.to_string()))
    };
    site(from).is_some_and(|a| Some(a) == site(to))
}
/// Pages to which two or more different links on a wiki page redirect, while they are about something else: the site has
/// taken away the pages themselves and sends everybody to a general page.
fn general_pages(visits: &[(&str, &str)]) -> std::collections::HashSet<String> {
    let mut from: HashMap<&str, std::collections::HashSet<String>> = HashMap::new();
    for (url, to) in visits.iter().filter(|(url, to)| elsewhere(url, to)) {
        let path = Url::parse(url).map_or(String::new(), |u| u.path().trim_matches('/').into());
        from.entry(to).or_default().insert(path);
    }
    from.into_iter()
        .filter(|(_, paths)| paths.len() > 1)
        .map(|(to, _)| to.into())
        .collect()
}
fn start_like(u: &Url) -> bool {
    ["nl", "en", "home", "index.html", "index.php"]
        .contains(&u.path().trim_matches('/').to_lowercase().as_str())
}

/// A domain that is for sale has often had other owners since. Only a version from around the access date is
/// certain enough; the newest one can be a parked page or a completely different site.
fn from_then(date: Date, year: Option<&str>) -> bool {
    let asked = year.and_then(|y| y.parse::<i32>().ok());
    asked.is_some_and(|y| (i32::from(date.year()) - y).abs() <= 1)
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

/// Another address in the same template, for which the archived version could be as well.
const PART: [&str; 7] = [
    "chapterurl",
    "contributionurl",
    "sectionurl",
    "entryurl",
    "capítulourl",
    "urlcapítulo",
    "ссылкачасть",
];

/// Citation templates with an address and without an archived version.
pub fn locate(text: &str, host: &str) -> Vec<Sourcelink> {
    let m = scan::edit_mask(text, false);
    let dutch = customs::language(host) == "nl";
    let all = templates::every(text);
    let known = |name: &str| {
        let name = name.replace('_', " ").to_lowercase();
        let mut styles = sources::styles(host).iter();
        styles.find(|s| s.templates.contains(&name.as_str()))
    };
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
    for c in START.captures_iter(text) {
        let g = c.get(0).unwrap();
        let Some(style) = known(&c[1]).filter(|_| !m[g.start()]) else {
            continue;
        };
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
                .find(|(k, w)| names.contains(&fold(k).as_str()) && !w.is_empty())
                .map(|x| x.1.clone())
        };
        let Some(url) = fetch(&[style.url]).filter(|u| u.starts_with("http")) else {
            continue;
        };
        let has_archive = style
            .spellings
            .iter()
            .any(|s| fetch(&[&fold(s.archive)]).is_some());
        if has_archive || fetch(style.archives).is_some() || is_archive(&url) {
            continue;
        }
        if !dutch && (fetch(&PART).is_some() || archived_already(&text[end..])) {
            continue;
        }
        let whole = with_marker(text, &all, g.start()..end, &url);
        out.push(Sourcelink {
            begin: g.start(),
            end,
            whole,
            style: Some(style),
            url,
            accessed: fetch(style.accessed).unwrap_or_default(),
            kind: Kind::Template,
        });
    }
    out
}

/// How often a text gives this parameter.
fn uses(text: &str, name: &str) -> usize {
    if name.is_empty() {
        return 0;
    }
    text.match_indices(name)
        .filter(|(i, _)| {
            text[..*i].trim_end().ends_with('|')
                && text[i + name.len()..].trim_start().starts_with('=')
        })
        .count()
}
/// The spelling that the article uses most, or else the first one.
fn spelling(text: &str, style: &'static Style) -> &'static Spelling {
    let mut best = (&style.spellings[0], 0);
    for s in style.spellings {
        let n = uses(text, s.archive) + uses(text, s.dead.name());
        if n > best.1 {
            best = (s, n);
        }
    }
    best.0
}

/// The template with an archived version of `d`. `page` is the whole article, `accessed` the example for the date.
pub fn with_archive(
    template: &str,
    archive: &str,
    d: Date,
    style: &'static Style,
    (page, host, accessed): (&str, &str, &str),
) -> String {
    let language = customs::language(host);
    let names = spelling(page, style);
    let words = |s: &str| {
        if style.iso {
            d.to_string()
        } else {
            wikidate::like(language, s, d)
        }
    };
    let dead = match names.dead {
        Dead::Word(n, _) if style.careful && uses(page, n) == 0 => None,
        Dead::Word(n, v) => Some((n, v.to_string())),
        Dead::Today(n) => {
            let today = crate::days::today();
            Some((n, wikidate::like(language, accessed, today)))
        }
        Dead::Nothing => None,
    };
    let old: Vec<String> = style
        .spellings
        .iter()
        .flat_map(|s| [fold(s.archive), fold(s.date), fold(s.dead.name())])
        .collect();
    // An empty archiefurl or a dodeurl=nee that is there already would make them double.
    let original = template;
    let mut template = template.to_string();
    let own = crate::templates::every(&template)
        .into_iter()
        .find(|s| s.begin == 0);
    for p in own.iter().flat_map(|s| s.params.iter().rev()) {
        let name = fold(&p.name);
        if !name.is_empty()
            && (old.contains(&name)
                || style.archives.contains(&name.as_str())
                || style.drop.contains(&name.as_str()))
        {
            template.replace_range(p.begin - 1..p.end, "");
        }
    }
    let template = template.as_str();
    // Only its own brackets: the last value can end with a template as well.
    let inside = template.strip_suffix("}}").unwrap_or(template).trim_end();
    // A multi-line template keeps its layout, and "|a=b|c=d" gets no spaces. The first one says little:
    // "{{Cite web |a=b|c=d" is common.
    let pipes: Vec<bool> = own
        .iter()
        .flat_map(|t| &t.params)
        .map(|p| original[..p.begin - 1].ends_with(char::is_whitespace))
        .collect();
    let rest = if pipes.len() > 1 {
        &pipes[1..]
    } else {
        &pipes[..]
    };
    let s = if template.contains('\n') {
        "\n"
    } else if rest.iter().filter(|x| **x).count() * 2 >= rest.len() {
        " "
    } else {
        ""
    };
    let slot = if template.contains('\n') { "\n" } else { "" };
    let archive = archive.replace('|', "%7C");
    let dead = dead.map_or(String::new(), |(n, v)| format!("{s}|{n}={v}"));
    let (url, date, day) = (names.archive, names.date, words(accessed));
    format!("{inside}{s}|{url}={archive}{s}|{date}={day}{dead}{slot}}}}}")
}

/// Ok(None) if there is no archived version, Err if the Internet Archive could not tell.
pub(crate) async fn archive(
    http: &reqwest::Client,
    url: &str,
    year: Option<&str>,
) -> Result<Option<(String, Date)>, ()> {
    let base = if cfg!(debug_assertions) {
        std::env::var("WIKIMANITAS_ARCHIVE").ok()
    } else {
        None
    }
    .unwrap_or("https://archive.org/wayback/available".into());
    let mut q = vec![("url", url)];
    q.extend(year.map(|j| ("timestamp", j)));
    // Together for all pages that are being checked.
    static ROOM: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(6);
    let _room = ROOM.acquire().await;
    let r = http
        .get(base)
        .query(&q)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|_| ())?;
    snapshot(&r.json().await.map_err(|_| ())?)
}
fn snapshot(v: &Value) -> Result<Option<(String, Date)>, ()> {
    // During a failure it also answers with an empty list and an error.
    if !v["archived_snapshots"].is_object() || !v["error"].is_null() {
        return Err(());
    }
    Ok(closest(&v["archived_snapshots"]["closest"]))
}
/// The Wayback Machine often gives the page with its default port: /web/2007/http://a.org:80/x. Without it, the link
/// leads to the same copy.
pub(crate) fn without_port(archive: &str) -> String {
    lazy!(
        PORT,
        r"(?i)^(https?://web\.archive\.org(?::80|:443)?/web/\d+(?:[a-z]{2}_)?/)(?:(http://[^/?#:@]+):80|(https://[^/?#:@]+):443)([/?#]|$)"
    );
    PORT.replace(archive, "$1$2$3$4").into_owned()
}
fn closest(s: &Value) -> Option<(String, Date)> {
    let ts = s["timestamp"]
        .as_str()
        .filter(|t| t.len() >= 8 && t.is_ascii())?;
    if s["available"] != true || s["status"].as_str() != Some("200") {
        return None;
    }
    let d = crate::days::stamp(ts)?;
    Some((
        s["url"].as_str().map(|u| {
            let u = without_port(u);
            u.strip_prefix("http://")
                .map_or(u.clone(), |rest| format!("https://{rest}"))
        })?,
        d,
    ))
}

/// Whether there really is a page at an address the AI gave. If the site refuses or does not answer, an archived copy is the proof.
async fn exists(http: &reqwest::Client, url: &str, local: bool) -> bool {
    match source::condition(url, local).await {
        Ok(c) if c.for_sale => false,
        Ok(c) if c.certificate => {
            matches!(archive(http, url, None).await, Ok(Some(_)))
        }
        Ok(c) if (200..300).contains(&c.status) => !silently_gone(url, &c.to),
        // These say something about the visitor or the moment, not about the page.
        Ok(c) if !matches!(c.status, 401 | 403 | 405 | 406 | 408 | 429 | 500..=599) => false,
        _ => matches!(archive(http, url, None).await, Ok(Some(_))),
    }
}
/// The addresses for which the app found no page.
pub async fn missing(urls: Vec<String>, local: bool) -> Vec<String> {
    let Ok(http) = reqwest::Client::builder()
        .timeout(Duration::from_secs(25))
        .user_agent("WikiManitas link maintenance")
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

/// The user looked at a link that is marked as dead while its site responds. If it works, the mark goes; if not, an
/// archived version from the time of the mark comes in its place. Gives the text, and what is left to check.
pub async fn settle(
    host: &str,
    text: &str,
    url: &str,
    works: bool,
) -> crate::Res<(String, Option<String>)> {
    let mut links = locate(text, host);
    links.extend(locate_plain(text, host));
    links.retain(|l| l.url == url && l.whole != (l.begin..l.end));
    links.sort_by_key(|l| std::cmp::Reverse(l.begin));
    let Some(first) = links.last() else {
        return Err("This link is not marked as dead any more.".into());
    };
    let mut out = text.to_string();
    if works {
        for l in &links {
            out.replace_range(l.whole.clone(), &text[l.begin..l.end]);
        }
        return Ok((out, None));
    }
    lazy!(YEAR, r"\b(?:19|20)\d\d");
    // What the site shows today can be something else, so the latest archived version may be wrong too.
    let mark = &text[first.end..first.whole.end.max(first.end)];
    let year = YEAR.find(&first.accessed).or_else(|| YEAR.find(mark));
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(25))
        .user_agent("WikiManitas link maintenance")
        .build()
        .map_err(|_| "The link check could not start.")?;
    match archive(&http, url, year.map(|y| y.as_str())).await {
        Err(()) => Err(format!(
            "The Internet Archive did not respond. Try this link again later: {url}"
        )
        .into()),
        Ok(None) => Err(format!("Dead, without an archived version: {url}").into()),
        Ok(Some((a, d))) => {
            for l in &links {
                out.replace_range(l.whole.clone(), &archived(l, text, host, &a, d));
            }
            let check = format!("Check whether the archived version shows the source: {a}");
            Ok((out, Some(check)))
        }
    }
}
/// For the edit summary, in the language of the wiki.
pub fn unmarked(language: &str) -> &'static str {
    match language {
        "nl" => "markering als dode link verwijderd, de link werkt",
        "de" => "Markierung als defekter Weblink entfernt, der Link funktioniert",
        "fr" => "marque de lien mort retirée, le lien fonctionne",
        "es" => "marca de enlace roto retirada, el enlace funciona",
        "it" => "rimosso l'avviso di collegamento interrotto, il collegamento funziona",
        "pt" => "marca de ligação inativa removida, a ligação funciona",
        "sv" => "markering som död länk borttagen, länken fungerar",
        "pl" => "usunięto oznaczenie martwego linku, link działa",
        "ru" => "убрана пометка о мёртвой ссылке, ссылка работает",
        "uk" => "прибрано позначку про мертве посилання, посилання працює",
        "vi" => "gỡ đánh dấu liên kết hỏng, liên kết hoạt động",
        "id" => "tanda pranala mati dihapus, pranala berfungsi",
        "zh" => "移除失效链接标记，链接可用",
        "ja" => "リンク切れの表示を除去、リンクは有効",
        "ar" => "إزالة وسم الوصلة المكسورة، الوصلة تعمل",
        "fa" => "حذف برچسب پیوند مرده، پیوند کار می‌کند",
        _ => "dead link mark removed, the link works",
    }
}

/// What the check of a page looked at, for a page on which nothing had to change.
#[derive(Default)]
pub struct Looked {
    checked: usize,
    /// Addresses where the site refused, or had an error of its own.
    refused: Vec<String>,
    /// Only links to this website were looked at.
    site: Option<String>,
}
impl Looked {
    pub fn says(&self) -> String {
        if let Some(site) = self.site.as_ref().filter(|_| self.checked == 0) {
            return format!("No link to {site} that the app can repair here.");
        }
        let (n, mut which) = (self.checked, self.refused.clone());
        which.sort();
        which.dedup();
        let which = which.join(", ");
        match (n, which.is_empty()) {
            (0, true) => "No links to check on this page.".into(),
            (0, false) => {
                format!("Not checked, because the site refused or had an error: {which}")
            }
            (_, true) => format!("{n} links checked, no dead links found."),
            (_, false) => format!("{n} links checked, no dead links found. Not checked, because the site refused or had an error: {which}"),
        }
    }
}

/// What came out of checking one link.
enum Found {
    Good,
    /// The site refuses or has an error, which can be temporary.
    Refused,
    /// The page is there, so a mark for a dead link is out of date.
    Works,
    /// Address and date of the archived version, and whether the link redirects silently.
    Repaired(String, Date, bool),
    NoneArchive,
    NoAnswer,
    ForSale,
    /// The site does not answer, which can be temporary; an archived version if there is one.
    Silent(Option<(String, Date)>),
    /// There are only archived versions from after this year.
    TooNew(i16),
}

/// A website that is gone, or that has another owner now. The user said so, so the app does not visit it.
#[derive(Clone, Debug, PartialEq)]
pub struct Gone {
    site: String,
    /// The last year that it was still good.
    until: Option<i16>,
}
impl Gone {
    pub fn of(site: &str, until: &str) -> Option<Self> {
        let s = site.trim().to_lowercase();
        let s = s.split_once("://").map_or(s.as_str(), |x| x.1);
        let s = s.split(['/', '?', '#', ':']).next().unwrap_or("");
        let s = s.trim_start_matches("*.");
        let s = s.strip_prefix("www.").unwrap_or(s).trim_matches('.');
        (!s.is_empty()).then(|| Self {
            site: s.into(),
            until: until.trim().parse().ok(),
        })
    }
    /// Is this address on the website, or on a part of it such as news.example.org?
    fn has(&self, url: &str) -> bool {
        Url::parse(url).is_ok_and(|u| {
            u.host_str().is_some_and(|h| {
                let rest = h.strip_suffix(self.site.as_str());
                rest.is_some_and(|x| x.is_empty() || x.ends_with('.'))
            })
        })
    }
    /// An archived version from the day of the visit if that is known, and never from after the last good year.
    async fn find(&self, http: &reqwest::Client, l: &Sourcelink) -> Found {
        lazy!(YEAR, r"\b(?:19|20)\d\d(?:\b|年)");
        let good = |y: i16| self.until.is_none_or(|u| y <= u);
        let accessed = YEAR
            .find(&l.accessed)
            .and_then(|m| m.as_str()[..4].parse::<i16>().ok())
            .filter(|y| good(*y));
        let mut moments: Vec<Option<String>> = vec![];
        moments.extend(accessed.map(|y| Some(y.to_string())));
        match self.until {
            // The archive gives the version that is closest, and that can be a later one. So also ask further back.
            Some(u) => {
                // The Wayback Machine begins in 1996; before that it does not answer in time.
                let years = [0, 2, 5].map(|n| u - n).into_iter();
                let asked = years.filter(|y| *y == u || *y >= 1996);
                moments.extend(asked.map(|y| Some(format!("{y}1231"))));
            }
            None if accessed.is_none() => moments.push(None),
            None => {}
        }
        let mut any = false;
        for m in moments {
            match archive(http, &l.url, m.as_deref()).await {
                Err(()) => return Found::NoAnswer,
                Ok(None) => {}
                Ok(Some((a, d))) if good(d.year()) => {
                    let sure =
                        self.until.is_some() || accessed.is_some_and(|y| (d.year() - y).abs() <= 1);
                    return Found::Repaired(a, d, !sure);
                }
                Ok(Some(_)) => any = true,
            }
        }
        match self.until {
            Some(u) if any => Found::TooNew(u),
            _ => Found::NoneArchive,
        }
    }
}
/// Whether the page of this link is gone, while the site sends you to another page. `general` comes from `general_pages`.
fn moved(l: &Sourcelink, to: &str, general: &std::collections::HashSet<String>) -> bool {
    // Somebody already found that a marked link is dead, so one redirect to something else is enough.
    let marked = l.whole != (l.begin..l.end);
    silently_gone(&l.url, to)
        || (elsewhere(&l.url, to) && (general.contains(to) || (marked && same_site(&l.url, to))))
}
async fn check(
    http: &reqwest::Client,
    l: &Sourcelink,
    visit: crate::Res<source::Condition>,
    general: &std::collections::HashSet<String>,
) -> Found {
    static YEAR: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(?:19|20)\d\d(?:\b|年)").unwrap());
    let certificate = visit.as_ref().is_ok_and(|c| c.certificate);
    let year = YEAR.find(&l.accessed).map(|m| m.as_str()[..4].to_string());
    // Other errors can be temporary or block bots, so they say nothing about the page.
    let (quiet, for_sale) = match visit {
        Ok(c) if c.for_sale => (false, true),
        Ok(c) if matches!(c.status, 404 | 410) => (false, false),
        Ok(c) if c.status == 200 && moved(l, &c.to, general) => (true, false),
        Ok(c) if c.status == 200 && certificate => (false, false),
        Ok(c) if c.status == 200 => return Found::Works,
        Ok(_) => return Found::Refused,
        Err(_) => return silent(archive(http, &l.url, year.as_deref()).await),
    };
    if for_sale && year.is_none() {
        return Found::ForSale;
    }
    match archive(http, &l.url, year.as_deref()).await {
        Ok(Some((_, d))) if for_sale && !from_then(d, year.as_deref()) => Found::ForSale,
        Ok(None) if for_sale => Found::ForSale,
        Err(()) => Found::NoAnswer,
        Ok(Some((a, d))) => Found::Repaired(a, d, quiet),
        // Without an archive, a silent redirect is too uncertain to report as dead.
        Ok(None) if quiet && !certificate => Found::Good,
        Ok(None) => Found::NoneArchive,
    }
}
/// What to do with a link that gives no answer at all, given what the archive has.
fn silent(archive: Result<Option<(String, Date)>, ()>) -> Found {
    archive.map_or(Found::NoAnswer, Found::Silent)
}
/// The moment of an archived version, from its address.
fn stamp(archive: &str) -> Option<&str> {
    lazy!(STAMP, r"^https?://web\.archive\.org/web/(\d{14})");
    STAMP.captures(archive).map(|c| c.get(1).unwrap().as_str())
}
/// A link outside a template with the archive template of the wiki. None if the wiki replaces the address.
fn with_template(l: &Sourcelink, page: &str, host: &str, safe: &str, d: Date) -> Option<String> {
    let old = &page[l.begin..l.end];
    let language = customs::language(host);
    match (sources::plain(host), stamp(safe)) {
        (Plain::Webarchive, _) => {
            let day = match language {
                "zh" | "id" => d.to_string(),
                "en" if page.to_lowercase().contains("{{use mdy dates") => wikidate::american(d),
                _ => wikidate::full(language, d),
            };
            Some(format!("{old} {{{{Webarchive|url={safe} |date={day}}}}}"))
        }
        (Plain::Wayback, Some(s)) => {
            let url = l.url.replace('|', "%7C");
            Some(format!("{old} {{{{Wayback|url={url} |date={s}}}}}"))
        }
        (Plain::Webarchiv, Some(s)) => {
            let url = l.url.replace('|', "%7C");
            let text = match l.kind {
                Kind::Brackets => l.accessed.trim(),
                _ => "",
            };
            // A | in the text would begin a new parameter, except inside a template of its own.
            let text = match text {
                "" => url.clone(),
                t if t.contains("{{") => t.into(),
                t => t.replace('|', "{{!}}"),
            };
            Some(format!(
                "{{{{Webarchiv |url={url} |wayback={s} |text={text}}}}}"
            ))
        }
        _ => None,
    }
}
/// The link `l` in `page` with the archived version `a` of date `d`.
fn archived(l: &Sourcelink, page: &str, host: &str, a: &str, d: Date) -> String {
    let old = &page[l.begin..l.end];
    let safe = a
        .replace('|', "%7C")
        .replace('[', "%5B")
        .replace(']', "%5D");
    if let Some(style) = l.style {
        return with_archive(old, a, d, style, (page, host, &l.accessed));
    }
    if let Some(new) = with_template(l, page, host, &safe, d) {
        return new;
    }
    match l.kind {
        Kind::Template => old.into(),
        Kind::Brackets => format!("[{safe}{}", &old[1 + l.url.len()..]),
        Kind::Address => format!("[{safe} {}]", l.url),
    }
}

/// A dead link that has an archived version.
pub(crate) struct Deadlink {
    /// The page with only this link repaired.
    pub text: String,
    /// Where the link was.
    pub at: usize,
    pub url: String,
    pub archive: String,
}
/// The first link that is certainly gone and has an archived version. `left` is how many links may still be visited.
pub(crate) async fn first_dead(
    host: &str,
    text: &str,
    local: bool,
    left: &mut usize,
) -> Option<Deadlink> {
    const PER_PAGE: usize = 12;
    let mut every = locate(text, host);
    every.extend(locate_plain(text, host));
    every.sort_by_key(|l| l.begin);
    every.truncate(PER_PAGE.min(*left));
    *left -= every.len();
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(25))
        .user_agent("WikiManitas link maintenance")
        .build()
        .ok()?;
    let mut tasks = tokio::task::JoinSet::new();
    for l in every {
        tasks.spawn(async move {
            let visit = source::condition(&l.url, local).await;
            // Whoever has no experience needs a clear case: a page that says itself that it is gone.
            let gone =
                visit.is_ok_and(|c| !c.for_sale && !c.certificate && matches!(c.status, 404 | 410));
            gone.then_some(l)
        });
    }
    let mut dead = vec![];
    while let Some(r) = tasks.join_next().await {
        dead.extend(r.ok().flatten());
    }
    dead.sort_by_key(|l| l.begin);
    for l in dead {
        let gone = source::Condition {
            status: 404,
            to: l.url.clone(),
            for_sale: false,
            certificate: false,
        };
        if let Found::Repaired(a, d, _) = check(&http, &l, Ok(gone), &Default::default()).await {
            let mut out = text.to_string();
            out.replace_range(l.whole.clone(), &archived(&l, text, host, &a, d));
            return Some(Deadlink {
                text: out,
                at: l.begin,
                url: l.url,
                archive: a,
            });
        }
    }
    None
}

type Visit = crate::Res<source::Condition>;
/// What is there now at each link. `known`: the website is gone, so what responds there says nothing.
async fn visit(
    links: Vec<Sourcelink>,
    slot: &std::sync::Arc<tokio::sync::Semaphore>,
    known: bool,
    local: bool,
) -> Vec<(Sourcelink, Visit)> {
    if known {
        return links.into_iter().map(|l| (l, Err("".into()))).collect();
    }
    let mut tasks = tokio::task::JoinSet::new();
    for l in links {
        let slot = slot.clone();
        tasks.spawn(async move {
            let _p = slot.acquire_owned().await;
            let visit = source::condition(&l.url, local).await;
            (l, visit)
        });
    }
    let mut visits = vec![];
    while let Some(r) = tasks.join_next().await {
        visits.extend(r.ok());
    }
    visits
}

/// What to check at a repaired link. With a note it is never published by itself: the site may work without https, or soon again.
fn doubt(url: &str, archive: &str, gone: bool, certificate: bool, quiet: bool) -> Option<String> {
    if gone {
        // Without a year, this can be a version from after the website was gone.
        return quiet
            .then(|| format!("Check whether the archived version shows the source: {archive}"));
    }
    let what = if certificate {
        "The certificate of this site is not valid"
    } else if quiet {
        "Redirects to a general or error page"
    } else {
        return None;
    };
    Some(format!(
        "{what}; check whether the source is really gone: {url}"
    ))
}

/// Returns the new text, the number of repaired links and notes. `host` is the wiki; empty is the Dutch Wikipedia.
pub async fn repair(
    host: &str,
    text: &str,
    templates: bool,
    plain: bool,
    gone: Option<&Gone>,
    local: bool,
) -> (String, usize, Vec<String>, Looked) {
    const MAX: usize = 60;
    let mut links = links_to_check(host, text, templates, plain, gone);
    let mut notes = vec![];
    if links.len() > MAX {
        notes.push(format!(
            "Only the first {MAX} of {} links were checked.",
            links.len()
        ));
        links.truncate(MAX);
    }
    let Ok(http) = reqwest::Client::builder()
        .timeout(Duration::from_secs(25))
        .user_agent("WikiManitas link maintenance")
        .build()
    else {
        return (
            text.into(),
            0,
            vec!["The link check could not start.".into()],
            Looked::default(),
        );
    };
    let mut checked = check_all(&http, links, gone, local).await;
    // From back to front, so that the places in front stay right.
    checked.sort_by_key(|x| std::cmp::Reverse(x.link.begin));
    let mut repairs = Repairs {
        host,
        text,
        gone: gone.is_some(),
        out: text.to_string(),
        repaired: 0,
        notes,
        looked: Looked {
            site: gone.map(|g| g.site.clone()),
            ..Default::default()
        },
    };
    for x in checked {
        repairs.add(x);
    }
    (repairs.out, repairs.repaired, repairs.notes, repairs.looked)
}

fn links_to_check(
    host: &str,
    text: &str,
    templates: bool,
    plain: bool,
    gone: Option<&Gone>,
) -> Vec<Sourcelink> {
    let mut links = if templates {
        locate(text, host)
    } else {
        vec![]
    };
    if plain {
        links.extend(locate_plain(text, host));
    }
    links.sort_by_key(|l| l.begin);
    if let Some(g) = gone {
        links.retain(|l| g.has(&l.url));
    }
    links
}

/// A link, and what came of looking at it.
struct Checked {
    link: Sourcelink,
    found: Found,
    /// The certificate of the site is not valid.
    certificate: bool,
}

/// Visits the links and looks for archived versions, a few at the same time. In no particular order.
async fn check_all(
    http: &reqwest::Client,
    links: Vec<Sourcelink>,
    gone: Option<&Gone>,
    local: bool,
) -> Vec<Checked> {
    let slot = std::sync::Arc::new(tokio::sync::Semaphore::new(6));
    let visits = visit(links, &slot, gone.is_some(), local).await;
    let ends: Vec<_> = visits
        .iter()
        .filter_map(|(l, v)| Some((l.url.as_str(), v.as_ref().ok()?)))
        .filter(|(_, c)| c.status == 200)
        .map(|(url, c)| (url, c.to.as_str()))
        .collect();
    let general = std::sync::Arc::new(general_pages(&ends));
    let mut tasks = tokio::task::JoinSet::new();
    for (link, visit) in visits {
        let (http, slot, general) = (http.clone(), slot.clone(), general.clone());
        let gone = gone.cloned();
        tasks.spawn(async move {
            let _p = slot.acquire_owned().await;
            let certificate = visit.as_ref().is_ok_and(|c| c.certificate);
            let found = match &gone {
                Some(g) => g.find(&http, &link).await,
                None => check(&http, &link, visit, &general).await,
            };
            Checked {
                link,
                found,
                certificate,
            }
        });
    }
    let mut ready = vec![];
    while let Some(r) = tasks.join_next().await {
        ready.extend(r.ok());
    }
    ready
}

/// What `repair` has so far.
struct Repairs<'a> {
    host: &'a str,
    /// The page as it was.
    text: &'a str,
    /// Only links to one website that is gone.
    gone: bool,
    out: String,
    repaired: usize,
    notes: Vec<String>,
    looked: Looked,
}

impl Repairs<'_> {
    /// Repairs one link if that is possible, and notes what the user should know about it.
    fn add(&mut self, x: Checked) {
        let (link, url) = (&x.link, &x.link.url);
        if matches!(x.found, Found::Refused) {
            self.looked.refused.push(url.clone());
            return;
        }
        self.looked.checked += 1;
        let note = match x.found {
            Found::Repaired(archive, date, quiet) => {
                self.put_archive(link, &archive, date);
                doubt(url, &archive, self.gone, x.certificate, quiet)
            }
            // Never published by itself: the site may be back tomorrow.
            Found::Silent(Some((archive, date))) => {
                self.put_archive(link, &archive, date);
                Some(format!("This site does not respond; check whether the source is really gone: {url}"))
            }
            Found::Silent(None) => Some(format!("Not responding, and there is no archived version: {url}")),
            Found::NoneArchive if x.certificate => Some(format!("The certificate of this site is not valid, and there is no archived version: {url}")),
            Found::NoneArchive => Some(format!("Dead, without an archived version: {url}")),
            Found::TooNew(year) => Some(format!("No archived version from {year} or before: {url}")),
            Found::NoAnswer => Some(format!("The Internet Archive did not respond. Try this link again later: {url}")),
            Found::ForSale => Some(format!("The domain is for sale. Look for an archived version from before that yourself: {url}")),
            Found::Works if link.whole != (link.begin..link.end) => Some(format!("Marked as dead, but it responds. Check it, and remove the mark if it works: {url}")),
            Found::Works | Found::Good | Found::Refused => None,
        };
        self.notes.extend(note);
    }

    fn put_archive(&mut self, link: &Sourcelink, archive: &str, date: Date) {
        let new = archived(link, self.text, self.host, archive, date);
        self.out.replace_range(link.whole.clone(), &new);
        self.repaired += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_and_fills_on() {
        let t = "a<ref>{{Citeer web |url=http://x.be/{{a|b}} |titel=[[A|B]] |bezochtdatum=3 mei 2009}}</ref> {{Citeer web|url=http://y.be|archiefurl=http://z}} <nowiki>{{Citeer web|url=http://n.be}}</nowiki> {{Citeer web|url=http://open";
        let v = locate(t, "");
        assert_eq!(v.len(), 1);
        assert_eq!(
            (v[0].url.as_str(), v[0].accessed.as_str()),
            ("http://x.be/{{a|b}}", "3 mei 2009")
        );
        let fill = |t: &str| {
            let d = crate::days::of(2010, 5, 1).unwrap();
            let style = &sources::styles("")[0];
            with_archive(t, "https://w/1", d, style, (t, "", "3 mei 2009"))
        };
        assert_eq!(
            fill("{{Citeer web|url=u|titel={{x|T}}}}"),
            "{{Citeer web|url=u|titel={{x|T}}|archiefurl=https://w/1|archiefdatum=1 mei 2010|dodeurl=ja}}"
        );
        assert_eq!(
            fill("{{Citeer web\n| url = u\n| archiefurl =\n| dodeurl = nee\n| titel = T\n}}"),
            "{{Citeer web\n| url = u\n| titel = T\n|archiefurl=https://w/1\n|archiefdatum=1 mei 2010\n|dodeurl=ja\n}}"
        );
        assert_eq!(
            fill("{{Citeer web|url=u}}"),
            "{{Citeer web|url=u|archiefurl=https://w/1|archiefdatum=1 mei 2010|dodeurl=ja}}"
        );
        // Not from the space in front of the first one, unless it is the only one.
        assert_eq!(
            fill("{{Citeer web |url=u|titel=T}}"),
            "{{Citeer web |url=u|titel=T|archiefurl=https://w/1|archiefdatum=1 mei 2010|dodeurl=ja}}"
        );
        assert_eq!(
            fill("{{Citeer web |url=u}}"),
            "{{Citeer web |url=u |archiefurl=https://w/1 |archiefdatum=1 mei 2010 |dodeurl=ja}}"
        );
    }
    /// The first link of a page repaired, as `repair` does it.
    fn first(host: &str, t: &str) -> String {
        let a = "https://web.archive.org/web/20100503120000/http://a.be/x";
        let d = crate::days::of(2010, 5, 3).unwrap();
        let mut all = locate(t, host);
        all.extend(locate_plain(t, host));
        let Some(l) = all.first() else {
            return "(nothing)".into();
        };
        let mut out = t.to_string();
        out.replace_range(l.whole.clone(), &archived(l, t, host, a, d));
        out.replace(a, "A")
    }
    /// Every link of real articles, as if all of them were dead. `CORPUS` and `WIKI` as in `robust.rs`.
    #[test]
    #[ignore = "needs a file with articles"]
    fn corpus_links() {
        let file = std::env::var("CORPUS").expect("CORPUS");
        let host = std::env::var("WIKI").map_or(String::new(), |w| format!("{w}.wikipedia.org"));
        let all: Vec<(String, String)> =
            serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        let a = "https://web.archive.org/web/20100503120000/http://a.be/x";
        let d = crate::days::of(2010, 5, 3).unwrap();
        let (mut n, mut bad) = (0, 0);
        for (title, t) in &all {
            let mut links = locate(t, &host);
            links.extend(locate_plain(t, &host));
            links.sort_by_key(|l| std::cmp::Reverse(l.begin));
            let mut out = t.clone();
            for l in &links {
                let new = archived(l, t, &host, a, d);
                n += 1;
                if n % 40 == 1 {
                    println!("  -{}\n  +{new}", &t[l.whole.clone()]);
                }
                if let Some(s) = templates::every(&new).first().filter(|_| l.style.is_some()) {
                    let mut seen = std::collections::HashSet::new();
                    let twice = |p: &&templates::Param| {
                        !seen.insert(fold(&p.name)) && !t[l.begin..l.end].contains("||")
                    };
                    if let Some(p) = s.params.iter().find(twice) {
                        bad += 1;
                        println!("TWICE {}\t{title}\t{new}", p.name);
                    }
                }
                out.replace_range(l.whole.clone(), &new);
            }
            let left = locate(&out, &host).len() + locate_plain(&out, &host).len();
            if left > 0 {
                bad += 1;
                println!("LEFT {left}\t{title}");
            }
        }
        println!("{bad} bad, {n} links in {} articles", all.len());
    }
    /// The templates come from articles of each wiki, made shorter.
    #[test]
    fn citation_templates_of_every_wiki() {
        let today = wikidate::full("fr", crate::days::today());
        for (w, t, new) in [
            ("en", "{{cite web|url=http://a.be/x|title=T|access-date=July 3, 2023|url-status=live}}",
                "{{cite web|url=http://a.be/x|title=T|access-date=July 3, 2023|archive-url=A|archive-date=May 3, 2010|url-status=dead}}"),
            ("en", "{{Cite news|url=http://a.be/x}} {{cite web|url=http://b.be|archiveurl=http://c.be|archivedate=1 May 2010}}",
                "{{Cite news|url=http://a.be/x|archiveurl=A|archivedate=2010-05-03|url-status=dead}} {{cite web|url=http://b.be|archiveurl=http://c.be|archivedate=1 May 2010}}"),
            ("de", "{{Internetquelle |url=http://a.be/x |titel=T |abruf=2011-09-14}}",
                "{{Internetquelle |url=http://a.be/x |titel=T |abruf=2011-09-14 |archiv-url=A |archiv-datum=2010-05-03 |offline=ja}}"),
            ("fr", "{{Lien web |titre=T |url=http://a.be/x |consulté le=3 mars 2016}}",
                &format!("{{{{Lien web |titre=T |url=http://a.be/x |consulté le=3 mars 2016 |archive-url=A |archive-date=3 mai 2010 |brisé le={today}}}}}")),
            ("es", "{{Enlace roto|1={{Cita web|url=http://a.be/x |título=T |fechaacceso=21 de septiembre de 2010}} |2=http://a.be/x |bot=InternetArchiveBot }}.",
                "{{Cita web|url=http://a.be/x |título=T |fechaacceso=21 de septiembre de 2010 |urlarchivo=A |fechaarchivo=3 de mayo de 2010 |deadurl=yes}}."),
            ("it", "{{Cita web|url=http://a.be/x|titolo=T|accesso=8 dicembre 2012|urlmorto=no}}",
                "{{Cita web|url=http://a.be/x|titolo=T|accesso=8 dicembre 2012|urlarchivio=A|dataarchivio=3 maggio 2010|urlmorto=sì}}"),
            ("pt", "{{citar web|url=http://a.be/x|titulo=T|acessodata=9 de outubro de 2026}}{{Ligação inativa|1={{subst:DATA}} }}",
                "{{citar web|url=http://a.be/x|titulo=T|acessodata=9 de outubro de 2026|arquivourl=A|arquivodata=3 de maio de 2010|urlmorta=sim}}"),
            ("pt", "{{citar web|url=http://a.be/x|titulo=T|wayb=20100101000000}}", "(nothing)"),
            ("pl", "{{Cytuj | url = http://a.be/x | tytuł = T | data dostępu = 11 października 2026}}",
                "{{Cytuj | url = http://a.be/x | tytuł = T | data dostępu = 11 października 2026 |archiwum=A |zarchiwizowano=3 maja 2010}}"),
            ("sv", "{{webbref |url= http://a.be/x |titel= T |hämtdatum= 24 september 2012 |arkivurl= |arkivdatum= }}",
                "{{webbref |url= http://a.be/x |titel= T |hämtdatum= 24 september 2012 |arkivurl=A |arkivdatum=3 maj 2010}}"),
            ("ru", "{{cite web|url=http://a.be/x|title=T|access-date=2016-01-29|lang=en}} {{Недоступная ссылка|date=2020-01|bot=InternetArchiveBot }}",
                "{{cite web|url=http://a.be/x|title=T|access-date=2016-01-29|lang=en|archive-url=A|archive-date=2010-05-03|url-status=dead}}"),
            ("ru", "{{книга|автор=И|заглавие=Т|ссылка=http://a.be/x}}",
                "{{книга|автор=И|заглавие=Т|ссылка=http://a.be/x|archive-url=A|archive-date=2010-05-03}}"),
            ("ja", "{{Cite web |url=http://a.be/x |title=T |accessdate=2017年10月2日}}",
                "{{Cite web |url=http://a.be/x |title=T |accessdate=2017年10月2日 |archive-url=A |archive-date=2010年5月3日 |url-status=dead}}"),
            ("zh", "{{Cite web|title=T|url=http://a.be/x|accessdate=2021-09-15|dead-url=no}}",
                "{{Cite web|title=T|url=http://a.be/x|accessdate=2021-09-15|archive-url=A|archive-date=2010-05-03|dead-url=yes}}"),
            ("ar", "{{استشهاد ويب|مسار=http://a.be/x|عنوان=ت|تاريخ الوصول=3 سبتمبر 2019}}",
                "{{استشهاد ويب|مسار=http://a.be/x|عنوان=ت|تاريخ الوصول=3 سبتمبر 2019|مسار أرشيف=A|تاريخ أرشيف=3 مايو 2010|حالة المسار=dead}}"),
            ("id", "{{cite web|url=http://a.be/x|title=T|accessdate=12 Mei 2025}}",
                "{{cite web|url=http://a.be/x|title=T|accessdate=12 Mei 2025|archive-url=A|archive-date=3 Mei 2010|url-status=dead}}"),
            // A wiki the app does not know: only English names, and no status that the page does not use itself.
            ("fi", "{{Cite web|url=http://a.be/x|title=T}}",
                "{{Cite web|url=http://a.be/x|title=T|archive-url=A|archive-date=2010-05-03}}"),
            ("fi", "{{Verkkoviite|osoite=http://a.be/x}}", "(nothing)"),
            ("en", "{{cite book|url=http://a.be/x|chapter-url=http://b.be|title=T}}", "(nothing)"),
        ] {
            assert_eq!(first(&format!("{w}.wikipedia.org"), t), new, "{w}");
        }
    }
    #[test]
    fn archive_templates_of_every_wiki() {
        for (w, t, new) in [
            ("nl", "[http://a.be/x T] {{dode link}}", "[A T]"),
            ("nl", "<ref>[http://a.be/x T] {{Dode link|datum=mei 2016}}</ref> {{dode link}}", "<ref>[A T]</ref> {{dode link}}"),
            ("nl", "<ref>{{Citeer web|url=http://a.be/x|titel=T}} {{Dode link}}</ref>", "<ref>{{Citeer web|url=http://a.be/x|titel=T|archiefurl=A|archiefdatum=2010-05-03|dodeurl=ja}}</ref>"),
            ("nl", "{{Appendix|1= Bron|2=\n*Zie [[B]]: [http://a.be/x T, p. 183.]{{dode link|datum=augustus 2017 |bot=InternetArchiveBot }}\n{{References}}\n}}", "{{Appendix|1= Bron|2=\n*Zie [[B]]: [A T, p. 183.]\n{{References}}\n}}"),
            ("nl", "{{Appendix|2=* {{Citeer web|url=http://a.be/x|titel=T}}}}", "{{Appendix|2=* {{Citeer web|url=http://a.be/x|titel=T|archiefurl=A|archiefdatum=2010-05-03|dodeurl=ja}}}}"),
            ("nl", "{{Infobox X|a=1<ref>[http://a.be/x T]</ref>|b=2}}", "{{Infobox X|a=1<ref>[A T]</ref>|b=2}}"),
            ("nl", "{{Infobox X|site=[http://a.be/x T] {{dode link}}}}", "{{Infobox X|site=[A T]}}"),
            ("nl", "{{Infobox X|site=[http://a.be/x T]}}", "(nothing)"),
            ("nl", "{{Citeer web|titel=[http://a.be/x T] {{dode link}}}}", "(nothing)"),
            ("en", "* [http://a.be/x T]{{dead link|date=May 2016}}", "* [http://a.be/x T] {{Webarchive|url=A |date=3 May 2010}}"),
            ("en", "{{Use mdy dates|date=May 2016}} [http://a.be/x T]", "{{Use mdy dates|date=May 2016}} [http://a.be/x T] {{Webarchive|url=A |date=May 3, 2010}}"),
            ("en", "[http://a.be/x T] {{Webarchive|url=https://web.archive.org/web/1/x |date=1 May 2010}}", "(nothing)"),
            ("de", "<ref>[http://a.be/x ''T'' in: B]</ref>", "<ref>{{Webarchiv |url=http://a.be/x |wayback=20100503120000 |text=''T'' in: B}}</ref>"),
            ("de", "[http://a.be/x T] ([https://web.archive.org/web/2010/http://a.be/x Memento])", "(nothing)"),
            ("fr", "[http://a.be/x T]", "[A T]"),
            ("es", "{{Enlace roto|1=[http://a.be/x T] |2=http://a.be/x |bot=B }}", "[http://a.be/x T] {{Wayback|url=http://a.be/x |date=20100503120000}}"),
            ("it", "[http://a.be/x T]", "[http://a.be/x T] {{Webarchive|url=A |date=3 maggio 2010}}"),
            ("pt", "[http://a.be/x T]", "[http://a.be/x T] {{Webarchive|url=A |date=3 de maio de 2010}}"),
            ("pl", "[http://a.be/x T]", "[A T]"),
            ("sv", "[http://a.be/x T] {{Död länk|datum=2026-06 |bot=B }}", "[http://a.be/x T] {{Wayback|url=http://a.be/x |date=20100503120000}}"),
            ("ru", "<ref>http://a.be/x</ref>", "<ref>http://a.be/x {{Wayback|url=http://a.be/x |date=20100503120000}}</ref>"),
            ("ja", "[http://a.be/x T]", "[http://a.be/x T] {{Webarchive|url=A |date=2010年5月3日}}"),
            ("zh", "[http://a.be/x T]", "[http://a.be/x T] {{Webarchive|url=A |date=2010-05-03}}"),
            ("ar", "[http://a.be/x T]", "[http://a.be/x T] {{Webarchive|url=A |date=3 مايو 2010}}"),
            ("id", "[http://a.be/x T]", "[http://a.be/x T] {{Webarchive|url=A |date=2010-05-03}}"),
            ("fi", "[http://a.be/x T]", "[A T]"),
        ] {
            assert_eq!(first(&format!("{w}.wikipedia.org"), t), new, "{w}");
        }
    }
    /// Checks the links of a real article, given as a file: `ARTICLE`.
    #[tokio::test]
    #[ignore = "needs a file with an article, and the internet"]
    async fn real_article() {
        let t = std::fs::read_to_string(std::env::var("ARTICLE").expect("ARTICLE")).unwrap();
        let (new, n, notes, looked) = repair("nl.wikipedia.org", &t, true, true, None, false).await;
        println!(
            "{n} repaired, changed: {}, {notes:#?}, {}",
            new != t,
            looked.says()
        );
    }
    #[test]
    fn plain_links() {
        let v = locate_plain("[http://a.be/x Titel 2009] <ref name=\"b/1\"> http://b.be/y </ref> {{X|[http://c.be z]}} [[http://d.be]] http://e.be [https://web.archive.org/web/1/x y] <ref>Zie http://f.be</ref> <!-- [http://g.be] -->", "");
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
        assert_eq!(snapshot(&json!({"archived_snapshots": {}})), Ok(None));
        assert_eq!(
            snapshot(&json!({"archived_snapshots": {}, "error": {"code": "timeout"}})),
            Err(())
        );
        assert_eq!(snapshot(&json!({"message": "busy"})), Err(()));
        let v = json!({"archived_snapshots": {"closest": {"available": true, "status": "200", "timestamp": "20090601120000", "url": "http://w/1"}}});
        assert_eq!(
            snapshot(&v),
            Ok(Some((
                "https://w/1".into(),
                crate::days::of(2009, 6, 1).unwrap()
            )))
        );
    }
    #[test]
    fn archive_without_default_port() {
        use serde_json::json;
        let at = |u: &str| format!("https://web.archive.org/web/20070507122149/{u}");
        for (given, expected) in [
            ("http://www.a.nl:80/x?Id=149", "http://www.a.nl/x?Id=149"),
            ("http://a.nl:80", "http://a.nl"),
            ("https://a.nl:443/x", "https://a.nl/x"),
            // Another port is another site, and the rest of the address stays as it is.
            ("http://a.nl:8080/x", "http://a.nl:8080/x"),
            ("https://a.nl:80/x", "https://a.nl:80/x"),
            (
                "http://a.nl/x?u=http://b.nl:80/",
                "http://a.nl/x?u=http://b.nl:80/",
            ),
        ] {
            assert_eq!(without_port(&at(given)), at(expected));
        }
        let v = json!({"available": true, "status": "200", "timestamp": "20070507122149", "url": "http://web.archive.org/web/20070507122149/http://www.a.nl:80/x"});
        assert_eq!(closest(&v).unwrap().0, at("http://www.a.nl/x"));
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
    #[tokio::test]
    async fn says_what_was_checked() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let s = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", s.local_addr().unwrap());
        tokio::spawn(async move {
            while let Ok((mut c, _)) = s.accept().await {
                let mut b = [0; 2048];
                let n = c.read(&mut b).await.unwrap_or(0);
                let head = if String::from_utf8_lossy(&b[..n]).contains(" /closed") {
                    "403 Forbidden"
                } else {
                    "200 OK"
                };
                let _ = c.write_all(format!("HTTP/1.1 {head}\r\ncontent-type: text/html\r\ncontent-length: 2\r\nconnection: close\r\n\r\nok").as_bytes()).await;
            }
        });
        let link = |p: &str| format!("* [{base}{p} Title]\n");
        let no = "Not checked, because the site refused or had an error:";
        for (t, says) in [
            (
                "Text [https://web.archive.org/web/2010/http://a.be A]".to_string(),
                "No links to check on this page.".to_string(),
            ),
            (
                link("/a") + &link("/b"),
                "2 links checked, no dead links found.".into(),
            ),
            (link("/closed"), format!("{no} {base}/closed")),
            (
                link("/a") + &link("/closed"),
                format!("1 links checked, no dead links found. {no} {base}/closed"),
            ),
        ] {
            let (new, n, notes, looked) = repair("", &t, true, true, None, true).await;
            assert_eq!((new, n, notes.len()), (t, 0, 0));
            assert_eq!(looked.says(), says);
        }
    }
    #[test]
    fn a_site_that_does_not_answer() {
        let v = (
            "https://w/1".to_string(),
            crate::days::of(2009, 6, 1).unwrap(),
        );
        assert!(matches!(silent(Ok(Some(v.clone()))), Found::Silent(Some(x)) if x == v));
        assert!(matches!(silent(Ok(None)), Found::Silent(None)));
        // The archive is out of order, or the computer has no internet: that says nothing.
        assert!(matches!(silent(Err(())), Found::NoAnswer));
    }
    #[test]
    fn version_from_then() {
        for (d, y, v) in [
            ("2009-06-01", Some("2009"), true),
            ("2010-01-03", Some("2009"), true),
            ("2023-08-16", Some("2009"), false),
            ("2023-08-16", None, false),
        ] {
            assert_eq!(from_then(d.parse().unwrap(), y), v, "{d} {y:?}");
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
        let (text, n, notes, _) = repair("", &t, true, true, None, true).await;
        assert_eq!((text, n), (t, 0));
        assert_eq!(notes, [format!("The domain is for sale. Look for an archived version from before that yourself: {url}")]);
    }
    #[test]
    fn a_website_that_is_gone() {
        for typed in ["marchdb.net", "http://www.MarchDB.net/", "*.marchdb.net"] {
            let g = Gone::of(typed, " 2012 ").unwrap();
            assert_eq!((g.site.as_str(), g.until), ("marchdb.net", Some(2012)));
            assert!(g.has("http://marchdb.net/x") && g.has("https://www.marchdb.net:80"));
            assert!(
                !g.has("http://notmarchdb.net/") && !g.has("http://a.org/?u=http://marchdb.net")
            );
        }
        assert_eq!(Gone::of(" ", "2012"), None);
        assert_eq!(Gone::of("a.org", "").unwrap().until, None);
    }
    /// The archive of this test gives one version for each moment that is asked for.
    #[tokio::test]
    #[ignore = "asks the real Internet Archive"]
    async fn live_gone() {
        let t = "* [http://marchdb.net/composers/show/23/ Sam Rydberg] [http://example.org/ x]";
        for until in ["2012", ""] {
            let g = Gone::of("marchdb.net", until);
            let (new, n, notes, _) =
                repair("nl.wikipedia.org", t, true, true, g.as_ref(), false).await;
            println!("{n} {new} {notes:?}");
            assert!(n == 1 && new.contains("/web/2006") && new.contains("[http://example.org/ x]"));
            assert_eq!(notes.is_empty(), !until.is_empty());
        }
        let g = Gone::of("marchdb.net", "1999");
        let (new, _, notes, _) = repair("nl.wikipedia.org", t, true, true, g.as_ref(), false).await;
        assert!(
            new == t && notes[0].starts_with("No archived version from 1999"),
            "{notes:?}"
        );
    }
    /// Series 30+ on the Dutch Wikipedia: every phone led to the same page about licences.
    #[test]
    fn redirect_to_a_general_page() {
        let to = "https://www.nokia.com/support/licensed-products/";
        let phone = |n: &str| format!("https://www.nokia.com/phones/nl_nl/nokia-{n}");
        let (a, b) = (phone("150"), phone("150-2016"));
        assert!(elsewhere(&a, to) && same_site(&a, to));
        assert!(general_pages(&[(&a, to), (&b, to)]).contains(to));
        // One link, or the same one twice, proves nothing.
        assert!(general_pages(&[(&a, to), (&a, to)]).is_empty());
        for (a, b, v) in [
            ("http://a.be/nieuws/1", "https://a.be/nieuws/1-titel", false),
            (
                "http://a.be/oud/nokia-150.html",
                "https://a.be/phones/nokia-150",
                false,
            ),
            (
                "http://a.be/phones/nokia-150",
                "https://a.be/phones/nokia",
                true,
            ),
            ("http://a.be/phones/nokia-150", "https://a.be/phones", true),
            (
                "http://a.be/artikel/tram",
                "https://a.be/login?next=x",
                false,
            ),
            ("http://a.be/", "https://a.be/nl/welkom", false),
        ] {
            assert_eq!(elsewhere(a, b), v, "{a} {b}");
        }
        assert!(!same_site(
            "https://doi.org/10.1/x",
            "https://www.uitgever.nl/y"
        ));
    }
    #[tokio::test]
    async fn a_mark_goes_when_you_say_that_the_link_works() {
        let link = "[http://a.be/x Titel]";
        let page = |mark: &str| {
            format!("* {link}{mark}\n* [http://b.be/y Ander] {{{{dode link|datum=2020}}}}")
        };
        let text = page(" {{dode link|datum=oktober 2017 |bot=InternetArchiveBot }}");
        let host = "nl.wikipedia.org";
        let r = settle(host, &text, "http://a.be/x", true).await;
        assert_eq!(r, Ok((page(""), None)));
        assert!(settle(host, &page(""), "http://a.be/x", true)
            .await
            .is_err());
    }
    #[test]
    fn a_mark_stays_when_the_link_leads_to_something_else() {
        let on = |t: &str| locate_plain(t, "nl.wikipedia.org").remove(0);
        let link = "* [https://www.nokia.com/phones/nl_nl/nokia-150 T]";
        let marked = on(&format!("{link} {{{{dode link|datum=2020}}}}"));
        let to = "https://www.nokia.com/support/licensed-products/";
        let none = Default::default();
        assert!(moved(&marked, to, &none));
        assert!(!moved(
            &marked,
            "https://www.nokia.com/nl/nokia-150/",
            &none
        ));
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
