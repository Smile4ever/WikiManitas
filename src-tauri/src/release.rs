//! The day a version came out, from the page of its maker. An item on Wikidata often names the repository on GitHub.
//! Otherwise the article on Tweakers links to the source. Tweakers first asks visitors for a privacy choice, and that is
//! up to the user: the app opens the article in a hidden window, only shows that when there is a choice to make, and only
//! reads the links once the user is let in.
use crate::days;
use crate::{progress::report, source, state::AppState, versions, Res};
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::atomic::Ordering::SeqCst;
use tauri::{AppHandle, State};
use url::Url;

/// Tweakers seldom writes about a version that is older than this. An older day is that of something else.
const DAYS: i64 = 60;
/// Pages to look at for one version.
const PAGES: usize = 3;

lazy!(TAG, r"\d[\w.+-]*$");
lazy!(REPO, r"^/([\w.-]+)/([\w.-]+?)(?:\.git)?(?:/|$)");
lazy!(
    DATE,
    r"(?i)\b(?:(\d{4})-(\d{2})-(\d{2})|(\d{1,2})(?:st|nd|rd|th)?\.? (\p{L}{3,9})\.?,? (\d{4})|(\p{L}{3,9})\.? (\d{1,2})(?:st|nd|rd|th)?,? (\d{4}))\b"
);
lazy!(
    PUBLISHED,
    r#"(?i)(?:property="article:published_time"[^>]*content|content|"datePublished"\s*:\s*|<time[^>]*datetime)=?"(\d{4}-\d{2}-\d{2})[^"]*""#
);
lazy!(
    FILE,
    r"(?i)\.(?:exe|msi|zip|7z|rar|dmg|pkg|iso|img|apk|deb|rpm|appimage|gz|xz|bz2|zst|jar|pdf|png|jpe?g)$"
);
lazy!(
    ELSEWHERE,
    r"(?i)(?:^|\.)(?:tweakers\.net|tweakimg\.net|dpgmedia\.(?:nl|net)|facebook\.com|twitter\.com|x\.com|linkedin\.com|reddit\.com|whatsapp\.com|youtube\.com|youtu\.be|instagram\.com|bsky\.app|wikipedia\.org|wikidata\.org)$"
);
lazy!(NEWS, r"(?i)release|change|news|blog|history|what");

/// What to look up: an article of the list.
#[derive(Deserialize, Clone, Debug)]
pub struct Ask {
    article: String,
    /// When Tweakers wrote it. The release was not later.
    written: String,
    version: String,
    repo: String,
}
/// The page of the maker, with the day if it was found there.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Release {
    pub(crate) day: String,
    pub(crate) url: String,
    pub(crate) title: String,
}
#[derive(Deserialize, Clone, Debug)]
struct Link {
    url: String,
    text: String,
}

/// Owner and name of a repository on GitHub.
pub(crate) fn repo(url: &str) -> Option<(String, String)> {
    let u = Url::parse(url).ok()?;
    if !matches!(u.host_str(), Some("github.com" | "www.github.com")) {
        return None;
    }
    let c = REPO.captures(u.path())?;
    // These are pages of GitHub itself.
    (!["sponsors", "orgs", "topics", "features"].contains(&&c[1]))
        .then(|| (c[1].to_string(), c[2].to_string()))
}
/// The release of this version in the answer of GitHub. A tag is often "v5.3.2" or "release-5.3.2".
fn in_releases(all: &Value, version: &str) -> Option<Release> {
    let own = versions::numbers(version);
    let t = |v: &Value| v.as_str().unwrap_or("").to_string();
    all.as_array()?
        .iter()
        .filter(|r| r["draft"] != true && r["prerelease"] != true)
        .find(|r| {
            let tag = t(&r["tag_name"]).replace('_', ".");
            TAG.find(&tag)
                .is_some_and(|m| versions::numbers(m.as_str()) == own)
                || versions::numbers(&tag) == own
        })
        .map(|r| Release {
            day: t(&r["published_at"]).chars().take(10).collect(),
            url: t(&r["html_url"]),
            title: Some(t(&r["name"]))
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| t(&r["tag_name"])),
        })
}
pub(crate) async fn on_github(url: &str, version: &str) -> Option<Release> {
    let (owner, name) = repo(url)?;
    // The screen tests have a GitHub of their own.
    let test = versions::local()
        .then(|| std::env::var("WIKIMANITAS_GITHUB").ok())
        .flatten();
    let base = test.as_deref().unwrap_or("https://api.github.com");
    let address = format!("{base}/repos/{owner}/{name}/releases?per_page=40");
    let text = source::fetch(&address, test.is_some()).await.ok()?;
    in_releases(&serde_json::from_str(&text).ok()?, version)
}

