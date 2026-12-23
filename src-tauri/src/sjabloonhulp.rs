//! Hulp bij het invullen van sjablonen: parameters uit de documentatie (TemplateData) of uit de code van het sjabloon.
use crate::{scan, sjablonen::{self, Actie}, wiki::Wiki, Res, Staat};
use regex::Regex;
use serde::Serialize;
use serde_json::Value;
use std::sync::LazyLock;
use tauri::State;

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Veld {
    pub naam: String,
    pub aliassen: Vec<String>,
    pub label: String,
    pub uitleg: String,
    /// string, date, number, wiki-page-name, wiki-file-name, url, boolean, content ...
    pub soort: String,
    pub verplicht: bool,
    pub aangeraden: bool,
    pub verouderd: bool,
    pub voorbeeld: String,
    pub standaard: String,
    pub opties: Vec<String>,
    /// Eigenschappen op Wikidata die hier meestal bij passen.
    pub wikidata: Vec<&'static str>,
}
#[derive(Serialize, Debug, Default)]
pub struct Info {
    pub naam: String,
    pub uitleg: String,
    /// Heeft het sjabloon documentatie, of zijn alleen de namen uit de code bekend?
    pub gedocumenteerd: bool,
    pub blok: bool,
    pub velden: Vec<Veld>,
}
/// Sjabloon rond de cursor. Posities tellen in UTF-16, zoals een tekstvak in de browser.
#[derive(Serialize, Debug, PartialEq)]
pub struct Plek {
    pub begin: usize,
    pub eind: usize,
    pub naam: String,
    pub waarden: Vec<(String, String)>,
}

/// Interface-tekst: soms een gewone tekst, soms per taal.
fn vertaald(v: &Value) -> String {
    v.as_str().or(v["nl"].as_str()).or(v["en"].as_str()).or_else(|| v.as_object()?.values().next()?.as_str()).unwrap_or("").trim().to_string()
}

/// Veelgebruikte parameternamen en hun eigenschap op Wikidata.
pub fn eigenschap(naam: &str) -> Vec<&'static str> {
    let n: String = naam.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
    let v: &[&str] = match n.as_str() {
        "geboortedatum" | "geboren" | "geboorte" | "gebdatum" | "gebdat" => &["P569"],
        "geboorteplaats" | "gebplaats" => &["P19"],
        "overlijdensdatum" | "sterfdatum" | "overleden" | "overldatum" | "sterfdat" => &["P570"],
        "overlijdensplaats" | "sterfplaats" | "overlplaats" => &["P20"],
        "afbeelding" | "foto" | "beeld" | "image" => &["P18"],
        "logo" => &["P154"],
        "vlag" => &["P41"],
        "wapen" => &["P94"],
        "land" | "staat" => &["P17", "P27", "P495"],
        "nationaliteit" => &["P27"],
        "beroep" | "beroepen" | "functie" => &["P106", "P39"],
        "website" | "site" | "url" | "webpagina" | "officielewebsite" => &["P856"],
        "oprichting" | "opgericht" | "begindatum" | "ontstaan" => &["P571"],
        "opheffing" | "opgeheven" | "einddatum" => &["P576"],
        "oprichter" | "oprichters" => &["P112"],
        "hoofdkantoor" | "hoofdzetel" | "zetel" => &["P159"],
        "eigenaar" => &["P127"],
        "directeur" | "ceo" => &["P169"],
        "sector" | "industrie" | "bedrijfstak" => &["P452"],
        "werknemers" | "personeel" => &["P1128"],
        "omzet" => &["P2139"],
        "inwoners" | "inwonertal" | "bevolking" => &["P1082"],
        "oppervlakte" => &["P2046"],
        "hoogte" => &["P2044", "P2048"],
        "lengte" => &["P2043", "P2048"],
        "breedte" => &["P2049"],
        "gewicht" | "massa" => &["P2067"],
        "coordinaten" | "coördinaten" | "coor" | "breedtegraad" | "lengtegraad" => &["P625"],
        "provincie" | "gemeente" | "locatie" | "plaats" | "regio" => &["P131", "P276"],
        "burgemeester" => &["P6"],
        "architect" => &["P84"],
        "bouwjaar" | "gebouwd" | "opening" | "geopend" => &["P571", "P1619"],
        "stijl" | "bouwstijl" | "stroming" => &["P149", "P135"],
        "genre" | "genres" => &["P136"],
        "regie" | "regisseur" => &["P57"],
        "producent" => &["P162"],
        "scenario" | "schrijver" | "auteur" => &["P58", "P50"],
        "muziek" | "componist" => &["P86"],
        "uitgever" => &["P123"],
        "ontwikkelaar" => &["P178"],
        "programmeertaal" | "geschrevenin" => &["P277"],
        "besturingssysteem" | "platform" => &["P306", "P400"],
        "licentie" => &["P275"],
        "versie" | "laatsteversie" => &["P348"],
        "taal" | "talen" => &["P407", "P1412"],
        "partner" | "echtgenoot" | "echtgenote" => &["P26"],
        "opleiding" | "almamater" => &["P69"],
        "partij" => &["P102"],
        "isbn" => &["P212"],
        "spoorbreedte" => &["P1064"],
        "beheerder" | "exploitant" | "vervoerder" => &["P137"],
        "lijn" | "lijnen" => &["P81"],
        "fabrikant" => &["P176"],
        _ => &[],
    };
    v.to_vec()
}

