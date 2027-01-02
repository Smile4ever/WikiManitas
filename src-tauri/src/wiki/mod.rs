//! Small MediaWiki client: read, date sentences and save one approved edit.
pub mod follow;
pub mod history;
pub mod lists;
pub mod login;
pub mod pages;
pub mod save;
pub mod services;
pub mod talk;
#[cfg(test)]
mod tests;
pub mod vandal;
use crate::error::{Error, Kind};
use reqwest::Client;
use serde_json::Value;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::time::{Duration, Instant};

pub type Res<T> = crate::Res<T>;

#[derive(Clone)]
pub struct Page {
    pub id: i64,
    pub revision: i64,
    pub title: String,
    pub text: String,
    pub time: String,
    pub author: String,
}

/// What the wiki itself knows about a page.
#[derive(Debug, Default, PartialEq)]
pub struct Marks {
    pub disambiguation: bool,
    pub image: bool,
    pub category: bool,
}

/// One version of a page. The text is missing if a moderator hid it.
pub struct Version {
    pub rev: i64,
    /// The page began with this version.
    pub first: bool,
    pub user: String,
    pub time: String,
    pub summary: String,
    pub text: Option<String>,
}

pub struct Sourcearticle {
    pub page: Page,
    /// Title of the article about this subject in the other language.
    pub existing: String,
    pub wikidata: String,
}

fn page(p: &Value) -> Option<Page> {
    let r = &p["revisions"][0];
    Some(Page {
        id: p["pageid"].as_i64()?,
        revision: r["revid"].as_i64()?,
        title: p["title"].as_str()?.into(),
        text: r["slots"]["main"]["content"].as_str()?.into(),
        time: r["timestamp"].as_str().unwrap_or("").into(),
        author: r["user"].as_str().unwrap_or("").into(),
    })
}

fn continuation(v: &Value) -> Vec<(String, String)> {
    v["continue"]
        .as_object()
        .map(|o| {
            o.iter()
                .map(|(k, w)| {
                    (
                        k.clone(),
                        w.as_str().map_or_else(|| w.to_string(), String::from),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}
/// The text of a parsed page with its categories below it, as on the page itself. The text comes first: its first tag gives the language.
fn with_categories(parse: &Value) -> Option<String> {
    let categories = parse["categorieshtml"].as_str().unwrap_or("");
    Some(format!("{}{categories}", parse["text"].as_str()?))
}

/// Where the wiki serves its layout: that of the classic Vector skin, of the wiki itself, and of what is on this page.
fn style_address(api: &str, html: &str, modules: &Value) -> Option<String> {
    let mut u = url::Url::parse(api).ok()?;
    let path = format!("{}load.php", u.path().strip_suffix("api.php")?);
    u.set_path(&path);
    // The language also decides the direction of the layout.
    let head = &html[..html.find('>').unwrap_or(0)];
    let language = head
        .split_once("lang=\"")
        .and_then(|(_, r)| r.split_once('"'))
        .map_or("en", |(l, _)| l);
    let mut m = vec!["skins.vector.styles.legacy", "site.styles"];
    m.extend(
        modules
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str())
            .filter(|x| {
                x.chars()
                    .all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c))
            }),
    );
    u.query_pairs_mut()
        .clear()
        .append_pair("lang", language)
        .append_pair("modules", &m.join("|"))
        .append_pair("only", "styles")
        .append_pair("skin", "vector");
    Some(u.into())
}

/// Addresses in a style sheet are relative to the wiki, but the preview is not there.
fn full_addresses(css: &str, address: &str) -> String {
    let origin = url::Url::parse(address)
        .map(|u| u.origin().ascii_serialization())
        .unwrap_or_default();
    let mut t = css.replace("</", "<\\/");
    for q in ["", "\"", "'"] {
        t = t
            .replace(&format!("url({q}//"), &format!("url({q}https://"))
            .replace(&format!("url({q}/"), &format!("url({q}{origin}/"));
    }
    t
}

pub struct Wiki {
    http: Client,
    api: String,
    /// Access token of an account that logged in through the browser.
    bearer: Option<String>,
    /// What saving does to the watchlist.
    watch: String,
    /// Name the app in the summary of what is saved.
    named: bool,
}

#[derive(Debug, PartialEq)]
pub enum Storage {
    Succeeded(i64),
    /// The article changed in the meantime; nothing was saved.
    Conflict(String),
}

/// A redirect may repeat the form that was sent, with a password or a text in it. So it is only followed within the same site,
/// or between two wikis of Wikimedia, and never from https to http.
fn near() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|a| {
        if a.previous().len() < 5 && a.previous().last().is_some_and(|from| kin(from, a.url())) {
            a.follow()
        } else {
            a.stop()
        }
    })
}

fn kin(from: &url::Url, to: &url::Url) -> bool {
    let known = |u: &url::Url| {
        u.port().is_none()
            && u.host_str()
                .is_some_and(|h| crate::db::wikihost(h).as_deref() == Some(h))
    };
    (from.scheme() != "https" || to.scheme() == "https")
        && ((from.host_str(), from.port()) == (to.host_str(), to.port())
            || (known(from) && known(to)))
}

