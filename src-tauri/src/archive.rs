//! The tool `archive_url` for the AI: finds an archived copy of a source, or has the Wayback Machine make one.
//! An archive address only ever comes from an answer of the Internet Archive.
use crate::{links, source};
use reqwest::header::HeaderValue;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::Path;
use std::time::{Duration, Instant};
use url::{Host, Url};

pub const TOOL: &str = "archive_url";
/// Per question, so that one instruction cannot use up your daily captures.
pub const MAX_CALLS: usize = 10;
pub const TOO_MANY: &str = "The limit of 10 archive links per question has been reached. Tell the editor which sources are left.";
/// How long to wait for one capture.
pub const PATIENCE: Duration = Duration::from_secs(180);
/// First argument with which the app starts as a tool for Claude Code, without a window.
pub const ARGUMENT: &str = "--archive-tool";
const NOT_REACHED: &str = "The Internet Archive did not respond. Try again later.";
const NO_KEYS: &str = "There is no archived version yet. To save the page, first enter your archive.org keys in Settings, under AI.";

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
    let (access, secret) = (
        crate::preferences::secret("archive_access"),
        crate::preferences::secret("archive_secret"),
    );
    if access.is_empty() || secret.is_empty() {
        return Err(NO_KEYS.into());
    }
    save(
        &http,
        &base("WIKIMANITAS_SAVE", "https://web.archive.org/save"),
        &format!("LOW {access}:{secret}"),
        &url,
        PATIENCE,
        Duration::from_secs(5),
    )
    .await
}

/// What Save Page Now says itself about a failure.
fn failure(v: &Value) -> String {
    let m = v["message"]
        .as_str()
        .or(v["status_ext"].as_str())
        .unwrap_or("no reason given");
    format!(
        "The Internet Archive could not save this page: {}",
        m.chars().take(300).collect::<String>()
    )
}

async fn save(
    http: &reqwest::Client,
    base: &str,
    login: &str,
    url: &str,
    patience: Duration,
    pause: Duration,
) -> Result<Archived, String> {
    let mut login = HeaderValue::from_str(login).map_err(|_| "Your archive.org keys contain an invalid character. Enter them again in Settings, under AI.")?;
    login.set_sensitive(true);
    let r = http
        .post(base)
        .header("accept", "application/json")
        .header("authorization", login.clone())
        .form(&[("url", url), ("skip_first_archive", "1")])
        .send()
        .await
        .map_err(|_| NOT_REACHED)?;
    match r.status().as_u16() {
        401 | 403 => {
            return Err(
                "archive.org did not accept your keys. Check them in Settings, under AI.".into(),
            )
        }
        429 => {
            return Err(
                "The Internet Archive gets too many requests from you right now. Try again later."
                    .into(),
            )
        }
        _ => {}
    }
    let v: Value = r.json().await.map_err(|_| NOT_REACHED)?;
    // The number ends up in an address.
    let Some(job) = v["job_id"].as_str().filter(|j| {
        !j.is_empty()
            && j.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    }) else {
        return Err(failure(&v));
    };
    let start = Instant::now();
    while start.elapsed() < patience {
        tokio::time::sleep(pause).await;
        // One failed question says nothing about the capture itself.
        let Ok(r) = http
            .get(format!("{base}/status/{job}"))
            .header("accept", "application/json")
            .header("authorization", login.clone())
            .send()
            .await
        else {
            continue;
        };
        let Ok(v) = r.json::<Value>().await else {
            continue;
        };
        match v["status"].as_str() {
            Some("success") => return captured(&v, url),
            Some("error") => return Err(failure(&v)),
            _ => {}
        }
    }
    Err(format!(
        "The Internet Archive is still busy with this page after {} minutes. Try again later.",
        patience.as_secs() / 60
    ))
}

/// The address of a finished capture, put together as the documentation of Save Page Now prescribes.
fn captured(v: &Value, asked: &str) -> Result<Archived, String> {
    let ts = v["timestamp"]
        .as_str()
        .filter(|t| t.len() == 14 && t.bytes().all(|b| b.is_ascii_digit()));
    let date = ts.and_then(|t| chrono::NaiveDate::parse_from_str(&t[..8], "%Y%m%d").ok());
    let original = v["original_url"]
        .as_str()
        .filter(|u| Url::parse(u).is_ok_and(|u| matches!(u.scheme(), "http" | "https")));
    let (Some(ts), Some(date), Some(original)) = (ts, date, original) else {
        return Err("The Internet Archive did not give a usable address for the capture.".into());
    };
    // This is the address after redirects.
    if links::silently_gone(asked, original) {
        return Err(format!("The page now leads to a home or error page, so the capture does not show the source: {original}"));
    }
    Ok(Archived {
        url: for_wikitext(&format!("https://web.archive.org/web/{ts}/{original}")),
        date: date.to_string(),
        existing: false,
    })
}

