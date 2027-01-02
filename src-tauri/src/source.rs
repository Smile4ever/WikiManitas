//! Checks whether a quote really is on the given page.
use crate::error::{Error, Kind};
use crate::scan::normal;
use crate::Res;
use regex::Regex;
use std::collections::VecDeque;
use std::net::IpAddr;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;
use url::{Host, Url};

static DROPPED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)<script\b.*?</script\s*>|<style\b.*?</style\s*>|<!--.*?-->").unwrap()
});
static TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)</?(?:a|b|i|em|strong|span|abbr|sup|sub|mark|u)(?:\s[^>]*)?>").unwrap()
});
static BLOCK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]*>").unwrap());

pub(crate) fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => {
            let o = a.octets();
            !(a.is_private()
                || a.is_loopback()
                || a.is_link_local()
                || a.is_unspecified()
                || a.is_broadcast()
                || a.is_multicast()
                || o[0] == 0
                || (o[0] == 100 && (64..128).contains(&o[1]))
                || o[0] >= 240
                || (o[0] == 198 && matches!(o[1], 18 | 19))
                || o[..3] == [192, 0, 0])
        }
        IpAddr::V6(a) => match a.to_ipv4_mapped() {
            Some(v4) => public_ip(v4.into()),
            // An IPv4 address inside an IPv6 address, by NAT64 or 6to4.
            None if a.octets()[..12] == [0, 0x64, 0xff, 0x9b, 0, 0, 0, 0, 0, 0, 0, 0] => {
                let o = a.octets();
                public_ip(IpAddr::from([o[12], o[13], o[14], o[15]]))
            }
            None if a.segments()[0] == 0x2002 => {
                let o = a.octets();
                public_ip(IpAddr::from([o[2], o[3], o[4], o[5]]))
            }
            None => {
                !((a.segments()[0] & 0xffc0) == 0xfec0
                    || a.is_loopback()
                    || a.is_unspecified()
                    || a.is_multicast()
                    || (a.segments()[0] & 0xfe00) == 0xfc00
                    || (a.segments()[0] & 0xffc0) == 0xfe80)
            }
        },
    }
}

/// Looks up names, and refuses those in the local network. The check in `allowed` alone is not enough:
/// a name can lead somewhere else a moment later, when the page itself is fetched.
struct Public;
impl reqwest::dns::Resolve for Public {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        Box::pin(async move {
            let v: Vec<std::net::SocketAddr> =
                tokio::net::lookup_host((name.as_str(), 0)).await?.collect();
            if v.is_empty() || !v.iter().all(|a| public_ip(a.ip())) {
                return Err("not a public address".into());
            }
            Ok(Box::new(v.into_iter()) as reqwest::dns::Addrs)
        })
    }
}
fn client(local: bool, seconds: u64, name: &str) -> Res<reqwest::Client> {
    builder(local, seconds, name)
        .build()
        .map_err(|e| e.to_string().into())
}
fn builder(local: bool, seconds: u64, name: &str) -> reqwest::ClientBuilder {
    let b = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(seconds))
        .user_agent(name);
    if local {
        b
    } else {
        b.dns_resolver(std::sync::Arc::new(Public))
    }
}

/// The AI chooses the URL, so addresses in the local network are forbidden.
async fn allowed(u: &Url, local: bool) -> bool {
    if !matches!(u.scheme(), "http" | "https") {
        return false;
    }
    if local {
        return true;
    }
    match u.host() {
        Some(Host::Ipv4(a)) => public_ip(a.into()),
        Some(Host::Ipv6(a)) => public_ip(a.into()),
        Some(Host::Domain(d)) => {
            match tokio::net::lookup_host((d, u.port_or_known_default().unwrap_or(443))).await {
                Ok(it) => {
                    let v: Vec<_> = it.collect();
                    !v.is_empty() && v.iter().all(|s| public_ip(s.ip()))
                }
                Err(_) => false,
            }
        }
        None => false,
    }
}

pub fn is_in_page(html: &str, quote: &str) -> bool {
    let c = normal(quote);
    // Chinese and Japanese have no spaces: there the characters count.
    let wide = c
        .chars()
        .filter(|c| matches!(c, '\u{3040}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}'))
        .count();
    if c.split(' ').count() < 4 && wide < 10 {
        return false;
    }
    let t = DROPPED.replace_all(html, " ");
    let t = TAG.replace_all(&t, "");
    let t = BLOCK.replace_all(&t, " ");
    normal(&html_escape::decode_html_entities(&t)).contains(&c)
}