/// Why a request failed, without technical details where the user can do something about it.
pub fn unreachable(e: reqwest::Error) -> Error {
    if e.is_connect() {
        Error::no_connection()
    } else if e.is_timeout() {
        let text = "Wikipedia does not answer. Try again in a moment.";
        Error::new(Kind::WikiSilent, text)
    } else {
        let text = format!("Wikipedia cannot be reached: {}", e.without_url());
        Error::new(Kind::WikiAway, text)
    }
}

fn unreadable() -> Error {
    Error::new(Kind::WikiAway, "Unreadable answer from Wikipedia")
}
/// For an answer with an error status. Only an error of the server goes away by itself.
pub fn returned(status: reqwest::StatusCode) -> Error {
    let kind = if status.is_server_error() {
        Kind::WikiAway
    } else {
        Kind::Message
    };
    Error::new(kind, format!("Wikipedia returned HTTP {status}"))
}

pub struct Facts {
    /// The title as the wiki writes it.
    pub title: String,
    pub space: i64,
    pub missing: bool,
    pub redirect: bool,
}

/// The import of the history of a source into a page.
pub struct Imported {
    pub page_id: i64,
    pub revision: i64,
    /// Nobody but the importer changed the page since.
    pub untouched: bool,
}

/// How often "Stop" was clicked. Counted, so that an earlier click does not touch what begins later.
static STOPS: AtomicU32 = AtomicU32::new(0);
/// Requests that only read no longer wait for another attempt.
pub fn stop_waiting() {
    STOPS.fetch_add(1, SeqCst);
}
/// Waits before another attempt. False if somebody clicked "Stop" since there were `stops`.
async fn wait(time: Duration, stops: u32) -> bool {
    let end = Instant::now() + time;
    while STOPS.load(SeqCst) == stops {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return true;
        }
        tokio::time::sleep(left.min(Duration::from_millis(100))).await;
    }
    false
}

/// When the connection drops, a request that only reads is sent again after so many milliseconds. Short: what saves
/// by itself has its own, longer waits for when Wikipedia is gone for a while.
const AGAIN: [u64; 3] = if cfg!(test) {
    [20, 40, 60]
} else {
    [500, 1500, 3000]
};
/// But not when it already took this long, such as when the wiki does not answer at all.
const IN_TIME: Duration = Duration::from_secs(15);

/// A POST that only reads, because its question is too long for an address. What is not here could change something.
fn only_reads(params: &[(&str, &str)]) -> bool {
    const READS: [&str; 7] = [
        "query",
        "parse",
        "expandtemplates",
        "templatedata",
        "compare",
        "wbgetentities",
        "wbsearchentities",
    ];
    params
        .iter()
        .any(|(k, v)| *k == "action" && READS.contains(v))
        && !params.iter().any(|(k, _)| *k == "token")
}

/// The summary or reason of a request that saves something, with the name of the app. An empty one of a revert stays
/// empty: then the wiki writes which edit it was.
fn named(params: &[(&str, &str)]) -> Option<(&'static str, String)> {
    let has = |k: &str| params.iter().find(|x| x.0 == k).map(|x| x.1);
    let key = match has("action")? {
        "edit" | "wbeditentity" => "summary",
        "move" | "delete" | "protect" => "reason",
        _ => return None,
    };
    let text = has(key)?;
    if text.trim().is_empty() && has("undo").is_some() {
        return None;
    }
    crate::rules::summary::with_app(text).map(|t| (key, t))
}

/// What the wiki answered. The body is only there if it succeeded.
struct Answer {
    status: reqwest::StatusCode,
    /// How long the wiki asks to wait, in seconds.
    wait: Option<u64>,
    body: Vec<u8>,
}

