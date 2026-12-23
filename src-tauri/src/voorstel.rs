//! Voetnoot opbouwen en een voorgestelde zin mechanisch nakijken.
use crate::ai::Oordeel;
use chrono::{Datelike, NaiveDate};
use regex::Regex;
use std::sync::LazyLock;

static GETAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+(?:[.,]\d+)*").unwrap());
static REF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<ref\b[^>]*/>|<ref\b[^>]*>.*?</ref\s*>").unwrap());

fn veld(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").replace("{{", "").replace("}}", "").replace('|', "{{!}}").replace('<', "&lt;")
}

pub fn datum_nl(d: NaiveDate) -> String {
    let m = ["januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus", "september", "oktober", "november", "december"];
    format!("{} {} {}", d.day(), m[d.month0() as usize], d.year())
}

pub fn voetnoot(o: &Oordeel, vandaag: NaiveDate) -> String {
    let url = o.bron_url.trim().replace('|', "%7C").replace('{', "%7B").replace('}', "%7D").replace('<', "%3C").replace(' ', "%20");
    let titel = if o.bron_titel.trim().is_empty() { url.clone() } else { veld(&o.bron_titel) };
    let uitgever = if o.bron_uitgever.trim().is_empty() { String::new() } else { format!(" |uitgever={}", veld(&o.bron_uitgever)) };
    format!("<ref>{{{{Citeer web |url={url} |titel={titel}{uitgever} |bezochtdatum={vandaag}}}}}</ref>")
}

/// Waarschuwingen voor de redacteur; ze houden het goedkeuren niet tegen.
pub fn controles(oud: &str, nieuw: &str, citaat: &str, toegevoegd: Option<&str>, actualiseren: bool) -> Vec<String> {
    let mut w = vec![];
    let refs: Vec<&str> = REF.find_iter(oud).map(|m| m.as_str()).collect();
    if refs.iter().any(|r| !nieuw.contains(r)) {
        w.push("Een bestaande voetnoot is verdwenen of gewijzigd.".into());
    } else if actualiseren && !refs.is_empty() {
        w.push("De oude voetnoot staat er nog. Kijk na of die de nieuwe zin ondersteunt.".into());
    }
    let kaal = |s: &str| REF.replace_all(s, "").into_owned();
    let (o, n) = (kaal(oud), kaal(nieuw));
    let bekend = format!("{o} {citaat} {}", toegevoegd.map_or("", |t| t.get(..4).unwrap_or("")));
    let bekend: Vec<&str> = GETAL.find_iter(&bekend).map(|m| m.as_str()).collect();
    let mut vreemd: Vec<&str> = GETAL.find_iter(&n).map(|m| m.as_str()).filter(|g| !bekend.contains(g)).collect();
    vreemd.dedup();
    if !vreemd.is_empty() {
        w.push(format!("Niet teruggevonden in de oude zin of het citaat: {}.", vreemd.join(", ")));
    }
    if n.matches("[[").count() < o.matches("[[").count() {
        w.push("Er zijn interne links verdwenen.".into());
    }
    for (a, b, naam) in [("{{", "}}", "sjabloon"), ("[[", "]]", "link")] {
        if nieuw.matches(a).count() != nieuw.matches(b).count() {
            w.push(format!("Een {naam} is niet goed afgesloten."));
        }
    }
    if nieuw.matches("<ref").count() != REF.find_iter(nieuw).count() {
        w.push("Een voetnoot is niet goed afgesloten.".into());
    }
    if n.chars().count() > o.chars().count() * 2 + 40 {
        w.push("De nieuwe zin is veel langer dan de oude.".into());
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn noot_is_veilig() {
        let o = Oordeel { bron_url: "https://x.be/a|b".into(), bron_titel: "A | B }} <ref>".into(), ..Default::default() };
        let n = voetnoot(&o, NaiveDate::from_ymd_opt(2026, 12, 22).unwrap());
        assert_eq!(n, "<ref>{{Citeer web |url=https://x.be/a%7Cb |titel=A {{!}} B  &lt;ref> |bezochtdatum=2026-12-22}}</ref>");
    }
    #[test]
    fn meldt_vreemd_getal_en_verloren_ref() {
        let w = controles("Er zijn momenteel 40 [[winkel]]s.<ref>a</ref>", "In 2024 waren er 55 winkels.", "had 55 winkels in totaal", Some("2008-01-01"), true);
        assert!(w.iter().any(|x| x.contains("voetnoot is verdwenen")));
        assert!(w.iter().any(|x| x.contains(": 2024.")));
        assert!(w.iter().any(|x| x.contains("interne links")));
        assert!(controles("Er zijn momenteel 40 winkels.", "In 2008 waren er 40 winkels.", "", Some("2008-01-01"), false).is_empty());
    }
}
