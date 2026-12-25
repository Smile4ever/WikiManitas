//! Checks whether a quote really is on the given page.
use crate::scan::normal;
use regex::Regex;
use std::net::IpAddr;
use std::sync::LazyLock;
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
fn client(local: bool, seconds: u64, name: &str) -> Result<reqwest::Client, String> {
    let b = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(seconds))
        .user_agent(name);
    let b = if local {
        b
    } else {
        b.dns_resolver(std::sync::Arc::new(Public))
    };
    b.build().map_err(|e| e.to_string())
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
const SELLERS: [&str; 11] = [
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
        Regex::new(r#"(?i)location(?:\.href)?\s*=\s*["']/lander\b|window\.LANDER_SYSTEM|<(?:script|link|i?frame|meta)\b[^>]*(?:/parking-lander/|/adsense/domains/caf\.js|\b(?:sedoparking\.com|parkingcrew\.net|forsale\.godaddy\.com|hugedomains\.com/domain_profile))"#).unwrap()
    });
    CODE.is_match(html)
}

#[derive(Debug, PartialEq)]
pub struct Condition {
    pub status: u16,
    /// Address after redirects
    pub to: String,
    pub for_sale: bool,
}

/// HTTP status and final address after redirects, and whether the domain is for sale. Reads only the start of the page.
pub async fn condition(url: &str, local: bool) -> Result<Condition, String> {
    const START: usize = 64_000;
    let mut u = Url::parse(url).map_err(|_| "Invalid URL".to_string())?;
    // Some hosts drop the connection when the name contains "(compatible; ...)".
    let http = client(local, 20, "Mozilla/5.0 WikiManitas link check")?;
    let from = u.clone();
    for _ in 0..8 {
        // These sites often block bots, so the address is enough.
        if sold_at(&from, &u) {
            return Ok(Condition {
                status: 200,
                to: u.to_string(),
                for_sale: true,
            });
        }
        if !allowed(&u, local).await {
            return Err("Cannot be reached at a public address".into());
        }
        let mut r = http
            .get(u.clone())
            .send()
            .await
            .map_err(|_| "Does not load".to_string())?;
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
            return Ok(Condition {
                status: r.status().as_u16(),
                to: u.to_string(),
                for_sale: parked(&String::from_utf8_lossy(&b)),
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

/// Ok(()) if the quote was found, otherwise the reason.
pub async fn verify(url: &str, quote: &str, local: bool) -> Result<(), String> {
    if is_in_page(&fetch(url, local).await?, quote) {
        Ok(())
    } else {
        Err("The quote is not literally on the source page".into())
    }
}

pub const NONE_SOURCE: &str = "Wikipedia itself is not a source";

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

/// HTML of a public web page.
pub async fn fetch(url: &str, local: bool) -> Result<String, String> {
    let mut u = Url::parse(url).map_err(|_| "Invalid source URL".to_string())?;
    if u.host_str()
        .is_some_and(|h| h == "wikipedia.org" || h.ends_with(".wikipedia.org"))
    {
        return Err(NONE_SOURCE.into());
    }
    let http = client(local, 25, "Mozilla/5.0 WikiManitas source check")?;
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
            return Err(format!(
                "The source page returned HTTP {}",
                r.status().as_u16()
            ));
        }
        let kind = r
            .headers()
            .get("content-type")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("")
            .to_lowercase();
        if kind.contains("pdf") {
            return Err("The source is a PDF; check it yourself".into());
        }
        let mut b = vec![];
        while let Some(c) = r
            .chunk()
            .await
            .map_err(|_| "The source page broke off".to_string())?
        {
            b.extend_from_slice(&c);
            if b.len() > 6_000_000 {
                break;
            }
        }
        return Ok(decode(&b, &kind));
    }
    Err("Too many redirects".into())
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn reads_one_page() {
        let (t, x) = readable("<html><head><title>Tram &amp; bus</title><style>x</style></head><body><nav>menu</nav><h1>Kop</h1><p>De <b>tram</b> rijdt.</p><script>a()</script></body>");
        assert_eq!(
            (t.as_str(), x.as_str()),
            ("Tram & bus", "Kop\nDe tram rijdt.")
        );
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
