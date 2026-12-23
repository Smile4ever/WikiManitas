//! Schrijven op Wikidata, telkens na een klik, en het vergelijken van een infobox met het item.
use crate::{db::Instellingen, scan, sjabloonhulp, sjablonen, vertaal, wiki::{self, Wiki}, wikidata::{self, Kandidaat, Waarde}, Res, Staat};
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap};
use std::sync::LazyLock;
use tauri::State;

async fn opslaan(s: &Staat, i: &Instellingen, params: &[(&str, &str)]) -> Res<Value> {
    // Botwachtwoorden gelden voor alle wiki's van Wikimedia, dus hetzelfde account werkt ook hier.
    let j = Instellingen { api_url: wikidata::api(), ..i.clone() };
    let mut r = s.aangemeld(&j).await?.met_token(params).await;
    if matches!(&r, Err(e) if e == wiki::SESSIE_VERLOPEN) {
        s.sessie.lock().await.clear();
        r = s.aangemeld(&j).await?.met_token(params).await;
    }
    r
}
fn log(s: &Staat, id: &str, samenvatting: &str, rev: Option<i64>) -> Res<()> {
    s.db().0.execute("INSERT INTO plaatsing(vertaling,titel,samenvatting,rev) VALUES(-1,?1,?2,?3)", rusqlite::params![id, samenvatting, rev]).map(|_| ()).map_err(|e| format!("Database: {e}"))
}
/// Eén bewerking van een bestaand item. `rev` is de versie waarop ze steunt, zodat Wikidata een botsing merkt.
async fn bewerk(s: &Staat, i: &Instellingen, id: &str, rev: i64, data: &Value, wat: &str, samenvatting: &str) -> Res<()> {
    let v = opslaan(s, i, &[("action", "wbeditentity"), ("id", id), ("baserevid", &rev.to_string()), ("data", &data.to_string()), ("summary", samenvatting)]).await?;
    log(s, id, wat, v["entity"]["lastrevid"].as_i64().filter(|r| *r != rev))
}
async fn lees(i: &Instellingen, id: &str, props: &str) -> Res<Value> {
    let v = wikidata::client(i)?.opvragen(&[("action", "wbgetentities"), ("ids", id), ("props", props), ("languages", "nl|en")]).await?;
    let e = v["entities"][id].clone();
    if e.get("missing").is_some() || !e.is_object() { Err(format!("Item {id} bestaat niet op Wikidata.")) } else { Ok(e) }
}

/// Eén wijziging op Wikidata, na een klik: `label`, `beschrijving` of `koppeling` (de titel van het artikel).
/// `was` is wat de gebruiker zag; staat er intussen iets anders, dan wordt er niets overschreven.
#[tauri::command]
pub async fn wd_zet(s: State<'_, Staat>, id: String, wat: String, waarde: String, was: String) -> Res<String> {
    let i = s.db().instellingen()?.als_hoofd();
    let w = waarde.trim();
    if !wikidata::is_item(&id) || w.is_empty() {
        return Err("Vul eerst een waarde in.".into());
    }
    if w.chars().count() > 250 {
        return Err("Wikidata aanvaardt hoogstens 250 tekens.".into());
    }
    if i.proefmodus {
        return Ok(format!("Proefmodus: {id} is niet gewijzigd."));
    }
    let site = i.site();
    let _slot = s.opslaan.lock().await;
    let e = lees(&i, &id, "info|labels|descriptions|sitelinks").await?;
    let (nu, data, naam) = match wat.as_str() {
        "label" => (wikidata::tekst(&e, "labels", "nl"), json!({"labels": {"nl": {"language": "nl", "value": w}}}), "Nederlands label"),
        "beschrijving" => (wikidata::tekst(&e, "descriptions", "nl"), json!({"descriptions": {"nl": {"language": "nl", "value": w}}}), "Nederlandse beschrijving"),
        "koppeling" => (e["sitelinks"][&site]["title"].as_str().unwrap_or("").to_string(), json!({"sitelinks": {site.as_str(): {"site": site, "title": w}}}), "koppeling met"),
        _ => return Err("Onbekende wijziging".into()),
    };
    if nu == w {
        return Err(format!("Dit staat al op Wikidata: {w}"));
    }
    if nu != was {
        return Err(format!("Er staat intussen iets anders op Wikidata: {nu}. Er is niets overschreven; kijk het artikel opnieuw na."));
    }
    bewerk(&s, &i, &id, e["lastrevid"].as_i64().unwrap_or(0), &data, &format!("{naam}: {w}"), "via WikiManitas").await?;
    Ok(format!("{id}: opgeslagen op Wikidata."))
}