/// Sites that only sell or park domain names.
const SELLERS: [&str; 12] = [
    "forsale.godaddy.com",
    "afternic.com",
    "hugedomains.com",
    "sedo.com",
    "sedoparking.com",
    "dan.com",
    "parkingcrew.net",
    "bodis.com",
    "buydomains.com",
    "domainmarket.com",
    "undeveloped.com",
    "nameshift.com",
];

fn sold_at(from: &Url, to: &Url) -> bool {
    let at = |u: &Url, s: &str| {
        u.host_str()
            .is_some_and(|h| h == s || h.strip_suffix(s).is_some_and(|x| x.ends_with('.')))
    };
    // A link to such a site itself is an ordinary link.
    SELLERS.iter().any(|s| at(to, s) && !at(from, s))
}

/// Parked pages answer with 200. Only code counts, so that an article about domain trading is not a match.
fn parked(html: &str) -> bool {
    static CODE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)location(?:\.href)?\s*=\s*["']/lander\b|window\.LANDER_SYSTEM|<(?:script|link|i?frame|meta)\b[^>]*(?:/parking-lander/|/adsense/domains/caf\.js|\b(?:sedoparking\.com|parkingcrew\.net|forsale\.godaddy\.com|hugedomains\.com/domain_profile|buy\.nameshift\.com/_app/))"#).unwrap()
    });
    CODE.is_match(html)
}

#[derive(Debug, PartialEq)]
pub struct Condition {
    pub status: u16,
    /// Address after redirects
    pub to: String,
    pub for_sale: bool,
    /// The certificate is of another site or has expired: a browser warns visitors, and most do not get to see the page.
    pub certificate: bool,
}

/// What is wrong with a certificate.
#[derive(Debug, PartialEq, Clone, Copy)]
enum Flaw {
    /// Of another site, or expired: every browser refuses it.
    Invalid,
    /// By an unknown issuer. The site may only have forgotten a part that browsers find themselves.
    Issuer,
}
/// From the error of a request, written out with `{:?}`: only there is the error of the certificate itself.
fn flaw(error: &str) -> Option<Flaw> {
    let (_, what) = error.split_once("InvalidCertificate(")?;
    if ["NotValidForName", "Expired"]
        .iter()
        .any(|x| what.starts_with(x))
    {
        Some(Flaw::Invalid)
    } else if what.starts_with("UnknownIssuer") {
        Some(Flaw::Issuer)
    } else {
        None
    }
}

/// HTTP status and final address after redirects, and whether the domain is for sale. Reads only the start of the page.
pub async fn condition(url: &str, local: bool) -> Res<Condition> {
    const START: usize = 64_000;
    let mut u = Url::parse(url).map_err(|_| "Invalid URL".to_string())?;
    // Some hosts drop the connection when the name contains "(compatible; ...)".
    let http = client(local, 20, "Mozilla/5.0 WikiManitas link check")?;
    let from = u.clone();
    let mut worst: Option<Flaw> = None;
    for _ in 0..8 {
        // These sites often block bots, so the address is enough.
        if sold_at(&from, &u) {
            return Ok(Condition {
                status: 200,
                to: u.to_string(),
                for_sale: true,
                certificate: worst == Some(Flaw::Invalid),
            });
        }
        if !allowed(&u, local).await {
            return Err("Cannot be reached at a public address".into());
        }
        let mut r = match http.get(u.clone()).send().await {
            Ok(r) => r,
            Err(e) => {
                let found = flaw(&format!("{e:?}")).ok_or("Does not load")?;
                if worst != Some(Flaw::Invalid) {
                    worst = Some(found);
                }
                // Only to see whether the page is still there. Nothing is sent along, and the text is not used.
                builder(local, 20, "Mozilla/5.0 WikiManitas link check")
                    .danger_accept_invalid_certs(true)
                    .build()
                    .map_err(|e| e.to_string())?
                    .get(u.clone())
                    .send()
                    .await
                    .map_err(|_| "Does not load".to_string())?
            }
        };
        if !r.status().is_redirection() {
            let mut b = vec![];
            if r.status().is_success()
                && r.headers()
                    .get("content-type")
                    .and_then(|h| h.to_str().ok())
                    .is_some_and(|k| k.to_lowercase().contains("html"))
            {
                while b.len() < START {
                    let Ok(Some(c)) = r.chunk().await else { break };
                    b.extend_from_slice(&c);
                }
            }
            let status = r.status().as_u16();
            // The page may work in a browser, so this says nothing about it. That it is gone, does.
            if worst == Some(Flaw::Issuer) && !matches!(status, 404 | 410) {
                return Err("Does not load".into());
            }
            return Ok(Condition {
                status,
                to: u.to_string(),
                for_sale: parked(&String::from_utf8_lossy(&b)),
                certificate: worst.is_some(),
            });
        }
        let l = r
            .headers()
            .get("location")
            .and_then(|h| h.to_str().ok())
            .ok_or("Broken redirect")?;
        u = u.join(l).map_err(|_| "Broken redirect".to_string())?;
    }
    Err("Too many redirects".into())
}

