//! Logging in through the browser, with OAuth 2.0 and PKCE. The app never sees a password.
//! A desktop app cannot keep a secret, so it is registered as a public ("non-confidential") client: the client ID is all there is.
use crate::db::Settings;
use crate::error::{Error, Kind};
use crate::Res;
use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use url::Url;

/// Client ID of WikiManitas on Meta-Wiki, approved for all Wikimedia wikis, where everybody can see it. The secret that came with it is not needed here
/// and may never be in the code: see docs/development.md.
const CLIENT_ID: &str = "a58bd41c0230a112b806c6e058dc4740";
const META: &str = "https://meta.wikimedia.org";
/// Part after the name in the login of such an account. A bot password can never look like this.
const MARK: &str = "@@oauth";
/// Registered without a port: for this address the wiki accepts every port.
const PATH: &str = "/wikimanitas";
/// This long you have to log in and give permission in the browser.
const PATIENCE: Duration = Duration::from_secs(600);

pub fn login_for(name: &str) -> String {
    format!("{name}{MARK}")
}
pub fn is(login: &str) -> bool {
    login.trim().ends_with(MARK)
}
/// The client ID to use: your own, or else that of the app. Empty means that logging in through the browser is not possible yet.
pub fn client(settings: &Settings) -> String {
    let own = settings.oauth_client.trim();
    if !own.is_empty() {
        own.into()
    } else if base(&settings.api_url).is_ok_and(|b| b.starts_with(META)) {
        CLIENT_ID.into()
    } else {
        // Another wiki does not know our registration.
        String::new()
    }
}

/// Where the wiki handles permissions. All Wikimedia wikis do that together on Meta-Wiki.
pub fn base(api: &str) -> Res<String> {
    let u = Url::parse(api).map_err(|_| "Invalid API address")?;
    let host = u.host_str().unwrap_or("");
    let ours = [
        "wikipedia.org",
        "wikimedia.org",
        "mediawiki.org",
        "wikidata.org",
        "wiktionary.org",
        "wikiquote.org",
        "wikibooks.org",
        "wikisource.org",
        "wikinews.org",
        "wikivoyage.org",
        "wikiversity.org",
    ];
    if ours
        .iter()
        .any(|d| host == *d || host.ends_with(&format!(".{d}")))
    {
        return Ok(format!("{META}/w/rest.php"));
    }
    api.strip_suffix("api.php")
        .map(|a| format!("{a}rest.php"))
        .ok_or("Invalid API address".into())
}

/// Where you log out in the browser. Without that, the wiki keeps asking permission for the same account.
pub fn logout(base: &str) -> String {
    format!(
        "{}?title=Special:UserLogout",
        base.replace("rest.php", "index.php")
    )
}

/// What stays in the keychain. The access token itself only lives in memory.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Permission {
    pub base: String,
    pub client: String,
    pub refresh: String,
}
#[derive(Clone)]
pub struct Token {
    pub access: String,
    until: Instant,
}
impl Token {
    pub fn valid(&self) -> bool {
        self.until > Instant::now()
    }
}

fn random() -> Res<String> {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).map_err(|e| format!("No random numbers: {e}"))?;
    Ok(URL_SAFE_NO_PAD.encode(b))
}
fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier))
}

/// What you read in the browser afterwards, in the language of the app.
pub struct Texts<'a> {
    pub ready: &'a str,
    pub failed: &'a str,
    /// You chose not to give permission, perhaps because it was the wrong account.
    pub refused: &'a str,
    /// The link below that: its text, and the page where you log out in the browser.
    pub logout: Option<(&'a str, String)>,
    /// The button that leads back to the app, where a browser can open it.
    pub back: &'a str,
}
/// Android opens the app for this address: see AndroidManifest.xml. It says nothing, so another app learns nothing from it.
const APP: &str = "wikimanitas://back";
/// The button back to the app on a phone, where the browser covers it. If it went well, the page also goes there by
/// itself. Not every browser allows that without a tap, and after a failure you first have to read what happened.
fn way_back(ready: bool, text: &str) -> String {
    let button = format!("<a href=\"{APP}\">{}</a>", html_escape::encode_text(text));
    if ready {
        format!("{button}<script>location.href = '{APP}';</script>")
    } else {
        button
    }
}
fn refused() -> Error {
    let text = "You did not give permission in the browser.";
    Error::new(Kind::PermissionRefused, text)
}

