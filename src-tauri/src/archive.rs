//! The tool `archive_url` for the AI: finds an archived copy of a source, or has the Wayback Machine make one.
//! An archive address only ever comes from an answer of the Internet Archive.
use crate::{links, source};
use regex::Regex;
use serde_json::{json, Value};
use std::sync::LazyLock;
use std::time::Duration;
use url::{Host, Url};

pub const TOOL: &str = "archive_url";
/// Per question, so that one instruction cannot use up your daily captures.
pub const MAX_CALLS: usize = 10;
pub const TOO_MANY: &str = "The limit of 10 archive links per question has been reached. Tell the editor which sources are left.";
/// How long to wait for one capture.
pub const PATIENCE: Duration = Duration::from_secs(180);
/// First argument with which the app starts as a tool for Claude Code, without a window.
pub const ARGUMENT: &str = "--archive-tool";
const TOO_BUSY: &str =
    "The Internet Archive gets too many requests from you right now. Try again later.";
const NOT_REACHED: &str = "The Internet Archive did not respond. Try again later.";

#[derive(Debug, PartialEq)]
pub struct Archived {
    pub url: String,
    /// Day of the capture, YYYY-MM-DD.
    pub date: String,
    pub existing: bool,
}
impl Archived {
    pub fn answer(&self) -> String {
        json!({"archive_url": self.url, "archive_date": self.date, "existing_copy": self.existing})
            .to_string()
    }
}

pub fn description() -> &'static str {
    "Gives the address and date of an archived version of a web page in the Wayback Machine. Looks for an existing copy first; without one it publicly saves the page now and waits for the capture, which can take minutes. Gives an error when there is no archived version."
}
pub fn input_schema() -> Value {
    json!({"type": "object", "properties": {"url": {"type": "string", "description": "The full original address of the source, starting with http"}}, "required": ["url"]})
}

fn base(variable: &str, real: &str) -> String {
    if cfg!(debug_assertions) {
        std::env::var(variable).ok()
    } else {
        None
    }
    .unwrap_or_else(|| real.into())
}

/// The AI chooses the address, so only ordinary public ones.
fn address(url: &str, local: bool) -> Result<String, String> {
    let mut u = Url::parse(url.trim()).map_err(|_| "Invalid URL")?;
    let public = match u.host() {
        Some(Host::Domain(d)) => d.trim_end_matches('.').contains('.') && !d.ends_with(".local"),
        Some(Host::Ipv4(a)) => source::public_ip(a.into()),
        Some(Host::Ipv6(a)) => source::public_ip(a.into()),
        None => false,
    };
    if !matches!(u.scheme(), "http" | "https")
        || !(public || local)
        || !u.username().is_empty()
        || u.password().is_some()
    {
        return Err("This is not a public web address.".into());
    }
    if links::is_archive(u.as_str()) {
        return Err("This address is already an archived version.".into());
    }
    u.set_fragment(None);
    Ok(u.into())
}

/// Characters that would break a link or template in wikitext.
fn for_wikitext(url: &str) -> String {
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
    .fold(url.into(), |u: String, (c, s)| u.replace(*c, s))
}

/// Finds an archived version, or saves the page and waits until that is finished.
pub async fn find_or_save(url: &str) -> Result<Archived, String> {
    let local = cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some();
    let url = address(url, local)?;
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .user_agent("WikiManitas archive links")
        .build()
        .map_err(|e| e.to_string())?;
    match links::archive(&http, &url, None).await {
        Ok(Some((u, date))) => {
            return Ok(Archived {
                url: for_wikitext(&u),
                date: date.to_string(),
                existing: true,
            })
        }
        Ok(None) => {}
        // Not knowing is different from there being none.
        Err(()) => return Err(NOT_REACHED.into()),
    }
    let service = base("WIKIMANITAS_SAVE", "https://web.archive.org/save");
    save(&no_redirects()?, &service, &url, PATIENCE).await
}

/// The answer of a capture is the redirect itself, so it must not be followed.
fn no_redirects() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("WikiManitas archive links")
        .build()
        .map_err(|e| e.to_string())
}

/// The day, time and original address in the address of a capture.
static CAPTURE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"/web/(\d{14})(?:[a-z]{2}_)?/(.+)$").unwrap());
/// The page with which Save Page Now explains why it did not save anything.
static SORRY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<h2>\s*Sorry\s*</h2>\s*<p>(.*?)</p>").unwrap());

/// Saves a page the way a browser does. The answer only comes when the capture is finished:
/// a redirect to it, or a page with the reason why there is none.
async fn save(
    http: &reqwest::Client,
    base: &str,
    url: &str,
    patience: Duration,
) -> Result<Archived, String> {
    let lost = |e: reqwest::Error| {
        if e.is_timeout() {
            format!(
                "The Internet Archive is still busy with this page after {} minutes. Try again later.",
                patience.as_secs() / 60
            )
        } else {
            NOT_REACHED.into()
        }
    };
    let r = http
        .get(format!("{base}/{url}"))
        .timeout(patience)
        .send()
        .await
        .map_err(lost)?;
    let status = r.status();
    if status.is_redirection() {
        let to = r
            .headers()
            .get("location")
            .map(|l| String::from_utf8_lossy(l.as_bytes()).into_owned())
            .unwrap_or_default();
        return captured(&to, url);
    }
    let page = r.text().await.map_err(lost)?;
    // The daily limit for one address is also a 429, so the reason goes first.
    if let Some(c) = SORRY.captures(&page) {
        return Err(format!(
            "The Internet Archive could not save this page: {}",
            c[1].trim().chars().take(300).collect::<String>()
        ));
    }
    Err(if status.as_u16() == 429 {
        TOO_BUSY
    } else {
        NOT_REACHED
    }
    .into())
}