/// Mogelijke bestaande items voor een artikel zonder koppeling: op naam in twee talen, en via dezelfde titel op andere Wikipedia's.
#[tauri::command]
pub async fn wd_kandidaten(s: State<'_, Staat>, titel: String) -> Res<Vec<Kandidaat>> {
    let i = s.db().instellingen()?;
    let c = wikidata::client(&i)?;
    let naam = titel.split(" (").next().unwrap_or(&titel).trim().to_string();
    let mut uit: Vec<Kandidaat> = vec![];
    let v = c.opvragen(&[("action", "wbgetentities"), ("sites", "enwiki|dewiki|frwiki|eswiki"), ("titles", &titel), ("props", "labels|descriptions|sitelinks"), ("languages", "nl|en"), ("sitefilter", &format!("{}|enwiki", i.site()))]).await;
    // Dit is een extra controle; mislukt ze, dan blijft de zoektocht op naam over.
    for e in v.iter().flat_map(|v| v["entities"].as_object().into_iter().flatten()).map(|x| x.1).filter(|e| e.get("missing").is_none()) {
        let k = |a: String, b: String| if a.is_empty() { b } else { a };
        // Is het al aan een ander Nederlands artikel gekoppeld, dan kan dit het niet zijn.
        if e["sitelinks"].get(i.site().as_str()).is_some() { continue; }
        uit.push(Kandidaat { id: e["id"].as_str().unwrap_or("").into(), label: k(wikidata::tekst(e, "labels", "nl"), wikidata::tekst(e, "labels", "en")), beschrijving: k(wikidata::tekst(e, "descriptions", "nl"), wikidata::tekst(e, "descriptions", "en")) });
    }
    for taal in ["nl", "en"] {
        let v = c.opvragen(&[("action", "wbsearchentities"), ("search", &naam), ("language", taal), ("uselang", "nl"), ("type", "item"), ("limit", "8")]).await?;
        let t = |x: &Value| x.as_str().unwrap_or("").to_string();
        uit.extend(v["search"].as_array().into_iter().flatten().map(|r| Kandidaat { id: t(&r["id"]), label: t(&r["label"]), beschrijving: t(&r["description"]) }));
    }
    let mut gezien = BTreeSet::new();
    uit.retain(|k| !k.id.is_empty() && gezien.insert(k.id.clone()));
    Ok(uit)
}

/// Nieuw item voor een artikel dat nog nergens aan gekoppeld is. `is_een` is verplicht: zonder P31 is een item nauwelijks te vinden.
#[tauri::command]
pub async fn wd_nieuw(s: State<'_, Staat>, titel: String, beschrijving: String, is_een: String) -> Res<String> {
    let i = s.db().instellingen()?.als_hoofd();
    if !wikidata::is_item(&is_een) {
        return Err("Kies eerst wat voor onderwerp dit is, bijvoorbeeld mens of gemeente.".into());
    }
    if i.proefmodus {
        return Ok("Proefmodus: er is geen item gemaakt.".into());
    }
    let wiki = Wiki::nieuw(&i.api_url, &i.gebruiker)?;
    if wiki.revisies(std::slice::from_ref(&titel)).await?.is_empty() {
        return Err(format!("De pagina {titel} bestaat niet."));
    }
    if wiki.wikidata_ids(std::slice::from_ref(&titel)).await?.contains_key(&titel) {
        return Err("Dit artikel is intussen al gekoppeld.".into());
    }
    lees(&i, &is_een, "info").await?;
    // De toevoeging tussen haakjes hoort in de titel, niet in het label.
    let label = titel.split(" (").next().unwrap_or(&titel);
    let site = i.site();
    let mut d = json!({"labels": {"nl": {"language": "nl", "value": label}}, "sitelinks": {site.as_str(): {"site": site, "title": titel}}, "claims": [uitspraak("P31", &entiteit(&is_een), None, None)]});
    if !beschrijving.trim().is_empty() {
        d["descriptions"] = json!({"nl": {"language": "nl", "value": beschrijving.trim()}});
    }
    let _slot = s.opslaan.lock().await;
    let v = opslaan(&s, &i, &[("action", "wbeditentity"), ("new", "item"), ("data", &d.to_string()), ("summary", "via WikiManitas")]).await?;
    let id = v["entity"]["id"].as_str().unwrap_or("").to_string();
    // Zonder nummer in het logboek: een nieuw item kun je niet terugdraaien, alleen laten verwijderen.
    log(&s, &id, &format!("nieuw item voor {titel}"), None)?;
    Ok(format!("{id}: nieuw item gemaakt voor {titel}."))
}

