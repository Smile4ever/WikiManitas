//! Small MediaWiki client: read, date sentences and save one approved edit.
use crate::scan::normal;
use reqwest::Client;
use serde_json::Value;
use std::collections::{HashSet, VecDeque};
use std::time::Duration;

pub type Res<T> = Result<T, String>;

pub struct Page {
    pub id: i64,
    pub revision: i64,
    pub title: String,
    pub text: String,
    pub time: String,
    pub author: String,
}

pub struct Sourcearticle {
    pub page: Page,
    pub dutch: String,
    pub wikidata: String,
}

pub const SESSION_EXPIRED: &str = "You are no longer logged in to Wikipedia.";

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
pub fn unreachable(e: reqwest::Error) -> String {
    if e.is_connect() {
        NO_CONNECTION.into()
    } else if e.is_timeout() {
        "Wikipedia does not answer. Try again in a moment.".into()
    } else {
        format!("Wikipedia cannot be reached: {}", e.without_url())
    }
}
pub const NO_CONNECTION: &str = "No connection to Wikipedia. Check your internet connection.";
pub struct Facts {
    pub space: i64,
    pub missing: bool,
    pub redirect: bool,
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
    /// Who the wiki thinks is asking.
    pub async fn whoami(&self) -> Res<String> {
        let v = self
            .query(&[("action", "query"), ("meta", "userinfo")])
            .await?;
        let u = &v["query"]["userinfo"];
        u["name"]
            .as_str()
            .filter(|_| u["anon"] != true)
            .map(String::from)
            .ok_or(SESSION_EXPIRED.into())
    }

    /// Is there a message on your talk page that you did not read yet?
    pub async fn has_message(&self) -> Res<bool> {
        let v = self
            .query(&[
                ("action", "query"),
                ("meta", "userinfo"),
                ("uiprop", "hasmsg"),
            ])
            .await?;
        Ok(v["query"]["userinfo"]["messages"] == true)
    }
    pub async fn message_read(&self) -> Res<()> {
        self.with_token(&[("action", "clearhasmsg")])
            .await
            .map(|_| ())
    }

    async fn question(&self, params: &[(&str, &str)], post: bool) -> Res<Value> {
        let mut p: Vec<(&str, &str)> =
            vec![("format", "json"), ("formatversion", "2"), ("maxlag", "5")];
        p.extend_from_slice(params);
        for attempt in 0..5u64 {
            let r = if post {
                self.http.post(&self.api).form(&p)
            } else {
                self.http.get(&self.api).query(&p)
            };
            let r = match &self.bearer {
                Some(t) => r.bearer_auth(t),
                None => r,
            };
            let r = r.send().await.map_err(unreachable)?;
            let waiting = r
                .headers()
                .get("retry-after")
                .and_then(|h| h.to_str().ok()?.parse().ok())
                .unwrap_or(2 + attempt * 3)
                .min(60);
            let status = r.status();
            // We do not repeat a POST with a server error: it may have been processed after all.
            if status.as_u16() == 429 || (status.is_server_error() && !post) {
                tokio::time::sleep(Duration::from_secs(waiting)).await;
                continue;
            }
            if status.as_u16() == 401 && self.bearer.is_some() {
                return Err(SESSION_EXPIRED.into());
            }
            if !status.is_success() {
                return Err(format!("Wikipedia returned HTTP {status}"));
            }
            let v: Value = r
                .json()
                .await
                .map_err(|_| "Unreadable answer from Wikipedia".to_string())?;
            // The access token is no longer valid; nothing was done, so it can be tried again with a new one.
            if self.bearer.is_some() && v["error"]["code"] == "mwoauth-invalid-authorization" {
                return Err(SESSION_EXPIRED.into());
            }
            if v["error"]["code"] == "maxlag" {
                tokio::time::sleep(Duration::from_secs(waiting)).await;
                continue;
            }
            return Ok(v);
        }
        Err("Wikipedia is overloaded; try again later".into())
    }