/// The language of the page if the quote was found, otherwise the reason.
pub async fn verify(url: &str, quote: &str, local: bool) -> Res<String> {
    let html = fetch_text(url, local).await?;
    if is_in_page(&html, quote) {
        Ok(language(&html))
    } else {
        Err("The quote is not literally on the source page".into())
    }
}

pub fn none_source() -> Error {
    Error::new(Kind::WikipediaAsSource, "Wikipedia itself is not a source")
}

/// The code of the language that a page says it is in, such as "es", or empty.
pub fn language(html: &str) -> String {
    static ROOT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)<html\b[^>]*?\s(?:xml:)?lang\s*=\s*["']?([a-z]{2,3})(?:[-_][a-z0-9_-]*)?["'\s>]"#)
            .unwrap()
    });
    static LOCALE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)<meta\b[^>]*\bog:locale["'][^>]*\bcontent\s*=\s*["']([a-z]{2,3})(?:[-_][a-z0-9_-]*)?["']"#)
            .unwrap()
    });
    ROOT.captures(html)
        .or_else(|| LOCALE.captures(html))
        .map_or(String::new(), |c| c[1].to_lowercase())
}

/// Title and readable text of a web page.
pub fn readable(html: &str) -> (String, String) {
    static TITLE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title\s*>").unwrap());
    static ASIDE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?is)<nav\b.*?</nav\s*>|<footer\b.*?</footer\s*>|<noscript\b.*?</noscript\s*>|<svg\b.*?</svg\s*>|<head\b.*?</head\s*>").unwrap()
    });
    static FORM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?is)<form\b.*?</form\s*>").unwrap());
    let straight = |s: &str| {
        html_escape::decode_html_entities(s)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let title = TITLE
        .captures(html)
        .map_or(String::new(), |c| straight(&c[1]));
    let t = DROPPED.replace_all(html, " ");
    let t = ASIDE.replace_all(&t, " ");
    let lines = |t: &str| {
        let t = TAG.replace_all(t, "");
        let t = BLOCK.replace_all(&t, "\n");
        t.lines()
            .map(straight)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    };
    let (all, without) = (lines(&t), lines(&FORM.replace_all(&t, " ")));
    // Some sites put the whole page in one form.
    let text = if without.len() * 2 < all.len() {
        all
    } else {
        without
    };
    (title.chars().take(200).collect(), text)
}

/// The text of a page in the character set it says it has. Many old pages only say so in the page itself, or not at all.
pub fn decode(b: &[u8], kind: &str) -> String {
    static CHARSET: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"(?i)charset\s*=\s*["']?\s*([\w-]+)"#).unwrap());
    if let Ok(t) = std::str::from_utf8(b) {
        // Windows programs put a mark at the start, which is no part of the first title.
        return t.trim_start_matches('\u{feff}').into();
    }
    let given = |s: &str| {
        CHARSET
            .captures(s)
            .and_then(|c| encoding_rs::Encoding::for_label(c[1].as_bytes()))
    };
    given(kind)
        .or_else(|| given(&String::from_utf8_lossy(&b[..b.len().min(4096)])))
        .unwrap_or(encoding_rs::WINDOWS_1252)
        .decode(b)
        .0
        .into_owned()
}