/// The page that says how it went. Its first sentence is the title. Everything is in the page itself: this door closes right after it.
fn page(ready: bool, text: &str, link: &str) -> String {
    let logo = format!(
        "data:image/svg+xml;base64,{}",
        STANDARD.encode(include_str!("../../brand/logo.svg"))
    );
    let end = text
        .char_indices()
        .map(|(i, c)| (i + c.len_utf8(), c))
        .find(|(i, c)| match c {
            '。' => true,
            '.' | '।' | '۔' => text[*i..].starts_with(' '),
            _ => false,
        })
        .map_or(text.len(), |(i, _)| i);
    let (title, rest) = text.split_at(end);
    include_str!("oauth.html")
        .replace("{logo}", &logo)
        .replace("{kind}", if ready { "ready" } else { "failed" })
        .replace(
            "{shape}",
            if ready {
                "M5 13l4.5 4.5L19 7.5"
            } else {
                "M12 5.5v8M12 18.2v.1"
            },
        )
        .replace("{link}", link)
        .replace("{title}", &html_escape::encode_text(title))
        .replace("{text}", &html_escape::encode_text(rest.trim()))
}

/// Where the browser brings its answer. It listens before the browser opens, so that the answer always arrives.
pub struct Door {
    listener: TcpListener,
    pub redirect: String,
    pub state: String,
    pub verifier: String,
}
/// One attempt to log in to the wiki.
pub struct Attempt {
    door: Door,
    base: String,
    client: String,
}
impl Attempt {
    pub async fn new(base: &str, client: &str) -> Res<Self> {
        if client.is_empty() {
            return Err(
                "Logging in through the browser is not available yet. Use a bot password.".into(),
            );
        }
        Ok(Self {
            door: Door::new("127.0.0.1").await?,
            base: base.into(),
            client: client.into(),
        })
    }
    /// The page to open in the browser.
    pub fn address(&self) -> Res<Url> {
        let q = [
            ("response_type", "code"),
            ("client_id", self.client.as_str()),
            ("redirect_uri", &self.door.redirect),
            ("state", &self.door.state),
            ("code_challenge", &self.door.challenge()),
            ("code_challenge_method", "S256"),
        ];
        Url::parse_with_params(&format!("{}/oauth2/authorize", self.base), q)
            .map_err(|e| e.to_string().into())
    }
    /// Waits for the browser.
    pub async fn wait(self, texts: &Texts<'_>) -> Res<(Permission, Token)> {
        let code = self.door.wait(texts).await?;
        let form = [
            ("grant_type", "authorization_code"),
            ("client_id", self.client.as_str()),
            ("redirect_uri", &self.door.redirect),
            ("code", &code),
            ("code_verifier", &self.door.verifier),
        ];
        exchange(&self.base, &self.client, &form).await
    }
}
impl Door {
    /// `host` is the name of this computer that the service accepts.
    pub async fn new(host: &str) -> Res<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0))
            .await
            .map_err(|e| format!("The app cannot receive the answer of the browser: {e}"))?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        Ok(Self {
            listener,
            redirect: format!("http://{host}:{port}{PATH}"),
            state: random()?,
            verifier: random()?,
        })
    }
    pub fn challenge(&self) -> String {
        challenge(&self.verifier)
    }
    /// Waits for the code of the browser.
    pub async fn wait(&self, texts: &Texts<'_>) -> Res<String> {
        tokio::time::timeout(PATIENCE, self.code(texts))
            .await
            .map_err(|_| "You did not give permission in the browser in time. Try again.")?
    }
    async fn code(&self, texts: &Texts<'_>) -> Res<String> {
        loop {
            let Ok((mut c, _)) = self.listener.accept().await else {
                continue;
            };
            // A browser also opens connections it does not use; those must not hold up the real one.
            let Ok(Some(line)) =
                tokio::time::timeout(Duration::from_secs(2), first_line(&mut c)).await
            else {
                continue;
            };
            let answer = self.read(&line);
            let (status, text) = match &answer {
                None => ("404 Not Found", texts.failed),
                Some(Ok(_)) => ("200 OK", texts.ready),
                Some(Err(e)) if e.is(Kind::PermissionRefused) => ("200 OK", texts.refused),
                Some(Err(_)) => ("200 OK", texts.failed),
            };
            let mut link = match (&answer, &texts.logout) {
                (Some(Err(e)), Some((text, to))) if e.is(Kind::PermissionRefused) => format!(
                    "<a href=\"{}\">{}</a>",
                    html_escape::encode_double_quoted_attribute(to),
                    html_escape::encode_text(text)
                ),
                _ => String::new(),
            };
            let ready = matches!(answer, Some(Ok(_)));
            if cfg!(target_os = "android") && answer.is_some() {
                link += &way_back(ready, texts.back);
            }
            let html = page(ready, text, &link);
            let _ = c.write_all(format!("HTTP/1.1 {status}\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\ncache-control: no-store\r\nreferrer-policy: no-referrer\r\nconnection: close\r\n\r\n{html}", html.len()).as_bytes()).await;
            let _ = c.shutdown().await;
            if let Some(r) = answer {
                return r;
            }
        }
    }
    /// The code from the first line of the request. `None` if it is not the answer to this attempt.
    fn read(&self, line: &str) -> Option<Res<String>> {
        let mut w = line.split(' ');
        let (Some("GET"), Some(path)) = (w.next(), w.next()) else {
            return None;
        };
        let u = Url::parse("http://127.0.0.1").ok()?.join(path).ok()?;
        let q = |k: &str| {
            u.query_pairs()
                .find(|(a, _)| a == k)
                .map(|(_, v)| v.into_owned())
        };
        // Another program or website could send a code of its own here; only this attempt knows the state.
        if u.path() != PATH {
            return None;
        }
        let Some(state) = q("state") else {
            // MediaWiki leaves out the state when you click "Cancel", and calls that "unauthorized_client".
            // Anybody could send this, so it can only end the attempt, and nothing from it is shown.
            return match q("error")?.as_str() {
                "unauthorized_client" | "access_denied" => Some(Err(refused())),
                _ => Some(Err("Login failed: unknown reason".into())),
            };
        };
        if state != self.state {
            return None;
        }
        Some(match (q("code"), q("error").as_deref()) {
            (Some(c), None) => Ok(c),
            (_, Some("access_denied")) => Err(refused()),
            (_, e) => Err(format!(
                "Login failed: {}",
                q("error_description")
                    .as_deref()
                    .or(e)
                    .unwrap_or("unknown reason")
            )
            .into()),
        })
    }
}