fn month(s: &str) -> Option<u32> {
    const MONTHS: [&[&str]; 12] = [
        &["jan"],
        &["feb"],
        &["mar", "maart", "mrt"],
        &["apr"],
        &["may", "mei"],
        &["jun"],
        &["jul"],
        &["aug"],
        &["sep"],
        &["oct", "okt"],
        &["nov"],
        &["dec"],
    ];
    let s = s.to_lowercase();
    let n = MONTHS
        .iter()
        .position(|m| m.iter().any(|b| s.starts_with(b)))?;
    u32::try_from(n + 1).ok()
}
/// The dates in a text, with their places. 12/05/2026 can mean two days, so that is not one.
fn dates(text: &str) -> Vec<(usize, Date)> {
    DATE.captures_iter(text)
        .filter_map(|c| {
            let n = |i: usize| c.get(i).and_then(|m| m.as_str().parse::<u32>().ok());
            let (y, m, d) = if c.get(1).is_some() {
                (n(1)?, n(2)?, n(3)?)
            } else if c.get(4).is_some() {
                (n(6)?, month(&c[5])?, n(4)?)
            } else {
                (n(9)?, month(&c[7])?, n(8)?)
            };
            let day = crate::days::of(i32::try_from(y).ok()?, m, d)?;
            Some((c.get(0)?.start(), day))
        })
        .collect()
}
/// The places of exactly this version: 5.3.2 is not in 5.3.21, nor in 15.3.2.
fn places(text: &str, version: &str) -> Vec<usize> {
    let part = |c: char| c.is_ascii_digit();
    text.match_indices(version)
        .filter(|(i, _)| {
            let before = text[..*i].trim_end_matches('.');
            let after = &text[i + version.len()..];
            let next = after.strip_prefix('.').unwrap_or(after);
            !before.ends_with(part) && !next.starts_with(part)
        })
        .map(|(i, _)| i)
        .collect()
}
/// The day that belongs to a version on the page of the maker. Only a day shortly before the article counts.
fn on_page(html: &str, version: &str, written: Date) -> Option<Date> {
    const NEAR: usize = 250;
    let fits = |d: &Date| (0..=DAYS).contains(&days::between(*d, written));
    let (title, text) = source::readable(html);
    let near = places(&text, version);
    let all: Vec<_> = dates(&text).into_iter().filter(|(_, d)| fits(d)).collect();
    let close = near
        .iter()
        .flat_map(|p| all.iter().map(move |(i, d)| (i.abs_diff(*p), *d)))
        .filter(|(far, _)| *far <= NEAR)
        .min_by_key(|(far, _)| *far)
        .map(|(_, d)| d);
    // A page about this version alone, such as an article on a blog, has the day in its head.
    close.or_else(|| {
        if places(&title, version).is_empty() {
            return None;
        }
        PUBLISHED
            .captures_iter(html)
            .filter_map(|c| days::read(&c[1]))
            .find(fits)
    })
}