pub fn uit_templatedata(naam: &str, v: &Value) -> Info {
    let p = v["params"].as_object();
    let volgorde: Vec<String> = v["paramOrder"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_else(|| p.map(|o| o.keys().cloned().collect()).unwrap_or_default());
    let velden = volgorde.into_iter().filter_map(|n| {
        let d = p?.get(&n)?;
        Some(Veld {
            aliassen: d["aliases"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect(),
            label: vertaald(&d["label"]), uitleg: vertaald(&d["description"]), soort: d["type"].as_str().unwrap_or("unknown").into(),
            verplicht: d["required"] == true, aangeraden: d["suggested"] == true, verouderd: d["deprecated"].is_string() || d["deprecated"] == true,
            voorbeeld: vertaald(&d["example"]), standaard: vertaald(&d["default"]),
            opties: d["suggestedvalues"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect(),
            wikidata: eigenschap(&n), naam: n,
        })
    }).collect();
    let vorm = v["format"].as_str().unwrap_or("");
    Info { naam: naam.into(), uitleg: vertaald(&v["description"]), gedocumenteerd: true, blok: vorm == "block" || vorm.contains("\n"), velden }
}
/// Zonder documentatie: elke {{{naam|...}}} in de code is een parameter.
pub fn uit_code(naam: &str, code: &str) -> Info {
    static P: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{\{\{\s*([^{}|<>\n]{1,60}?)\s*(?:\||\}\}\})").unwrap());
    static N: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<noinclude>.*?</noinclude>").unwrap());
    let code = N.replace_all(code, "");
    let mut velden: Vec<Veld> = vec![];
    for c in P.captures_iter(&code) {
        if !velden.iter().any(|v| v.naam == c[1]) {
            velden.push(Veld { naam: c[1].into(), soort: "unknown".into(), wikidata: eigenschap(&c[1]), ..Default::default() });
        }
    }
    Info { naam: naam.into(), blok: velden.len() > 5, velden, ..Default::default() }
}

/// Binnenste sjabloon rond een plaats in de tekst.
pub fn plek(t: &str, cursor: usize) -> Option<Plek> {
    let mut b = t.len();
    let mut tel = 0;
    for (i, c) in t.char_indices() {
        if tel >= cursor { b = i; break }
        tel += c.len_utf16();
    }
    let s = sjablonen::alle(t).into_iter().filter(|s| s.begin <= b && b <= s.eind && !s.naam.starts_with('#')).min_by_key(|s| s.eind - s.begin)?;
    let u = |i: usize| t[..i].encode_utf16().count();
    let waarden = s.params.iter().map(|p| (p.naam.clone(), t[p.na_is.unwrap_or(p.begin)..p.eind].trim().to_string())).collect();
    Some(Plek { begin: u(s.begin), eind: u(s.eind), naam: s.naam, waarden })
}

/// Bouwt een nieuw sjabloon, of past een bestaand aan zonder de rest van de opmaak te veranderen.
pub fn bouw(oud: &str, naam: &str, waarden: &[(String, String)], blok: bool) -> String {
    if oud.trim().is_empty() {
        let v: Vec<_> = waarden.iter().filter(|w| !w.1.trim().is_empty()).collect();
        // Naamloze parameters in volgorde, zolang de nummering klopt en er geen = in staat.
        let mut nr = 0;
        let delen: Vec<String> = v.iter().map(|(n, w)| {
            let w = w.trim();
            if n.parse::<usize>().is_ok_and(|x| x == nr + 1) { nr += 1; if !w.contains('=') { return w.to_string() } }
            if blok { format!("{n} = {w}") } else { format!("{n}={w}") }
        }).collect();
        return if delen.is_empty() { format!("{{{{{naam}}}}}") } else if blok { format!("{{{{{naam}\n| {}\n}}}}", delen.join("\n| ")) } else { format!("{{{{{naam} |{}}}}}", delen.join(" |")) };
    }
    let Some(s) = sjablonen::alle(oud).into_iter().next() else { return oud.into() };
    let mut uit = oud.to_string();
    for (n, w) in waarden {
        let nu = s.params.iter().find(|p| p.naam == *n).map(|p| oud[p.na_is.unwrap_or(p.begin)..p.eind].trim());
        if nu.unwrap_or("") != w.trim() {
            uit = sjablonen::pas_toe(&uit, &Actie { sjabloon: s.naam.clone(), actie: "param_zet".into(), param: n.clone(), waarde: w.clone() });
        }
    }
    uit
}

#[tauri::command]
pub async fn sjabloon_zoek(s: State<'_, Staat>, wiki: String, tekst: String) -> Res<Vec<String>> {
    let i = s.db().instellingen()?.voor(&wiki)?;
    if tekst.trim().is_empty() {
        return Ok(vec![]);
    }
    let v = Wiki::nieuw(&i.api_url, &i.gebruiker)?.opvragen(&[("action", "query"), ("list", "prefixsearch"), ("pssearch", tekst.trim()), ("psnamespace", "10"), ("pslimit", "12")]).await?;
    Ok(v["query"]["prefixsearch"].as_array().into_iter().flatten().filter_map(|r| r["title"].as_str()?.split_once(':').map(|x| x.1.to_string())).filter(|t| !t.ends_with("/doc")).collect())
}
#[tauri::command]
pub async fn sjabloon_info(s: State<'_, Staat>, wiki: String, naam: String) -> Res<Info> {
    let i = s.db().instellingen()?.voor(&wiki)?;
    haal(&i, &naam).await
}
/// Documentatie van een sjabloon, of anders wat de code prijsgeeft.
pub async fn haal(i: &crate::db::Instellingen, naam: &str) -> Res<Info> {
    let w = Wiki::nieuw(&i.api_url, &i.gebruiker)?;
    let naam = sjablonen::naam_van(naam);
    let titel = format!("Template:{naam}");
    let v = w.opvragen(&[("action", "templatedata"), ("titles", &titel), ("redirects", "1"), ("includeMissingTitles", "1"), ("lang", i.wikitaal())]).await?;
    let p = v["pages"].as_object().and_then(|o| o.values().next()).or_else(|| v["pages"].get(0)).cloned().unwrap_or_default();
    if p["params"].as_object().is_some_and(|o| !o.is_empty()) {
        return Ok(uit_templatedata(&naam, &p));
    }
    let code = w.sjablooncode(&titel).await?.ok_or_else(|| format!("Sjabloon {naam} bestaat niet."))?;
    if scan::is_doorverwijzing(&code) {
        return Err(format!("Sjabloon {naam} verwijst door. Gebruik de naam waar het naartoe gaat."));
    }
    Ok(uit_code(&naam, &code))
}
#[tauri::command]
pub fn sjabloon_plek(tekst: String, cursor: usize) -> Option<Plek> {
    plek(&tekst, cursor)
}
#[tauri::command]
pub fn sjabloon_bouw(oud: String, naam: String, waarden: Vec<(String, String)>, blok: bool) -> String {
    bouw(&oud, &naam, &waarden, blok)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn w(v: &[(&str, &str)]) -> Vec<(String, String)> { v.iter().map(|x| (x.0.into(), x.1.into())).collect() }
    #[test]
    fn leest_documentatie_en_code() {
        let i = uit_templatedata("X", &json!({"description": {"nl": "Uitleg"}, "format": "block", "paramOrder": ["b", "geboortedatum"], "params": {"geboortedatum": {"label": "Datum", "type": "date", "required": true, "example": {"en": "3 mei"}}, "b": {"suggested": true, "aliases": ["c"], "deprecated": false}}}));
        assert_eq!((i.uitleg.as_str(), i.blok, i.velden[0].naam.as_str(), i.velden[0].aangeraden, i.velden[0].verouderd), ("Uitleg", true, "b", true, false));
        assert_eq!((i.velden[1].verplicht, i.velden[1].voorbeeld.as_str(), i.velden[1].wikidata.clone()), (true, "3 mei", vec!["P569"]));
        let c = uit_code("X", "{{{naam|{{{1|}}}}}} {{{ foto }}}<noinclude>{{{doc}}}</noinclude> {{{naam}}}");
        assert_eq!(c.velden.iter().map(|v| v.naam.as_str()).collect::<Vec<_>>(), ["naam", "1", "foto"]);
    }
    #[test]
    fn vindt_het_sjabloon_onder_de_cursor() {
        let t = "é😀 {{A|x={{B|1}}|y = 2 }} z";
        let p = plek(t, 5).unwrap();
        assert_eq!((p.begin, p.naam.as_str(), p.waarden), (4, "A", w(&[("x", "{{B|1}}"), ("y", "2")])));
        assert_eq!(plek(t, 13).unwrap().naam, "B");
        assert_eq!(plek(t, 0), None);
        assert_eq!(plek(t, 99), None);
    }
    #[test]
    fn bouwt_en_wijzigt() {
        assert_eq!(bouw("", "X", &w(&[("1", "a"), ("2", "b=c"), ("n", "v"), ("leeg", " ")]), false), "{{X |a |2=b=c |n=v}}");
        assert_eq!(bouw("", "X", &w(&[("n", "v"), ("m", "w")]), true), "{{X\n| n = v\n| m = w\n}}");
        assert_eq!(bouw("", "X", &[], true), "{{X}}");
        assert_eq!(bouw("{{X\n| n = v\n| onbekend = 1\n}}", "X", &w(&[("n", "w"), ("m", "2"), ("leeg", "")]), true), "{{X\n| n = w\n| onbekend = 1\n| m = 2\n}}");
        assert_eq!(bouw("{{X|n=v}}", "X", &w(&[("n", "")]), false), "{{X|n=}}");
    }
}