/// Maakt een eigen bewerking op Wikidata ongedaan.
#[tauri::command]
pub async fn wd_terug(s: State<'_, Staat>, id: i64) -> Res<String> {
    let i = s.db().instellingen()?.als_hoofd();
    if i.proefmodus {
        return Err("Zet eerst de proefmodus uit om een bewerking terug te draaien.".into());
    }
    let (q, rev): (String, Option<i64>) = s.db().0.query_row("SELECT titel,rev FROM plaatsing WHERE id=?1 AND vertaling=-1 AND terug=0", [id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|_| "Deze bewerking was al teruggedraaid.")?;
    let rev = rev.ok_or("Deze bewerking kun je hier niet terugdraaien. Doe het op Wikidata zelf.")?;
    let _slot = s.opslaan.lock().await;
    let r = opslaan(&s, &i, &[("action", "edit"), ("title", &q), ("undo", &rev.to_string()), ("nocreate", "1"), ("summary", "Reverted own edit, via WikiManitas")]).await;
    match r {
        Ok(v) if v["edit"]["result"] == "Success" => {}
        Ok(_) => return Err("Wikidata bevestigde het terugdraaien niet. Kijk de geschiedenis van het item na.".into()),
        Err(e) => return Err(format!("{q}: terugdraaien lukt niet, misschien door latere bewerkingen. {e}")),
    }
    s.db().0.execute("UPDATE plaatsing SET terug=1 WHERE id=?1", [id]).map_err(|e| e.to_string())?;
    Ok(format!("{q}: teruggedraaid."))
}

// ---------------------------------------------------------------- waarden lezen en bouwen

const MAANDEN: [&str; 12] = ["januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus", "september", "oktober", "november", "december"];
/// Eerste datum in een tekst: jaar, maand en dag; nul is onbekend.
fn datum(s: &str) -> Option<(i32, u32, u32)> {
    static ISO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(\d{4})-(\d{2})-(\d{2})\b").unwrap());
    static VOL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:\b(\d{1,2})\s+)?\b(januari|februari|maart|april|mei|juni|juli|augustus|september|oktober|november|december)\s+(\d{3,4})\b").unwrap());
    static JAAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(\d{4})\b").unwrap());
    let g = |c: &regex::Captures, n: usize| c.get(n).and_then(|x| x.as_str().parse::<u32>().ok()).unwrap_or(0);
    let d = if let Some(c) = ISO.captures(s) { (g(&c, 1) as i32, g(&c, 2), g(&c, 3)) }
        else if let Some(c) = VOL.captures(s) { (g(&c, 3) as i32, MAANDEN.iter().position(|m| *m == c[2].to_lowercase())? as u32 + 1, g(&c, 1)) }
        else { (g(&JAAR.captures(s)?, 1) as i32, 0, 0) };
    chrono::NaiveDate::from_ymd_opt(d.0, d.1.max(1), d.2.max(1)).map(|_| d)
}
fn tijdwaarde(s: &str) -> Res<Value> {
    let (j, m, d) = datum(s).ok_or("Deze datum is onleesbaar. Schrijf bijvoorbeeld 3 mei 1950, mei 1950 of 1950.")?;
    // Voor 1583 is niet zeker welke kalender bedoeld is.
    if j < 1583 {
        return Err("Datums van voor 1583 voeg je beter op Wikidata zelf toe, met de juiste kalender.".into());
    }
    let p = if d > 0 { 11 } else if m > 0 { 10 } else { 9 };
    Ok(json!({"type": "time", "value": {"time": format!("+{j:04}-{m:02}-{d:02}T00:00:00Z"), "timezone": 0, "before": 0, "after": 0, "precision": p, "calendarmodel": "http://www.wikidata.org/entity/Q1985727"}}))
}
/// Nederlands getal: 265.086 is een geheel getal, 12,5 heeft een decimaal. Bij twijfel een fout.
fn getal(s: &str) -> Res<String> {
    static R: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(-?)(\d{1,3}(?:[. \u{a0}]\d{3})+|\d+)(?:,(\d+))?$").unwrap());
    let c = R.captures(s.trim()).ok_or("Dit getal is onleesbaar. Schrijf bijvoorbeeld 265.086 of 12,5.")?;
    let heel: String = c[2].chars().filter(char::is_ascii_digit).collect();
    Ok(format!("{}{heel}{}", if &c[1] == "-" { "-" } else { "+" }, c.get(3).map_or(String::new(), |d| format!(".{}", d.as_str()))))
}
fn entiteit(q: &str) -> Value {
    json!({"type": "wikibase-entityid", "value": {"entity-type": "item", "id": q}})
}
/// Eigenschappen met een getal zonder eenheid; bij andere zou een ontbrekende eenheid een fout zijn.
const ZONDER_EENHEID: &[&str] = &["P1082", "P1083", "P1092", "P1098", "P1101", "P1103", "P1104", "P1113", "P1114", "P1120", "P1128", "P1132", "P1174", "P1350", "P1351", "P1436", "P1538", "P2124", "P2196"];
const EENHEID: &[(&str, &str, &str)] = &[("P2046", "Q712226", "km²"), ("P2044", "Q11573", "m"), ("P2048", "Q11573", "m")];
/// Afbeeldingen, een indeling, een eigen site en identificatienummers wijzen zichzelf aan en vragen geen aparte bron.
fn zonder_bron(p: &str, datatype: &str) -> bool {
    datatype == "external-id" || datatype == "commonsMedia" || ["P31", "P856", "P373"].contains(&p)
}