    async fn read(&self, params: &[(&str, &str)]) -> Res<Value> {
        let v = self.question(params, false).await?;
        match v.get("error") {
            Some(e) => Err(format!(
                "Wikipedia: {}",
                e["info"].as_str().unwrap_or("unknown error")
            )),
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
            )),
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
            Some(e) if e["code"] == "assertuserfailed" => Err(SESSION_EXPIRED.into()),
            Some(e) => Err(format!(
                "Not saved: {}",
                e["info"].as_str().unwrap_or("unknown error")
            )),
        }
    }

    pub async fn sparql(&self, address: &str, question: &str) -> Res<Value> {
        let r = self
            .http
            .post(address)
            .header("accept", "application/sparql-results+json")
            .form(&[("query", question)])
            .send()
            .await
            .map_err(|_| "The Wikidata query service cannot be reached.".to_string())?;
        match r.status().as_u16() {
            200..=299 => r.json().await.map_err(|_| "Unreadable answer from Wikidata's query service.".into()),
            400 => Err("Wikidata does not understand this query. Check the SPARQL.".into()),
            429 => Err("Wikidata's query service asks you to wait a moment.".into()),
            403 | 404 | 410 => Err("Wikidata's query service refuses the query. Check its address in Settings; Wikidata is moving that service in 2027.".into()),
            _ => Err("The query took too long or failed. Make it stricter or lower the maximum.".into()),
        }
    }

    /// Reads a public address on Quarry.
    pub async fn quarry(&self, path: &str) -> Res<Value> {
        let base = crate::quarry::home();
        let r = self
            .http
            .get(format!("{base}/{path}"))
            .send()
            .await
            .map_err(|_| "Quarry cannot be reached.".to_string())?;
        match r.status().as_u16() {
            200..=299 => r
                .json()
                .await
                .map_err(|_| "Unreadable answer from Quarry.".into()),
            404 | 500 => Err("Quarry has no result for this query. Run it there first.".into()),
            n => Err(format!("Quarry cannot be reached. (HTTP {n})")),
        }
    }

    /// What Wikimedia's Citoid service knows about a source. `None`: nothing, or it cannot be reached.
    pub async fn citoid(
        &self,
        what: &str,
        language: &str,
    ) -> Option<serde_json::Map<String, Value>> {
        let mut u = url::Url::parse(&self.api)
            .ok()?
            .join("/api/rest_v1/data/citation/mediawiki/")
            .ok()?;
        u.path_segments_mut().ok()?.pop_if_empty().push(what);
        let r = self
            .http
            .get(u)
            .header("accept-language", language)
            .send()
            .await
            .ok()
            .filter(|r| r.status().is_success())?;
        r.json::<Value>().await.ok()?.get(0)?.as_object().cloned()
    }

    /// Q-number per title, also through redirects.
    pub async fn wikidata_ids(
        &self,
        titles: &[String],
    ) -> Res<std::collections::HashMap<String, String>> {
        let mut out = std::collections::HashMap::new();
        for part in titles.chunks(50) {
            let v = self
                .query(&[
                    ("action", "query"),
                    ("prop", "pageprops"),
                    ("ppprop", "wikibase_item"),
                    ("redirects", "1"),
                    ("titles", &part.join("|")),
                ])
                .await?;
            let mut to: std::collections::HashMap<String, String> = Default::default();
            for k in ["normalized", "redirects"] {
                to.extend(
                    v["query"][k]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|n| {
                            Some((
                                n["from"].as_str()?.to_string(),
                                n["to"].as_str()?.to_string(),
                            ))
                        }),
                );
            }
            let per: std::collections::HashMap<&str, &str> = v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| {
                    Some((
                        p["title"].as_str()?,
                        p["pageprops"]["wikibase_item"].as_str()?,
                    ))
                })
                .collect();
            for t in part {
                let mut n = t;
                for _ in 0..3 {
                    match to.get(n) {
                        Some(x) => n = x,
                        None => break,
                    }
                }
                if let Some(q) = per.get(n.as_str()) {
                    out.insert(t.clone(), q.to_string());
                }
            }
        }
        Ok(out)
    }

    /// Which of these titles no article links to, apart from redirects. What stays unknown is left out.
    pub async fn orphans(&self, titles: &[String]) -> Res<Vec<String>> {
        let mut left = titles.to_vec();
        // One popular article can fill a whole answer: ask again about those without a link so far.
        for _ in 0..6 {
            if left.is_empty() {
                break;
            }
            let v = self
                .query(&[
                    ("action", "query"),
                    ("prop", "linkshere"),
                    ("lhnamespace", "0"),
                    ("lhshow", "!redirect"),
                    ("lhprop", "title"),
                    ("lhlimit", "500"),
                    ("titles", &left.join("|")),
                ])
                .await?;
            let linked: std::collections::HashSet<&str> = v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|p| {
                    p["linkshere"]
                        .as_array()
                        .is_some_and(|l| l.iter().any(|x| x["title"] != p["title"]))
                })
                .filter_map(|p| p["title"].as_str())
                .collect();
            let before = left.len();
            left.retain(|t| !linked.contains(t.as_str()));
            if v["continue"].is_null() {
                return Ok(left);
            }
            if left.len() == before {
                break;
            }
        }
        Ok(vec![])
    }

    /// Wikitext of a template, following redirects.
    pub async fn templatecode(&self, title: &str) -> Res<Option<String>> {
        let v = self
            .query(&[
                ("action", "query"),
                ("prop", "revisions"),
                ("titles", title),
                ("redirects", "1"),
                ("rvprop", "content"),
                ("rvslots", "main"),
            ])
            .await?;
        Ok(
            v["query"]["pages"][0]["revisions"][0]["slots"]["main"]["content"]
                .as_str()
                .map(String::from),
        )
    }

    /// Language and namespaces of a wiki. Fails if no MediaWiki answers.
    pub async fn wikifacts(&self) -> Res<crate::db::WikiChoice> {
        let v = self
            .query(&[
                ("action", "query"),
                ("meta", "siteinfo"),
                ("siprop", "general|namespaces|namespacealiases"),
            ])
            .await?;
        let q = &v["query"];
        let language = q["general"]["lang"]
            .as_str()
            .ok_or("Unreadable answer from Wikipedia")?
            .to_string();
        let names = |n: i64| {
            let r = &q["namespaces"][n.to_string().as_str()];
            let mut u: Vec<String> = [&r["name"], &r["canonical"]]
                .into_iter()
                .filter_map(|x| x.as_str())
                .map(String::from)
                .collect();
            u.extend(
                q["namespacealiases"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|a| a["id"] == n)
                    .filter_map(|a| a["alias"].as_str())
                    .map(String::from),
            );
            u.dedup();
            u
        };
        Ok(crate::db::WikiChoice {
            language,
            cat: names(14),
            file: names(6),
            ..Default::default()
        })
    }

    /// The summary this wiki itself suggests for undoing, in its own language.
    pub async fn undone(&self, rev: i64, user: &str) -> Res<Option<String>> {
        let args = format!("{rev}|{user}");
        let v = self
            .query(&[
                ("action", "query"),
                ("meta", "allmessages"),
                ("ammessages", "undo-summary"),
                ("amargs", &args),
                ("amlang", "content"),
            ])
            .await;
        // Not every version knows "content"; without amlang the content language applies to anyone not logged in.
        let v = match v {
            Ok(v) if v["query"]["allmessages"][0]["content"].is_string() => v,
            _ => {
                self.query(&[
                    ("action", "query"),
                    ("meta", "allmessages"),
                    ("ammessages", "undo-summary"),
                    ("amargs", &args),
                ])
                .await?
            }
        };
        Ok(v["query"]["allmessages"][0]["content"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .map(String::from))
    }

    /// Categories up to `depth`, without duplicates or loops.
    pub async fn categories(&self, start: &str, depth: u32, max: usize) -> Res<Vec<String>> {
        let start = if start.starts_with("Category:") {
            start.to_string()
        } else {
            format!(
                "Categorie:{}",
                start.trim().trim_start_matches("Categorie:")
            )
        };
        let v = self
            .read(&[
                ("action", "query"),
                ("prop", "categoryinfo"),
                ("titles", &start),
            ])
            .await?;
        let p = &v["query"]["pages"][0];
        if p["categoryinfo"]["size"].as_i64().unwrap_or(0) == 0 {
            return Err(format!(
                "{start} does not exist or is empty. Change the name in Settings."
            ));
        }
        let start = p["title"].as_str().unwrap_or(&start).to_string();
        let mut seen = HashSet::from([start.clone()]);
        let mut row = VecDeque::from([(start, 0)]);
        let mut out = vec![];
        while let Some((cat, d)) = row.pop_front() {
            out.push(cat.clone());
            if out.len() >= max {
                break;
            }
            if d >= depth {
                continue;
            }
            let mut further = String::new();
            loop {
                let mut q = vec![
                    ("action", "query"),
                    ("list", "categorymembers"),
                    ("cmtype", "subcat"),
                    ("cmlimit", "500"),
                    ("cmtitle", cat.as_str()),
                ];
                if !further.is_empty() {
                    q.push(("cmcontinue", &further));
                }
                let v = self.read(&q).await?;
                for s in v["query"]["categorymembers"]
                    .as_array()
                    .into_iter()
                    .flatten()
                {
                    if let Some(t) = s["title"].as_str() {
                        if seen.insert(t.into()) {
                            row.push_back((t.into(), d + 1));
                        }
                    }
                }
                match v["continue"]["cmcontinue"].as_str() {
                    Some(c) => further = c.into(),
                    None => break,
                }
            }
        }
        Ok(out)
    }

    /// One batch of articles from a category; `further` holds the continuation.
    pub async fn articles(&self, cat: &str, further: &mut Vec<(String, String)>) -> Res<Vec<Page>> {
        let mut q = vec![
            ("action", "query"),
            ("generator", "categorymembers"),
            ("gcmtitle", cat),
            ("gcmnamespace", "0"),
            ("gcmlimit", "50"),
            ("prop", "revisions"),
            ("rvprop", "ids|content"),
            ("rvslots", "main"),
        ];
        q.extend(further.iter().map(|(a, b)| (a.as_str(), b.as_str())));
        let v = self.read(&q).await?;
        *further = continuation(&v);
        Ok(v["query"]["pages"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(page)
            .collect())
    }

    /// Titles from an AWB-like source: `kind` decides what `value` means.
    pub async fn list(
        &self,
        kind: &str,
        value: &str,
        spaces: &str,
        max: usize,
        depth: u32,
        stop: impl Fn() -> bool,
    ) -> Res<Vec<String>> {
        let w = value.trim();
        if w.is_empty()
            && !matches!(
                kind,
                "updated"
                    | "recent"
                    | "watchlist"
                    | "random"
                    | "random_redirects"
                    | "all"
                    | "all_redirects"
                    | "protected"
                    | "without_langlinks"
                    | "disambiguation"
                    | "new_files"
                    | "users"
            )
        {
            return Err("Enter a value first.".into());
        }
        // These lists take one namespace at a time.
        let per_space = matches!(
            kind,
            "prefix" | "all" | "all_redirects" | "protected" | "without_langlinks"
        );
        let sources = if kind == "category" {
            self.categories(w, depth, 2000).await?
        } else if per_space {
            spaces.split('|').map(String::from).collect()
        } else {
            vec![w.to_string()]
        };
        let intitle = if w.contains(':') {
            w.to_string()
        } else {
            format!("intitle:\"{}\"", w.replace('"', ""))
        };
        let template = if w.contains(':') {
            w.to_string()
        } else {
            format!("Sjabloon:{w}")
        };
        let file = if w.contains(':') {
            w.to_string()
        } else {
            format!("File:{w}")
        };
        let plain = w.split_once("://").map_or(w, |x| x.1);
        let (mut seen, mut out) = (HashSet::new(), vec![]);
        for b in &sources {
            let (field, mut q): (&str, Vec<(&str, &str)>) = match kind {
                "category" => (
                    "categorymembers",
                    vec![
                        ("list", "categorymembers"),
                        ("cmtitle", b),
                        ("cmnamespace", spaces),
                        ("cmtype", "page|file"),
                        ("cmlimit", "500"),
                    ],
                ),
                "whatlinkshere" => (
                    "backlinks",
                    vec![
                        ("list", "backlinks"),
                        ("bltitle", b),
                        ("blnamespace", spaces),
                        ("bllimit", "500"),
                    ],
                ),
                "template" => (
                    "embeddedin",
                    vec![
                        ("list", "embeddedin"),
                        ("eititle", &template),
                        ("einamespace", spaces),
                        ("eilimit", "500"),
                    ],
                ),
                "search" => (
                    "search",
                    vec![
                        ("list", "search"),
                        ("srsearch", b),
                        ("srnamespace", spaces),
                        ("srlimit", "500"),
                        ("srprop", ""),
                        ("srinfo", ""),
                    ],
                ),
                "contributions" => (
                    "usercontribs",
                    vec![
                        ("list", "usercontribs"),
                        ("ucuser", b),
                        ("ucnamespace", spaces),
                        ("uclimit", "500"),
                        ("ucprop", "title"),
                    ],
                ),
                "external_links" => (
                    "exturlusage",
                    vec![
                        ("list", "exturlusage"),
                        ("euquery", plain),
                        ("eunamespace", spaces),
                        ("eulimit", "500"),
                        ("euprop", "title"),
                    ],
                ),
                "prefix" => (
                    "allpages",
                    vec![
                        ("list", "allpages"),
                        ("apprefix", w),
                        ("aplimit", "500"),
                        ("apnamespace", b),
                    ],
                ),
                "all" => (
                    "allpages",
                    vec![
                        ("list", "allpages"),
                        ("apfrom", w),
                        ("apfilterredir", "nonredirects"),
                        ("aplimit", "500"),
                        ("apnamespace", b),
                    ],
                ),
                "all_redirects" => (
                    "allpages",
                    vec![
                        ("list", "allpages"),
                        ("apfrom", w),
                        ("apfilterredir", "redirects"),
                        ("aplimit", "500"),
                        ("apnamespace", b),
                    ],
                ),
                "protected" => (
                    "allpages",
                    vec![
                        ("list", "allpages"),
                        ("apfrom", w),
                        ("apprtype", "edit|move"),
                        ("aplimit", "500"),
                        ("apnamespace", b),
                    ],
                ),
                "without_langlinks" => (
                    "allpages",
                    vec![
                        ("list", "allpages"),
                        ("apfrom", w),
                        ("apfilterredir", "nonredirects"),
                        ("apfilterlanglinks", "withoutlanglinks"),
                        ("aplimit", "500"),
                        ("apnamespace", b),
                    ],
                ),
                "property" => (
                    "pageswithprop",
                    vec![
                        ("list", "pageswithprop"),
                        ("pwppropname", b),
                        ("pwpprop", "title"),
                        ("pwplimit", "500"),
                    ],
                ),
                "disambiguation" => (
                    "pageswithprop",
                    vec![
                        ("list", "pageswithprop"),
                        ("pwppropname", "disambiguation"),
                        ("pwpprop", "title"),
                        ("pwplimit", "500"),
                    ],
                ),
                "new_files" => (
                    "allimages",
                    vec![
                        ("list", "allimages"),
                        ("aisort", "timestamp"),
                        ("aidir", "older"),
                        ("aiprop", ""),
                        ("ailimit", "500"),
                    ],
                ),
                "users" => (
                    "allusers",
                    vec![
                        ("list", "allusers"),
                        ("auprefix", w),
                        ("auwitheditsonly", "1"),
                        ("aulimit", "500"),
                    ],
                ),
                "random_redirects" => (
                    "random",
                    vec![
                        ("list", "random"),
                        ("rnnamespace", spaces),
                        ("rnfilterredir", "redirects"),
                        ("rnlimit", "500"),
                    ],
                ),
                "title_search" => (
                    "search",
                    vec![
                        ("list", "search"),
                        ("srsearch", &intitle),
                        ("srnamespace", spaces),
                        ("srlimit", "500"),
                        ("srprop", ""),
                        ("srinfo", ""),
                    ],
                ),
                "here_redirects" => (
                    "backlinks",
                    vec![
                        ("list", "backlinks"),
                        ("bltitle", b),
                        ("blnamespace", spaces),
                        ("blredirect", "1"),
                        ("bllimit", "250"),
                    ],
                ),
                "page_categories" => (
                    "categories",
                    vec![("prop", "categories"), ("titles", b), ("cllimit", "500")],
                ),
                "page_visible" => (
                    "categories",
                    vec![
                        ("prop", "categories"),
                        ("titles", b),
                        ("clshow", "!hidden"),
                        ("cllimit", "500"),
                    ],
                ),
                "page_hidden" => (
                    "categories",
                    vec![
                        ("prop", "categories"),
                        ("titles", b),
                        ("clshow", "hidden"),
                        ("cllimit", "500"),
                    ],
                ),
                "page_files" => (
                    "images",
                    vec![("prop", "images"), ("titles", b), ("imlimit", "500")],
                ),
                "page_templates" => (
                    "templates",
                    vec![("prop", "templates"), ("titles", b), ("tllimit", "500")],
                ),
                "links_red" | "links_blue" => (
                    "pages",
                    vec![
                        ("generator", "links"),
                        ("titles", b),
                        ("gplnamespace", spaces),
                        ("gpllimit", "500"),
                        ("prop", "info"),
                    ],
                ),
                "updated" => (
                    "recentchanges",
                    vec![
                        ("list", "recentchanges"),
                        ("rctype", "new"),
                        ("rcnamespace", spaces),
                        ("rclimit", "500"),
                        ("rcprop", "title"),
                    ],
                ),
                "recent" => (
                    "recentchanges",
                    vec![
                        ("list", "recentchanges"),
                        ("rctype", "edit|new"),
                        ("rcnamespace", spaces),
                        ("rclimit", "500"),
                        ("rcprop", "title"),
                    ],
                ),
                "random" => (
                    "random",
                    vec![
                        ("list", "random"),
                        ("rnnamespace", spaces),
                        ("rnfilterredir", "nonredirects"),
                        ("rnlimit", "500"),
                    ],
                ),
                "special" => (
                    "querypage",
                    vec![("list", "querypage"), ("qppage", b), ("qplimit", "500")],
                ),
                "watchlist" => (
                    "watchlistraw",
                    vec![
                        ("list", "watchlistraw"),
                        ("wrnamespace", spaces),
                        ("wrlimit", "500"),
                        ("assert", "user"),
                    ],
                ),
                "redirects" => (
                    "backlinks",
                    vec![
                        ("list", "backlinks"),
                        ("bltitle", b),
                        ("blnamespace", spaces),
                        ("blfilterredir", "redirects"),
                        ("bllimit", "500"),
                    ],
                ),
                "fileusage" => (
                    "imageusage",
                    vec![
                        ("list", "imageusage"),
                        ("iutitle", &file),
                        ("iunamespace", spaces),
                        ("iulimit", "500"),
                    ],
                ),
                "links" => (
                    "links",
                    vec![
                        ("prop", "links"),
                        ("titles", b),
                        ("plnamespace", spaces),
                        ("pllimit", "500"),
                    ],
                ),
                _ => return Err("Unknown source".into()),
            };
            q.push(("action", "query"));
            let mut further: Vec<(String, String)> = vec![];
            loop {
                if stop() {
                    return Ok(out);
                }
                let mut p = q.clone();
                p.extend(further.iter().map(|(a, b)| (a.as_str(), b.as_str())));
                let v = self.read(&p).await?;
                let before = out.len();
                let rows = match kind {
                    "links" | "page_categories" | "page_visible" | "page_hidden" | "page_files"
                    | "page_templates" => &v["query"]["pages"][0][field],
                    "special" => &v["query"][field]["results"],
                    // In MediaWiki, this list is outside "query".
                    "watchlist" if v[field].is_array() => &v[field],
                    _ => &v["query"][field],
                };
                // A list of categories, templates or files has only one namespace.
                let one = ["ategories", "emplates", "mages", "files"]
                    .iter()
                    .any(|x| w.ends_with(x))
                    && !matches!(w, "Mostcategories" | "Mostimages");
                let by_space =
                    matches!(kind, "property" | "disambiguation") || (kind == "special" && !one);
                let fits = |r: &Value| match kind {
                    "links_red" => r["missing"] == true && r["known"] != true,
                    "links_blue" => r["missing"] != true,
                    _ => {
                        !by_space
                            || r["ns"]
                                .as_i64()
                                .is_some_and(|n| spaces.split('|').any(|x| x == n.to_string()))
                    }
                };
                let found = rows
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|r| fits(r))
                    .flat_map(|r| {
                        let user = r["name"]
                            .as_str()
                            .filter(|_| kind == "users")
                            .map(|n| format!("User:{n}"));
                        // Pages that link through a redirect stand below that redirect.
                        let through = r["redirlinks"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|x| x["title"].as_str().map(String::from));
                        user.or_else(|| r["title"].as_str().map(String::from))
                            .into_iter()
                            .chain(through.collect::<Vec<_>>())
                    });
                for t in found {
                    if seen.insert(t.clone()) {
                        out.push(t);
                        if out.len() >= max {
                            return Ok(out);
                        }
                    }
                }
                further = continuation(&v);
                // Random pages never run out, so on a small wiki it ends when nothing new comes.
                if further.is_empty() || (kind.starts_with("random") && out.len() == before) {
                    break;
                }
            }
        }
        Ok(out)
    }

    /// Articles about a subject that have no Dutch counterpart, out of the first `max` that the search finds.
    pub async fn without_dutch(&self, subject: &str, max: usize) -> Res<Vec<crate::ideas::Idea>> {
        let mut out: Vec<crate::ideas::Idea> = vec![];
        let mut further: Vec<(String, String)> = vec![];
        for _ in 0..max.div_ceil(50) {
            let mut q = vec![
                ("action", "query"),
                ("generator", "search"),
                ("gsrsearch", subject),
                ("gsrnamespace", "0"),
                ("gsrlimit", "50"),
                ("prop", "langlinks|langlinkscount|description|pageprops"),
                ("lllang", "nl"),
                ("lllimit", "500"),
                ("ppprop", "disambiguation"),
            ];
            q.extend(further.iter().map(|(a, b)| (a.as_str(), b.as_str())));
            let v = self.read(&q).await?;
            let t = |x: &Value| x.as_str().unwrap_or("").to_string();
            out.extend(
                v["query"]["pages"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|p| {
                        p["langlinks"].get(0).is_none()
                            && p["pageprops"]["disambiguation"].is_null()
                            && p["title"].is_string()
                    })
                    .map(|p| crate::ideas::Idea {
                        title: t(&p["title"]),
                        source: t(&p["title"]),
                        about: t(&p["description"]),
                        language: String::new(),
                        languages: p["langlinkscount"].as_i64().unwrap_or(0) + 1,
                        ..Default::default()
                    }),
            );
            further = continuation(&v);
            if further.is_empty() {
                break;
            }
        }
        let mut seen = HashSet::new();
        out.retain(|x| seen.insert(x.title.clone()));
        Ok(out)
    }

    /// Special:WantedPages: articles that do not exist, with the number of links to them.
    pub async fn wanted(&self, max: usize) -> Res<Vec<(String, i64)>> {
        let mut out = vec![];
        let mut further: Vec<(String, String)> = vec![];
        while out.len() < max {
            let mut q = vec![
                ("action", "query"),
                ("list", "querypage"),
                ("qppage", "Wantedpages"),
                ("qplimit", "500"),
            ];
            q.extend(further.iter().map(|(a, b)| (a.as_str(), b.as_str())));
            let v = self.read(&q).await?;
            // The number is a text in some versions of MediaWiki.
            let number = |x: &Value| x.as_i64().or_else(|| x.as_str()?.parse().ok()).unwrap_or(0);
            out.extend(
                v["query"]["querypage"]["results"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|r| r["ns"] == 0)
                    .filter_map(|r| Some((r["title"].as_str()?.to_string(), number(&r["value"])))),
            );
            further = continuation(&v);
            if further.is_empty() {
                break;
            }
        }
        Ok(out)
    }

    /// Per title: does the page exist, and is it a disambiguation page? Titles of other wikis are not in the answer.
    pub async fn targets(
        &self,
        titles: &[String],
    ) -> Res<std::collections::BTreeMap<String, crate::check::Target>> {
        let mut out = std::collections::BTreeMap::new();
        for part in titles.chunks(50) {
            let v = self
                .query(&[
                    ("action", "query"),
                    ("prop", "pageprops"),
                    ("ppprop", "disambiguation"),
                    ("redirects", "1"),
                    ("titles", &part.join("|")),
                ])
                .await?;
            let q = &v["query"];
            let to: std::collections::HashMap<&str, &str> = ["normalized", "redirects"]
                .iter()
                .flat_map(|k| q[k].as_array().into_iter().flatten())
                .filter_map(|n| Some((n["from"].as_str()?, n["to"].as_str()?)))
                .collect();
            let pages: std::collections::HashMap<&str, &Value> = q["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| Some((p["title"].as_str()?, p)))
                .collect();
            for t in part {
                let mut n = t.as_str();
                for _ in 0..3 {
                    match to.get(n) {
                        Some(x) => n = x,
                        None => break,
                    }
                }
                let Some(p) = pages.get(n) else { continue };
                // A file on Commons is missing here, but known.
                let missing = p["missing"] == true && p["known"] != true;
                let disambiguation = if p["pageprops"].get("disambiguation").is_some() {
                    n.to_string()
                } else {
                    String::new()
                };
                out.insert(
                    t.clone(),
                    crate::check::Target {
                        missing,
                        space: p["ns"].as_i64().unwrap_or(0),
                        disambiguation,
                        choices: vec![],
                    },
                );
            }
        }
        Ok(out)
    }

    /// Which of these edits were reverted since, by anybody. MediaWiki marks them itself.
    pub async fn reverted(&self, revs: &[i64]) -> Res<HashSet<i64>> {
        let mut out = HashSet::new();
        for part in revs.chunks(50) {
            let ids: Vec<String> = part.iter().map(|r| r.to_string()).collect();
            let v = self
                .query(&[
                    ("action", "query"),
                    ("prop", "revisions"),
                    ("rvprop", "ids|tags"),
                    ("revids", &ids.join("|")),
                ])
                .await?;
            let revisions = v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|p| p["revisions"].as_array().into_iter().flatten());
            out.extend(
                revisions
                    .filter(|r| {
                        r["tags"]
                            .as_array()
                            .is_some_and(|t| t.iter().any(|x| x == "mw-reverted"))
                    })
                    .filter_map(|r| r["revid"].as_i64()),
            );
        }
        Ok(out)
    }

    /// The talk page of each page, or the other way round. Pages that are already of the wanted kind stay as they are.
    pub async fn counterparts(
        &self,
        titles: &[String],
        talk: bool,
    ) -> Res<std::collections::HashMap<String, String>> {
        let mut out = std::collections::HashMap::new();
        for part in titles.chunks(50) {
            let v = self
                .query(&[
                    ("action", "query"),
                    ("prop", "info"),
                    ("inprop", "associatedpage"),
                    ("titles", &part.join("|")),
                ])
                .await?;
            let from: std::collections::HashMap<&str, &str> = v["query"]["normalized"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|n| Some((n["from"].as_str()?, n["to"].as_str()?)))
                .collect();
            let per: std::collections::HashMap<&str, &str> = v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|p| {
                    p["ns"]
                        .as_i64()
                        .is_some_and(|n| n >= 0 && (n % 2 == 1) != talk)
                })
                .filter_map(|p| Some((p["title"].as_str()?, p["associatedpage"].as_str()?)))
                .collect();
            for t in part {
                if let Some(x) = per.get(from.get(t.as_str()).copied().unwrap_or(t)) {
                    out.insert(t.clone(), x.to_string());
                }
            }
        }
        Ok(out)
    }

    /// Per title as given: its namespace, whether it is missing and whether it is a redirect. Titles of other wikis are not in the answer.
    pub async fn facts(&self, titles: &[String]) -> Res<std::collections::HashMap<String, Facts>> {
        let mut out = std::collections::HashMap::new();
        for part in titles.chunks(50) {
            let v = self
                .query(&[
                    ("action", "query"),
                    ("prop", "info"),
                    ("titles", &part.join("|")),
                ])
                .await?;
            let from: std::collections::HashMap<&str, &str> = v["query"]["normalized"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|n| Some((n["from"].as_str()?, n["to"].as_str()?)))
                .collect();
            let per: std::collections::HashMap<&str, &Value> = v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| Some((p["title"].as_str()?, p)))
                .collect();
            for t in part {
                if let Some(p) = per.get(from.get(t.as_str()).copied().unwrap_or(t)) {
                    out.insert(
                        t.clone(),
                        Facts {
                            space: p["ns"].as_i64().unwrap_or(0),
                            missing: p["missing"] == true && p["known"] != true,
                            redirect: p["redirect"] == true,
                        },
                    );
                }
            }
        }
        Ok(out)
    }
    /// Where redirects lead to. Only titles that are redirects are in the answer.
    pub async fn redirect_targets(
        &self,
        titles: &[String],
    ) -> Res<std::collections::HashMap<String, String>> {
        let mut out = std::collections::HashMap::new();
        for part in titles.chunks(50) {
            let v = self
                .query(&[
                    ("action", "query"),
                    ("redirects", "1"),
                    ("titles", &part.join("|")),
                ])
                .await?;
            let map = |k: &str| -> std::collections::HashMap<String, String> {
                v["query"][k]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|n| {
                        Some((
                            n["from"].as_str()?.to_string(),
                            n["to"].as_str()?.to_string(),
                        ))
                    })
                    .collect()
            };
            let (from, to) = (map("normalized"), map("redirects"));
            for t in part {
                let mut n = from.get(t).unwrap_or(t);
                let begin = n;
                for _ in 0..5 {
                    match to.get(n) {
                        Some(x) => n = x,
                        None => break,
                    }
                }
                if n != begin {
                    out.insert(t.clone(), n.clone());
                }
            }
        }
        Ok(out)
    }
    pub async fn watch_page(&self, title: &str, on: bool) -> Res<()> {
        let token = self.token("watch").await?;
        let mut q = vec![
            ("action", "watch"),
            ("titles", title),
            ("assert", "user"),
            ("token", token.as_str()),
        ];
        if !on {
            q.push(("unwatch", "1"));
        }
        let v = self.question(&q, true).await?;
        match v.get("error") {
            None => Ok(()),
            Some(e) if e["code"] == "assertuserfailed" => Err(SESSION_EXPIRED.into()),
            Some(e) => Err(format!(
                "Not saved: {}",
                e["info"].as_str().unwrap_or("unknown error")
            )),
        }
    }

    /// Text of at most 50 titles. Missing pages are not in the answer.
    /// The first value is the title as requested, even if Wikipedia writes it differently.
    pub async fn pages(&self, titles: &[String]) -> Res<Vec<(String, Page)>> {
        let together = titles.join("|");
        let mut out = vec![];
        let mut further: Vec<(String, String)> = vec![];
        loop {
            let mut q = vec![
                ("action", "query"),
                ("prop", "revisions"),
                ("rvprop", "ids|content|timestamp|user"),
                ("rvslots", "main"),
                ("titles", together.as_str()),
            ];
            q.extend(further.iter().map(|(a, b)| (a.as_str(), b.as_str())));
            // POST, because 50 titles do not always fit in a URL.
            let v = self.question(&q, true).await?;
            if let Some(e) = v.get("error") {
                return Err(format!(
                    "Wikipedia: {}",
                    e["info"].as_str().unwrap_or("unknown error")
                ));
            }
            let from: std::collections::HashMap<&str, &str> = v["query"]["normalized"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|n| Some((n["to"].as_str()?, n["from"].as_str()?)))
                .collect();
            for p in v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(page)
            {
                out.push((
                    from.get(p.title.as_str())
                        .map_or_else(|| p.title.clone(), |s| s.to_string()),
                    p,
                ));
            }
            further = continuation(&v);
            if further.is_empty() {
                return Ok(out);
            }
        }
    }

    /// Which titles are disambiguation pages, also through a redirect. The value is the title of that page.
    pub async fn disambigpages(
        &self,
        titles: &[String],
    ) -> Res<std::collections::HashMap<String, String>> {
        let mut out = std::collections::HashMap::new();
        for part in titles.chunks(50) {
            let v = self
                .question(
                    &[
                        ("action", "query"),
                        ("prop", "pageprops"),
                        ("ppprop", "disambiguation"),
                        ("redirects", "1"),
                        ("titles", &part.join("|")),
                    ],
                    true,
                )
                .await?;
            if let Some(e) = v.get("error") {
                return Err(format!(
                    "Wikipedia: {}",
                    e["info"].as_str().unwrap_or("unknown error")
                ));
            }
            let map = |k: &str| -> std::collections::HashMap<String, String> {
                v["query"][k]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|n| Some((n["from"].as_str()?.into(), n["to"].as_str()?.into())))
                    .collect()
            };
            let (normal, door) = (map("normalized"), map("redirects"));
            let dp: HashSet<&str> = v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|p| p["pageprops"].get("disambiguation").is_some())
                .filter_map(|p| p["title"].as_str())
                .collect();
            for t in part {
                let n = normal.get(t).unwrap_or(t);
                let e = door.get(n).unwrap_or(n);
                if dp.contains(e.as_str()) {
                    out.insert(t.clone(), e.clone());
                }
            }
        }
        Ok(out)
    }

    /// Last revision of a page: number, author and summary. Zero if it does not exist.
    pub async fn last_revision(&self, title: &str) -> Res<(i64, String, String)> {
        let v = self
            .read(&[
                ("action", "query"),
                ("prop", "revisions"),
                ("titles", title),
                ("rvprop", "ids|user|comment"),
                ("rvlimit", "1"),
            ])
            .await?;
        let r = &v["query"]["pages"][0]["revisions"][0];
        let s = |k: &str| r[k].as_str().unwrap_or("").to_string();
        Ok((r["revid"].as_i64().unwrap_or(0), s("user"), s("comment")))
    }

    /// HTML of a text that is not saved yet.
    pub async fn example(&self, title: &str, text: &str) -> Res<String> {
        let v = self
            .question(
                &[
                    ("action", "parse"),
                    ("title", title),
                    ("text", text),
                    ("contentmodel", "wikitext"),
                    ("prop", "text|modules"),
                    ("pst", "1"),
                    ("disableeditsection", "1"),
                    ("disablelimitreport", "1"),
                    ("preview", "1"),
                ],
                true,
            )
            .await?;
        let html = v["parse"]["text"].as_str().ok_or_else(|| {
            format!(
                "No preview: {}",
                v["error"]["info"].as_str().unwrap_or("unknown error")
            )
        })?;
        Ok(self.styled(html, &v["parse"]["modulestyles"]).await)
    }

    /// HTML of a revision that is on the wiki.
    pub async fn revision_html(&self, rev: i64) -> Res<String> {
        self.html_of("oldid", &rev.to_string()).await
    }
    /// HTML of the newest version of a page.
    pub async fn page_html(&self, title: &str) -> Res<String> {
        self.html_of("page", title).await
    }
    async fn html_of(&self, what: &str, which: &str) -> Res<String> {
        let v = self
            .read(&[
                ("action", "parse"),
                (what, which),
                ("prop", "text|modules"),
                ("disableeditsection", "1"),
                ("disablelimitreport", "1"),
            ])
            .await?;
        let html = v["parse"]["text"]
            .as_str()
            .ok_or("This revision can no longer be read on Wikipedia.")?;
        Ok(self.styled(html, &v["parse"]["modulestyles"]).await)
    }

    /// Puts the wiki's own layout in front of page HTML, so that a preview looks like the article. Without it the interface uses a simple layout.
    async fn styled(&self, html: &str, modules: &Value) -> String {
        static KNOWN: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());
        let Some(address) = style_address(&self.api, html, modules) else {
            return html.into();
        };
        let known = KNOWN.lock().ok().and_then(|k| {
            k.iter()
                .find(|(a, _)| *a == address)
                .map(|(_, c)| c.clone())
        });
        let css = match known {
            Some(c) => c,
            None => {
                let Ok(r) = self
                    .http
                    .get(&address)
                    .timeout(Duration::from_secs(10))
                    .send()
                    .await
                else {
                    return html.into();
                };
                let is_css = r
                    .headers()
                    .get("content-type")
                    .and_then(|h| h.to_str().ok())
                    .is_some_and(|h| h.starts_with("text/css"));
                if !r.status().is_success() || !is_css {
                    return html.into();
                }
                let Ok(t) = r.text().await else {
                    return html.into();
                };
                let c = full_addresses(&t, &address);
                if let Ok(mut k) = KNOWN.lock() {
                    if k.len() >= 20 {
                        k.remove(0);
                    }
                    k.push((address, c.clone()));
                }
                c
            }
        };
        format!("<style data-wiki>{css}</style>{html}")
    }

    /// Saves a full page, only if it did not change since `revision`.
    pub async fn edit_page(
        &self,
        page_id: i64,
        revision: i64,
        text: &str,
        summary: &str,
        minor: bool,
        botflag: bool,
    ) -> Res<Storage> {
        let pid = page_id.to_string();
        let v = self
            .read(&[
                ("action", "query"),
                ("pageids", &pid),
                ("prop", "revisions"),
                ("rvprop", "ids"),
                ("curtimestamp", "1"),
            ])
            .await?;
        match v["query"]["pages"][0]["revisions"][0]["revid"].as_i64() {
            Some(r) if r == revision => {}
            Some(_) => {
                return Ok(Storage::Conflict(
                    "The page has been changed in the meantime.".into(),
                ))
            }
            None => return Ok(Storage::Conflict("The page no longer exists.".into())),
        }
        self.saving(
            &pid,
            revision,
            v["curtimestamp"].as_str().unwrap_or("now"),
            text,
            summary,
            minor,
            botflag,
        )
        .await
    }

    /// Estimates when a sentence was added, with a binary search in the history.
    pub async fn redate(&self, title: &str, anchor: &str) -> Res<Option<String>> {
        let mut revs: Vec<(i64, String)> = vec![];
        let mut further = String::new();
        for _ in 0..10 {
            let mut q = vec![
                ("action", "query"),
                ("prop", "revisions"),
                ("titles", title),
                ("rvprop", "ids|timestamp"),
                ("rvlimit", "500"),
                ("rvdir", "newer"),
            ];
            if !further.is_empty() {
                q.push(("rvcontinue", &further));
            }
            let v = self.read(&q).await?;
            for r in v["query"]["pages"][0]["revisions"]
                .as_array()
                .into_iter()
                .flatten()
            {
                if let (Some(i), Some(t)) = (r["revid"].as_i64(), r["timestamp"].as_str()) {
                    revs.push((i, t.into()));
                }
            }
            match v["continue"]["rvcontinue"].as_str() {
                Some(c) => further = c.into(),
                None => {
                    further.clear();
                    break;
                }
            }
        }
        if revs.is_empty() || !further.is_empty() {
            return Ok(None);
        }
        let (mut lo, mut hi) = (0, revs.len() - 1);
        if !self.contains(revs[hi].0, anchor).await? {
            return Ok(None);
        }
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.contains(revs[mid].0, anchor).await? {
                hi = mid
            } else {
                lo = mid + 1
            }
        }
        Ok(Some(revs[lo].1.clone()))
    }

    async fn contains(&self, rev: i64, anchor: &str) -> Res<bool> {
        let id = rev.to_string();
        let v = self
            .read(&[
                ("action", "query"),
                ("prop", "revisions"),
                ("revids", &id),
                ("rvprop", "content"),
                ("rvslots", "main"),
            ])
            .await?;
        Ok(
            v["query"]["pages"][0]["revisions"][0]["slots"]["main"]["content"]
                .as_str()
                .is_some_and(|t| normal(t).contains(anchor)),
        )
    }

    async fn token(&self, kind: &str) -> Res<String> {
        let v = self
            .read(&[("action", "query"), ("meta", "tokens"), ("type", kind)])
            .await?;
        v["query"]["tokens"][format!("{kind}token")]
            .as_str()
            .map(String::from)
            .ok_or("No token received from Wikipedia".into())
    }

    /// Logs in with a bot password (Special:BotPasswords).
    pub async fn login(&self, name: &str, password: &str) -> Res<String> {
        if name.trim().is_empty() || password.is_empty() {
            return Err(
                "First log in with your Wikipedia account in Settings, under Accounts.".into(),
            );
        }
        let t = self.token("login").await?;
        let v = self
            .question(
                &[
                    ("action", "login"),
                    ("lgname", name.trim()),
                    ("lgpassword", password),
                    ("lgtoken", &t),
                ],
                true,
            )
            .await?;
        if v["login"]["result"] == "Success" {
            return Ok(v["login"]["lgusername"].as_str().unwrap_or(name).into());
        }
        let reason = v["login"]["reason"]
            .as_str()
            .or(v["login"]["reason"]["text"].as_str())
            .or(v["error"]["info"].as_str())
            .unwrap_or("unknown reason");
        Err(format!("Login failed: {reason}"))
    }

    /// Replaces exactly one sentence. Requires that `login` succeeded.
    pub async fn edit(
        &self,
        page_id: i64,
        old: &str,
        updated: &str,
        summary: &str,
        botflag: bool,
    ) -> Res<Storage> {
        let pid = page_id.to_string();
        let v = self
            .read(&[
                ("action", "query"),
                ("pageids", &pid),
                ("prop", "revisions"),
                ("rvprop", "ids|content"),
                ("rvslots", "main"),
                ("curtimestamp", "1"),
            ])
            .await?;
        let r = &v["query"]["pages"][0]["revisions"][0];
        let (Some(text), Some(rev)) = (r["slots"]["main"]["content"].as_str(), r["revid"].as_i64())
        else {
            return Ok(Storage::Conflict("The article no longer exists.".into()));
        };
        match text.matches(old).count() {
            1 => {}
            0 => {
                return Ok(Storage::Conflict(
                    "This sentence is no longer like this in the article.".into(),
                ))
            }
            _ => {
                return Ok(Storage::Conflict(
                    "This sentence is in the article more than once.".into(),
                ))
            }
        }
        let updated = text.replacen(old, updated, 1);
        self.saving(
            &pid,
            rev,
            v["curtimestamp"].as_str().unwrap_or("now"),
            &updated,
            summary,
            false,
            botflag,
        )
        .await
    }

    /// Reverts one of your own edits. Later edits by others stay, or it fails.
    pub async fn revert_edit(
        &self,
        page_id: i64,
        revision: i64,
        summary: &str,
        botflag: bool,
    ) -> Res<Storage> {
        self.undo(page_id, revision, None, summary, botflag).await
    }

    async fn undo(
        &self,
        page_id: i64,
        revision: i64,
        after: Option<i64>,
        summary: &str,
        botflag: bool,
    ) -> Res<Storage> {
        let after = after.map(|n| n.to_string());
        let (pid, rev, token) = (
            page_id.to_string(),
            revision.to_string(),
            self.token("csrf").await?,
        );
        let mut q = vec![
            ("action", "edit"),
            ("pageid", pid.as_str()),
            ("undo", rev.as_str()),
            ("summary", summary),
            ("nocreate", "1"),
            ("assert", "user"),
        ];
        if botflag {
            q.push(("bot", "1"));
        }
        if let Some(n) = &after {
            // With baserevid, Wikipedia refuses if somebody just got in between.
            q.extend([("undoafter", n.as_str()), ("baserevid", rev.as_str())]);
        }
        q.push(("token", &token));
        let v = self.question(&q, true).await?;
        if v["edit"]["result"] == "Success" {
            return Ok(match v["edit"]["newrevid"].as_i64() {
                Some(r) => Storage::Succeeded(r),
                None => Storage::Conflict("This edit had already been reverted.".into()),
            });
        }
        match v["error"]["code"].as_str() {
            Some("undofailure" | "undo-failure" | "editconflict") => Ok(Storage::Conflict(
                "Later edits make automatic reverting impossible. Do it on Wikipedia itself."
                    .into(),
            )),
            Some("assertuserfailed") => Err(SESSION_EXPIRED.into()),
            _ => Err(format!(
                "Not reverted: {}",
                v["error"]["info"]
                    .as_str()
                    .unwrap_or("Wikipedia refused the edit")
            )),
        }
    }

    /// Newest edits in articles that are still at the top of the history, without bots.
    /// With `watchlist` only pages you watch; you have to be logged in for that.
    pub async fn recent_edits(&self, max: usize, watchlist: bool) -> Res<Vec<crate::vandal::Edit>> {
        let max = max.to_string();
        let v = if watchlist {
            let v = self
                .question(
                    &[
                        ("action", "query"),
                        ("list", "watchlist"),
                        ("wltype", "edit"),
                        ("wlnamespace", "0"),
                        ("wlshow", "!bot"),
                        ("wlprop", "title|ids|sizes|flags|user|timestamp|comment"),
                        ("wllimit", &max),
                        ("assert", "user"),
                    ],
                    false,
                )
                .await?;
            match v["error"]["code"].as_str() {
                None => v,
                Some("assertuserfailed") => return Err(SESSION_EXPIRED.into()),
                Some("permissiondenied") if self.bearer.is_some() => return Err("WikiManitas has no permission to read your watchlist.".into()),
                Some("permissiondenied") => return Err("Your bot password may not read your watchlist. Give it the right to view your watchlist on Special:BotPasswords.".into()),
                Some(_) => return Err(format!("Wikipedia: {}", v["error"]["info"].as_str().unwrap_or("unknown error"))),
            }
        } else {
            self.read(&[
                ("action", "query"),
                ("list", "recentchanges"),
                ("rctype", "edit"),
                ("rcnamespace", "0"),
                ("rcshow", "!bot"),
                ("rctoponly", "1"),
                ("rcprop", "title|ids|sizes|flags|user|timestamp|comment"),
                ("rclimit", &max),
            ])
            .await?
        };
        Ok(v["query"][if watchlist {
            "watchlist"
        } else {
            "recentchanges"
        }]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| {
            let t = |k: &str| r[k].as_str().unwrap_or("").to_string();
            Some(crate::vandal::Edit {
                title: r["title"].as_str()?.into(),
                rev: r["revid"].as_i64()?,
                user: r["user"].as_str().filter(|u| !u.is_empty())?.into(),
                without_account: r["anon"].as_bool().unwrap_or(false)
                    || r["temp"].as_bool().unwrap_or(false),
                changes: None,
                time: t("timestamp"),
                summary: t("comment"),
                diff: r["newlen"].as_i64().unwrap_or(0) - r["oldlen"].as_i64().unwrap_or(0),
                risk: None,
            })
        })
        .collect())
    }

    /// Source article with its Dutch counterpart and Wikidata item, if they exist.
    pub async fn sourcearticle(&self, title: &str) -> Res<Sourcearticle> {
        let v = self
            .read(&[
                ("action", "query"),
                ("prop", "revisions|langlinks|pageprops"),
                ("titles", title),
                ("redirects", "1"),
                ("rvprop", "ids|content|timestamp|user"),
                ("rvslots", "main"),
                ("lllang", "nl"),
                ("ppprop", "wikibase_item"),
            ])
            .await?;
        let p = &v["query"]["pages"][0];
        let t = |x: &Value| x.as_str().unwrap_or("").to_string();
        Ok(Sourcearticle {
            dutch: t(&p["langlinks"][0]["title"]),
            wikidata: t(&p["pageprops"]["wikibase_item"]),
            page: page(p)
                .ok_or_else(|| format!("The article {title} does not exist in that language."))?,
        })
    }

    /// Dutch title per title, also through redirects. Titles without a Dutch page are missing.
    pub async fn in_dutch(&self, titles: &[String]) -> Res<Vec<(String, String)>> {
        let mut out = vec![];
        for part in titles.chunks(50) {
            let together = part.join("|");
            let (mut per, mut to): (
                std::collections::HashMap<String, String>,
                std::collections::HashMap<String, String>,
            ) = Default::default();
            let mut further: Vec<(String, String)> = vec![];
            loop {
                let mut q = vec![
                    ("action", "query"),
                    ("prop", "langlinks"),
                    ("lllang", "nl"),
                    ("lllimit", "500"),
                    ("redirects", "1"),
                    ("titles", together.as_str()),
                ];
                q.extend(further.iter().map(|(a, b)| (a.as_str(), b.as_str())));
                let v = self.question(&q, true).await?;
                if let Some(e) = v.get("error") {
                    return Err(format!(
                        "Wikipedia: {}",
                        e["info"].as_str().unwrap_or("unknown error")
                    ));
                }
                for k in ["normalized", "redirects"] {
                    to.extend(
                        v["query"][k]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|n| {
                                Some((
                                    n["from"].as_str()?.to_string(),
                                    n["to"].as_str()?.to_string(),
                                ))
                            }),
                    );
                }
                per.extend(
                    v["query"]["pages"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|p| {
                            Some((
                                p["title"].as_str()?.to_string(),
                                p["langlinks"][0]["title"].as_str()?.to_string(),
                            ))
                        }),
                );
                further = continuation(&v);
                if further.is_empty() {
                    break;
                }
            }
            for t in part {
                let mut n = t;
                for _ in 0..3 {
                    match to.get(n) {
                        Some(x) => n = x,
                        None => break,
                    }
                }
                if let Some(x) = per.get(n) {
                    out.push((t.clone(), x.clone()));
                }
            }
        }
        Ok(out)
    }

    /// Files that exist neither here nor on Commons.
    pub async fn unknown_files(&self, names: &[String]) -> Res<std::collections::BTreeSet<String>> {
        let mut out = std::collections::BTreeSet::new();
        for part in names.chunks(50) {
            let t: Vec<String> = part.iter().map(|n| format!("File:{n}")).collect();
            let v = self
                .question(
                    &[
                        ("action", "query"),
                        ("prop", "imageinfo"),
                        ("titles", &t.join("|")),
                    ],
                    true,
                )
                .await?;
            // The app compares by name without namespace.
            out.extend(
                v["query"]["pages"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|p| p.get("imageinfo").is_none())
                    .filter_map(|p| {
                        p["title"]
                            .as_str()?
                            .split_once(':')
                            .map(|x| x.1.to_string())
                    }),
            );
        }
        Ok(out)
    }

    /// Creates a new page. If it already exists, nothing happens.
    pub async fn make_page(
        &self,
        title: &str,
        text: &str,
        summary: &str,
        bot: bool,
    ) -> Res<(i64, Storage)> {
        let token = self.token("csrf").await?;
        let mut p = vec![
            ("action", "edit"),
            ("title", title),
            ("text", text),
            ("summary", summary),
            ("createonly", "1"),
            ("notminor", "1"),
            ("watchlist", self.watch.as_str()),
            ("assert", "user"),
            ("token", &token),
        ];
        if bot {
            p.push(("bot", "1"));
        }
        let v = self.question(&p, true).await?;
        if v["edit"]["result"] == "Success" {
            return Ok((
                v["edit"]["pageid"].as_i64().unwrap_or(0),
                Storage::Succeeded(v["edit"]["newrevid"].as_i64().unwrap_or(0)),
            ));
        }
        match v["error"]["code"].as_str() {
            Some("articleexists") => Ok((
                0,
                Storage::Conflict(
                    "This page already exists. Choose another title, or update the existing page."
                        .into(),
                ),
            )),
            Some("assertuserfailed") => Err(SESSION_EXPIRED.into()),
            _ => Err(format!(
                "Not published: {}",
                v["error"]["info"]
                    .as_str()
                    .or(v["edit"]["info"].as_str())
                    .unwrap_or("Wikipedia refused the edit")
            )),
        }
    }

    /// Chance of a revert according to Lift Wing. `None` if the model cannot judge this revision.
    pub async fn risk(&self, address: &str, language: &str, rev: i64) -> Res<Option<f64>> {
        let r = self
            .http
            .post(address)
            .json(&serde_json::json!({"rev_id": rev, "lang": language}))
            .timeout(Duration::from_secs(20))
            .send()
            .await
            .map_err(|_| "The Wikimedia risk service cannot be reached.".to_string())?;
        match r.status().as_u16() {
            200..=299 => {}
            429 => return Err("Wikimedia's risk service asks you to wait a moment.".into()),
            401 | 403 | 404 | 410 => return Err(format!("Wikimedia's risk service refuses the request (HTTP {}). Wikimedia is changing these addresses step by step; check the address in Settings.", r.status().as_u16())),
            _ => return Ok(None),
        }
        let v: Value = r.json().await.unwrap_or_default();
        Ok(v["output"]["probabilities"]["true"].as_f64())
    }

    pub async fn editcounts(
        &self,
        names: &[String],
    ) -> Res<std::collections::HashMap<String, i64>> {
        let mut out = std::collections::HashMap::new();
        let names: Vec<String> = names
            .iter()
            .cloned()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        for part in names.chunks(50) {
            let v = self
                .question(
                    &[
                        ("action", "query"),
                        ("list", "users"),
                        ("usprop", "editcount"),
                        ("ususers", &part.join("|")),
                    ],
                    true,
                )
                .await?;
            out.extend(
                v["query"]["users"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|u| {
                        Some((u["name"].as_str()?.to_string(), u["editcount"].as_i64()?))
                    }),
            );
        }
        Ok(out)
    }

    /// Last article edits by a user.
    pub async fn contributions(&self, who: &str) -> Res<Vec<crate::vandal::Contribution>> {
        let v = self
            .read(&[
                ("action", "query"),
                ("list", "usercontribs"),
                ("ucuser", who),
                ("ucnamespace", "0"),
                ("uclimit", "15"),
                ("ucprop", "title|ids|timestamp|comment|sizediff|tags|flags"),
            ])
            .await?;
        Ok(v["query"]["usercontribs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| {
                Some(crate::vandal::Contribution {
                    title: r["title"].as_str()?.into(),
                    rev: r["revid"].as_i64()?,
                    time: r["timestamp"].as_str().unwrap_or("").into(),
                    summary: r["comment"].as_str().unwrap_or("").into(),
                    diff: r["sizediff"].as_i64().unwrap_or(0),
                    last: r["top"].as_bool().unwrap_or(false),
                    reverted: r["tags"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|t| t == "mw-reverted"),
                })
            })
            .collect())
    }

    /// What helps to judge a user: age of the account, a block, reverted edits and subjects on the talk page.
    pub async fn about_user(&self, who: &str) -> Res<crate::vandal::About> {
        let v = self
            .read(&[
                ("action", "query"),
                ("list", "users|usercontribs"),
                ("ususers", who),
                ("usprop", "registration|blockinfo"),
                ("ucuser", who),
                ("uclimit", "50"),
                ("ucprop", "tags"),
            ])
            .await?;
        let (u, edits) = (
            &v["query"]["users"][0],
            v["query"]["usercontribs"]
                .as_array()
                .cloned()
                .unwrap_or_default(),
        );
        let talk = format!("User talk:{who}");
        let page = self.pages(&[talk]).await?.into_iter().next().map(|x| x.1);
        Ok(crate::vandal::About {
            since: u["registration"].as_str().unwrap_or("").into(),
            // A partial block only covers some pages.
            blocked: u["blockid"].is_i64() && !u["blockpartial"].as_bool().unwrap_or(false),
            recent: edits.len(),
            reverted: edits
                .iter()
                .filter(|r| {
                    r["tags"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|t| t == "mw-reverted")
                })
                .count(),
            talk: page.map(|p| crate::vandal::subjects(&p.text)),
        })
    }

    /// Page number and the newest revisions with their user; a hidden user is empty.
    pub async fn history(&self, title: &str, max: usize) -> Res<(i64, Vec<(i64, String)>)> {
        let v = self
            .read(&[
                ("action", "query"),
                ("prop", "revisions"),
                ("titles", title),
                ("rvprop", "ids|user"),
                ("rvlimit", &max.to_string()),
            ])
            .await?;
        let p = &v["query"]["pages"][0];
        let revs = p["revisions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| {
                Some((
                    r["revid"].as_i64()?,
                    r["user"].as_str().unwrap_or("").to_string(),
                ))
            })
            .collect();
        Ok((p["pageid"].as_i64().unwrap_or(0), revs))
    }

    /// The last 50 revisions with all details, newest first. Empty if the page does not exist.
    pub async fn latest_edits(&self, title: &str) -> Res<Vec<crate::vandal::Edit>> {
        self.edits_from(title, 0).await
    }
    /// The same, from a revision; 0 begins at the newest.
    pub async fn edits_from(&self, title: &str, from: i64) -> Res<Vec<crate::vandal::Edit>> {
        let from = from.to_string();
        let mut q = vec![
            ("action", "query"),
            ("prop", "revisions"),
            ("titles", title),
            ("rvprop", "ids|user|comment|timestamp|size|flags"),
            ("rvlimit", "50"),
        ];
        if from != "0" {
            q.push(("rvstartid", from.as_str()));
        }
        let v = self.read(&q).await?;
        let revs: Vec<&Value> = v["query"]["pages"][0]["revisions"]
            .as_array()
            .into_iter()
            .flatten()
            .collect();
        let size = |n: usize| revs.get(n).and_then(|r| r["size"].as_i64()).unwrap_or(0);
        Ok(revs
            .iter()
            .enumerate()
            .filter_map(|(n, r)| {
                let t = |k: &str| r[k].as_str().unwrap_or("").to_string();
                Some(crate::vandal::Edit {
                    title: title.into(),
                    rev: r["revid"].as_i64()?,
                    user: t("user"),
                    without_account: r["anon"].as_bool().unwrap_or(false)
                        || r["temp"].as_bool().unwrap_or(false),
                    changes: None,
                    time: t("timestamp"),
                    summary: t("comment"),
                    diff: size(n) - size(n + 1),
                    risk: None,
                })
            })
            .collect())
    }

    pub async fn revisiontext(&self, rev: i64) -> Res<String> {
        let v = self
            .read(&[
                ("action", "query"),
                ("prop", "revisions"),
                ("revids", &rev.to_string()),
                ("rvprop", "content"),
                ("rvslots", "main"),
            ])
            .await?;
        v["query"]["pages"][0]["revisions"][0]["slots"]["main"]["content"]
            .as_str()
            .map(String::from)
            .ok_or("This revision can no longer be read on Wikipedia.".into())
    }

    /// Last revision per existing title: number, user and summary.
    pub async fn revisions(
        &self,
        titles: &[String],
    ) -> Res<std::collections::HashMap<String, (i64, String, String)>> {
        let mut out = std::collections::HashMap::new();
        for part in titles.chunks(50) {
            let v = self
                .question(
                    &[
                        ("action", "query"),
                        ("prop", "revisions"),
                        ("rvprop", "ids|user|comment"),
                        ("titles", &part.join("|")),
                    ],
                    true,
                )
                .await?;
            if let Some(e) = v.get("error") {
                return Err(format!(
                    "Wikipedia: {}",
                    e["info"].as_str().unwrap_or("unknown error")
                ));
            }
            let from: std::collections::HashMap<&str, &str> = v["query"]["normalized"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|n| Some((n["from"].as_str()?, n["to"].as_str()?)))
                .collect();
            let per: std::collections::HashMap<&str, &Value> = v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| Some((p["title"].as_str()?, p["revisions"].get(0)?)))
                .collect();
            for t in part {
                if let Some(r) = per.get(from.get(t.as_str()).copied().unwrap_or(t)) {
                    let s = |k: &str| r[k].as_str().unwrap_or("").to_string();
                    out.insert(
                        t.clone(),
                        (r["revid"].as_i64().unwrap_or(0), s("user"), s("comment")),
                    );
                }
            }
        }
        Ok(out)
    }

    /// Puts a page back to `base`, if `rev` is still the latest revision.
    pub async fn revert_series(
        &self,
        page_id: i64,
        rev: i64,
        base: i64,
        summary: &str,
    ) -> Res<Storage> {
        self.undo(page_id, rev, Some(base), summary, false).await
    }

    /// Thanks the author of a revision. Everybody can see that in the log of the wiki, and it cannot be undone.
    pub async fn thank(&self, rev: i64) -> Res<()> {
        let token = self.token("csrf").await?;
        let v = self
            .question(
                &[
                    ("action", "thank"),
                    ("rev", &rev.to_string()),
                    ("source", "wikimanitas"),
                    ("assert", "user"),
                    ("token", &token),
                ],
                true,
            )
            .await?;
        if v["result"]["success"] == 1 {
            return Ok(());
        }
        if v["error"]["code"] == "assertuserfailed" {
            return Err(SESSION_EXPIRED.into());
        }
        Err(format!(
            "Not thanked: {}",
            v["error"]["info"]
                .as_str()
                .unwrap_or("Wikipedia did not confirm it")
        ))
    }

    /// New heading on somebody's talk page.
    pub async fn talk(&self, user: &str, heading: &str, text: &str) -> Res<()> {
        let token = self.token("csrf").await?;
        let v = self
            .question(
                &[
                    ("action", "edit"),
                    ("title", &format!("User talk:{user}")),
                    ("section", "new"),
                    ("sectiontitle", heading),
                    ("text", text),
                    ("assert", "user"),
                    ("token", &token),
                ],
                true,
            )
            .await?;
        if v["edit"]["result"] == "Success" {
            return Ok(());
        }
        if v["error"]["code"] == "assertuserfailed" {
            return Err(SESSION_EXPIRED.into());
        }
        Err(format!(
            "Message not placed: {}",
            v["error"]["info"]
                .as_str()
                .unwrap_or("Wikipedia refused the edit")
        ))
    }

    #[allow(clippy::too_many_arguments)]
    async fn saving(
        &self,
        pid: &str,
        rev: i64,
        started: &str,
        updated: &str,
        summary: &str,
        minor: bool,
        botflag: bool,
    ) -> Res<Storage> {
        let (rev, token) = (rev.to_string(), self.token("csrf").await?);
        let mut q = vec![
            ("action", "edit"),
            ("pageid", pid),
            ("text", updated),
            ("summary", summary),
            ("baserevid", rev.as_str()),
            ("starttimestamp", started),
            ("nocreate", "1"),
            ("assert", "user"),
            ("watchlist", self.watch.as_str()),
        ];
        if botflag {
            q.push(("bot", "1"));
        }
        q.push(if minor {
            ("minor", "1")
        } else {
            ("notminor", "1")
        });
        q.push(("token", &token));
        let v = self.question(&q, true).await?;
        if v["edit"]["result"] == "Success" {
            return Ok(Storage::Succeeded(
                v["edit"]["newrevid"].as_i64().unwrap_or(0),
            ));
        }
        if v["error"]["code"] == "editconflict" {
            return Ok(Storage::Conflict(
                "Somebody else just edited the article. Try again.".into(),
            ));
        }
        if v["error"]["code"] == "assertuserfailed" {
            return Err(SESSION_EXPIRED.into());
        }
        Err(format!(
            "Not saved: {}",
            v["error"]["info"]
                .as_str()
                .or(v["edit"]["info"].as_str())
                .unwrap_or("Wikipedia refused the edit")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn a_password_does_not_follow_a_redirect() {
        let k = |a: &str, b: &str| kin(&url::Url::parse(a).unwrap(), &url::Url::parse(b).unwrap());
        assert!(
            k("https://wiki.example/w/api.php", "https://wiki.example/x")
                && k(
                    "https://be-x-old.wikipedia.org/a",
                    "https://be-tarask.wikipedia.org/a"
                )
        );
        assert!(
            !k("https://nl.wikipedia.org/a", "https://evil.example/a")
                && !k("https://nl.wikipedia.org/a", "http://nl.wikipedia.org/a")
                && !k(
                    "https://nl.wikipedia.org/a",
                    "https://nl.wikipedia.org:8443/a"
                )
        );
    }
    #[test]
    fn layout_of_the_wiki() {
        let a = style_address(
            "https://ar.wikipedia.org/w/api.php",
            "<div class=\"x\" lang=\"ar\" dir=\"rtl\">t</div>",
            &json!(["ext.cite.styles", "a b&c"]),
        )
        .unwrap();
        assert_eq!(a, "https://ar.wikipedia.org/w/load.php?lang=ar&modules=skins.vector.styles.legacy%7Csite.styles%7Cext.cite.styles&only=styles&skin=vector");
        assert!(style_address("https://x.org/other", "", &json!(null)).is_none());
        assert_eq!(
            full_addresses("a{b:url(/w/i.svg)}c{d:url(\"//u.org/i\")}</style>", &a),
            "a{b:url(https://ar.wikipedia.org/w/i.svg)}c{d:url(\"https://u.org/i\")}<\\/style>"
        );
    }
}