async fn first_line(c: &mut tokio::net::TcpStream) -> Option<String> {
    let (mut all, mut part) = (vec![], [0u8; 2048]);
    // Read up to the end of the headers: closing with unread data would make the browser show an error.
    while !all.windows(4).any(|w| w == b"\r\n\r\n") {
        let n = c.read(&mut part).await.ok().filter(|n| *n > 0)?;
        all.extend_from_slice(&part[..n]);
        if all.len() > 64 * 1024 {
            return None;
        }
    }
    String::from_utf8_lossy(&all)
        .lines()
        .next()
        .map(String::from)
}

async fn exchange(base: &str, client: &str, form: &[(&str, &str)]) -> Res<(Permission, Token)> {
    // No redirects: the code and the refresh token go to this one address only.
    let http = reqwest::Client::builder()
        .user_agent(concat!("WikiManitas/", env!("CARGO_PKG_VERSION")))
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())?;
    let r = http
        .post(format!("{base}/oauth2/access_token"))
        .form(form)
        .send()
        .await
        .map_err(crate::wiki::unreachable)?;
    let status = r.status();
    let v: Value = r.json().await.unwrap_or_default();
    let t = |k: &str| v[k].as_str().filter(|s| !s.is_empty()).map(String::from);
    if let (true, Some(access)) = (status.is_success(), t("access_token")) {
        let refresh = t("refresh_token").ok_or("Wikipedia only gave permission for a short time. The app has to be registered with refresh tokens.")?;
        let seconds = v["expires_in"].as_u64().unwrap_or(3600);
        // A bit early, so that it does not expire halfway through an edit.
        return Ok((
            Permission {
                base: base.into(),
                client: client.into(),
                refresh,
            },
            Token {
                access,
                until: Instant::now() + Duration::from_secs(seconds.saturating_sub(120)),
            },
        ));
    }
    if status.is_server_error() || status.as_u16() == 429 {
        return Err(crate::wiki::returned(status));
    }
    // Used up, withdrawn on the wiki, or too old.
    if form[0].1 == "refresh_token" && matches!(v["error"].as_str(), Some("invalid_grant")) {
        return Err(expired());
    }
    Err(format!(
        "Login failed: {}",
        t("error_description")
            .or(t("message"))
            .or(t("error"))
            .unwrap_or_else(|| format!("HTTP {status}"))
    )
    .into())
}
pub fn expired() -> Error {
    let text = "Your permission has expired or was withdrawn. Log in again.";
    Error::new(Kind::PermissionExpired, text)
}

