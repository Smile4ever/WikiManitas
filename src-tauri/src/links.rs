//! Onderhoud van dode links in {{Citeer web}}: controleren en een archiefversie voorstellen.
use crate::bron;
use crate::scan;
use crate::voorstel::datum_nl;
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;
use std::time::Duration;
use url::Url;

static KAAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(https?://[^\s\[\]<>|{}]+)([ \t][^\[\]\n]*)?\]").unwrap());
static REFURL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(<ref[^>/]*>\s*)(https?://[^\s\[\]<>|{}]+)(\s*</ref\s*>)").unwrap());

static START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\{\{\s*(?:citeer|cite)[ _]web\s*\|").unwrap());

#[derive(Debug, PartialEq, Clone)]
pub struct Bronlink {
    pub begin: usize,
    pub eind: usize,
    pub url: String,
    pub bezocht: String,
    pub soort: Soort,
}
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Soort {
    /// {{Citeer web}}
    Sjabloon,
    /// [https://... tekst]
    Haken,
    /// Een voetnoot met alleen een adres
    Adres,
}

/// Links buiten sjablonen: tussen vierkante haken, of als enige inhoud van een voetnoot.
pub fn vind_kaal(tekst: &str) -> Vec<Bronlink> {
    let m = scan::masker_voor_bewerken(tekst, false);
    let sjablonen: Vec<_> = crate::sjablonen::alle(tekst).into_iter().map(|s| s.begin..s.eind).collect();
    let mut v: Vec<Bronlink> = KAAL.captures_iter(tekst).map(|c| {
        let g = c.get(0).unwrap();
        Bronlink { begin: g.start(), eind: g.end(), url: c[1].into(), bezocht: c.get(2).map_or("", |x| x.as_str()).into(), soort: Soort::Haken }
    }).chain(REFURL.captures_iter(tekst).map(|c| {
        let g = c.get(2).unwrap();
        Bronlink { begin: g.start(), eind: g.end(), url: g.as_str().into(), bezocht: String::new(), soort: Soort::Adres }
    })).filter(|l| !m[l.begin] && !sjablonen.iter().any(|s| s.contains(&l.begin)) && !["web.archive.org", "archive.is", "archive.today", "archive.ph"].iter().any(|a| l.url.contains(a))).collect();
    v.sort_by_key(|l| l.begin);
    v
}

/// Een diep adres dat op de startpagina of een foutpagina eindigt, is meestal verdwenen.
fn stil_verdwenen(van: &str, naar: &str) -> bool {
    let (Ok(a), Ok(b)) = (Url::parse(van), Url::parse(naar)) else { return false };
    let diep = |u: &Url| u.path().trim_matches('/').split('/').filter(|s| !s.is_empty()).count();
    // /nl of /home/ tellen ook als startpagina.
    let start = diep(&b) == 0 || (diep(&b) == 1 && ["nl", "en", "fr", "de", "be", "home", "index.html", "index.php", "nl-be", "nl-nl"].contains(&b.path().trim_matches('/').to_lowercase().as_str()));
    let was_diep = diep(&a) > 1 || (diep(&a) == 1 && !start_achtig(&a)) || a.query().is_some();
    let foutpagina = b.path().to_lowercase().split(['/', '-', '_', '.']).any(|s| s == "404" || s == "notfound") || b.path().to_lowercase().contains("not-found") || b.path().to_lowercase().contains("niet-gevonden");
    a != b && ((start && b.query().is_none() && was_diep) || (foutpagina && a.path() != b.path()))
}
fn start_achtig(u: &Url) -> bool {
    ["nl", "en", "home", "index.html", "index.php"].contains(&u.path().trim_matches('/').to_lowercase().as_str())
}

/// Parameters op het hoogste niveau van één sjabloon.
fn parameters(s: &str) -> Vec<(String, String)> {
    let (mut diep, mut l, mut v) = (0i32, 0, vec![]);
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match (b[i], b.get(i + 1)) {
            (b'{', Some(b'{')) | (b'[', Some(b'[')) => { diep += 1; i += 1 }
            (b'}', Some(b'}')) | (b']', Some(b']')) => { diep -= 1; i += 1 }
            (b'|', _) if diep == 0 => { v.push(&s[l..i]); l = i + 1 }
            _ => {}
        }
        i += 1;
    }
    v.push(&s[l..]);
    v.into_iter().filter_map(|p| p.split_once('=')).map(|(k, w)| (k.trim().to_lowercase(), w.trim().to_string())).collect()
}

pub fn vind(tekst: &str) -> Vec<Bronlink> {
    let m = scan::masker_voor_bewerken(tekst, false);
    let mut uit = vec![];
    for g in START.find_iter(tekst).filter(|g| !m[g.start()]) {
        let (b, mut diep, mut i) = (tekst.as_bytes(), 0, g.start());
        let eind = loop {
            if i + 1 >= b.len() {
                break None;
            }
            match &b[i..i + 2] {
                b"{{" => { diep += 1; i += 2 }
                b"}}" => { diep -= 1; i += 2; if diep == 0 { break Some(i) } }
                _ => i += 1,
            }
        };
        let Some(eind) = eind else { continue };
        let p = parameters(&tekst[g.end()..eind - 2]);
        let haal = |namen: &[&str]| p.iter().find(|(k, w)| namen.contains(&k.as_str()) && !w.is_empty()).map(|x| x.1.clone());
        let Some(url) = haal(&["url"]).filter(|u| u.starts_with("http")) else { continue };
        if haal(&["archiefurl", "archiveurl", "archive-url"]).is_some() || url.contains("web.archive.org") {
            continue;
        }
        uit.push(Bronlink { begin: g.start(), eind, url, bezocht: haal(&["bezochtdatum", "accessdate", "access-date"]).unwrap_or_default(), soort: Soort::Sjabloon });
    }
    uit
}

pub fn met_archief(sjabloon: &str, archief: &str, datum: &str) -> String {
    let binnen = sjabloon.trim_end_matches('}').trim_end();
    // Een meerregelig sjabloon houdt zijn opmaak.
    let s = if sjabloon.contains('\n') { "\n" } else { " " };
    let slot = if sjabloon.contains('\n') { "\n" } else { "" };
    let archief = archief.replace('|', "%7C");
    format!("{binnen}{s}|archiefurl={archief}{s}|archiefdatum={datum}{s}|dodeurl=ja{slot}}}}}")
}

async fn archief(http: &reqwest::Client, url: &str, jaar: Option<&str>, voluit: bool) -> Option<(String, String)> {
    let basis = if cfg!(debug_assertions) { std::env::var("WIKIMANITAS_ARCHIEF").ok() } else { None }.unwrap_or("https://archive.org/wayback/available".into());
    let mut q = vec![("url", url)];
    q.extend(jaar.map(|j| ("timestamp", j)));
    let v: Value = http.get(basis).query(&q).send().await.ok()?.json().await.ok()?;
    let s = &v["archived_snapshots"]["closest"];
    let ts = s["timestamp"].as_str().filter(|t| t.len() >= 8 && t.is_ascii())?;
    if s["available"] != true || s["status"].as_str() != Some("200") {
        return None;
    }
    let d = chrono::NaiveDate::parse_from_str(&ts[..8], "%Y%m%d").ok()?;
    Some((s["url"].as_str()?.replacen("http://", "https://", 1), if voluit { datum_nl(d) } else { d.to_string() }))
}

/// Geeft de nieuwe tekst, het aantal herstelde links en meldingen terug.
pub async fn herstel(tekst: &str, sjablonen: bool, kaal: bool, lokaal: bool) -> (String, usize, Vec<String>) {
    const MAX: usize = 60;
    enum Uitslag { Goed, Hersteld(String, String, bool), GeenArchief, Stil }
    let mut alle = if sjablonen { vind(tekst) } else { vec![] };
    if kaal {
        alle.extend(vind_kaal(tekst));
    }
    alle.sort_by_key(|l| l.begin);
    let mut meldingen = vec![];
    if alle.len() > MAX {
        meldingen.push(format!("Alleen de eerste {MAX} van {} links zijn gecontroleerd.", alle.len()));
    }
    let Ok(http) = reqwest::Client::builder().timeout(Duration::from_secs(25)).user_agent("WikiManitas linkonderhoud (nlwiki)").build() else {
        return (tekst.into(), 0, vec!["Linkcontrole kon niet starten.".into()]);
    };
    static JAAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(?:19|20)\d\d\b").unwrap());
    let mut taken = tokio::task::JoinSet::new();
    let slot = std::sync::Arc::new(tokio::sync::Semaphore::new(6));
    for l in alle.into_iter().take(MAX) {
        let (http, slot) = (http.clone(), slot.clone());
        taken.spawn(async move {
            let _p = slot.acquire_owned().await;
            // Andere fouten kunnen tijdelijk zijn of bots weren; die melden we alleen.
            let stil = match bron::toestand(&l.url, lokaal).await {
                Ok((404 | 410, _)) => false,
                Ok((200, naar)) if stil_verdwenen(&l.url, &naar) => true,
                Ok(_) => return (l, Uitslag::Goed),
                Err(_) => return (l, Uitslag::Stil),
            };
            let jaar = JAAR.find(&l.bezocht).map(|m| m.as_str().to_string());
            // Zelfde notatie als de andere datum in het sjabloon; zonder voorbeeld de aanbevolen JJJJ-MM-DD.
            let voluit = l.bezocht.chars().any(char::is_alphabetic);
            let u = match archief(&http, &l.url, jaar.as_deref(), voluit).await {
                Some((a, d)) => Uitslag::Hersteld(a, d, stil),
                // Zonder archief is een stille doorverwijzing te onzeker om te melden als dood.
                None if stil => Uitslag::Goed,
                None => Uitslag::GeenArchief,
            };
            (l, u)
        });
    }
    let mut klaar = vec![];
    while let Some(r) = taken.join_next().await {
        klaar.extend(r.ok());
    }
    klaar.sort_by_key(|x| std::cmp::Reverse(x.0.begin));
    let (mut uit, mut n) = (tekst.to_string(), 0);
    for (l, r) in klaar {
        match r {
            Uitslag::Hersteld(a, d, stil) => {
                let oud = &tekst[l.begin..l.eind];
                let veilig = a.replace('|', "%7C").replace('[', "%5B").replace(']', "%5D");
                let nieuw = match l.soort {
                    Soort::Sjabloon => met_archief(oud, &a, &d),
                    Soort::Haken => format!("[{veilig}{}", &oud[1 + l.url.len()..]),
                    Soort::Adres => format!("[{veilig} {}]", l.url),
                };
                uit.replace_range(l.begin..l.eind, &nieuw);
                n += 1;
                if stil {
                    meldingen.push(format!("Stuurt door naar een start- of foutpagina; kijk na of de bron echt weg is: {}", l.url));
                }
            }
            Uitslag::GeenArchief => meldingen.push(format!("Dood, zonder archiefversie: {}", l.url)),
            Uitslag::Stil => meldingen.push(format!("Reageert niet, niet aangepast: {}", l.url)),
            Uitslag::Goed => {}
        }
    }
    (uit, n, meldingen)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vindt_en_vult_aan() {
        let t = "a<ref>{{Citeer web |url=http://x.be/{{a|b}} |titel=[[A|B]] |bezochtdatum=3 mei 2009}}</ref> {{Citeer web|url=http://y.be|archiefurl=http://z}} <nowiki>{{Citeer web|url=http://n.be}}</nowiki> {{Citeer web|url=http://open";
        let v = vind(t);
        assert_eq!(v.len(), 1);
        assert_eq!((v[0].url.as_str(), v[0].bezocht.as_str()), ("http://x.be/{{a|b}}", "3 mei 2009"));
        assert_eq!(met_archief("{{Citeer web|url=u}}", "https://w/1", "1 mei 2010"), "{{Citeer web|url=u |archiefurl=https://w/1 |archiefdatum=1 mei 2010 |dodeurl=ja}}");
    }
    #[test]
    fn kale_links() {
        let v = vind_kaal("[http://a.be/x Titel 2009] <ref> http://b.be/y </ref> {{X|[http://c.be z]}} [[http://d.be]] http://e.be [https://web.archive.org/web/1/x y] <ref>Zie http://f.be</ref> <!-- [http://g.be] -->");
        assert_eq!(v.iter().map(|l| (l.url.as_str(), l.soort)).collect::<Vec<_>>(), [("http://a.be/x", Soort::Haken), ("http://b.be/y", Soort::Adres), ("http://d.be", Soort::Haken)]);
    }
    #[test]
    fn stille_doorverwijzing() {
        for (a, b, v) in [
            ("http://a.be/nieuws/1", "https://www.a.be/", true), ("http://a.be/nieuws/1", "https://a.be/nl/", true), ("http://a.be/x?id=3", "https://a.be/404.html", true),
            ("http://a.be/", "https://www.a.be/", false), ("http://a.be/nl", "https://a.be/", false), ("http://a.be/nieuws/1", "https://a.be/nieuws/1-titel", false),
            ("http://a.be/x/404", "http://a.be/x/404", false), ("http://a.be/area-404-story", "https://a.be/area-404-story", false),
        ] {
            assert_eq!(stil_verdwenen(a, b), v, "{a} {b}");
        }
    }
}