fn bouw_waarde(p: &str, datatype: &str, s: &str) -> Res<Value> {
    let s = s.trim();
    if s.is_empty() {
        return Err("Vul eerst een waarde in.".into());
    }
    match datatype {
        "wikibase-item" if wikidata::is_item(s) => Ok(entiteit(s)),
        "wikibase-item" => Err("Kies een item uit de lijst.".into()),
        "time" => tijdwaarde(s),
        "quantity" => {
            let eenheid = if ZONDER_EENHEID.contains(&p) { "1".to_string() } else {
                EENHEID.iter().find(|e| e.0 == p).map(|e| format!("http://www.wikidata.org/entity/{}", e.1)).ok_or("Bij deze eigenschap hoort een eenheid. Voeg ze op Wikidata zelf toe.")?
            };
            Ok(json!({"type": "quantity", "value": {"amount": getal(s)?, "unit": eenheid}}))
        }
        "url" if url::Url::parse(s).is_ok_and(|u| matches!(u.scheme(), "http" | "https")) => Ok(json!({"type": "string", "value": s})),
        "url" => Err("Dit is geen webadres.".into()),
        "commonsMedia" => Ok(json!({"type": "string", "value": s.split_once(':').filter(|x| ["bestand", "file", "afbeelding", "image"].contains(&x.0.trim().to_lowercase().as_str())).map_or(s, |x| x.1).trim().replace('_', " ")})),
        "string" | "external-id" => Ok(json!({"type": "string", "value": s})),
        "monolingualtext" => Ok(json!({"type": "monolingualtext", "value": {"text": s, "language": "nl"}})),
        _ => Err("Dit soort waarde kan de app niet toevoegen. Doe het op Wikidata zelf.".into()),
    }
}
fn snak(p: &str, w: &Value) -> Value {
    json!({"snaktype": "value", "property": p, "datavalue": w})
}
/// Uitspraak met optioneel een datum en een bron (adres en titel).
fn uitspraak(p: &str, w: &Value, wanneer: Option<&Value>, bron: Option<(&str, &str)>) -> Value {
    let mut c = json!({"mainsnak": snak(p, w), "type": "statement", "rank": "normal"});
    if let Some(d) = wanneer {
        c["qualifiers"] = json!({"P585": [snak("P585", d)]});
    }
    if let Some((url, titel)) = bron {
        let mut s = json!({"P854": [snak("P854", &json!({"type": "string", "value": url}))]});
        if !titel.trim().is_empty() {
            // De taal van de bron is niet bekend; "und" zegt dat eerlijk.
            s["P1476"] = json!([snak("P1476", &json!({"type": "monolingualtext", "value": {"text": titel.trim().chars().take(250).collect::<String>(), "language": "und"}}))]);
        }
        c["references"] = json!([{"snaks": s}]);
    }
    c
}

#[derive(Serialize)]
pub struct Eigenschap {
    p: String,
    naam: String,
    datatype: String,
    /// Eenheid die de app erbij zet, of leeg.
    eenheid: String,
    bron_nodig: bool,
}
async fn eigenschap(i: &Instellingen, p: &str) -> Res<Eigenschap> {
    if !(p.len() > 1 && p.starts_with('P') && p[1..].bytes().all(|b| b.is_ascii_digit())) {
        return Err("Kies eerst een eigenschap.".into());
    }
    let e = lees(i, p, "labels|datatype").await?;
    let datatype = e["datatype"].as_str().unwrap_or("").to_string();
    let naam = Some(wikidata::tekst(&e, "labels", "nl")).filter(|n| !n.is_empty()).unwrap_or_else(|| wikidata::tekst(&e, "labels", "en"));
    Ok(Eigenschap { naam, eenheid: EENHEID.iter().find(|e| e.0 == p).map_or("", |e| e.2).into(), bron_nodig: !zonder_bron(p, &datatype), p: p.into(), datatype })
}
#[tauri::command]
pub async fn wd_eigenschap(s: State<'_, Staat>, p: String) -> Res<Eigenschap> {
    let i = s.db().instellingen()?;
    eigenschap(&i, &p).await
}

