//! Kleine MediaWiki-client: lezen, zinnen dateren en één goedgekeurde wijziging opslaan.
use crate::scan::normaal;
use reqwest::Client;
use serde_json::Value;
use std::collections::{HashSet, VecDeque};
use std::time::Duration;

pub type Res<T> = Result<T, String>;

pub struct Pagina {
    pub id: i64,
    pub revisie: i64,
    pub titel: String,
    pub tekst: String,
    pub tijd: String,
    pub auteur: String,
}

pub struct Bronartikel {
    pub pagina: Pagina,
    pub nederlands: String,
    pub wikidata: String,
}

pub const SESSIE_VERLOPEN: &str = "Je bent niet meer aangemeld bij Wikipedia.";

fn pagina(p: &Value) -> Option<Pagina> {
    let r = &p["revisions"][0];
    Some(Pagina { id: p["pageid"].as_i64()?, revisie: r["revid"].as_i64()?, titel: p["title"].as_str()?.into(), tekst: r["slots"]["main"]["content"].as_str()?.into(),
        tijd: r["timestamp"].as_str().unwrap_or("").into(), auteur: r["user"].as_str().unwrap_or("").into() })
}

fn voortzetting(v: &Value) -> Vec<(String, String)> {
    v["continue"].as_object().map(|o| o.iter().map(|(k, w)| (k.clone(), w.as_str().map_or_else(|| w.to_string(), String::from))).collect()).unwrap_or_default()
}

pub struct Wiki {
    http: Client,
    api: String,
}

#[derive(Debug, PartialEq)]
pub enum Opslag {
    Gelukt(i64),
    /// Het artikel is intussen veranderd; er is niets opgeslagen.
    Conflict(String),
}