/// The text of a PDF as simple HTML, one heading for each page, so that everything that reads web pages can read it too.
fn pdf_html(b: &[u8]) -> Res<String> {
    static HYPHEN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(\p{Ll})[-\u{ad}][ \t]*\r?\n\s*(\p{Ll}+)").unwrap());
    // The library stops with a panic at some damaged files.
    let pages = crate::crash::expected(|| pdf_extract::extract_text_from_mem_by_pages(b))
        .ok()
        .and_then(Result::ok)
        .ok_or("The PDF cannot be read")?;
    if pages
        .iter()
        .flat_map(|p| p.chars())
        .filter(|c| c.is_alphanumeric())
        .count()
        < 20
    {
        return Err("The PDF has no text, probably only scanned pages".into());
    }
    let mut out = String::new();
    for (i, p) in pages.iter().enumerate() {
        // A word that was split at the end of a line, but not "pre- and postwar".
        let p = HYPHEN.replace_all(p, |c: &regex::Captures| {
            if matches!(
                &c[2],
                "en" | "of" | "and" | "or" | "und" | "oder" | "et" | "ou"
            ) {
                format!("{}- {}", &c[1], &c[2])
            } else {
                format!("{}{}", &c[1], &c[2])
            }
        });
        let p = p.replace('\0', "");
        out += &format!(
            "<h2>Page {} of the PDF</h2>\n<p>{}</p>\n",
            i + 1,
            html_escape::encode_text(&p)
        );
    }
    Ok(out)
}

/// The PDFs that were read last: the AI reads a long one in parts, and its quotes are looked up in it afterwards.
static PDFS: Mutex<VecDeque<(String, String)>> = Mutex::new(VecDeque::new());