const AL_EEN: &str = "Er staat al een andere waarde: ";
/// Voegt één uitspraak toe, met bron. Bestaande uitspraken blijven staan.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn wd_toevoegen(s: State<'_, Staat>, id: String, p: String, waarde: String, wanneer: String, bron_url: String, bron_titel: String, ook: bool, voorrang: bool) -> Res<String> {
    let i = s.db().instellingen()?.als_hoofd();
    if !wikidata::is_item(&id) {
        return Err("Kies eerst een item.".into());
    }
    let e = eigenschap(&i, &p).await?;
    let w = bouw_waarde(&p, &e.datatype, &waarde)?;
    let punt = if wanneer.trim().is_empty() { None } else { Some(tijdwaarde(&wanneer)?) };
    let url = bron_url.trim();
    if url.is_empty() && e.bron_nodig {
        return Err("Geef een bron. Zonder bron kan niemand deze waarde nakijken.".into());
    }
    if !url.is_empty() {
        let u = url::Url::parse(url).ok().filter(|u| matches!(u.scheme(), "http" | "https")).ok_or("De bron is geen webadres.")?;
        let h = u.host_str().unwrap_or("").to_lowercase();
        if ["wikipedia.org", "wikidata.org"].iter().any(|x| h == *x || h.ends_with(&format!(".{x}"))) {
            return Err("Wikipedia en Wikidata zijn geen bron. Gebruik de bron die in het artikel staat.".into());
        }
    }
    if voorrang && punt.is_none() {
        return Err("Vul in vanaf wanneer de waarde geldt voor je ze voorrang geeft.".into());
    }
    let _slot = s.opslaan.lock().await;
    let item = lees(&i, &id, "info|claims").await?;
    let er: Vec<&Value> = item["claims"][&p].as_array().into_iter().flatten().filter(|c| c["rank"] != "deprecated" && c["mainsnak"]["snaktype"] == "value").collect();
    let (nieuw, dag) = (wikidata::ruw(&w), punt.as_ref().map(|d| wikidata::tijd_ruw(&d["value"])).unwrap_or_default());
    let dag_van = |c: &Value| c["qualifiers"]["P585"][0]["datavalue"].get("value").map(wikidata::tijd_ruw).unwrap_or_default();
    if er.iter().any(|c| zelfde(&nieuw, &wikidata::ruw(&c["mainsnak"]["datavalue"])) && (dag.is_empty() || dag_van(c) == dag)) {
        return Err("Deze waarde staat al op Wikidata.".into());
    }
    if !er.is_empty() && !ook {
        let ids: Vec<String> = er.iter().map(|c| wikidata::ruw(&c["mainsnak"]["datavalue"])).filter(|r| wikidata::is_item(r)).take(50).collect();
        let namen = if ids.is_empty() { HashMap::new() } else { wikidata::entiteiten(&wikidata::client(&i)?, &ids, "labels", "", "nl").await? };
        let toon: Vec<String> = er.iter().take(5).map(|c| { let r = wikidata::ruw(&c["mainsnak"]["datavalue"]); let n = namen.get(&r).map(|x| wikidata::tekst(x, "labels", "nl")).filter(|n| !n.is_empty()).unwrap_or(r); let d = dag_van(c); if d.is_empty() { n } else { format!("{n} ({d})") } }).collect();
        return Err(format!("{AL_EEN}{}. Voeg er alleen een bij als beide kloppen.", toon.join(", ")));
    }
    if i.proefmodus {
        return Ok(format!("Proefmodus: {id} is niet gewijzigd."));
    }
    let c = uitspraak(&p, &w, punt.as_ref(), (!url.is_empty()).then_some((url, bron_titel.as_str())));
    let claims = if voorrang { met_voorrang(c, &er) } else { vec![c] };
    bewerk(&s, &i, &id, item["lastrevid"].as_i64().unwrap_or(0), &json!({"claims": claims}), &format!("{} ({p}): {waarde}", e.naam), "via WikiManitas").await?;
    if !voorrang && er.iter().any(|c| c["rank"] == "preferred") {
        return Ok(format!("{id}: opgeslagen op Wikidata. Een andere waarde heeft daar nog voorrang; pas de rang aan op Wikidata zelf als de nieuwe geldt."));
    }
    Ok(format!("{id}: opgeslagen op Wikidata."))
}
/// De nieuwe waarde krijgt voorrang; wat die had, wordt weer gewoon. De oude waarden zelf, met hun bronnen, blijven staan.
fn met_voorrang(mut c: Value, er: &[&Value]) -> Vec<Value> {
    c["rank"] = json!("preferred");
    er.iter().filter(|x| x["rank"] == "preferred").map(|x| { let mut x = (*x).clone(); x["rank"] = json!("normal"); x }).chain([c]).collect()
}
fn zelfde(a: &str, b: &str) -> bool {
    a == b || matches!((a.parse::<f64>(), b.parse::<f64>()), (Ok(x), Ok(y)) if x == y && a.len() < 16)
}

// ---------------------------------------------------------------- infobox vergelijken

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Bronadres {
    pub url: String,
    pub titel: String,
}
#[derive(Serialize)]
pub struct Rij {
    param: String,
    label: String,
    p: String,
    naam: String,
    datatype: String,
    /// Leesbare waarde uit het artikel.
    artikel: String,
    /// Item van de eerste link, als de eigenschap een item vraagt.
    q: String,
    bronnen: Vec<Bronadres>,
    waarden: Vec<Waarde>,
    keuze: Vec<usize>,
    /// gelijk, anders, alleen_artikel, alleen_wikidata of onleesbaar
    stand: String,
}
#[derive(Serialize)]
pub struct Vergelijking {
    id: String,
    /// Plaats van de infobox in de tekst, in UTF-16. Beide nul: geen infobox.
    begin: usize,
    eind: usize,
    sjabloon: String,
    rijen: Vec<Rij>,
    bronnen: Vec<Bronadres>,
}