/// The links of an article that can be its source, the best first.
fn candidates(links: &[Link], version: &str) -> Vec<Link> {
    let mut out: Vec<(u8, Link)> = vec![];
    for l in links {
        let Ok(u) = Url::parse(&l.url) else { continue };
        let host = u.host_str().unwrap_or("");
        if !matches!(u.scheme(), "http" | "https")
            || ELSEWHERE.is_match(host)
            || FILE.is_match(u.path())
            || out.iter().any(|(_, o)| o.url == l.url)
        {
            continue;
        }
        let written = [".", "-", "_", ""].iter().any(|s| {
            let v = version.replace('.', s);
            v.len() > 2 && !places(u.path(), &v).is_empty()
        });
        let rank = match (repo(&l.url).is_some(), written) {
            (true, true) => 0,
            (true, false) => 1,
            (false, true) => 2,
            _ if NEWS.is_match(u.path()) || NEWS.is_match(&l.text) => 3,
            _ => 4,
        };
        out.push((rank, l.clone()));
    }
    // The order on the page stays for equal ones: the source stands above the reactions.
    out.sort_by_key(|(rank, _)| *rank);
    out.into_iter().map(|(_, l)| l).collect()
}
async fn from_links(links: &[Link], version: &str, written: Date) -> Option<Release> {
    let all = candidates(links, version);
    let mut best = None;
    for l in all.iter().take(PAGES) {
        if let Some(r) = on_github(&l.url, version).await {
            return Some(r);
        }
        let Ok(html) = source::fetch(&l.url, false).await else {
            continue;
        };
        let (title, text) = source::readable(&html);
        let known = !places(&title, version).is_empty() || !places(&text, version).is_empty();
        let day = on_page(&html, version, written);
        let r = Release {
            day: day.map_or(String::new(), |d| d.to_string()),
            url: l.url.clone(),
            title,
        };
        if day.is_some() {
            return Some(r);
        }
        // Without a day it is still a page where you can look, if it is about this version.
        if known && best.is_none() {
            best = Some(r);
        }
    }
    best
}

#[cfg(desktop)]
mod window {
    use super::Link;
    use crate::{versions::SITE, websearch, Res};
    use std::time::{Duration, Instant};
    use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
    use url::Url;

    const WINDOW: &str = "article";
    /// An article that is not there after this time may be waiting for something you have to do.
    const HIDDEN: Duration = Duration::from_secs(15);
    /// On its way to an article, Tweakers may pass the site for the privacy choice without asking anything.
    const PASSING: Duration = Duration::from_secs(3);

    /// Tweakers, and the site of its publisher where you make your privacy choice.
    pub(super) fn is_ours(u: &Url) -> bool {
        lazy!(
            HOST,
            r"^(?:[a-z0-9-]+\.)*(?:tweakers\.net|dpgmedia\.(?:nl|net))$"
        );
        u.as_str() == "about:blank"
            || (u.scheme() == "https" && u.host_str().is_some_and(|h| HOST.is_match(h)))
    }
    pub(super) fn close(app: &AppHandle) {
        if let Some(w) = app.get_webview_window(WINDOW) {
            let _ = w.close();
        }
    }
    /// The links in one article, once it is open. `None`: it did not open in time, or you closed the window.
    /// With `ask`, the window appears when the article does not open without you.
    pub(super) async fn links(
        app: &AppHandle,
        article: &str,
        patience: Duration,
        ask: bool,
        stopped: impl Fn() -> bool,
    ) -> Res<Option<Vec<Link>>> {
        let u = Url::parse(article).map_err(|_| "This is not a web address.")?;
        let Some(number) = u
            .path()
            .strip_prefix("/downloads/")
            .filter(|_| article.starts_with(SITE))
            .and_then(|p| p.split('/').next())
            .filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        else {
            return Err("This is not a web address.".into());
        };
        // Nothing until this article itself is there: before that you may be asked for your privacy choice.
        let read = format!(
            "(() => {{ if (location.hostname !== 'tweakers.net' || !location.pathname.startsWith('/downloads/{number}/') || document.readyState === 'loading') return null; \
             return [...(document.querySelector('main') ?? document.body).querySelectorAll('a[href]')].map((a) => ({{ url: String(a.href), text: a.textContent.trim().slice(0, 100) }})); }})()"
        );
        if let Some(w) = app.get_webview_window(WINDOW) {
            w.navigate(u).map_err(|e| e.to_string())?;
        } else {
            // This window is not in capabilities, so the website cannot run commands of the app.
            WebviewWindowBuilder::new(app, WINDOW, WebviewUrl::External(u))
                .title("tweakers.net")
                .inner_size(1000.0, 760.0)
                .zoom_hotkeys_enabled(cfg!(windows))
                .visible(false)
                .on_navigation(is_ours)
                .build()
                .map_err(|e| e.to_string())?;
        }
        let begin = Instant::now();
        while begin.elapsed() < patience && !stopped() {
            tokio::time::sleep(Duration::from_millis(700)).await;
            let Some(w) = app.get_webview_window(WINDOW) else {
                return Ok(None);
            };
            // While a page is changing it may not answer.
            let answer = websearch::ask(&w, &read, Duration::from_secs(5)).await;
            let list = answer.and_then(|j| serde_json::from_str::<Option<Vec<Link>>>(&j).ok());
            if let Some(l) = list.flatten() {
                let _ = w.hide();
                return Ok(Some(l));
            }
            let choice = w
                .url()
                .is_ok_and(|u| u.host_str().is_some_and(|h| h != "tweakers.net"));
            let since = begin.elapsed();
            if ask
                && (since > HIDDEN || (choice && since > PASSING))
                && !w.is_visible().unwrap_or(true)
            {
                let _ = w.show();
                let _ = w.set_focus();
            }
        }
        Ok(None)
    }
    pub(super) fn is_open(app: &AppHandle) -> bool {
        app.get_webview_window(WINDOW).is_some()
    }
}