/// A new access token. The old refresh token may then no longer work, so store the new one at once.
pub async fn renew(p: &Permission) -> Res<(Permission, Token)> {
    exchange(
        &p.base,
        &p.client,
        &[
            ("grant_type", "refresh_token"),
            ("client_id", &p.client),
            ("refresh_token", &p.refresh),
        ],
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_challenge_follows_the_standard() {
        // The example in RFC 7636, appendix B.
        assert_eq!(
            challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        assert!(random().unwrap().len() == 43 && random().unwrap() != random().unwrap());
    }
    #[test]
    fn wikimedia_wikis_share_meta() {
        for h in [
            "nl.wikipedia.org",
            "www.wikidata.org",
            "commons.wikimedia.org",
            "nl.wiktionary.org",
        ] {
            assert_eq!(
                base(&format!("https://{h}/w/api.php")).unwrap(),
                "https://meta.wikimedia.org/w/rest.php"
            );
        }
        assert_eq!(
            base("https://wiki.example/w/api.php").unwrap(),
            "https://wiki.example/w/rest.php"
        );
        assert_eq!(
            base("https://notwikipedia.org/w/api.php").unwrap(),
            "https://notwikipedia.org/w/rest.php"
        );
        assert!(base("https://wiki.example/other").is_err());
    }
    #[test]
    fn every_wikimedia_wiki_has_the_login_through_the_browser() {
        let of = |api: &str, own: &str| {
            client(&Settings {
                api_url: api.into(),
                oauth_client: own.into(),
                ..Default::default()
            })
        };
        assert_eq!(of("https://en.wikipedia.org/w/api.php", ""), CLIENT_ID);
        assert_eq!(of("https://nl.wiktionary.org/w/api.php", " "), CLIENT_ID);
        // Another wiki does not know it; there you need a registration of your own.
        assert_eq!(of("https://wiki.example/w/api.php", ""), "");
        assert_eq!(of("https://wiki.example/w/api.php", "abc"), "abc");
    }
    #[test]
    fn the_first_sentence_is_the_title() {
        let p = page(true, "You are in. Close <this> tab. Bye.", "");
        assert!(
            p.contains("<h1>You are in.</h1>") && p.contains("<p>Close &lt;this&gt; tab. Bye.</p>")
        );
        assert!(p.contains(r#"<main class="ready">"#) && p.contains(r#"rel="icon""#));
        assert!(page(false, "ログインしました。閉じて", "").contains("<h1>ログインしました。</h1>"));
        assert!(page(false, "Version 1.5 only", "").contains("<h1>Version 1.5 only</h1>"));
        for x in ["{logo}", "{kind}", "{shape}", "{link}", "{title}", "{text}"] {
            assert!(!p.contains(x), "{x}");
        }
    }
    #[test]
    fn only_a_success_goes_back_by_itself() {
        let (ready, failed) = (way_back(true, "Back <b>"), way_back(false, "Back"));
        assert!(ready.contains(r#"<a href="wikimanitas://back">Back &lt;b&gt;</a>"#));
        assert!(ready.contains("<script>") && !failed.contains("<script>"));
        let manifest = include_str!("../gen/android/app/src/main/AndroidManifest.xml");
        assert!(manifest.contains(r#"android:scheme="wikimanitas" android:host="back""#));
    }
    /// Writes the pages to look at them: PAGES is a folder.
    #[test]
    #[ignore = "writes files"]
    fn write_the_pages() {
        let to = std::path::PathBuf::from(std::env::var("PAGES").unwrap());
        let link = r#"<a href="https://meta.wikimedia.org/">Log out of Wikipedia</a>"#;
        for (name, ready, text, link) in [
            ("ready", true, "You are logged in. You can close this tab and go back to WikiManitas.", ""),
            ("android", true, "You are logged in. You can close this tab and go back to WikiManitas.", &way_back(true, "Back to WikiManitas")),
            ("failed", false, "Logging in did not work. Go back to WikiManitas to see what went wrong.", ""),
            ("refused", false, "You did not give permission, so WikiManitas is not logged in. Was it the wrong account? Then log out of Wikipedia first, go back to WikiManitas and try again. You can then log in with the right one.", link),
            ("arabic", false, "لم تمنح الإذن، لذلك لم يُسجَّل دخول WikiManitas. هل كان الحساب خاطئًا؟", link),
        ] {
            std::fs::write(to.join(format!("{name}.html")), page(ready, text, link)).unwrap();
        }
    }
    #[test]
    fn logins_are_recognised() {
        let l = login_for("Jan Janssen");
        assert!(is(&l) && !is("Jan@oauth") && !is("Jan"));
        assert_eq!(l.split('@').next(), Some("Jan Janssen"));
    }

    /// A wiki that answers the given requests in order, and returns what it was asked.
    async fn wiki(
        answers: Vec<(&'static str, &'static str)>,
    ) -> (String, tokio::task::JoinHandle<Vec<String>>) {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}/w/rest.php", l.local_addr().unwrap());
        (
            address,
            tokio::spawn(async move {
                let mut out = vec![];
                for (status, body) in answers {
                    let (mut c, _) = l.accept().await.unwrap();
                    let mut all = vec![];
                    let mut b = [0u8; 4096];
                    loop {
                        let n = c.read(&mut b).await.unwrap();
                        all.extend_from_slice(&b[..n]);
                        let t = String::from_utf8_lossy(&all).to_string();
                        if let Some((h, rest)) = t.split_once("\r\n\r\n") {
                            let len = h
                                .lines()
                                .find_map(|r| {
                                    r.to_lowercase()
                                        .strip_prefix("content-length: ")
                                        .and_then(|x| x.parse::<usize>().ok())
                                })
                                .unwrap_or(0);
                            if rest.len() >= len {
                                out.push(rest.to_string());
                                break;
                            }
                        }
                    }
                    c.write_all(format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).as_bytes()).await.unwrap();
                }
                out
            }),
        )
    }
    const TEXTS: Texts = Texts {
        ready: "Done <b>",
        failed: "Not",
        refused: "Refused",
        logout: None,
        back: "Back",
    };
    async fn visit(u: &str) -> String {
        reqwest::get(u).await.unwrap().text().await.unwrap()
    }

    #[tokio::test]
    async fn the_browser_brings_the_code_back() {
        let (base, served) = wiki(vec![
            (
                "200 OK",
                r#"{"access_token":"A1","refresh_token":"R1","expires_in":14400}"#,
            ),
            (
                "200 OK",
                r#"{"access_token":"A2","refresh_token":"R2","expires_in":60}"#,
            ),
        ])
        .await;
        let a = Attempt::new(&base, "client").await.unwrap();
        let u = a.address().unwrap();
        let q: std::collections::HashMap<String, String> = u.query_pairs().into_owned().collect();
        assert_eq!(
            (q["client_id"].as_str(), q["code_challenge_method"].as_str()),
            ("client", "S256")
        );
        let (to, state, sent) = (
            q["redirect_uri"].clone(),
            q["state"].clone(),
            q["code_challenge"].clone(),
        );
        let browser = tokio::spawn(async move {
            // A connection that says nothing, the icon, and somebody else's code do not count.
            let _silent = tokio::net::TcpStream::connect(
                to.trim_start_matches("http://").trim_end_matches(PATH),
            )
            .await
            .unwrap();
            visit(&to.replace(PATH, "/favicon.ico")).await;
            assert!(!visit(&format!("{to}?code=EVIL&state=other"))
                .await
                .contains("Done"));
            visit(&format!("{to}?code=C%2B1&state={state}")).await
        });
        let (p, t) = a.wait(&TEXTS).await.unwrap();
        assert!(browser.await.unwrap().contains("Done &lt;b&gt;"));
        assert_eq!(
            (t.access.as_str(), t.valid(), p.refresh.as_str()),
            ("A1", true, "R1")
        );
        let (p, t) = renew(&p).await.unwrap();
        // It expires within the margin, so it is renewed again next time.
        assert_eq!(
            (t.access.as_str(), t.valid(), p.refresh.as_str()),
            ("A2", false, "R2")
        );
        let asked = served.await.unwrap();
        let f: std::collections::HashMap<String, String> =
            url::form_urlencoded::parse(asked[0].as_bytes())
                .into_owned()
                .collect();
        assert_eq!(
            (f["code"].as_str(), challenge(&f["code_verifier"])),
            ("C+1", sent)
        );
        assert!(!asked[0].contains("client_secret") && asked[1].contains("refresh_token=R1"));
    }
    #[tokio::test]
    async fn refusals_are_clear() {
        let a = Attempt::new("http://127.0.0.1:1/w/rest.php", "client")
            .await
            .unwrap();
        let (to, state) = (a.door.redirect.clone(), a.door.state.clone());
        let b =
            tokio::spawn(
                async move { visit(&format!("{to}?error=access_denied&state={state}")).await },
            );
        assert!(a
            .wait(&TEXTS)
            .await
            .err()
            .unwrap()
            .contains("did not give permission"));
        assert!(b.await.unwrap().contains("Refused"));
        // "Cancel" on Wikimedia comes back without the state. A code without it never counts.
        let a = Attempt::new("http://127.0.0.1:1/w/rest.php", "client")
            .await
            .unwrap();
        let to = a.door.redirect.clone();
        let b = tokio::spawn(async move {
            let code = visit(&format!("{to}?code=EVIL")).await;
            let other = visit(&format!("{to}?error=unauthorized_client&state=other")).await;
            let cancel = visit(&format!(
                "{to}?error=unauthorized_client&error_description=x&message=x"
            ))
            .await;
            (code, other, cancel)
        });
        let texts = Texts {
            logout: Some(("Out <b>", logout("https://meta.wikimedia.org/w/rest.php"))),
            ..TEXTS
        };
        assert_eq!(a.wait(&texts).await.err().unwrap(), refused());
        let (code, other, cancel) = b.await.unwrap();
        assert!(code.contains("Not") && other.contains("Not") && cancel.contains("Refused"));
        // Only there you can log out, to try again with another account.
        assert!(cancel.contains(r#"<a href="https://meta.wikimedia.org/w/index.php?title=Special:UserLogout">Out &lt;b&gt;</a>"#));
        assert!(!code.contains("<a ") && !other.contains("<a "));
        assert!(Attempt::new("https://x/w/rest.php", "").await.is_err());
        let (base, _) = wiki(vec![
            (
                "400 Bad Request",
                r#"{"error":"invalid_grant","message":"x"}"#,
            ),
            ("503 Service Unavailable", ""),
        ])
        .await;
        let p = Permission {
            base,
            client: "c".into(),
            refresh: "r".into(),
        };
        assert_eq!(renew(&p).await.err().unwrap(), expired());
        // A failure of the server says nothing about the permission.
        let e = renew(&p).await.err().unwrap();
        assert!(e.contains("503") && e.wiki_is_away());
    }
}
