//! Leest een wikipagina met werk: per lijstregel of tabelrij de eerste link, en de rest als omschrijving.
use crate::doorverwijs::{kaal, LINK};
use crate::scan;
use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub struct Punt {
    pub titel: String,
    pub probleem: String,
    /// De volledige regel of tabelrij, met regeleinde.
    pub plek: Range<usize>,
    pub in_tabel: bool,
}

/// Nummer van een zoekopdracht op Quarry, uit het adres.
pub fn quarry_nr(s: &str) -> Option<u64> {
    let s = s.trim();
    let r = s.strip_prefix("quarry:").or_else(|| s.split_once("quarry.").and_then(|x| x.1.split_once("/query/")).map(|x| x.1))?;
    r.split(['/', '?', '#']).next()?.trim().parse().ok()
}
const RUIMTEN: [(i64, &str); 16] = [(0, ""), (1, "Overleg"), (2, "Gebruiker"), (3, "Overleg gebruiker"), (4, "Wikipedia"), (5, "Overleg Wikipedia"), (6, "Bestand"), (7, "Overleg bestand"), (8, "MediaWiki"), (10, "Sjabloon"), (11, "Overleg sjabloon"), (12, "Help"), (14, "Categorie"), (100, "Portaal"), (101, "Overleg portaal"), (828, "Module")];
/// Deze namen werken op elke wiki.
const ENGELS: [(i64, &str); 16] = [(0, ""), (1, "Talk"), (2, "User"), (3, "User talk"), (4, "Project"), (5, "Project talk"), (6, "File"), (7, "File talk"), (8, "MediaWiki"), (10, "Template"), (11, "Template talk"), (12, "Help"), (14, "Category"), (100, "Portal"), (101, "Portal talk"), (828, "Module")];
/// Titels uit een resultaat van Quarry. De kolom page_title of titel is de pagina, page_namespace de naamruimte; de andere kolommen worden de omschrijving.
pub fn quarry(v: &serde_json::Value, engels: bool) -> Result<Vec<(String, String)>, String> {
    let koppen: Vec<String> = v["headers"].as_array().ok_or("Quarry gaf geen tabel terug.")?.iter().map(|h| h.as_str().unwrap_or("").to_lowercase()).collect();
    let zoek = |namen: &[&str]| koppen.iter().position(|k| namen.contains(&k.as_str()));
    let titel = zoek(&["page_title", "titel", "title", "pagina", "page", "artikel"]).ok_or_else(|| format!("In dit resultaat zit geen kolom page_title. De kolommen zijn: {}.", koppen.join(", ")))?;
    let ruimte = zoek(&["page_namespace", "naamruimte", "namespace", "ns"]);
    let tekst = |x: &serde_json::Value| x.as_str().map_or_else(|| if x.is_null() { String::new() } else { x.to_string() }, String::from);
    let mut gezien = std::collections::HashSet::new();
    Ok(v["rows"].as_array().into_iter().flatten().filter_map(|r| {
        let t = titel_van(&tekst(&r[titel]));
        let ns = ruimte.map_or(0, |i| r[i].as_i64().or_else(|| r[i].as_str()?.parse().ok()).unwrap_or(0));
        let voor = if engels { &ENGELS } else { &RUIMTEN }.iter().find(|x| x.0 == ns)?.1;
        let t = if voor.is_empty() { t } else { format!("{voor}:{t}") };
        let rest: Vec<String> = koppen.iter().enumerate().filter(|(i, k)| *i != titel && Some(*i) != ruimte && *k != "page_id").map(|(i, k)| (k, tekst(&r[i]))).filter(|x| !x.1.is_empty()).map(|(k, w)| format!("{k}: {}", w.replace('_', " "))).collect();
        (!t.is_empty() && gezien.insert(t.clone())).then(|| (t, rest.join(", ")))
    }).collect())
}

pub fn titel_van(s: &str) -> String {
    let s = s.replace('_', " ");
    let s = s.trim().trim_start_matches(':').trim();
    let mut c = s.chars();
    c.next().map_or(String::new(), |e| e.to_uppercase().chain(c).collect())
}

/// Bestanden, categorieën en ondertekeningen zijn geen pagina's om aan te werken.
fn bruikbaar(t: &str) -> bool {
    let ruimte = t.split_once(':').map_or(String::new(), |x| x.0.trim().to_lowercase());
    !t.is_empty() && !["bestand", "file", "afbeelding", "image", "categorie", "category", "gebruiker", "user", "overleg gebruiker", "user talk", "speciaal", "special"].contains(&ruimte.as_str())
}