/// The capture to which Save Page Now redirects.
fn captured(to: &str, asked: &str) -> Result<Archived, String> {
    let found = CAPTURE.captures(to).and_then(|c| {
        let (_, [ts, original]) = c.extract();
        let date = crate::days::stamp(ts)?;
        let u = Url::parse(original).ok()?;
        matches!(u.scheme(), "http" | "https").then_some((ts, date, original))
    });
    let Some((ts, date, original)) = found else {
        return Err("The Internet Archive did not give a usable address for the capture.".into());
    };
    // This is the address after redirects.
    if links::silently_gone(asked, original) {
        return Err(format!("The page now leads to a home or error page, so the capture does not show the source: {original}"));
    }
    Ok(Archived {
        url: for_wikitext(&links::without_port(&format!(
            "https://web.archive.org/web/{ts}/{original}"
        ))),
        date: date.to_string(),
        existing: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// One answer to a capture: status, extra headers and page.
    async fn run(answer: &'static str) -> (Result<Archived, String>, String) {
        let s = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}/save", s.local_addr().unwrap());
        let seen = tokio::spawn(async move {
            let (mut c, _) = s.accept().await.unwrap();
            let mut b = [0; 4096];
            let n = c.read(&mut b).await.unwrap();
            c.write_all(answer.as_bytes()).await.unwrap();
            // Without an answer, keep the connection open.
            if answer.is_empty() {
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
            String::from_utf8_lossy(&b[..n]).into_owned()
        });
        let http = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap();
        let r = save(
            &http,
            &base,
            "https://a.be/x?y=1&z=2",
            Duration::from_millis(500),
        )
        .await;
        let seen = if answer.is_empty() {
            String::new()
        } else {
            seen.await.unwrap()
        };
        (r, seen)
    }
    #[tokio::test]
    async fn saves_a_page() {
        let (r, seen) = run("HTTP/1.1 302 FOUND\r\nlocation: https://web.archive.org/web/20261227105116/https://a.be/x?y=[1]&z=2\r\ncontent-length: 0\r\nconnection: close\r\n\r\n").await;
        assert_eq!(
            r,
            Ok(Archived {
                url: "https://web.archive.org/web/20261227105116/https://a.be/x?y=%5B1%5D&z=2"
                    .into(),
                date: "2026-12-27".into(),
                existing: false
            })
        );
        assert!(
            seen.starts_with("GET /save/https://a.be/x?y=1&z=2 ")
                && !seen.to_lowercase().contains("authorization"),
            "{seen}"
        );
    }
    #[tokio::test]
    async fn failures_give_no_address() {
        for (answer, expected) in [
            ("HTTP/1.1 523 X\r\nconnection: close\r\n\r\n<h2>Sorry</h2>\n <p>The target server cannot find it. (HTTP status=404)</p>", "could not save this page: The target server cannot find it. (HTTP status=404)"),
            ("HTTP/1.1 429 X\r\nconnection: close\r\n\r\n<h2>Sorry</h2><p>This URL has been already captured 5 times today</p>", "5 times today"),
            ("HTTP/1.1 429 X\r\nconnection: close\r\n\r\n", "too many requests"),
            ("HTTP/1.1 503 X\r\nconnection: close\r\n\r\n", "did not respond"),
            ("HTTP/1.1 302 X\r\nlocation: https://archive.org/account/login\r\ncontent-length: 0\r\n\r\n", "usable address"),
            ("HTTP/1.1 302 X\r\nlocation: /web/20261227105116/https://a.be/\r\ncontent-length: 0\r\n\r\n", "home or error page"),
            ("", "still busy"),
        ] {
            let e = run(answer).await.0.unwrap_err();
            assert!(e.contains(expected), "{e} / {expected}");
        }
    }
    /// Really saves a page: `cargo test --lib really_saves -- --ignored`.
    #[tokio::test]
    #[ignore = "uses the real Internet Archive"]
    async fn really_saves() {
        let r = save(
            &no_redirects().unwrap(),
            "https://web.archive.org/save",
            "https://www.python.org/about/",
            PATIENCE,
        )
        .await;
        println!("{r:?}");
        assert!(r.unwrap().url.ends_with("/https://www.python.org/about/"));
    }
    #[test]
    fn only_public_addresses() {
        for u in [
            "ftp://a.be",
            "http://localhost/x",
            "http://192.168.1.1/",
            "http://u:p@a.be/",
            "niets",
            "https://web.archive.org/web/1/http://a.be",
            "",
        ] {
            assert!(address(u, false).is_err(), "{u}");
        }
        assert_eq!(
            address(" https://a.be/x?q=https://web.archive.org/#top ", false).unwrap(),
            "https://a.be/x?q=https://web.archive.org/"
        );
    }
}
