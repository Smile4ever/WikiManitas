//! Controleert of een citaat echt op de opgegeven pagina staat.
use crate::scan::normaal;
use regex::Regex;
use std::net::IpAddr;
use std::sync::LazyLock;
use std::time::Duration;
use url::{Host, Url};

static WEG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<script\b.*?</script\s*>|<style\b.*?</style\s*>|<!--.*?-->").unwrap());
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)</?(?:a|b|i|em|strong|span|abbr|sup|sub|mark|u)(?:\s[^>]*)?>").unwrap());
static BLOK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]*>").unwrap());

fn openbaar_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => {
            let o = a.octets();
            !(a.is_private() || a.is_loopback() || a.is_link_local() || a.is_unspecified() || a.is_broadcast() || a.is_multicast() || o[0] == 0 || (o[0] == 100 && (64..128).contains(&o[1])))
        }
        IpAddr::V6(a) => match a.to_ipv4_mapped() {
            Some(v4) => openbaar_ip(v4.into()),
            None => !(a.is_loopback() || a.is_unspecified() || a.is_multicast() || (a.segments()[0] & 0xfe00) == 0xfc00 || (a.segments()[0] & 0xffc0) == 0xfe80),
        },
    }
}

/// De AI kiest de URL, dus adressen in het eigen netwerk zijn verboden.
async fn toegelaten(u: &Url, lokaal: bool) -> bool {
    if !matches!(u.scheme(), "http" | "https") {
        return false;
    }
    if lokaal {
        return true;
    }
    match u.host() {
        Some(Host::Ipv4(a)) => openbaar_ip(a.into()),
        Some(Host::Ipv6(a)) => openbaar_ip(a.into()),
        Some(Host::Domain(d)) => match tokio::net::lookup_host((d, u.port_or_known_default().unwrap_or(443))).await {
            Ok(it) => {
                let v: Vec<_> = it.collect();
                !v.is_empty() && v.iter().all(|s| openbaar_ip(s.ip()))
            }
            Err(_) => false,
        },
        None => false,
    }
}

pub fn staat_erin(html: &str, citaat: &str) -> bool {
    let c = normaal(citaat);
    if c.split(' ').count() < 4 {
        return false;
    }
    let t = WEG.replace_all(html, " ");
    let t = TAG.replace_all(&t, "");
    let t = BLOK.replace_all(&t, " ");
    normaal(&html_escape::decode_html_entities(&t)).contains(&c)
}

/// HTTP-status en eindadres na doorverwijzingen, zonder de inhoud te lezen.
pub async fn toestand(url: &str, lokaal: bool) -> Result<(u16, String), String> {
    let mut u = Url::parse(url).map_err(|_| "Ongeldige URL".to_string())?;
    let http = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(20))
        .user_agent("Mozilla/5.0 (compatible; WikiManitas linkcontrole)").build().map_err(|e| e.to_string())?;
    for _ in 0..8 {
        if !toegelaten(&u, lokaal).await {
            return Err("Niet bereikbaar op een openbaar adres".into());
        }
        let r = http.get(u.clone()).send().await.map_err(|_| "Laadt niet".to_string())?;
        if !r.status().is_redirection() {
            return Ok((r.status().as_u16(), u.to_string()));
        }
        let l = r.headers().get("location").and_then(|h| h.to_str().ok()).ok_or("Kapotte doorverwijzing")?;
        u = u.join(l).map_err(|_| "Kapotte doorverwijzing".to_string())?;
    }
    Err("Te veel doorverwijzingen".into())
}

/// Ok(()) als het citaat gevonden is, anders de reden.
pub async fn controleer(url: &str, citaat: &str, lokaal: bool) -> Result<(), String> {
    if staat_erin(&haal(url, lokaal).await?, citaat) { Ok(()) } else { Err("Het citaat staat niet letterlijk op de bronpagina".into()) }
}

pub const GEEN_BRON: &str = "Wikipedia is zelf geen bron";