/// Looks up the days for a list of articles. In the answer, `null` means that nothing was found.
#[tauri::command]
pub async fn versions_released(
    app: AppHandle,
    state: State<'_, AppState>,
    asks: Vec<Ask>,
) -> Res<Vec<Option<Release>>> {
    let _busy = state.start()?;
    let mut out = vec![None; asks.len()];
    let tell = |n| {
        report(&app, "Looking up the days of release".into(), n, asks.len());
    };
    for (i, a) in asks.iter().enumerate() {
        tell(i);
        if state.stop.load(SeqCst) {
            break;
        }
        out[i] = on_github(&a.repo, &a.version).await;
    }
    #[cfg(desktop)]
    let mut wrong = None;
    // The screen tests have no Tweakers.
    #[cfg(desktop)]
    if !versions::local() {
        use std::time::Duration;
        // A hidden window must not keep the app open after you closed it.
        let stopped = || state.stop.load(SeqCst) || crate::window::labels().is_empty();
        // The first time you may have to make a choice.
        let mut patience = Duration::from_secs(180);
        for (i, a) in asks.iter().enumerate() {
            if out[i].is_some() {
                continue;
            }
            tell(i);
            let Some(written) = days::read(&a.written) else {
                continue;
            };
            let first = patience.as_secs() > 30;
            let links = match window::links(&app, &a.article, patience, first, stopped).await {
                Ok(l) => l,
                Err(e) => {
                    wrong = Some(e);
                    break;
                }
            };
            if let Some(l) = links {
                patience = Duration::from_secs(30);
                out[i] = from_links(&l, &a.version, written).await;
            } else if stopped() || !window::is_open(&app) || first {
                break;
            }
        }
        window::close(&app);
        if crate::window::labels().is_empty() {
            return Ok(out);
        }
    }
    // Also after "Stop" or a closed window: then the app does not begin again by itself.
    for (a, r) in asks.iter().zip(&out) {
        versions::change(&state.db(), &a.article, |row| {
            row.tried();
            if let Some(r) = r {
                row.found(r.clone());
            }
        })?;
    }
    #[cfg(desktop)]
    if let Some(e) = wrong {
        return Err(e);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn d(s: &str) -> Date {
        s.parse().unwrap()
    }
    fn page(title: &str, body: &str) -> String {
        format!("<html><head><title>{title}</title></head><body><p>{body}</p></body></html>")
    }

    #[test]
    fn repositories() {
        let r = |s| repo(s).map(|(a, b)| format!("{a}/{b}"));
        for s in [
            "https://github.com/a/b.c",
            "https://github.com/a/b.c.git",
            "https://github.com/a/b.c/releases/tag/v1",
        ] {
            assert_eq!(r(s).as_deref(), Some("a/b.c"), "{s}");
        }
        for s in [
            "",
            "https://github.com/a",
            "https://gitlab.com/a/b",
            "https://github.com/sponsors/a",
        ] {
            assert_eq!(r(s), None, "{s}");
        }
    }
    #[test]
    fn releases_on_github() {
        let all = json!([
            {"tag_name": "v5.4.0", "prerelease": true, "published_at": "2026-12-27T10:00:00Z"},
            {"tag_name": "release-5.3.21", "published_at": "2026-12-26T10:00:00Z"},
            {"tag_name": "photos-v5.3.2", "name": "", "html_url": "https://github.com/a/b/releases/tag/x", "published_at": "2026-12-25T06:26:46Z"},
        ]);
        let r = in_releases(&all, "5.3.2").unwrap();
        assert_eq!(
            (r.day.as_str(), r.title.as_str()),
            ("2026-12-25", "photos-v5.3.2")
        );
        assert!(in_releases(&all, "5.4").is_none() && in_releases(&json!({}), "1").is_none());
    }
    #[test]
    fn days_on_the_page_of_the_maker() {
        let w = d("2026-12-28");
        for (body, day) in [
            (
                "Version 5.3.2 (2026-12-26) and version 5.3.1 (2026-11-30)",
                Some("2026-12-26"),
            ),
            ("December 24th, 2026: 5.3.2 is out", Some("2026-12-24")),
            ("5.3.2, released on 23 dec. 2026", Some("2026-12-23")),
            // Another version, a day long ago, a day after the article, and a day that can be read in two ways.
            ("Version 5.3.21 (2026-12-26)", None),
            ("Version 5.3.2 (2025-12-26)", None),
            ("Version 5.3.2 (2026-12-30)", None),
            ("Version 5.3.2 (12/05/2026)", None),
        ] {
            assert_eq!(
                on_page(&page("Changes", body), "5.3.2", w),
                day.map(d),
                "{body}"
            );
        }
        let blog = page("Kali Linux 2026.4 Release", "New tools.").replace(
            "</head>",
            r#"<meta property="article:published_time" content="2026-12-22T00:00:00Z"></head>"#,
        );
        assert_eq!(on_page(&blog, "2026.4", w), Some(d("2026-12-22")));
        assert_eq!(on_page(&blog, "2026.3", w), None);
    }
    #[test]
    fn the_source_goes_first() {
        let links: Vec<Link> = [
            ("https://tweakers.net/downloads/", "Downloads"),
            ("https://www.facebook.com/sharer", "Share"),
            ("https://example.org/", "Example"),
            ("https://example.org/setup.exe", "Download"),
            ("https://example.org/changelog", "Changelog"),
            ("https://example.org/blog/tool-5-3-2-released", "Tool"),
            ("https://github.com/a/tool/releases/tag/v5.3.2", "GitHub"),
        ]
        .map(|(u, t)| Link {
            url: u.into(),
            text: t.into(),
        })
        .to_vec();
        let c: Vec<String> = candidates(&links, "5.3.2")
            .into_iter()
            .map(|l| l.url)
            .collect();
        assert_eq!(
            c,
            [
                "https://github.com/a/tool/releases/tag/v5.3.2",
                "https://example.org/blog/tool-5-3-2-released",
                "https://example.org/changelog",
                "https://example.org/"
            ]
        );
    }
    #[cfg(desktop)]
    #[test]
    fn only_tweakers_in_the_window() {
        let ok = |s: &str| window::is_ours(&Url::parse(s).unwrap());
        assert!(
            ok("https://tweakers.net/downloads/1/a.html")
                && ok("https://myprivacy.dpgmedia.nl/consent")
        );
        assert!(!ok("https://tweakers.net.example.org/") && !ok("http://tweakers.net/"));
    }
    /// Asks the real sites, and changes nothing: `cargo test --lib released_live -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "uses the network"]
    async fn released_live() {
        let link = |u: &str| {
            [Link {
                url: u.into(),
                text: String::new(),
            }]
        };
        for (u, v) in [
            ("https://github.com/MichaIng/DietPi", "10.10"),
            ("https://github.com/ente-io/ente", "1.3.73"),
            ("https://github.com/qbittorrent/qBittorrent", "5.3.2"),
            (
                "https://www.kali.org/blog/kali-linux-2026-4-release/",
                "2026.4",
            ),
            ("https://dietpi.com/docs/releases/v10_10/", "10.10"),
            ("https://www.system-rescue.org/Changes-x86/", "13.04"),
        ] {
            println!(
                "{u} {v}: {:?}",
                from_links(&link(u), v, d("2026-12-28")).await
            );
        }
    }
}