/// Webbronnen uit voetnoten, zonder dubbels.
pub fn bronnen(t: &str) -> Vec<Bronadres> {
    static REF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<ref\b[^>/]*>(.*?)</ref\s*>").unwrap());
    static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\[?(https?://[^\s\]|<>"{}]+)(?: ([^\]\n]+)\])?"#).unwrap());
    let mut gezien = BTreeSet::new();
    REF.captures_iter(t).filter_map(|c| {
        let r = c.get(1)?.as_str();
        let s = sjablonen::alle(r).into_iter().next();
        let veld = |namen: &[&str]| s.as_ref().and_then(|s| s.params.iter().find(|p| namen.contains(&p.naam.to_lowercase().as_str()))).map(|p| r[p.na_is.unwrap_or(p.begin)..p.eind].trim().to_string()).unwrap_or_default();
        let (url, titel) = match veld(&["url"]) {
            u if u.starts_with("http") => (u, veld(&["titel", "title"])),
            _ => { let l = LINK.captures(r)?; (l[1].to_string(), l.get(2).map_or(String::new(), |x| x.as_str().into())) }
        };
        (!url.contains(".wikipedia.org") && gezien.insert(url.clone())).then(|| Bronadres { url, titel: leesbaar(&titel) })
    }).take(60).collect()
}
/// Wikitekst als gewone tekst: zonder voetnoten, sjablonen en opmaak.
fn leesbaar(t: &str) -> String {
    static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[(?:[^\]|]*\|)?([^\]|]*)\]\]").unwrap());
    static BR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<br\s*/?>").unwrap());
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
    let m = scan::masker(t);
    let s: String = t.char_indices().filter(|(i, _)| !m[*i]).map(|x| x.1).collect();
    let s = LINK.replace_all(&BR.replace_all(&s, ", "), "$1").replace("'''", "").replace("''", "").replace("&nbsp;", " ").replace('\u{a0}', " ");
    TAG.replace_all(&s, "").split_whitespace().collect::<Vec<_>>().join(" ").trim_matches([',', ' ']).into()
}
fn eerste_getal(s: &str) -> Option<f64> {
    static R: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"-?\d{1,3}(?:[. ]\d{3})+(?:,\d+)?|-?\d+(?:,\d+)?").unwrap());
    getal(R.find(s)?.as_str()).ok()?.parse().ok()
}
/// Komt de waarde uit de infobox overeen met wat Wikidata nu als geldig heeft?
fn komt_overeen(datatype: &str, wiki: &str, w: &[&Waarde]) -> bool {
    let kaal = leesbaar(wiki);
    let (laag, doelen) = (kaal.to_lowercase(), vertaal::linkdoelen(wiki));
    let bestand = |s: &str| s.rsplit(':').next().unwrap_or(s).trim().replace('_', " ").to_lowercase();
    let adres = |s: &str| s.trim().to_lowercase().trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.").trim_end_matches('/').to_string();
    match datatype {
        "time" => datum(&kaal).is_some_and(|(j, m, d)| w.iter().any(|x| {
            // Vergelijken tot op de grofste van de twee: 1950 past bij 3 mei 1950.
            let r: Vec<u32> = x.ruw.split('-').filter_map(|y| y.parse().ok()).collect();
            r.first() == Some(&(j as u32)) && r.get(1).is_none_or(|y| m == 0 || *y == m) && r.get(2).is_none_or(|y| d == 0 || *y == d)
        })),
        "quantity" => eerste_getal(&kaal).is_some_and(|g| w.iter().any(|x| x.ruw.parse::<f64>().is_ok_and(|y| (y - g).abs() < 1e-9 * y.abs().max(1.0)))),
        // Alle geldende items moeten genoemd zijn.
        "wikibase-item" => w.iter().all(|x| {
            let doel = x.wiki.trim_start_matches("[[").split(['|', ']']).next().unwrap_or("");
            (x.wiki.starts_with("[[") && doelen.contains(doel)) || (!x.tekst.is_empty() && !wikidata::is_item(&x.tekst) && laag.contains(&x.tekst.to_lowercase()))
        }),
        "commonsMedia" => w.iter().any(|x| bestand(wiki.trim_matches(['[', ']']).split('|').next().unwrap_or("")) == bestand(&x.ruw)),
        "url" => { let l = wiki.to_lowercase(); w.iter().any(|x| l.contains(&adres(&x.ruw))) }
        _ => w.iter().any(|x| laag.contains(&x.ruw.to_lowercase())),
    }
}