/// Titel en leesbare tekst van een webpagina.
pub fn leesbaar(html: &str) -> (String, String) {
    static TITEL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title\s*>").unwrap());
    static BIJZAAK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<nav\b.*?</nav\s*>|<footer\b.*?</footer\s*>|<form\b.*?</form\s*>|<noscript\b.*?</noscript\s*>|<svg\b.*?</svg\s*>|<head\b.*?</head\s*>").unwrap());
    let recht = |s: &str| html_escape::decode_html_entities(s).split_whitespace().collect::<Vec<_>>().join(" ");
    let titel = TITEL.captures(html).map_or(String::new(), |c| recht(&c[1]));
    let t = WEG.replace_all(html, " ");
    let t = BIJZAAK.replace_all(&t, " ");
    let t = TAG.replace_all(&t, "");
    let t = BLOK.replace_all(&t, "\n");
    (titel.chars().take(200).collect(), t.lines().map(recht).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n"))
}

/// HTML van een openbare webpagina.
pub async fn haal(url: &str, lokaal: bool) -> Result<String, String> {
    let mut u = Url::parse(url).map_err(|_| "Ongeldige bron-URL".to_string())?;
    if u.host_str().is_some_and(|h| h == "wikipedia.org" || h.ends_with(".wikipedia.org")) {
        return Err(GEEN_BRON.into());
    }
    let http = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(25))
        .user_agent("Mozilla/5.0 (compatible; WikiManitas bronscontrole)")
        .build()
        .map_err(|e| e.to_string())?;
    for _ in 0..6 {
        if !toegelaten(&u, lokaal).await {
            return Err("Bron is niet bereikbaar op een openbaar adres".into());
        }
        let mut r = http.get(u.clone()).send().await.map_err(|_| "De bronpagina laadt niet".to_string())?;
        if r.status().is_redirection() {
            let l = r.headers().get("location").and_then(|h| h.to_str().ok()).ok_or("Kapotte doorverwijzing")?;
            u = u.join(l).map_err(|_| "Kapotte doorverwijzing".to_string())?;
            continue;
        }
        if !r.status().is_success() {
            return Err(format!("De bronpagina gaf HTTP {}", r.status().as_u16()));
        }
        let soort = r.headers().get("content-type").and_then(|h| h.to_str().ok()).unwrap_or("").to_lowercase();
        if soort.contains("pdf") {
            return Err("De bron is een pdf; controleer ze zelf".into());
        }
        let mut b = vec![];
        while let Some(c) = r.chunk().await.map_err(|_| "De bronpagina brak af".to_string())? {
            b.extend_from_slice(&c);
            if b.len() > 6_000_000 {
                break;
            }
        }
        let latijn = soort.contains("8859-1") || soort.contains("1252");
        return Ok(if latijn { b.iter().map(|&x| x as char).collect() } else { String::from_utf8_lossy(&b).into_owned() });
    }
    Err("Te veel doorverwijzingen".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn citaat() {
        let h = "<p>De lijn telt <b>12</b>&nbsp;haltes sinds 2024.</p><script>de lijn telt 99 haltes sinds</script>";
        assert!(staat_erin(h, "De lijn telt 12 haltes sinds 2024"));
        assert!(!staat_erin(h, "De lijn telt 99 haltes sinds"));
        assert!(!staat_erin(h, "12 haltes"));
    }
    #[test]
    fn leest_een_pagina() {
        let (t, x) = leesbaar("<html><head><title>Tram &amp; bus</title><style>x</style></head><body><nav>menu</nav><h1>Kop</h1><p>De <b>tram</b> rijdt.</p><script>a()</script></body>");
        assert_eq!((t.as_str(), x.as_str()), ("Tram & bus", "Kop\nDe tram rijdt."));
    }
    #[tokio::test]
    async fn weigert_eigen_netwerk() {
        for u in ["http://127.0.0.1/", "http://192.168.1.1/", "http://[::1]/", "http://[::ffff:10.0.0.1]/", "file:///etc/passwd", "http://localhost/"] {
            assert!(!toegelaten(&Url::parse(u).unwrap(), false).await, "{u}");
        }
    }
}