/// HTML of a public web page, or the text of a public PDF as HTML.
pub async fn fetch_text(url: &str, local: bool) -> Res<String> {
    let known = || PDFS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, t)) = known().iter().find(|(u, _)| u == url) {
        return Ok(t.clone());
    }
    let (b, kind) = download(url, local, true).await?;
    if !is_pdf(&b, &kind) {
        return Ok(decode(&b, &kind));
    }
    let work = tokio::task::spawn_blocking(move || pdf_html(&b));
    let t = tokio::time::timeout(Duration::from_secs(60), work)
        .await
        .ok()
        .and_then(Result::ok)
        .ok_or("The PDF cannot be read")??;
    let mut all = known();
    all.push_back((url.into(), t.clone()));
    if all.len() > 3 {
        all.pop_front();
    }
    Ok(t)
}
/// HTML of a public web page.
pub async fn fetch(url: &str, local: bool) -> Res<String> {
    let (b, kind) = download(url, local, false).await?;
    Ok(decode(&b, &kind))
}
/// Some servers do not say that a file is a PDF.
fn is_pdf(b: &[u8], kind: &str) -> bool {
    b.starts_with(b"%PDF-") || kind.contains("pdf")
}
/// One request of an extension, without cookies and without following a redirect: `webext.svelte.js` looks first whether that is allowed too.
pub async fn request(
    method: &str,
    url: &str,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    local: bool,
) -> Res<(u16, Vec<(String, String)>, Vec<u8>)> {
    const MOST: usize = 20 << 20;
    let u = Url::parse(url).map_err(|_| "Invalid address".to_string())?;
    if !allowed(&u, local).await {
        return Err("This is not a public address".into());
    }
    let method: reqwest::Method = method.parse().map_err(|_| "Invalid method".to_string())?;
    let name = concat!("Mozilla/5.0 WikiManitas/", env!("CARGO_PKG_VERSION"));
    let mut q = client(local, 60, name)?.request(method, u).body(body);
    for (k, v) in headers {
        // What the connection itself needs is not for an extension.
        let own = ["host", "content-length", "connection", "transfer-encoding"];
        if !own.contains(&k.to_ascii_lowercase().as_str()) {
            q = q.header(k, v);
        }
    }
    let mut r = q
        .send()
        .await
        .map_err(|_| "The address cannot be reached".to_string())?;
    let status = r.status().as_u16();
    let text =
        |v: &reqwest::header::HeaderValue| String::from_utf8_lossy(v.as_bytes()).into_owned();
    let given = r.headers().iter();
    let given = given.map(|(k, v)| (k.to_string(), text(v))).collect();
    let mut b = vec![];
    while let Some(c) = r
        .chunk()
        .await
        .map_err(|_| "The answer broke off".to_string())?
    {
        b.extend_from_slice(&c);
        if b.len() > MOST {
            return Err("The answer is too large".into());
        }
    }
    Ok((status, given, b))
}
/// The content of a public address, and its type.
async fn download(url: &str, local: bool, pdf: bool) -> Res<(Vec<u8>, String)> {
    let mut u = Url::parse(url).map_err(|_| "Invalid source URL".to_string())?;
    if u.host_str()
        .is_some_and(|h| h == "wikipedia.org" || h.ends_with(".wikipedia.org"))
    {
        return Err(none_source());
    }
    let http = client(
        local,
        if pdf { 60 } else { 25 },
        "Mozilla/5.0 WikiManitas source check",
    )?;
    for _ in 0..6 {
        if !allowed(&u, local).await {
            return Err("The source cannot be reached at a public address".into());
        }
        let mut r = http
            .get(u.clone())
            .send()
            .await
            .map_err(|_| "The source page does not load".to_string())?;
        if r.status().is_redirection() {
            let l = r
                .headers()
                .get("location")
                .and_then(|h| h.to_str().ok())
                .ok_or("Broken redirect")?;
            u = u.join(l).map_err(|_| "Broken redirect".to_string())?;
            continue;
        }
        if !r.status().is_success() {
            return Err(format!("The source page returned HTTP {}", r.status().as_u16()).into());
        }
        let kind = r
            .headers()
            .get("content-type")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("")
            .to_lowercase();
        if !pdf && kind.contains("pdf") {
            return Err("The source is a PDF; check it yourself".into());
        }
        let mut b = vec![];
        while let Some(c) = r
            .chunk()
            .await
            .map_err(|_| "The source page broke off".to_string())?
        {
            b.extend_from_slice(&c);
            if is_pdf(&b, &kind) {
                if b.len() > 60_000_000 {
                    return Err("The PDF is too large to read".into());
                }
            } else if b.len() > 6_000_000 {
                break;
            }
        }
        return Ok((b, kind));
    }
    Err("Too many redirects".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tells_a_bad_certificate_from_silence() {
        for (e, is) in [
            ("source: Custom { kind: Other, error: InvalidCertificate(NotValidForNameContext { expected: x }) }", Some(Flaw::Invalid)),
            ("InvalidCertificate(NotValidForName)", Some(Flaw::Invalid)),
            ("InvalidCertificate(ExpiredContext { time: 1 })", Some(Flaw::Invalid)),
            ("InvalidCertificate(UnknownIssuer)", Some(Flaw::Issuer)),
            ("InvalidCertificate(NotValidYet)", None),
            ("ConnectError(\"tcp connect error\")", None),
        ] {
            assert_eq!(flaw(e), is, "{e}");
        }
    }
    /// The sites are made for this.
    #[tokio::test]
    #[ignore = "uses the network"]
    async fn certificates_live() {
        for (url, bad) in [
            ("https://wrong.host.badssl.com/", Some(true)),
            ("https://expired.badssl.com/", Some(true)),
            ("https://untrusted-root.badssl.com/", None),
            ("https://nl.wikipedia.org/", Some(false)),
        ] {
            let c = condition(url, false).await;
            println!("{url} {c:?}");
            assert_eq!(c.ok().map(|c| c.certificate), bad, "{url}");
        }
    }
    #[tokio::test]
    async fn a_request_of_an_extension() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/a", l.local_addr().unwrap());
        assert!(request("GET", &url, vec![], vec![], false).await.is_err());
        let there = tokio::spawn(async move {
            let (mut s, _) = l.accept().await.unwrap();
            let mut all = vec![];
            while !all.ends_with(b"body") {
                let mut b = [0; 1024];
                let n = s.read(&mut b).await.unwrap();
                all.extend_from_slice(&b[..n]);
            }
            s.write_all(
                b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.2/\r\nContent-Length: 2\r\n\r\nok",
            )
            .await
            .unwrap();
            String::from_utf8(all).unwrap()
        });
        let headers = vec![("X-A".into(), "1".into()), ("Host".into(), "other".into())];
        let (status, given, body) = request("POST", &url, headers, b"body".to_vec(), true)
            .await
            .unwrap();
        // The redirect is only told, not followed.
        assert_eq!((status, body.as_slice()), (302, &b"ok"[..]));
        assert!(given.contains(&("location".into(), "http://127.0.0.2/".into())));
        let sent = there.await.unwrap().to_lowercase();
        assert!(sent.contains("x-a: 1") && !sent.contains("other"));
    }
    #[tokio::test]
    async fn nothing_from_the_local_network() {
        for a in [
            "127.0.0.1",
            "10.1.2.3",
            "192.168.1.1",
            "198.18.0.1",
            "255.255.255.255",
            "::1",
            "fd00::1",
            "::ffff:10.0.0.1",
            "64:ff9b::7f00:1",
            "2002:7f00:1::1",
        ] {
            assert!(!public_ip(a.parse().unwrap()), "{a}");
        }
        for a in [
            "91.198.174.192",
            "2a02:ec80:300:ed1a::1",
            "64:ff9b::5bc6:aec0",
        ] {
            assert!(public_ip(a.parse().unwrap()), "{a}");
        }
        // Also when the name is only looked up at the last moment.
        assert!(client(false, 5, "t")
            .unwrap()
            .get("http://localhost:9/")
            .send()
            .await
            .is_err_and(|e| format!("{e:?}").contains("not a public address")));
    }
    #[test]
    fn quote() {
        let h = "<p>De lijn telt <b>12</b>&nbsp;haltes sinds 2024.</p><script>de lijn telt 99 haltes sinds</script>";
        assert!(is_in_page(h, "De lijn telt 12 haltes sinds 2024"));
        assert!(!is_in_page(h, "De lijn telt 99 haltes sinds"));
        assert!(!is_in_page(h, "12 haltes"));
        let h = "<p>新しい路線は2024年に開業した。</p>";
        assert!(is_in_page(h, "新しい路線は2024年に開業"));
        assert!(!is_in_page(h, "新しい路線"));
    }
    #[test]
    fn language_of_a_page() {
        for (html, expected) in [
            ("<!DOCTYPE html><html lang=\"es\"><body lang=\"en\">", "es"),
            ("<html class=\"a\" lang='en-US'>", "en"),
            ("<html lang=pt_BR>", "pt"),
            ("<HTML xmlns=\"x\" xml:lang=\"DE\">", "de"),
            (
                "<html><meta property=\"og:locale\" content=\"es_ES\"/>",
                "es",
            ),
            ("<html data-lang=\"fr\"><p lang=\"fr\">", ""),
            ("<html lang=\"\"><p>", ""),
        ] {
            assert_eq!(language(html), expected, "{html}");
        }
    }
    #[test]
    fn reads_one_page() {
        let (t, x) = readable("<html><head><title>Tram &amp; bus</title><style>x</style></head><body><nav>menu</nav><h1>Kop</h1><p>De <b>tram</b> rijdt.</p><script>a()</script></body>");
        assert_eq!(
            (t.as_str(), x.as_str()),
            ("Tram & bus", "Kop\nDe tram rijdt.")
        );
    }
    /// A PDF with these lines on one page.
    fn pdf(lines: &[&str]) -> Vec<u8> {
        let text: String = lines.iter().map(|l| format!("({l}) Tj T* ")).collect();
        let text = format!("BT /F1 12 Tf 14 TL 50 700 Td {text}ET");
        let parts = [
            "<</Type/Catalog/Pages 2 0 R>>".to_string(),
            "<</Type/Pages/Kids[3 0 R]/Count 1>>".into(),
            "<</Type/Page/Parent 2 0 R/MediaBox[0 0 600 800]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>".into(),
            format!("<</Length {}>>stream\n{text}\nendstream", text.len()),
            "<</Type/Font/Subtype/Type1/BaseFont/Helvetica/Encoding/WinAnsiEncoding>>".into(),
        ];
        let (mut out, mut table) = (String::from("%PDF-1.4\n"), String::new());
        for (i, p) in parts.iter().enumerate() {
            table += &format!("{:010} 00000 n \n", out.len());
            out += &format!("{} 0 obj{p}endobj\n", i + 1);
        }
        let at = out.len();
        out += &format!("xref\n0 6\n0000000000 65535 f \n{table}trailer<</Size 6/Root 1 0 R>>\nstartxref\n{at}\n%%EOF");
        out.into_bytes()
    }
    #[tokio::test]
    async fn wikipedia_is_not_a_source() {
        // This is refused before anything is asked.
        let page = "https://nl.wikipedia.org/wiki/Koffie";
        let e = fetch_text(page, false).await.unwrap_err();
        assert!(e.is(Kind::WikipediaAsSource));
        assert_eq!(e, "Wikipedia itself is not a source");
    }
    #[test]
    fn reads_a_pdf() {
        let h = pdf_html(&pdf(&[
            "The signal corps became an inde-",
            "pendent branch <in> 1949, with pre-",
            "and postwar traditions.",
        ]))
        .unwrap();
        let t = readable(&h).1;
        assert!(t.starts_with("Page 1 of the PDF"), "{t}");
        assert!(t.contains("an independent branch <in> 1949"), "{t}");
        assert!(t.contains("pre- and postwar"), "{t}");
        assert!(is_in_page(&h, "corps became an independent branch"));
        assert!(pdf_html(&pdf(&["1"])).unwrap_err().contains("no text"));
        let whole = pdf(&["The signal corps became independent"]);
        for b in [&whole[..whole.len() / 2], b"%PDF-1.4", b""] {
            assert!(pdf_html(b).is_err());
        }
    }
    #[test]
    fn page_in_one_form() {
        let r = |h: &str| readable(h).1;
        assert_eq!(
            r("<form id=f><p>De hele pagina staat hierin.</p></form><p>Voet</p>"),
            "De hele pagina staat hierin.\nVoet"
        );
        assert_eq!(
            r("<form>Zoek</form><p>De hele pagina staat hier.</p>"),
            "De hele pagina staat hier."
        );
    }
    #[test]
    fn character_sets() {
        let old = b"<meta charset=\"iso-8859-1\">caf\xe9 \x93x\x94";
        assert!(decode(old, "text/html").ends_with("café “x”"));
        assert_eq!(decode(b"caf\xe9", "text/html"), "café");
        assert_eq!(decode("\u{feff}Gent".as_bytes(), ""), "Gent");
        assert_eq!(decode(b"\xb1", "text/html; charset=iso-8859-2"), "ą");
        assert_eq!(decode("é".as_bytes(), "text/html; charset=iso-8859-1"), "é");
        assert_eq!(decode(b"a\xe9b", "text/html; charset=utf-8"), "a\u{fffd}b");
    }
    #[test]
    fn domain_for_sale() {
        for (h, v) in [
            (
                r#"<!DOCTYPE html><html><head><script>window.onload=function(){window.location.href="/lander"}</script></head></html>"#,
                true,
            ),
            (
                r#"<script defer="defer" src="https://img1.wsimg.com/parking-lander/static/js/main.js"></script>"#,
                true,
            ),
            (
                r#"<script src="https://www.google.com/adsense/domains/caf.js?abp=1"></script>"#,
                true,
            ),
            // marchdb.net, which stays at its own address.
            (
                r#"<link rel="preload" as="font" href="https://buy.nameshift.com/_app/immutable/assets/a.woff2">"#,
                true,
            ),
            (
                r#"<p>This domain is for sale at <a href="https://sedoparking.com/x">sedoparking.com</a></p>"#,
                false,
            ),
            (
                r#"<script>location.href="/landerneau"</script><script src="https://www.google.com/adsense/x.js"></script>"#,
                false,
            ),
        ] {
            assert_eq!(parked(h), v, "{h}");
        }
        for (a, b, v) in [
            (
                "http://upla.net/",
                "https://forsale.godaddy.com/forsale/upla.net",
                true,
            ),
            (
                "http://x.be/",
                "https://www.hugedomains.com/domain_profile.cfm?d=x",
                true,
            ),
            ("http://sedo.com/a", "https://www.sedo.com/b", false),
            ("http://x.be/", "https://jordan.com/", false),
        ] {
            assert_eq!(
                sold_at(&Url::parse(a).unwrap(), &Url::parse(b).unwrap()),
                v,
                "{a} {b}"
            );
        }
    }
    #[tokio::test]
    async fn refuses_own_network() {
        for u in [
            "http://127.0.0.1/",
            "http://192.168.1.1/",
            "http://[::1]/",
            "http://[::ffff:10.0.0.1]/",
            "file:///etc/passwd",
            "http://localhost/",
        ] {
            assert!(!allowed(&Url::parse(u).unwrap(), false).await, "{u}");
        }
    }
}