/// Zet elk herkend veld van de infobox naast het item. Leest alleen.
#[tauri::command]
pub async fn wd_vergelijk(s: State<'_, Staat>, titel: String, id: String, tekst: String) -> Res<Vergelijking> {
    let i = s.db().instellingen()?;
    let w = Wiki::nieuw(&i.api_url, &i.gebruiker)?;
    let id = if wikidata::is_item(&id) { id } else { w.wikidata_ids(std::slice::from_ref(&titel)).await?.remove(&titel).ok_or("Dit artikel is nog niet gekoppeld aan Wikidata.")? };
    let alle = sjablonen::alle(&tekst);
    // Een infobox draagt niet altijd die naam; dan telt het eerste sjabloon met minstens drie herkende velden.
    let bekend = |s: &sjablonen::Sjabloon| s.params.iter().filter(|p| !sjabloonhulp::eigenschap(&p.naam).is_empty()).count();
    let Some(sj) = alle.iter().find(|s| s.naam.to_lowercase().contains("infobox")).or_else(|| alle.iter().find(|s| !s.naam.starts_with("Citeer") && bekend(s) >= 3)) else {
        return Ok(Vergelijking { id, begin: 0, eind: 0, sjabloon: String::new(), rijen: vec![], bronnen: bronnen(&tekst) });
    };
    let c = wikidata::client(&i)?;
    let item = wikidata::haal_item(&c, &id, &i.site(), "nl").await?;
    // Velden uit het artikel, aangevuld met velden die het sjabloon kent maar die hier ontbreken.
    let mut velden: Vec<(String, String, String)> = sj.params.iter().filter_map(|p| Some((p.naam.clone(), p.naam.clone(), tekst[p.na_is?..p.eind].trim().to_string()))).collect();
    if let Ok(info) = sjabloonhulp::haal(&i, &sj.naam).await {
        for v in &info.velden {
            if let Some(x) = velden.iter_mut().find(|x| x.0 == v.naam || v.aliassen.contains(&x.0)) {
                if !v.label.is_empty() { x.1 = v.label.clone(); }
            } else if info.gedocumenteerd && !v.verouderd {
                velden.push((v.naam.clone(), if v.label.is_empty() { v.naam.clone() } else { v.label.clone() }, String::new()));
            }
        }
    }
    let mut rij: Vec<(String, String, String, &'static str)> = vec![];
    for (n, l, v) in velden {
        let ps = sjabloonhulp::eigenschap(&n);
        // Kent het veld meerdere eigenschappen, neem dan die van het item.
        let Some(p) = ps.iter().find(|p| item.uitspraken.iter().any(|u| u.p == **p)).or(if v.is_empty() { None } else { ps.first() }) else { continue };
        if *p != "P625" { rij.push((n, l, v, p)); }
    }
    let ps: Vec<String> = rij.iter().map(|r| r.3.to_string()).collect::<BTreeSet<_>>().into_iter().collect();
    let eig = if ps.is_empty() { HashMap::new() } else { wikidata::entiteiten(&c, &ps, "labels|datatype", "", "nl").await? };
    let datatype = |p: &str| eig.get(p).and_then(|e| e["datatype"].as_str()).unwrap_or("").to_string();
    let doelen: Vec<String> = rij.iter().filter(|r| datatype(r.3) == "wikibase-item").filter_map(|r| eerste_link(&r.2)).collect::<BTreeSet<_>>().into_iter().take(50).collect();
    let qs = if doelen.is_empty() { HashMap::new() } else { w.wikidata_ids(&doelen).await? };
    let rijen = rij.into_iter().map(|(param, label, v, p)| {
        let u = item.uitspraken.iter().find(|u| u.p == p);
        let (waarden, keuze) = u.map_or((vec![], vec![]), |u| (u.waarden.clone(), u.keuze.clone()));
        let nu: Vec<&Waarde> = if keuze.is_empty() { waarden.iter().collect() } else { keuze.iter().filter_map(|k| waarden.get(*k)).collect() };
        let (dt, kaal) = (datatype(p), leesbaar(&v));
        let stand = if v.is_empty() { "alleen_wikidata" } else if nu.is_empty() { if kaal.is_empty() { "onleesbaar" } else { "alleen_artikel" } }
            else if komt_overeen(&dt, &v, &nu) { "gelijk" } else if kaal.is_empty() { "onleesbaar" } else { "anders" };
        Rij { q: eerste_link(&v).and_then(|l| qs.get(&l).cloned()).unwrap_or_default(), bronnen: bronnen(&v), artikel: if kaal.is_empty() { v } else { kaal }, naam: eig.get(p).map(|e| wikidata::tekst(e, "labels", "nl")).filter(|n| !n.is_empty()).unwrap_or(p.into()), param, label, p: p.into(), datatype: dt, waarden, keuze, stand: stand.into() }
    }).collect();
    let u16 = |b: usize| tekst[..b].encode_utf16().count();
    Ok(Vergelijking { id, begin: u16(sj.begin), eind: u16(sj.eind), sjabloon: sj.naam.clone(), rijen, bronnen: bronnen(&tekst) })
}
fn eerste_link(v: &str) -> Option<String> {
    static L: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[([^\]|#:]+)").unwrap());
    Some(L.captures(v)?[1].trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn getallen_en_datums() {
        for (a, b) in [("265.086", "+265086"), ("1 234 567", "+1234567"), ("12,5", "+12.5"), ("-3", "-3"), ("1.234", "+1234")] { assert_eq!(getal(a).unwrap(), b); }
        // Een punt als decimaalteken is dubbelzinnig: liever een fout dan een factor duizend.
        for a in ["12.5", "1,234,567", "ca. 5", "", "1.23.456"] { assert!(getal(a).is_err(), "{a}"); }
        assert_eq!((datum("Gent, 3 mei 1950"), datum("mei 1950"), datum("in 1950"), datum("2024-02-30"), datum("x")), (Some((1950, 5, 3)), Some((1950, 5, 0)), Some((1950, 0, 0)), None, None));
        let t = tijdwaarde("mei 1950").unwrap();
        assert_eq!((t["value"]["time"].as_str(), t["value"]["precision"].as_i64()), (Some("+1950-05-00T00:00:00Z"), Some(10)));
        assert!(tijdwaarde("3 mei 1302").is_err());
    }
    #[test]
    fn waarden_bouwen() {
        assert!(bouw_waarde("P19", "wikibase-item", "Gent").is_err() && bouw_waarde("P2067", "quantity", "5").is_err() && bouw_waarde("P625", "globe-coordinate", "1").is_err() && bouw_waarde("P856", "url", "javascript:x").is_err());
        assert!(bouw_waarde("P2046", "quantity", "156,2").unwrap()["value"]["unit"].as_str().unwrap().ends_with("Q712226"));
        assert_eq!(bouw_waarde("P18", "commonsMedia", "Bestand:Gent_1.jpg").unwrap()["value"], "Gent 1.jpg");
        let c = uitspraak("P1082", &bouw_waarde("P1082", "quantity", "265.086").unwrap(), Some(&tijdwaarde("2024").unwrap()), Some(("https://a.be", "Titel")));
        assert_eq!(c["mainsnak"]["datavalue"]["value"]["amount"], "+265086");
        assert_eq!(c["references"][0]["snaks"]["P854"][0]["datavalue"]["value"], "https://a.be");
        assert_eq!(c["qualifiers"]["P585"][0]["datavalue"]["value"]["precision"], 9);
    }
    #[test]
    fn vergelijken() {
        let w = |ruw: &str, tekst: &str, wiki: &str| Waarde { ruw: ruw.into(), tekst: tekst.into(), wiki: wiki.into(), ..Default::default() };
        let (d, g, q) = (w("1950-05-03", "", ""), w("265086", "", ""), w("Q1", "Gent", "[[Gent (stad)|Gent]]"));
        assert!(komt_overeen("time", "[[Gent]], [[3 mei]] [[1950]]", &[&d]) && komt_overeen("time", "1950", &[&d]) && !komt_overeen("time", "4 mei 1950", &[&d]) && !komt_overeen("time", "onbekend", &[&d]));
        assert!(komt_overeen("quantity", "265.086 (1 januari 2024)<ref>9</ref>", &[&g]) && !komt_overeen("quantity", "265.087", &[&g]));
        assert!(komt_overeen("wikibase-item", "[[Gent (stad)|De stad]]", &[&q]) && komt_overeen("wikibase-item", "gent", &[&q]) && !komt_overeen("wikibase-item", "[[Brugge]]", &[&q]));
        assert!(!komt_overeen("wikibase-item", "[[Gent]]", &[&q, &w("Q2", "Brugge", "Brugge")]), "een van twee is niet genoeg");
        assert!(komt_overeen("commonsMedia", "[[Bestand:A_b.jpg|200px]]", &[&w("A b.jpg", "", "")]) && komt_overeen("url", "[https://www.gent.be/ site]", &[&w("http://gent.be", "", "")]));
    }
    #[test]
    fn bronnen_uit_voetnoten() {
        let b = bronnen("a<ref>{{Citeer web |url=https://a.be |titel=Een ''A''}}</ref><ref name=\"x\">[https://b.be/1 B een]</ref><ref name=\"x\" /><ref>https://c.be</ref><ref>Boek</ref><ref>[https://nl.wikipedia.org/wiki/X x]</ref><ref>{{Citeer web|url=https://a.be}}</ref>");
        assert_eq!(b.iter().map(|b| format!("{}={}", b.url, b.titel)).collect::<Vec<_>>(), ["https://a.be=Een A", "https://b.be/1=B een", "https://c.be="]);
    }
    #[test]
    fn voorrang() {
        let (a, b) = (json!({"id": "Q1$a", "rank": "preferred", "references": [1]}), json!({"id": "Q1$b", "rank": "normal"}));
        let r = met_voorrang(json!({"rank": "normal", "x": 1}), &[&a, &b]);
        assert_eq!(r, [json!({"id": "Q1$a", "rank": "normal", "references": [1]}), json!({"rank": "preferred", "x": 1})]);
    }
    #[test]
    fn dezelfde_waarde() {
        assert!(zelfde("+5".trim_start_matches('+'), "5.0") && zelfde("Q1", "Q1") && !zelfde("Q1", "Q2") && !zelfde("5", "6"));
    }
}