/// Het deel onder een kopje, tot het volgende kopje van hetzelfde of een hoger niveau.
fn onder_kop(t: &str, kop: &str) -> Option<Range<usize>> {
    let (mut pos, mut begin) = (0, None);
    for r in t.split_inclusive('\n') {
        let k = r.trim_end();
        let n = k.bytes().take_while(|b| *b == b'=').count();
        if n >= 1 && k.len() > 2 * n && k.ends_with(&"=".repeat(n)) {
            match begin {
                Some((b, m)) if n <= m => return Some(b..pos),
                None if kaal(&k[n..k.len() - n]).to_lowercase() == kop.trim().to_lowercase() => begin = Some((pos + r.len(), n)),
                _ => {}
            }
        }
        pos += r.len();
    }
    begin.map(|(b, _)| b..t.len())
}

fn eerste_link(t: &str, m: &[bool], r: Range<usize>) -> Option<(String, Range<usize>)> {
    LINK.captures_iter(&t[r.clone()]).find_map(|c| {
        let g = c.get(0).unwrap();
        let titel = titel_van(&c[1]);
        (!m[r.start + g.start()] && bruikbaar(&titel)).then(|| (titel, r.start + g.start()..r.start + g.end()))
    })
}

fn omschrijving(t: &str, r: Range<usize>, link: &Range<usize>, tabel: bool) -> String {
    let ruw = format!("{} {}", &t[r.start..link.start], &t[link.end..r.end]);
    let ruw = if tabel {
        // Celopmaak zoals style="..." | hoort niet bij de inhoud.
        ruw.lines().flat_map(|l| l.trim_start_matches(['|', '!']).split("||").map(|c| match c.split_once('|') {
            Some((a, b)) if a.contains('=') && !a.contains("[[") => b.to_string(),
            _ => c.to_string(),
        }).collect::<Vec<_>>()).filter(|c| !c.trim().is_empty() && c.trim() != "-").collect::<Vec<_>>().join("; ")
    } else {
        ruw.lines().map(|l| l.trim_start_matches(['*', '#', ':', ' '])).collect::<Vec<_>>().join(" ")
    };
    let s = kaal(&ruw);
    s.trim_matches(|c: char| c.is_whitespace() || ":;,-–—|".contains(c)).chars().take(400).collect()
}

pub fn lees(t: &str, kop: &str) -> Result<Vec<Punt>, String> {
    let bereik = if kop.trim().is_empty() { 0..t.len() } else { onder_kop(t, kop).ok_or_else(|| format!("Het kopje '{}' staat niet op deze pagina.", kop.trim()))? };
    let m = scan::masker_voor_bewerken(t, false);
    let mut uit: Vec<Punt> = vec![];
    let mut pos = bereik.start;
    let mut tabel = 0usize;
    // Begin van de lopende tabelrij, na de regel met |-
    let mut rij: Option<usize> = None;
    let mut diepte = 0usize;
    let mut voeg = |plek: Range<usize>, in_tabel: bool| -> bool {
        // Doorgestreept is al afgehandeld.
        let begin = t[plek.clone()].trim_start_matches(['*', '#', ':', ' ', '|', '\n', '-']);
        if ["<s>", "<del>", "<strike>"].iter().any(|s| begin.starts_with(s)) {
            return false;
        }
        let Some((titel, link)) = eerste_link(t, &m, plek.clone()) else { return false };
        uit.push(Punt { probleem: omschrijving(t, plek.clone(), &link, in_tabel), titel, plek, in_tabel });
        true
    };
    let mut lopend: Option<(Range<usize>, usize)> = None;
    for r in t[bereik.clone()].split_inclusive('\n') {
        let (a, b) = (pos, pos + r.len());
        pos = b;
        let k = r.trim_start();
        if k.starts_with("{|") {
            tabel += 1;
            rij = None;
        } else if tabel > 0 && (k.starts_with("|-") || k.starts_with("|}")) {
            if let Some(s) = rij.take() {
                voeg(s..a, true);
            }
            if k.starts_with("|}") { tabel -= 1 } else { rij = Some(a) }
        } else if tabel == 0 {
            let n = k.bytes().take_while(|x| b"*#:".contains(x)).count();
            let is_punt = n > 0 && !k.starts_with(':');
            // Een diepere regel zonder eigen link hoort bij de regel erboven.
            if let Some((l, d)) = &mut lopend {
                if n > *d && eerste_link(t, &m, a..b).is_none() {
                    l.end = b;
                    continue;
                }
            }
            if let Some((l, _)) = lopend.take() {
                voeg(l, false);
            }
            if is_punt {
                diepte = n;
                lopend = Some((a..b, diepte));
            }
        }
    }
    let _ = diepte;
    if let Some((l, _)) = lopend {
        voeg(l, false);
    }
    let mut gezien = std::collections::HashSet::new();
    uit.retain(|p| gezien.insert(p.titel.clone()) );
    if uit.is_empty() {
        return Err("Geen lijst gevonden. De app leest regels met * of # en tabelrijen waarin een link staat.".into());
    }
    Ok(uit)
}