impl Wiki {
    pub fn nieuw(api: &str, gebruiker: &str) -> Res<Self> {
        let contact = gebruiker.split('@').next().unwrap_or("").trim();
        let ua = format!("WikiManitas/{} (User:{})", env!("CARGO_PKG_VERSION"), if contact.is_empty() { "onbekend" } else { contact });
        let http = Client::builder()
            .user_agent(ua.chars().map(|c| if c.is_ascii() && !c.is_control() { c } else { '?' }).collect::<String>())
            .cookie_store(true)
            .timeout(Duration::from_secs(60))
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self { http, api: api.into() })
    }

    async fn vraag(&self, params: &[(&str, &str)], post: bool) -> Res<Value> {
        let mut p: Vec<(&str, &str)> = vec![("format", "json"), ("formatversion", "2"), ("maxlag", "5")];
        p.extend_from_slice(params);
        for poging in 0..5u64 {
            let r = if post { self.http.post(&self.api).form(&p) } else { self.http.get(&self.api).query(&p) };
            let r = r.send().await.map_err(|e| format!("Wikipedia is niet bereikbaar: {}", e.without_url()))?;
            let wacht = r.headers().get("retry-after").and_then(|h| h.to_str().ok()?.parse().ok()).unwrap_or(2 + poging * 3).min(60);
            let status = r.status();
            // Een POST met serverfout herhalen we niet: hij kan toch verwerkt zijn.
            if status.as_u16() == 429 || (status.is_server_error() && !post) {
                tokio::time::sleep(Duration::from_secs(wacht)).await;
                continue;
            }
            if !status.is_success() {
                return Err(format!("Wikipedia gaf HTTP {status}"));
            }
            let v: Value = r.json().await.map_err(|_| "Onleesbaar antwoord van Wikipedia".to_string())?;
            if v["error"]["code"] == "maxlag" {
                tokio::time::sleep(Duration::from_secs(wacht)).await;
                continue;
            }
            return Ok(v);
        }
        Err("Wikipedia is overbelast; probeer het later opnieuw".into())
    }

    async fn lees(&self, params: &[(&str, &str)]) -> Res<Value> {
        let v = self.vraag(params, false).await?;
        match v.get("error") {
            Some(e) => Err(format!("Wikipedia: {}", e["info"].as_str().unwrap_or("onbekende fout"))),
            None => Ok(v),
        }
    }

    /// Leesvraag voor andere onderdelen; POST, want de lijsten kunnen lang zijn.
    pub async fn opvragen(&self, params: &[(&str, &str)]) -> Res<Value> {
        let v = self.vraag(params, true).await?;
        match v.get("error") {
            Some(e) => Err(format!("Wikimedia: {}", e["info"].as_str().unwrap_or("onbekende fout"))),
            None => Ok(v),
        }
    }

    /// Schrijfvraag met token. Vereist dat `aanmelden` gelukt is.
    pub async fn met_token(&self, params: &[(&str, &str)]) -> Res<Value> {
        let token = self.token("csrf").await?;
        let mut q = params.to_vec();
        q.extend([("assert", "user"), ("token", token.as_str())]);
        let v = self.vraag(&q, true).await?;
        match v.get("error") {
            None => Ok(v),
            Some(e) if e["code"] == "assertuserfailed" => Err(SESSIE_VERLOPEN.into()),
            Some(e) => Err(format!("Niet opgeslagen: {}", e["info"].as_str().unwrap_or("onbekende fout"))),
        }
    }

    pub async fn sparql(&self, adres: &str, vraag: &str) -> Res<Value> {
        let r = self.http.post(adres).header("accept", "application/sparql-results+json").form(&[("query", vraag)]).send().await.map_err(|_| "De zoekdienst van Wikidata is niet bereikbaar.".to_string())?;
        match r.status().as_u16() {
            200..=299 => r.json().await.map_err(|_| "Onleesbaar antwoord van de zoekdienst van Wikidata.".into()),
            400 => Err("Wikidata begrijpt deze zoekvraag niet. Kijk de SPARQL na.".into()),
            429 => Err("De zoekdienst van Wikidata vraagt om even te wachten.".into()),
            403 | 404 | 410 => Err("De zoekdienst van Wikidata weigert de vraag. Controleer het adres bij Instellingen; Wikidata verhuist die dienst in 2027.".into()),
            _ => Err("De zoekvraag duurde te lang of mislukte. Maak ze strenger of verlaag het maximum.".into()),
        }
    }

    /// Laatste resultaat van een zoekopdracht op Quarry.
    pub async fn quarry(&self, nr: u64) -> Res<Value> {
        let basis = if cfg!(debug_assertions) { std::env::var("WIKIMANITAS_QUARRY").ok() } else { None }.unwrap_or("https://quarry.wmcloud.org".into());
        let r = self.http.get(format!("{basis}/query/{nr}/result/latest/0/json")).send().await.map_err(|_| "Quarry is niet bereikbaar.".to_string())?;
        if !r.status().is_success() {
            return Err("Quarry heeft geen resultaat voor deze zoekopdracht. Voer ze daar eerst uit.".into());
        }
        r.json().await.map_err(|_| "Onleesbaar antwoord van Quarry.".into())
    }

    /// Q-nummer per titel, ook via doorverwijzingen.
    pub async fn wikidata_ids(&self, titels: &[String]) -> Res<std::collections::HashMap<String, String>> {
        let mut uit = std::collections::HashMap::new();
        for deel in titels.chunks(50) {
            let v = self.opvragen(&[("action", "query"), ("prop", "pageprops"), ("ppprop", "wikibase_item"), ("redirects", "1"), ("titles", &deel.join("|"))]).await?;
            let mut naar: std::collections::HashMap<String, String> = Default::default();
            for k in ["normalized", "redirects"] {
                naar.extend(v["query"][k].as_array().into_iter().flatten().filter_map(|n| Some((n["from"].as_str()?.to_string(), n["to"].as_str()?.to_string()))));
            }
            let per: std::collections::HashMap<&str, &str> = v["query"]["pages"].as_array().into_iter().flatten().filter_map(|p| Some((p["title"].as_str()?, p["pageprops"]["wikibase_item"].as_str()?))).collect();
            for t in deel {
                let mut n = t;
                for _ in 0..3 {
                    match naar.get(n) { Some(x) => n = x, None => break }
                }
                if let Some(q) = per.get(n.as_str()) {
                    uit.insert(t.clone(), q.to_string());
                }
            }
        }
        Ok(uit)
    }

    /// Wikitekst van een sjabloon, met doorverwijzingen gevolgd.
    pub async fn sjablooncode(&self, titel: &str) -> Res<Option<String>> {
        let v = self.opvragen(&[("action", "query"), ("prop", "revisions"), ("titles", titel), ("redirects", "1"), ("rvprop", "content"), ("rvslots", "main")]).await?;
        Ok(v["query"]["pages"][0]["revisions"][0]["slots"]["main"]["content"].as_str().map(String::from))
    }

    /// Taal en naamruimten van een wiki. Mislukt als er geen MediaWiki antwoordt.
    pub async fn wikigegevens(&self) -> Res<crate::db::WikiKeuze> {
        let v = self.opvragen(&[("action", "query"), ("meta", "siteinfo"), ("siprop", "general|namespaces|namespacealiases")]).await?;
        let q = &v["query"];
        let taal = q["general"]["lang"].as_str().ok_or("Onleesbaar antwoord van Wikipedia")?.to_string();
        let namen = |n: i64| {
            let r = &q["namespaces"][n.to_string().as_str()];
            let mut u: Vec<String> = [&r["name"], &r["canonical"]].into_iter().filter_map(|x| x.as_str()).map(String::from).collect();
            u.extend(q["namespacealiases"].as_array().into_iter().flatten().filter(|a| a["id"] == n).filter_map(|a| a["alias"].as_str()).map(String::from));
            u.dedup();
            u
        };
        Ok(crate::db::WikiKeuze { taal, cat: namen(14), bestand: namen(6), ..Default::default() })
    }

    /// De samenvatting die deze wiki zelf voorstelt bij ongedaan maken, in haar eigen taal.
    pub async fn ongedaan(&self, rev: i64, gebruiker: &str) -> Res<Option<String>> {
        let args = format!("{rev}|{gebruiker}");
        let v = self.opvragen(&[("action", "query"), ("meta", "allmessages"), ("ammessages", "undo-summary"), ("amargs", &args), ("amlang", "content")]).await;
        // Niet elke versie kent "content"; zonder amlang geldt de inhoudstaal voor wie niet aangemeld is.
        let v = match v { Ok(v) if v["query"]["allmessages"][0]["content"].is_string() => v, _ => self.opvragen(&[("action", "query"), ("meta", "allmessages"), ("ammessages", "undo-summary"), ("amargs", &args)]).await? };
        Ok(v["query"]["allmessages"][0]["content"].as_str().filter(|s| !s.trim().is_empty()).map(String::from))
    }

    /// Categorieën tot en met `diepte`, zonder dubbels of lussen.
    pub async fn categorieen(&self, start: &str, diepte: u32, max: usize) -> Res<Vec<String>> {
        let start = if start.starts_with("Category:") { start.to_string() } else { format!("Categorie:{}", start.trim().trim_start_matches("Categorie:")) };
        let v = self.lees(&[("action", "query"), ("prop", "categoryinfo"), ("titles", &start)]).await?;
        let p = &v["query"]["pages"][0];
        if p["categoryinfo"]["size"].as_i64().unwrap_or(0) == 0 {
            return Err(format!("{start} bestaat niet of is leeg. Pas de naam aan bij Instellingen."));
        }
        let start = p["title"].as_str().unwrap_or(&start).to_string();
        let mut gezien = HashSet::from([start.clone()]);
        let mut rij = VecDeque::from([(start, 0)]);
        let mut uit = vec![];
        while let Some((cat, d)) = rij.pop_front() {
            uit.push(cat.clone());
            if uit.len() >= max {
                break;
            }
            if d >= diepte {
                continue;
            }
            let mut verder = String::new();
            loop {
                let mut q = vec![("action", "query"), ("list", "categorymembers"), ("cmtype", "subcat"), ("cmlimit", "500"), ("cmtitle", cat.as_str())];
                if !verder.is_empty() {
                    q.push(("cmcontinue", &verder));
                }
                let v = self.lees(&q).await?;
                for s in v["query"]["categorymembers"].as_array().into_iter().flatten() {
                    if let Some(t) = s["title"].as_str() {
                        if gezien.insert(t.into()) {
                            rij.push_back((t.into(), d + 1));
                        }
                    }
                }
                match v["continue"]["cmcontinue"].as_str() {
                    Some(c) => verder = c.into(),
                    None => break,
                }
            }
        }
        Ok(uit)
    }

    /// Eén portie artikelen uit een categorie; `verder` bevat de voortzetting.
    pub async fn artikelen(&self, cat: &str, verder: &mut Vec<(String, String)>) -> Res<Vec<Pagina>> {
        let mut q = vec![
            ("action", "query"), ("generator", "categorymembers"), ("gcmtitle", cat), ("gcmnamespace", "0"), ("gcmlimit", "50"),
            ("prop", "revisions"), ("rvprop", "ids|content"), ("rvslots", "main"),
        ];
        q.extend(verder.iter().map(|(a, b)| (a.as_str(), b.as_str())));
        let v = self.lees(&q).await?;
        *verder = voortzetting(&v);
        Ok(v["query"]["pages"].as_array().into_iter().flatten().filter_map(pagina).collect())
    }

    /// Titels uit een AWB-achtige bron: `soort` bepaalt wat `waarde` betekent.
    pub async fn lijst(&self, soort: &str, waarde: &str, ruimten: &str, max: usize, diepte: u32, stop: impl Fn() -> bool) -> Res<Vec<String>> {
        let w = waarde.trim();
        if w.is_empty() && !matches!(soort, "nieuw" | "recent" | "volglijst") {
            return Err("Vul eerst een waarde in.".into());
        }
        let bronnen = if soort == "categorie" { self.categorieen(w, diepte, 2000).await? } else { vec![w.to_string()] };
        let sjabloon = if w.contains(':') { w.to_string() } else { format!("Sjabloon:{w}") };
        let kaal = w.split_once("://").map_or(w, |x| x.1);
        let (mut gezien, mut uit) = (HashSet::new(), vec![]);
        for b in &bronnen {
            let (veld, mut q): (&str, Vec<(&str, &str)>) = match soort {
                "categorie" => ("categorymembers", vec![("list", "categorymembers"), ("cmtitle", b), ("cmnamespace", ruimten), ("cmtype", "page|file"), ("cmlimit", "500")]),
                "verwijzingen" => ("backlinks", vec![("list", "backlinks"), ("bltitle", b), ("blnamespace", ruimten), ("bllimit", "500")]),
                "sjabloon" => ("embeddedin", vec![("list", "embeddedin"), ("eititle", &sjabloon), ("einamespace", ruimten), ("eilimit", "500")]),
                "zoeken" => ("search", vec![("list", "search"), ("srsearch", b), ("srnamespace", ruimten), ("srlimit", "500"), ("srprop", ""), ("srinfo", "")]),
                "bijdragen" => ("usercontribs", vec![("list", "usercontribs"), ("ucuser", b), ("ucnamespace", ruimten), ("uclimit", "500"), ("ucprop", "title")]),
                "externe_links" => ("exturlusage", vec![("list", "exturlusage"), ("euquery", kaal), ("eunamespace", ruimten), ("eulimit", "500"), ("euprop", "title")]),
                "voorvoegsel" => ("allpages", vec![("list", "allpages"), ("apprefix", b), ("aplimit", "500"), ("apnamespace", ruimten.split('|').next().unwrap_or("0"))]),
                "nieuw" => ("recentchanges", vec![("list", "recentchanges"), ("rctype", "new"), ("rcnamespace", ruimten), ("rclimit", "500"), ("rcprop", "title")]),
                "recent" => ("recentchanges", vec![("list", "recentchanges"), ("rctype", "edit|new"), ("rcnamespace", ruimten), ("rclimit", "500"), ("rcprop", "title")]),
                "speciaal" => ("querypage", vec![("list", "querypage"), ("qppage", b), ("qplimit", "500")]),
                "volglijst" => ("watchlistraw", vec![("list", "watchlistraw"), ("wrnamespace", ruimten), ("wrlimit", "500"), ("assert", "user")]),
                "links" => ("links", vec![("prop", "links"), ("titles", b), ("plnamespace", ruimten), ("pllimit", "500")]),
                _ => return Err("Onbekende bron".into()),
            };
            q.push(("action", "query"));
            let mut verder: Vec<(String, String)> = vec![];
            loop {
                if stop() {
                    return Ok(uit);
                }
                let mut p = q.clone();
                p.extend(verder.iter().map(|(a, b)| (a.as_str(), b.as_str())));
                let v = self.lees(&p).await?;
                let rijen = match soort {
                    "links" => &v["query"]["pages"][0]["links"],
                    "speciaal" => &v["query"][veld]["results"],
                    // Deze lijst staat bij MediaWiki buiten "query".
                    "volglijst" if v[veld].is_array() => &v[veld],
                    _ => &v["query"][veld],
                };
                for t in rijen.as_array().into_iter().flatten().filter(|r| soort != "speciaal" || r["ns"].as_i64().is_some_and(|n| ruimten.split('|').any(|x| x == n.to_string()))).filter_map(|r| r["title"].as_str()) {
                    if gezien.insert(t.to_string()) {
                        uit.push(t.to_string());
                        if uit.len() >= max {
                            return Ok(uit);
                        }
                    }
                }
                verder = voortzetting(&v);
                if verder.is_empty() {
                    break;
                }
            }
        }
        Ok(uit)
    }

    /// Tekst van hoogstens 50 titels. Ontbrekende pagina's staan niet in het antwoord.
    /// De eerste waarde is de titel zoals gevraagd, ook als Wikipedia hem anders schrijft.
    pub async fn paginas(&self, titels: &[String]) -> Res<Vec<(String, Pagina)>> {
        let samen = titels.join("|");
        let mut uit = vec![];
        let mut verder: Vec<(String, String)> = vec![];
        loop {
            let mut q = vec![("action", "query"), ("prop", "revisions"), ("rvprop", "ids|content|timestamp|user"), ("rvslots", "main"), ("titles", samen.as_str())];
            q.extend(verder.iter().map(|(a, b)| (a.as_str(), b.as_str())));
            // POST, want 50 titels passen niet altijd in een URL.
            let v = self.vraag(&q, true).await?;
            if let Some(e) = v.get("error") {
                return Err(format!("Wikipedia: {}", e["info"].as_str().unwrap_or("onbekende fout")));
            }
            let van: std::collections::HashMap<&str, &str> = v["query"]["normalized"].as_array().into_iter().flatten()
                .filter_map(|n| Some((n["to"].as_str()?, n["from"].as_str()?))).collect();
            for p in v["query"]["pages"].as_array().into_iter().flatten().filter_map(pagina) {
                uit.push((van.get(p.titel.as_str()).map_or_else(|| p.titel.clone(), |s| s.to_string()), p));
            }
            verder = voortzetting(&v);
            if verder.is_empty() {
                return Ok(uit);
            }
        }
    }

    /// Welke titels een doorverwijspagina zijn, ook via een doorverwijzing. Waarde is de titel van die pagina.
    pub async fn doorverwijspaginas(&self, titels: &[String]) -> Res<std::collections::HashMap<String, String>> {
        let mut uit = std::collections::HashMap::new();
        for deel in titels.chunks(50) {
            let v = self.vraag(&[("action", "query"), ("prop", "pageprops"), ("ppprop", "disambiguation"), ("redirects", "1"), ("titles", &deel.join("|"))], true).await?;
            if let Some(e) = v.get("error") {
                return Err(format!("Wikipedia: {}", e["info"].as_str().unwrap_or("onbekende fout")));
            }
            let kaart = |k: &str| -> std::collections::HashMap<String, String> {
                v["query"][k].as_array().into_iter().flatten().filter_map(|n| Some((n["from"].as_str()?.into(), n["to"].as_str()?.into()))).collect()
            };
            let (normaal, door) = (kaart("normalized"), kaart("redirects"));
            let dp: HashSet<&str> = v["query"]["pages"].as_array().into_iter().flatten()
                .filter(|p| p["pageprops"].get("disambiguation").is_some()).filter_map(|p| p["title"].as_str()).collect();
            for t in deel {
                let n = normaal.get(t).unwrap_or(t);
                let e = door.get(n).unwrap_or(n);
                if dp.contains(e.as_str()) {
                    uit.insert(t.clone(), e.clone());
                }
            }
        }
        Ok(uit)
    }

    /// Laatste revisie van een pagina: nummer, auteur en samenvatting. Nul als ze niet bestaat.
    pub async fn laatste_revisie(&self, titel: &str) -> Res<(i64, String, String)> {
        let v = self.lees(&[("action", "query"), ("prop", "revisions"), ("titles", titel), ("rvprop", "ids|user|comment"), ("rvlimit", "1")]).await?;
        let r = &v["query"]["pages"][0]["revisions"][0];
        let s = |k: &str| r[k].as_str().unwrap_or("").to_string();
        Ok((r["revid"].as_i64().unwrap_or(0), s("user"), s("comment")))
    }

    /// HTML van een nog niet opgeslagen tekst.
    pub async fn voorbeeld(&self, titel: &str, tekst: &str) -> Res<String> {
        let v = self.vraag(&[("action", "parse"), ("title", titel), ("text", tekst), ("contentmodel", "wikitext"), ("prop", "text"), ("pst", "1"), ("disableeditsection", "1"), ("disablelimitreport", "1"), ("preview", "1")], true).await?;
        v["parse"]["text"].as_str().map(String::from).ok_or_else(|| format!("Geen voorbeeld: {}", v["error"]["info"].as_str().unwrap_or("onbekende fout")))
    }

    /// Slaat een volledige pagina op, alleen als ze sinds `revisie` niet veranderde.
    pub async fn bewerk_pagina(&self, page_id: i64, revisie: i64, tekst: &str, samenvatting: &str, klein: bool, botvlag: bool) -> Res<Opslag> {
        let pid = page_id.to_string();
        let v = self.lees(&[("action", "query"), ("pageids", &pid), ("prop", "revisions"), ("rvprop", "ids"), ("curtimestamp", "1")]).await?;
        match v["query"]["pages"][0]["revisions"][0]["revid"].as_i64() {
            Some(r) if r == revisie => {}
            Some(_) => return Ok(Opslag::Conflict("De pagina is intussen gewijzigd.".into())),
            None => return Ok(Opslag::Conflict("De pagina bestaat niet meer.".into())),
        }
        self.opslaan(&pid, revisie, v["curtimestamp"].as_str().unwrap_or("now"), tekst, samenvatting, klein, botvlag).await
    }

    /// Benadert wanneer een zin is toegevoegd, met een binaire zoektocht in de geschiedenis.
    pub async fn dateer(&self, titel: &str, anker: &str) -> Res<Option<String>> {
        let mut revs: Vec<(i64, String)> = vec![];
        let mut verder = String::new();
        for _ in 0..10 {
            let mut q = vec![("action", "query"), ("prop", "revisions"), ("titles", titel), ("rvprop", "ids|timestamp"), ("rvlimit", "500"), ("rvdir", "newer")];
            if !verder.is_empty() {
                q.push(("rvcontinue", &verder));
            }
            let v = self.lees(&q).await?;
            for r in v["query"]["pages"][0]["revisions"].as_array().into_iter().flatten() {
                if let (Some(i), Some(t)) = (r["revid"].as_i64(), r["timestamp"].as_str()) {
                    revs.push((i, t.into()));
                }
            }
            match v["continue"]["rvcontinue"].as_str() {
                Some(c) => verder = c.into(),
                None => { verder.clear(); break }
            }
        }
        if revs.is_empty() || !verder.is_empty() {
            return Ok(None);
        }
        let (mut lo, mut hi) = (0, revs.len() - 1);
        if !self.bevat(revs[hi].0, anker).await? {
            return Ok(None);
        }
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.bevat(revs[mid].0, anker).await? { hi = mid } else { lo = mid + 1 }
        }
        Ok(Some(revs[lo].1.clone()))
    }

    async fn bevat(&self, rev: i64, anker: &str) -> Res<bool> {
        let id = rev.to_string();
        let v = self.lees(&[("action", "query"), ("prop", "revisions"), ("revids", &id), ("rvprop", "content"), ("rvslots", "main")]).await?;
        Ok(v["query"]["pages"][0]["revisions"][0]["slots"]["main"]["content"].as_str().is_some_and(|t| normaal(t).contains(anker)))
    }

    async fn token(&self, soort: &str) -> Res<String> {
        let v = self.lees(&[("action", "query"), ("meta", "tokens"), ("type", soort)]).await?;
        v["query"]["tokens"][format!("{soort}token")].as_str().map(String::from).ok_or("Geen token van Wikipedia gekregen".into())
    }

    /// Meldt aan met een botwachtwoord (Speciaal:BotWachtwoorden).
    pub async fn aanmelden(&self, naam: &str, wachtwoord: &str) -> Res<String> {
        if naam.trim().is_empty() || wachtwoord.is_empty() {
            return Err("Vul eerst je botgebruikersnaam en botwachtwoord in bij Instellingen.".into());
        }
        let t = self.token("login").await?;
        let v = self.vraag(&[("action", "login"), ("lgname", naam.trim()), ("lgpassword", wachtwoord), ("lgtoken", &t)], true).await?;
        if v["login"]["result"] == "Success" {
            return Ok(v["login"]["lgusername"].as_str().unwrap_or(naam).into());
        }
        let reden = v["login"]["reason"].as_str().or(v["login"]["reason"]["text"].as_str()).or(v["error"]["info"].as_str()).unwrap_or("onbekende reden");
        Err(format!("Aanmelden mislukt: {reden}"))
    }

    /// Vervangt precies één zin. Vereist dat `aanmelden` gelukt is.
    pub async fn bewerk(&self, page_id: i64, oud: &str, nieuw: &str, samenvatting: &str, botvlag: bool) -> Res<Opslag> {
        let pid = page_id.to_string();
        let v = self.lees(&[("action", "query"), ("pageids", &pid), ("prop", "revisions"), ("rvprop", "ids|content"), ("rvslots", "main"), ("curtimestamp", "1")]).await?;
        let r = &v["query"]["pages"][0]["revisions"][0];
        let (Some(tekst), Some(rev)) = (r["slots"]["main"]["content"].as_str(), r["revid"].as_i64()) else {
            return Ok(Opslag::Conflict("Het artikel bestaat niet meer.".into()));
        };
        match tekst.matches(oud).count() {
            1 => {}
            0 => return Ok(Opslag::Conflict("Deze zin staat niet meer zo in het artikel.".into())),
            _ => return Ok(Opslag::Conflict("Deze zin staat meer dan één keer in het artikel.".into())),
        }
        let nieuw = tekst.replacen(oud, nieuw, 1);
        self.opslaan(&pid, rev, v["curtimestamp"].as_str().unwrap_or("now"), &nieuw, samenvatting, false, botvlag).await
    }

    /// Draait één eigen bewerking terug. Latere bewerkingen van anderen blijven staan, of het mislukt.
    pub async fn draai_terug(&self, page_id: i64, revisie: i64, samenvatting: &str, botvlag: bool) -> Res<Opslag> {
        self.undo(page_id, revisie, None, samenvatting, botvlag).await
    }

    async fn undo(&self, page_id: i64, revisie: i64, na: Option<i64>, samenvatting: &str, botvlag: bool) -> Res<Opslag> {
        let na = na.map(|n| n.to_string());
        let (pid, rev, token) = (page_id.to_string(), revisie.to_string(), self.token("csrf").await?);
        let mut q = vec![("action", "edit"), ("pageid", pid.as_str()), ("undo", rev.as_str()), ("summary", samenvatting), ("nocreate", "1"), ("assert", "user")];
        if botvlag {
            q.push(("bot", "1"));
        }
        if let Some(n) = &na {
            // Met baserevid weigert Wikipedia als iemand er net tussen kwam.
            q.extend([("undoafter", n.as_str()), ("baserevid", rev.as_str())]);
        }
        q.push(("token", &token));
        let v = self.vraag(&q, true).await?;
        if v["edit"]["result"] == "Success" {
            return Ok(match v["edit"]["newrevid"].as_i64() {
                Some(r) => Opslag::Gelukt(r),
                None => Opslag::Conflict("Deze bewerking was al teruggedraaid.".into()),
            });
        }
        match v["error"]["code"].as_str() {
            Some("undofailure" | "undo-failure" | "editconflict") => Ok(Opslag::Conflict("Latere bewerkingen maken automatisch terugdraaien onmogelijk. Doe het op Wikipedia zelf.".into())),
            Some("assertuserfailed") => Err(SESSIE_VERLOPEN.into()),
            _ => Err(format!("Niet teruggedraaid: {}", v["error"]["info"].as_str().unwrap_or("Wikipedia weigerde de bewerking"))),
        }
    }

    /// Nieuwste wijzigingen in artikelen die nog bovenaan de geschiedenis staan, zonder bots.
    /// Met `volglijst` alleen pagina's die je volgt; daarvoor moet je aangemeld zijn.
    pub async fn recente_wijzigingen(&self, max: usize, volglijst: bool) -> Res<Vec<crate::vandaal::Wijziging>> {
        let max = max.to_string();
        let v = if volglijst {
            let v = self.vraag(&[("action", "query"), ("list", "watchlist"), ("wltype", "edit"), ("wlnamespace", "0"), ("wlshow", "!bot"), ("wlprop", "title|ids|sizes|flags|user|timestamp|comment"), ("wllimit", &max), ("assert", "user")], false).await?;
            match v["error"]["code"].as_str() {
                None => v,
                Some("assertuserfailed") => return Err(SESSIE_VERLOPEN.into()),
                Some("permissiondenied") => return Err("Je botwachtwoord mag je volglijst niet lezen. Geef het op Speciaal:BotWachtwoorden het recht om je volglijst te bekijken.".into()),
                Some(_) => return Err(format!("Wikipedia: {}", v["error"]["info"].as_str().unwrap_or("onbekende fout"))),
            }
        } else { self.lees(&[("action", "query"), ("list", "recentchanges"), ("rctype", "edit"), ("rcnamespace", "0"), ("rcshow", "!bot"), ("rctoponly", "1"), ("rcprop", "title|ids|sizes|flags|user|timestamp|comment"), ("rclimit", &max)]).await? };
        Ok(v["query"][if volglijst { "watchlist" } else { "recentchanges" }].as_array().into_iter().flatten().filter_map(|r| {
            let t = |k: &str| r[k].as_str().unwrap_or("").to_string();
            Some(crate::vandaal::Wijziging {
                titel: r["title"].as_str()?.into(), rev: r["revid"].as_i64()?, gebruiker: r["user"].as_str().filter(|u| !u.is_empty())?.into(),
                zonder_account: r["anon"].as_bool().unwrap_or(false) || r["temp"].as_bool().unwrap_or(false), bewerkingen: None,
                tijd: t("timestamp"), samenvatting: t("comment"), verschil: r["newlen"].as_i64().unwrap_or(0) - r["oldlen"].as_i64().unwrap_or(0), risico: None,
            })
        }).collect())
    }

    /// Bronartikel met zijn Nederlandse tegenhanger en Wikidata-item, als die er zijn.
    pub async fn bronartikel(&self, titel: &str) -> Res<Bronartikel> {
        let v = self.lees(&[("action", "query"), ("prop", "revisions|langlinks|pageprops"), ("titles", titel), ("redirects", "1"), ("rvprop", "ids|content|timestamp|user"), ("rvslots", "main"), ("lllang", "nl"), ("ppprop", "wikibase_item")]).await?;
        let p = &v["query"]["pages"][0];
        let t = |x: &Value| x.as_str().unwrap_or("").to_string();
        Ok(Bronartikel { nederlands: t(&p["langlinks"][0]["title"]), wikidata: t(&p["pageprops"]["wikibase_item"]), pagina: pagina(p).ok_or_else(|| format!("Het artikel {titel} bestaat niet in die taal."))? })
    }

    /// Nederlandse titel per titel, ook via doorverwijzingen. Titels zonder Nederlandse pagina ontbreken.
    pub async fn in_het_nederlands(&self, titels: &[String]) -> Res<Vec<(String, String)>> {
        let mut uit = vec![];
        for deel in titels.chunks(50) {
            let samen = deel.join("|");
            let (mut per, mut naar): (std::collections::HashMap<String, String>, std::collections::HashMap<String, String>) = Default::default();
            let mut verder: Vec<(String, String)> = vec![];
            loop {
                let mut q = vec![("action", "query"), ("prop", "langlinks"), ("lllang", "nl"), ("lllimit", "500"), ("redirects", "1"), ("titles", samen.as_str())];
                q.extend(verder.iter().map(|(a, b)| (a.as_str(), b.as_str())));
                let v = self.vraag(&q, true).await?;
                if let Some(e) = v.get("error") {
                    return Err(format!("Wikipedia: {}", e["info"].as_str().unwrap_or("onbekende fout")));
                }
                for k in ["normalized", "redirects"] {
                    naar.extend(v["query"][k].as_array().into_iter().flatten().filter_map(|n| Some((n["from"].as_str()?.to_string(), n["to"].as_str()?.to_string()))));
                }
                per.extend(v["query"]["pages"].as_array().into_iter().flatten().filter_map(|p| Some((p["title"].as_str()?.to_string(), p["langlinks"][0]["title"].as_str()?.to_string()))));
                verder = voortzetting(&v);
                if verder.is_empty() {
                    break;
                }
            }
            for t in deel {
                let mut n = t;
                for _ in 0..3 {
                    match naar.get(n) { Some(x) => n = x, None => break }
                }
                if let Some(x) = per.get(n) {
                    uit.push((t.clone(), x.clone()));
                }
            }
        }
        Ok(uit)
    }

    /// Bestanden die hier niet bestaan en ook niet op Commons.
    pub async fn onbekende_bestanden(&self, namen: &[String]) -> Res<std::collections::BTreeSet<String>> {
        let mut uit = std::collections::BTreeSet::new();
        for deel in namen.chunks(50) {
            let t: Vec<String> = deel.iter().map(|n| format!("File:{n}")).collect();
            let v = self.vraag(&[("action", "query"), ("prop", "imageinfo"), ("titles", &t.join("|"))], true).await?;
            // De app vergelijkt op naam zonder naamruimte.
            uit.extend(v["query"]["pages"].as_array().into_iter().flatten().filter(|p| p.get("imageinfo").is_none())
                .filter_map(|p| p["title"].as_str()?.split_once(':').map(|x| x.1.to_string())));
        }
        Ok(uit)
    }

    /// Maakt een nieuwe pagina. Bestaat ze al, dan gebeurt er niets.
    pub async fn maak_pagina(&self, titel: &str, tekst: &str, samenvatting: &str) -> Res<(i64, Opslag)> {
        let token = self.token("csrf").await?;
        let v = self.vraag(&[("action", "edit"), ("title", titel), ("text", tekst), ("summary", samenvatting), ("createonly", "1"), ("notminor", "1"), ("assert", "user"), ("token", &token)], true).await?;
        if v["edit"]["result"] == "Success" {
            return Ok((v["edit"]["pageid"].as_i64().unwrap_or(0), Opslag::Gelukt(v["edit"]["newrevid"].as_i64().unwrap_or(0))));
        }
        match v["error"]["code"].as_str() {
            Some("articleexists") => Ok((0, Opslag::Conflict("Deze pagina bestaat al. Kies een andere titel, of werk de bestaande pagina bij.".into()))),
            Some("assertuserfailed") => Err(SESSIE_VERLOPEN.into()),
            _ => Err(format!("Niet geplaatst: {}", v["error"]["info"].as_str().or(v["edit"]["info"].as_str()).unwrap_or("Wikipedia weigerde de bewerking"))),
        }
    }

    /// Kans op terugdraaien volgens Lift Wing. `None` als het model deze revisie niet kan beoordelen.
    pub async fn risico(&self, adres: &str, taal: &str, rev: i64) -> Res<Option<f64>> {
        let r = self.http.post(adres).json(&serde_json::json!({"rev_id": rev, "lang": taal})).timeout(Duration::from_secs(20)).send().await
            .map_err(|_| "De risicodienst van Wikimedia is niet bereikbaar.".to_string())?;
        match r.status().as_u16() {
            200..=299 => {}
            429 => return Err("De risicodienst van Wikimedia vraagt om even te wachten.".into()),
            401 | 403 | 404 | 410 => return Err(format!("De risicodienst van Wikimedia weigert de vraag (HTTP {}). Wikimedia verandert deze adressen stap voor stap; controleer het adres bij Instellingen.", r.status().as_u16())),
            _ => return Ok(None),
        }
        let v: Value = r.json().await.unwrap_or_default();
        Ok(v["output"]["probabilities"]["true"].as_f64())
    }

    pub async fn bewerkingsaantallen(&self, namen: &[String]) -> Res<std::collections::HashMap<String, i64>> {
        let mut uit = std::collections::HashMap::new();
        let namen: Vec<String> = namen.iter().cloned().collect::<HashSet<_>>().into_iter().collect();
        for deel in namen.chunks(50) {
            let v = self.vraag(&[("action", "query"), ("list", "users"), ("usprop", "editcount"), ("ususers", &deel.join("|"))], true).await?;
            uit.extend(v["query"]["users"].as_array().into_iter().flatten().filter_map(|u| Some((u["name"].as_str()?.to_string(), u["editcount"].as_i64()?))));
        }
        Ok(uit)
    }

    /// Laatste artikelwijzigingen van een gebruiker.
    pub async fn bijdragen(&self, wie: &str) -> Res<Vec<crate::vandaal::Bijdrage>> {
        let v = self.lees(&[("action", "query"), ("list", "usercontribs"), ("ucuser", wie), ("ucnamespace", "0"), ("uclimit", "15"), ("ucprop", "title|ids|timestamp|comment|sizediff|tags|flags")]).await?;
        Ok(v["query"]["usercontribs"].as_array().into_iter().flatten().filter_map(|r| Some(crate::vandaal::Bijdrage {
            titel: r["title"].as_str()?.into(), rev: r["revid"].as_i64()?, tijd: r["timestamp"].as_str().unwrap_or("").into(), samenvatting: r["comment"].as_str().unwrap_or("").into(),
            verschil: r["sizediff"].as_i64().unwrap_or(0), laatste: r["top"].as_bool().unwrap_or(false),
            teruggedraaid: r["tags"].as_array().into_iter().flatten().any(|t| t == "mw-reverted"),
        })).collect())
    }

    /// Paginanummer en de nieuwste revisies met hun gebruiker; een verborgen gebruiker is leeg.
    pub async fn geschiedenis(&self, titel: &str, max: usize) -> Res<(i64, Vec<(i64, String)>)> {
        let v = self.lees(&[("action", "query"), ("prop", "revisions"), ("titles", titel), ("rvprop", "ids|user"), ("rvlimit", &max.to_string())]).await?;
        let p = &v["query"]["pages"][0];
        let revs = p["revisions"].as_array().into_iter().flatten().filter_map(|r| Some((r["revid"].as_i64()?, r["user"].as_str().unwrap_or("").to_string()))).collect();
        Ok((p["pageid"].as_i64().unwrap_or(0), revs))
    }

    pub async fn revisietekst(&self, rev: i64) -> Res<String> {
        let v = self.lees(&[("action", "query"), ("prop", "revisions"), ("revids", &rev.to_string()), ("rvprop", "content"), ("rvslots", "main")]).await?;
        v["query"]["pages"][0]["revisions"][0]["slots"]["main"]["content"].as_str().map(String::from).ok_or("Deze versie is niet meer leesbaar op Wikipedia.".into())
    }

    /// Laatste revisie per bestaande titel: nummer, gebruiker en samenvatting.
    pub async fn revisies(&self, titels: &[String]) -> Res<std::collections::HashMap<String, (i64, String, String)>> {
        let mut uit = std::collections::HashMap::new();
        for deel in titels.chunks(50) {
            let v = self.vraag(&[("action", "query"), ("prop", "revisions"), ("rvprop", "ids|user|comment"), ("titles", &deel.join("|"))], true).await?;
            if let Some(e) = v.get("error") {
                return Err(format!("Wikipedia: {}", e["info"].as_str().unwrap_or("onbekende fout")));
            }
            let van: std::collections::HashMap<&str, &str> = v["query"]["normalized"].as_array().into_iter().flatten().filter_map(|n| Some((n["from"].as_str()?, n["to"].as_str()?))).collect();
            let per: std::collections::HashMap<&str, &Value> = v["query"]["pages"].as_array().into_iter().flatten().filter_map(|p| Some((p["title"].as_str()?, p["revisions"].get(0)?))).collect();
            for t in deel {
                if let Some(r) = per.get(van.get(t.as_str()).copied().unwrap_or(t)) {
                    let s = |k: &str| r[k].as_str().unwrap_or("").to_string();
                    uit.insert(t.clone(), (r["revid"].as_i64().unwrap_or(0), s("user"), s("comment")));
                }
            }
        }
        Ok(uit)
    }

    /// Zet een pagina terug op `basis`, als `rev` nog de laatste versie is.
    pub async fn draai_reeks_terug(&self, page_id: i64, rev: i64, basis: i64, samenvatting: &str) -> Res<Opslag> {
        self.undo(page_id, rev, Some(basis), samenvatting, false).await
    }

    /// Nieuw kopje op iemands overlegpagina.
    pub async fn overleg(&self, gebruiker: &str, kop: &str, tekst: &str) -> Res<()> {
        let token = self.token("csrf").await?;
        let v = self.vraag(&[("action", "edit"), ("title", &format!("User talk:{gebruiker}")), ("section", "new"), ("sectiontitle", kop), ("text", tekst), ("assert", "user"), ("token", &token)], true).await?;
        if v["edit"]["result"] == "Success" {
            return Ok(());
        }
        if v["error"]["code"] == "assertuserfailed" {
            return Err(SESSIE_VERLOPEN.into());
        }
        Err(format!("Bericht niet geplaatst: {}", v["error"]["info"].as_str().unwrap_or("Wikipedia weigerde de bewerking")))
    }

    #[allow(clippy::too_many_arguments)]
    async fn opslaan(&self, pid: &str, rev: i64, begonnen: &str, nieuw: &str, samenvatting: &str, klein: bool, botvlag: bool) -> Res<Opslag> {
        let (rev, token) = (rev.to_string(), self.token("csrf").await?);
        let mut q = vec![
            ("action", "edit"), ("pageid", pid), ("text", nieuw), ("summary", samenvatting), ("baserevid", rev.as_str()),
            ("starttimestamp", begonnen), ("nocreate", "1"), ("assert", "user"),
        ];
        if botvlag {
            q.push(("bot", "1"));
        }
        q.push(if klein { ("minor", "1") } else { ("notminor", "1") });
        q.push(("token", &token));
        let v = self.vraag(&q, true).await?;
        if v["edit"]["result"] == "Success" {
            return Ok(Opslag::Gelukt(v["edit"]["newrevid"].as_i64().unwrap_or(0)));
        }
        if v["error"]["code"] == "editconflict" {
            return Ok(Opslag::Conflict("Iemand anders bewerkte het artikel net. Probeer opnieuw.".into()));
        }
        if v["error"]["code"] == "assertuserfailed" {
            return Err(SESSIE_VERLOPEN.into());
        }
        Err(format!("Niet opgeslagen: {}", v["error"]["info"].as_str().or(v["edit"]["info"].as_str()).unwrap_or("Wikipedia weigerde de bewerking")))
    }
}