impl Wiki {
    pub fn new(api: &str, user: &str) -> Res<Self> {
        let contact = user.split('@').next().unwrap_or("").trim();
        let ua = format!(
            "WikiManitas/{} (User:{})",
            env!("CARGO_PKG_VERSION"),
            if contact.is_empty() {
                "unknown"
            } else {
                contact
            }
        );
        let http = Client::builder()
            .user_agent(
                ua.chars()
                    .map(|c| {
                        if c.is_ascii() && !c.is_control() {
                            c
                        } else {
                            '?'
                        }
                    })
                    .collect::<String>(),
            )
            .cookie_store(true)
            .redirect(near())
            .timeout(Duration::from_secs(60))
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self {
            http,
            api: api.into(),
            bearer: None,
            watch: "preferences".into(),
            named: false,
        })
    }
    /// The same, for an account that logged in through the browser. `login` is not needed then.
    pub fn allowed(api: &str, user: &str, token: String) -> Res<Self> {
        Ok(Self {
            bearer: Some(token),
            ..Self::new(api, user)?
        })
    }
    pub fn watching(mut self, how: &str) -> Self {
        if ["nochange", "watch", "unwatch"].contains(&how) {
            self.watch = how.into();
        }
        self
    }

    pub fn naming(mut self, on: bool) -> Self {
        self.named = on;
        self
    }

    async fn question(&self, params: &[(&str, &str)], post: bool) -> Res<Value> {
        let mut p: Vec<(&str, &str)> = vec![("format", "json"), ("formatversion", "2")];
        // Only edits of pages wait when the wiki lags behind, because a task can make many of them.
        // Wikidata lags for hours at times, and there every edit is a click.
        if params.contains(&("action", "edit")) {
            p.push(("maxlag", "5"));
        }
        p.extend_from_slice(params);
        let named = if self.named { named(params) } else { None };
        if let Some((key, text)) = &named {
            for x in p.iter_mut().filter(|x| x.0 == *key) {
                x.1 = text;
            }
        }
        const LAST: u64 = 4;
        let reading = !post || only_reads(params);
        let (began, stops) = (Instant::now(), STOPS.load(SeqCst));
        let mut again = AGAIN.iter();
        for attempt in 0..=LAST {
            let r = loop {
                let (e, lost) = match self.send(&p, post).await {
                    Ok(r) => break r,
                    Err(e) => e,
                };
                // An edit may have been processed although the answer never came, so that is never sent again.
                let time = again
                    .next()
                    .filter(|_| lost && reading && began.elapsed() < IN_TIME);
                let Some(time) = time else { return Err(e) };
                if !wait(Duration::from_millis(*time), stops).await {
                    return Err(e);
                }
            };
            let waiting = Duration::from_secs(r.wait.unwrap_or(2 + attempt * 3).min(60));
            let status = r.status;
            // We do not repeat a POST with a server error: it may have been processed after all.
            if status.as_u16() == 429 || (status.is_server_error() && !post) {
                if attempt == LAST {
                    break;
                }
                if !reading {
                    tokio::time::sleep(waiting).await;
                } else if !wait(waiting, stops).await {
                    break;
                }
                continue;
            }
            if status.as_u16() == 401 && self.bearer.is_some() {
                return Err(Error::session_expired());
            }
            if !status.is_success() {
                return Err(returned(status));
            }
            let v: Value = serde_json::from_slice(&r.body).map_err(|_| unreadable())?;
            // The access token is no longer valid; nothing was done, so it can be tried again with a new one.
            if self.bearer.is_some() && v["error"]["code"] == "mwoauth-invalid-authorization" {
                return Err(Error::session_expired());
            }
            if v["error"]["code"] == "maxlag" {
                if attempt == LAST {
                    break;
                }
                tokio::time::sleep(waiting).await;
                continue;
            }
            return Ok(v);
        }
        let text = "Wikipedia is overloaded; try again later";
        Err(Error::new(Kind::WikiAway, text))
    }

    /// Sends a request once. An error comes with whether the connection was lost, so that it can be sent again.
    async fn send(&self, p: &[(&str, &str)], post: bool) -> Result<Answer, (Error, bool)> {
        let r = if post {
            self.http.post(&self.api).form(p)
        } else {
            self.http.get(&self.api).query(p)
        };
        let r = match &self.bearer {
            Some(t) => r.bearer_auth(t),
            None => r,
        };
        let r = r.send().await.map_err(|e| {
            let lost = !e.is_builder() && !e.is_redirect();
            (unreachable(e), lost)
        })?;
        let (status, wait) = (r.status(), r.headers().get("retry-after"));
        let wait = wait.and_then(|h| h.to_str().ok()?.parse().ok());
        let body = if status.is_success() {
            let all = r.bytes().await.map_err(|_| (unreadable(), true))?;
            all.to_vec()
        } else {
            vec![]
        };
        Ok(Answer { status, wait, body })
    }

    async fn read(&self, params: &[(&str, &str)]) -> Res<Value> {
        let v = self.question(params, false).await?;
        match v.get("error") {
            Some(e) => Err(format!(
                "Wikipedia: {}",
                e["info"].as_str().unwrap_or("unknown error")
            )
            .into()),
            None => Ok(v),
        }
    }

    /// Read request for other parts; POST, because the lists can be long.
    pub async fn query(&self, params: &[(&str, &str)]) -> Res<Value> {
        let v = self.question(params, true).await?;
        match v.get("error") {
            Some(e) => Err(format!(
                "Wikimedia: {}",
                e["info"].as_str().unwrap_or("unknown error")
            )
            .into()),
            None => Ok(v),
        }
    }

    /// Write request with a token. Requires that `login` succeeded.
    pub async fn with_token(&self, params: &[(&str, &str)]) -> Res<Value> {
        let token = self.token("csrf").await?;
        let mut q = params.to_vec();
        q.extend([("assert", "user"), ("token", token.as_str())]);
        let v = self.question(&q, true).await?;
        match v.get("error") {
            None => Ok(v),
            Some(e) if e["code"] == "assertuserfailed" => Err(Error::session_expired()),
            Some(_) => Err(save::not_saved(&save::refusal(&v))),
        }
    }
}