/// Haalt afgehandelde punten weg of streept ze door. Geeft de tekst, het aantal en het aantal overgeslagen tabelrijen.
pub fn afwerken(t: &str, kop: &str, klaar: &dyn Fn(&str) -> bool, doorstrepen: bool) -> Result<(String, usize, usize), String> {
    let punten = lees(t, kop)?;
    let (mut uit, mut n, mut over) = (t.to_string(), 0, 0);
    for p in punten.iter().rev().filter(|p| klaar(&p.titel)) {
        if !doorstrepen {
            uit.replace_range(p.plek.clone(), "");
        } else if p.in_tabel || t[p.plek.clone()].trim_end().contains('\n') {
            over += 1;
            continue;
        } else {
            let r = &t[p.plek.clone()];
            let kaal = r.trim_end();
            let kop = kaal.len() - kaal.trim_start_matches(['*', '#', ':', ' ']).len();
            uit.replace_range(p.plek.clone(), &format!("{}<s>{}</s>{}", &kaal[..kop], &kaal[kop..], &r[kaal.len()..]));
        }
        n += 1;
    }
    Ok((uit, n, over))
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: &str = "Inleiding met [[Link]].\n== Bronnen ==\n* [[gent]]: bron ''ontbreekt'' ([[Gebruiker:X|X]])\n** al sinds 2009\n* <s>[[Brugge]]</s>\n* [[Gebruiker:X]] meldt [[:Categorie:Y]] en [[Aalst#Kop|de stad]] is fout\n* zonder link\n=== Diep ===\n# [[Leuven]]\n== Tabel ==\n{| class=\"wikitable\"\n! Pagina !! Probleem\n|-\n| [[Mechelen]] || style=\"x\" | dode link\n|-\n| 2\n| [[Hasselt]]\n| verouderd\n|}\n* [[gent]] dubbel\n<!-- * [[Nee]] -->";
    fn kort(k: &str) -> Vec<String> {
        lees(T, k).unwrap().iter().map(|p| format!("{}={}", p.titel, p.probleem)).collect()
    }
    #[test]
    fn leest_quarry() {
        assert_eq!(quarry_nr("https://quarry.wmcloud.org/query/1234?x"), Some(1234));
        assert_eq!((quarry_nr("quarry:7"), quarry_nr("Wikipedia:Quarry"), quarry_nr("https://quarry.wmcloud.org/")), (Some(7), None, None));
        let v = serde_json::json!({"headers": ["page_namespace", "page_title", "aantal", "wat", "page_id"], "rows": [[0, "rode_tram", 3, null, 9], [14, "Trams", 1, "leeg_x", 8], [0, "Rode tram", 3, null, 9], [999, "Y", 1, null, 1]]});
        assert_eq!(quarry(&v, false).unwrap(), [("Rode tram".to_string(), "aantal: 3".to_string()), ("Categorie:Trams".into(), "aantal: 1, wat: leeg x".into())]);
        assert!(quarry(&serde_json::json!({"headers": ["a"], "rows": []}), false).is_err());
    }
    #[test]
    fn leest_lijsten_en_tabellen() {
        assert_eq!(kort(""), ["Gent=bron ontbreekt (X) al sinds 2009", "Aalst=Gebruiker:X meldt :Categorie:Y en is fout", "Leuven=", "Mechelen=dode link", "Hasselt=2; verouderd"]);
        assert_eq!(kort("bronnen").len(), 3);
        assert_eq!(kort("Diep"), ["Leuven="]);
        assert!(lees(T, "Weg").is_err() && lees("tekst [[A]]", "").is_err());
    }
    #[test]
    fn werkt_af() {
        let klaar = |t: &str| ["Gent", "Leuven", "Mechelen"].contains(&t);
        let (u, n, _) = afwerken(T, "", &klaar, false).unwrap();
        assert_eq!(n, 3);
        assert!(!u.contains("sinds 2009") && !u.contains("Leuven") && !u.contains("Mechelen") && u.contains("|-\n| 2\n| [[Hasselt]]\n| verouderd\n|}"));
        let (u, n, over) = afwerken(T, "", &klaar, true).unwrap();
        assert_eq!((n, over), (1, 2));
        assert!(u.contains("# <s>[[Leuven]]</s>\n"));
    }
}