/// Answers Claude Code over MCP: one JSON message per line. Writes each address it gave in `log`, for the app.
pub fn serve(log: Option<&Path>) {
    let mut calls = 0;
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        // Without a number it is a notification.
        if v["id"].is_null() {
            continue;
        }
        let mut answer = json!({"jsonrpc": "2.0", "id": v["id"]});
        match reply(&v, &mut calls, log) {
            Ok(r) => answer["result"] = r,
            Err(m) => answer["error"] = json!({"code": -32601, "message": m}),
        }
        let mut out = std::io::stdout().lock();
        if writeln!(out, "{answer}").and_then(|_| out.flush()).is_err() {
            break;
        }
    }
}
fn reply(v: &Value, calls: &mut usize, log: Option<&Path>) -> Result<Value, &'static str> {
    match v["method"].as_str().unwrap_or("") {
        "initialize" => Ok(
            json!({"protocolVersion": v["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18"), "capabilities": {"tools": {}}, "serverInfo": {"name": "wikimanitas", "version": env!("CARGO_PKG_VERSION")}}),
        ),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(
            json!({"tools": [{"name": TOOL, "description": description(), "inputSchema": input_schema()}]}),
        ),
        "tools/call" if v["params"]["name"] == TOOL => {
            *calls += 1;
            let r = if *calls > MAX_CALLS {
                Err(TOO_MANY.into())
            } else {
                tauri::async_runtime::block_on(find_or_save(
                    v["params"]["arguments"]["url"].as_str().unwrap_or(""),
                ))
            };
            if let (Ok(a), Some(p)) = (&r, log) {
                let _ = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(p)
                    .and_then(|mut f| writeln!(f, "{}", a.url));
            }
            let (text, wrong) = match &r {
                Ok(a) => (a.answer(), false),
                Err(e) => (e.clone(), true),
            };
            Ok(json!({"content": [{"type": "text", "text": text}], "isError": wrong}))
        }
        _ => Err("Unknown method"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// A server that gives these answers in turn, and remembers the requests.
    async fn server(answers: Vec<(u16, Value)>) -> (String, Arc<Mutex<Vec<String>>>) {
        let s = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (url, seen) = (
            format!("http://{}/save", s.local_addr().unwrap()),
            Arc::new(Mutex::new(vec![])),
        );
        let log = seen.clone();
        tokio::spawn(async move {
            for (status, body) in answers {
                let (mut c, _) = s.accept().await.unwrap();
                let (mut all, mut b) = (String::new(), [0; 4096]);
                loop {
                    let n = c.read(&mut b).await.unwrap();
                    all += &String::from_utf8_lossy(&b[..n]);
                    let size = all
                        .lines()
                        .find_map(|l| {
                            l.to_lowercase()
                                .strip_prefix("content-length: ")
                                .and_then(|x| x.parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    if n == 0
                        || all
                            .split_once("\r\n\r\n")
                            .is_some_and(|x| x.1.len() >= size)
                    {
                        break;
                    }
                }
                log.lock().unwrap().push(all);
                let t = body.to_string();
                c.write_all(format!("HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{t}", t.len()).as_bytes()).await.unwrap();
            }
        });
        (url, seen)
    }
    async fn run(answers: Vec<(u16, Value)>) -> (Result<Archived, String>, Vec<String>) {
        let (base, seen) = server(answers).await;
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        let r = save(
            &http,
            &base,
            "LOW a:b",
            "https://a.be/x?y=1&z=2",
            Duration::from_millis(400),
            Duration::from_millis(20),
        )
        .await;
        let seen = seen.lock().unwrap().clone();
        (r, seen)
    }

    #[tokio::test]
    async fn saves_and_waits() {
        let job = json!({"url": "https://a.be/x", "job_id": "spn2-1"});
        let (r, seen) = run(vec![(200, job), (200, json!({"status": "pending"})), (200, json!({"status": "success", "timestamp": "20261223235959", "original_url": "https://a.be/x?y=[1|2]"}))]).await;
        assert_eq!(
            r,
            Ok(Archived {
                url: "https://web.archive.org/web/20261223235959/https://a.be/x?y=%5B1%7C2%5D"
                    .into(),
                date: "2026-12-23".into(),
                existing: false
            })
        );
        assert!(
            seen[0].starts_with("POST /save ")
                && seen[0].contains("authorization: LOW a:b")
                && seen[0].contains("url=https%3A%2F%2Fa.be%2Fx%3Fy%3D1%26z%3D2"),
            "{}",
            seen[0]
        );
        assert!(seen.len() == 3 && seen[2].starts_with("GET /save/status/spn2-1 "));
    }
    #[tokio::test]
    async fn failures_give_no_address() {
        let job = || (200, json!({"job_id": "spn2-1"}));
        for (answers, expected) in [
            (
                vec![(401, json!({"message": "You need to be logged in"}))],
                "did not accept your keys",
            ),
            (vec![(429, json!({}))], "too many requests"),
            (
                vec![(
                    200,
                    json!({"status": "error", "message": "You have already reached the limit"}),
                )],
                "already reached the limit",
            ),
            (vec![(200, json!({"job_id": "../user"}))], "could not save"),
            (
                vec![
                    job(),
                    (
                        200,
                        json!({"status": "error", "status_ext": "error:not-found", "message": "Page not found"}),
                    ),
                ],
                "Page not found",
            ),
            (
                vec![
                    job(),
                    (
                        200,
                        json!({"status": "success", "original_url": "https://a.be/x"}),
                    ),
                ],
                "usable address",
            ),
            (
                vec![
                    job(),
                    (
                        200,
                        json!({"status": "success", "timestamp": "20261223235959", "original_url": "https://a.be/"}),
                    ),
                ],
                "home or error page",
            ),
            (
                std::iter::once(job())
                    .chain((0..50).map(|_| (200, json!({"status": "pending"}))))
                    .collect(),
                "still busy",
            ),
        ] {
            let e = run(answers).await.0.unwrap_err();
            assert!(e.contains(expected), "{e} / {expected}");
        }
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
    #[test]
    fn speaks_mcp() {
        let mut n = 0;
        let r = reply(&json!({"id": 1, "method": "tools/list"}), &mut n, None).unwrap();
        assert_eq!(r["tools"][0]["name"], TOOL);
        let r = reply(&json!({"id": 1, "method": "tools/call", "params": {"name": TOOL, "arguments": {"url": "http://localhost/"}}}), &mut n, None).unwrap();
        assert_eq!((r["isError"].as_bool(), n), (Some(true), 1));
        assert!(reply(&json!({"id": 1, "method": "resources/list"}), &mut n, None).is_err());
    }
}
