use crate::scan::{Vondst, STANDAARD_WOORDEN};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub type Res<T> = Result<T, String>;
fn f<E: std::fmt::Display>(e: E) -> String {
    format!("Database: {e}")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Instellingen {
    pub categorieen: Vec<String>,
    pub diepte: u32,
    pub max_artikelen: usize,
    pub woorden: Vec<String>,
    pub per_ronde: u32,
    pub model: String,
    pub zoekopdrachten: u32,
    pub api_url: String,
    pub gebruiker: String,
    pub botvlag: bool,
    /// Account voor wat je met de hand doet: vandalisme en losse pagina's. Leeg is het botaccount.
    pub hoofdgebruiker: String,
    /// Alleen in het geheugen: deze instellingen gelden voor het hoofdaccount.
    #[serde(skip)]
    pub hoofd: bool,
    /// Adres van het model dat de kans op terugdraaien schat.
    pub risico_url: String,
    /// Adres van de SPARQL-dienst van Wikidata.
    pub wikidata_query: String,
    /// Taal van de bediening; leeg volgt het systeem.
    pub taal: String,
    /// Andere wiki's die je zelf toevoegde.
    pub wikis: Vec<WikiKeuze>,
    /// Alleen in het geheugen: deze instellingen gelden voor deze andere wiki.
    #[serde(skip)]
    pub ander: Option<WikiKeuze>,
    pub proefmodus: bool,
    /// Minste aantal seconden tussen twee opgeslagen bewerkingen.
    pub pauze: u64,
    /// Stop met opslaan bij een nieuw bericht op de overlegpagina van het account.
    pub noodrem: bool,
    /// Losse letters als sneltoets bij het beoordelen.
    pub letters: bool,
    pub dump_pad: String,
    /// Dollar per miljoen tokens voor de API-route; nul is niet ingevuld.
    pub prijs_in: f64,
    pub prijs_uit: f64,
    /// Grenzen per ronde; nul is geen grens.
    pub max_tokens: u64,
    pub max_kosten: f64,
    pub ai_leren: bool,
    /// "claude_code" of "api"
    pub ai_route: String,
    pub claude_pad: String,
    /// Bij een bereikte limiet verdergaan met de betaalde API.
    pub terugval_api: bool,
}
impl Default for Instellingen {
    fn default() -> Self {
        Self {
            categorieen: vec!["Informatica".into(), "Mobiliteit".into()],
            diepte: 2,
            max_artikelen: 1000,
            woorden: STANDAARD_WOORDEN.iter().map(|s| s.to_string()).collect(),
            per_ronde: 10,
            model: "claude-sonnet-5-6".into(),
            zoekopdrachten: 3,
            api_url: "https://nl.wikipedia.org/w/api.php".into(),
            gebruiker: String::new(),
            botvlag: false,
            hoofdgebruiker: String::new(),
            hoofd: false,
            wikidata_query: "https://query.wikidata.org/sparql".into(),
            taal: String::new(),
            risico_url: "https://api.wikimedia.org/service/lw/inference/v1/models/revertrisk-language-agnostic:predict".into(),
            wikis: vec![],
            ander: None,
            proefmodus: true,
            pauze: 5,
            noodrem: true,
            letters: true,
            dump_pad: String::new(),
            prijs_in: 0.0,
            prijs_uit: 0.0,
            max_tokens: 0,
            max_kosten: 0.0,
            ai_leren: true,
            ai_route: "claude_code".into(),
            claude_pad: String::new(),
            terugval_api: false,
        }
    }
}

/// Een wiki naast de standaardwiki, met wat de app over de naamruimten moet weten.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WikiKeuze {
    pub host: String,
    /// Inhoudstaal van de wiki.
    pub taal: String,
    /// De gebruiker bevestigde dat zijn bot hier toestemming heeft.
    pub bot: bool,
    /// Namen van de naamruimten voor categorieën en bestanden, de plaatselijke naam eerst.
    pub cat: Vec<String>,
    pub bestand: Vec<String>,
}

/// Maakt van "en", "en.wikipedia.org" of een adres de naam van een wiki van Wikimedia. Je aanmeldgegevens gaan nergens anders heen.
pub fn wikihost(s: &str) -> Option<String> {
    let s = s.trim().to_lowercase();
    let s = s.split_once("://").map_or(s.as_str(), |x| x.1).split(['/', '?', '#']).next()?.replace(".m.", ".").replace("www.", "");
    let code = |c: &str| (2..=16).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') && !c.starts_with('-') && !c.ends_with('-');
    if code(&s) && !s.contains("wiki") {
        return Some(format!("{}.wikipedia.org", s));
    }
    let d: Vec<&str> = s.split('.').collect();
    let goed = d.len() == 3 && d[2] == "org" && match d[1] {
        "wikipedia" | "wiktionary" | "wikiquote" | "wikibooks" | "wikisource" | "wikinews" | "wikivoyage" | "wikiversity" => code(d[0]),
        "wikimedia" => ["commons", "meta", "species", "incubator"].contains(&d[0]),
        _ => false,
    };
    goed.then_some(s)
}

impl Instellingen {
    /// Naam van de wiki waarvoor deze instellingen gelden.
    pub fn host(&self) -> String {
        self.ander.as_ref().map_or_else(|| url::Url::parse(&self.api_url).ok().and_then(|u| u.host_str().map(String::from)).unwrap_or_default(), |a| a.host.clone())
    }
    /// Zoals host, maar een testserver telt als de Nederlandstalige Wikipedia.
    pub fn echte_host(&self) -> String {
        Some(self.host()).filter(|h| h.ends_with(".org")).unwrap_or_else(|| "nl.wikipedia.org".into())
    }
    /// Naam van de wiki op Wikidata en bij IABot, zoals nlwiki.
    pub fn site(&self) -> String {
        let h = self.echte_host();
        let (a, rest) = h.split_once('.').unwrap_or(("nl", ""));
        let a = a.replace('-', "_");
        match rest.trim_end_matches(".org") { "wikipedia" | "wikimedia" => format!("{a}wiki"), r => format!("{a}{r}") }
    }
    /// Taal van gegevens die in de wikitekst komen.
    pub fn wikitaal(&self) -> &str {
        self.ander.as_ref().map_or("nl", |a| if a.taal.is_empty() { "en" } else { &a.taal })
    }
    /// De instellingen voor een bepaalde wiki. Leeg is de standaardwiki. Een onbekende wiki is een fout, nooit stilzwijgend de standaardwiki.
    pub fn voor(&self, wiki: &str) -> Res<Self> {
        if wiki.is_empty() || wiki == self.host() {
            return Ok(self.clone());
        }
        let a = self.wikis.iter().find(|w| w.host == wiki && wikihost(&w.host).as_deref() == Some(wiki)).ok_or_else(|| format!("{wiki} staat niet in je lijst met wiki's. Voeg die wiki eerst toe op het startscherm."))?;
        Ok(Self { api_url: self.api_van(wiki), botvlag: self.botvlag && a.bot, ander: Some(a.clone()), ..self.clone() })
    }
    pub fn api_van(&self, host: &str) -> String {
        if cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some() {
            return self.api_url.replace("/w/api.php", &format!("/ander/{host}/w/api.php"));
        }
        format!("https://{host}/w/api.php")
    }
    /// Op een andere wiki mag de bot pas opslaan als de gebruiker bevestigde dat hij er toestemming heeft.
    pub fn bot_mag(&self) -> Res<()> {
        match &self.ander {
            Some(a) if !a.bot && !self.hoofd => Err(format!("Je bot heeft nog geen toestemming op {}. Bevestig dat bij Instellingen zodra je die hebt.", a.host)),
            _ => Ok(()),
        }
    }
    /// Voor bewerkingen met de hand: nooit een botvlag, en het hoofdaccount als dat is ingevuld.
    pub fn als_hoofd(&self) -> Self {
        let mut i = Self { botvlag: false, ..self.clone() };
        if !i.hoofdgebruiker.trim().is_empty() {
            i.gebruiker = i.hoofdgebruiker.clone();
            i.hoofd = true;
            // De noodrem dient om een bot te stoppen; op je eigen overlegpagina is een bericht gewoon.
            i.noodrem = false;
        }
        i
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub id: i64,
    pub page_id: i64,
    pub titel: String,
    pub categorie: String,
    pub zin: String,
    pub alinea: String,
    pub signaal: String,
    pub anker: String,
    pub score: i64,
    pub toegevoegd: Option<String>,
    pub status: String,
    pub soort: String,
    pub reden: String,
    pub nieuw: String,
    pub bron_url: String,
    pub bron_titel: String,
    pub bron_citaat: String,
    /// Leeg = citaat bevestigd; anders de reden waarom niet.
    pub bron_fout: Option<String>,
    pub samenvatting: String,
    pub melding: String,
    pub revisie: Option<i64>,
    /// Via welke AI-route het voorstel kwam.
    pub herkomst: String,
    /// Nog niet goedgekeurde eigen tekst (JSON), of leeg.
    pub concept: String,
    /// Het AI-voorstel als jij het voor goedkeuren aanpaste.
    pub ai_nieuw: String,
    pub afkeurreden: String,
}

pub struct Db(pub(crate) Connection);

const KOL: &str = "id,page_id,titel,categorie,zin,alinea,signaal,anker,score,toegevoegd,status,soort,reden,nieuw,bron_url,bron_titel,bron_citaat,bron_fout,samenvatting,melding,revisie,herkomst,concept,ai_nieuw,afkeurreden";

fn item(r: &Row) -> rusqlite::Result<Item> {
    Ok(Item {
        id: r.get(0)?, page_id: r.get(1)?, titel: r.get(2)?, categorie: r.get(3)?, zin: r.get(4)?, alinea: r.get(5)?, signaal: r.get(6)?,
        anker: r.get(7)?, score: r.get(8)?, toegevoegd: r.get(9)?, status: r.get(10)?, soort: r.get(11)?, reden: r.get(12)?, nieuw: r.get(13)?,
        bron_url: r.get(14)?, bron_titel: r.get(15)?, bron_citaat: r.get(16)?, bron_fout: r.get(17)?, samenvatting: r.get(18)?, melding: r.get(19)?, revisie: r.get(20)?, herkomst: r.get(21)?, concept: r.get(22)?, ai_nieuw: r.get(23)?, afkeurreden: r.get(24)?,
    })
}

impl Db {
    pub fn open(pad: &std::path::Path) -> Res<Self> {
        let c = Connection::open(pad).map_err(f)?;
        c.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS item(
               id INTEGER PRIMARY KEY, page_id INTEGER NOT NULL, titel TEXT NOT NULL, categorie TEXT NOT NULL,
               zin TEXT NOT NULL, alinea TEXT NOT NULL, signaal TEXT NOT NULL, anker TEXT NOT NULL, score INTEGER NOT NULL,
               toegevoegd TEXT, status TEXT NOT NULL DEFAULT 'kandidaat', soort TEXT NOT NULL DEFAULT '', reden TEXT NOT NULL DEFAULT '',
               nieuw TEXT NOT NULL DEFAULT '', bron_url TEXT NOT NULL DEFAULT '', bron_titel TEXT NOT NULL DEFAULT '', bron_citaat TEXT NOT NULL DEFAULT '',
               bron_fout TEXT, samenvatting TEXT NOT NULL DEFAULT '', melding TEXT NOT NULL DEFAULT '', revisie INTEGER,
               gewijzigd TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, UNIQUE(page_id, zin));
             CREATE INDEX IF NOT EXISTS item_status ON item(status, score DESC);
             CREATE TABLE IF NOT EXISTS taak(id INTEGER PRIMARY KEY, naam TEXT NOT NULL, config TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS pagina(
               id INTEGER PRIMARY KEY, taak_id INTEGER NOT NULL, titel TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'wacht',
               reden TEXT NOT NULL DEFAULT '', page_id INTEGER, revisie INTEGER, oud TEXT NOT NULL DEFAULT '', nieuw TEXT NOT NULL DEFAULT '',
               acties TEXT NOT NULL DEFAULT '[]', meldingen TEXT NOT NULL DEFAULT '[]', samenvatting TEXT NOT NULL DEFAULT '', klein INTEGER NOT NULL DEFAULT 0,
               nieuwe_revisie INTEGER, gewijzigd TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, UNIQUE(taak_id, titel));
             CREATE INDEX IF NOT EXISTS pagina_status ON pagina(taak_id, status, id);
             CREATE TABLE IF NOT EXISTS verbruik(dag TEXT NOT NULL DEFAULT (date('now','localtime')), route TEXT NOT NULL, model TEXT NOT NULL, invoer INTEGER NOT NULL, uitvoer INTEGER NOT NULL, zoek INTEGER NOT NULL, kosten REAL NOT NULL);
             CREATE TABLE IF NOT EXISTS typolijst(titel TEXT PRIMARY KEY, regels TEXT NOT NULL, aantal INTEGER NOT NULL, bijgewerkt TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS vertaling(id INTEGER PRIMARY KEY, taal TEXT NOT NULL, bron TEXT NOT NULL, rev INTEGER NOT NULL, titel TEXT NOT NULL, bestaand TEXT NOT NULL DEFAULT '', wikidata TEXT NOT NULL DEFAULT '', verlies TEXT NOT NULL DEFAULT '{}', categorieen TEXT NOT NULL DEFAULT '[]', geplaatst TEXT NOT NULL DEFAULT '{}');
             CREATE TABLE IF NOT EXISTS vertaaldeel(id INTEGER PRIMARY KEY, vertaling INTEGER NOT NULL, nr INTEGER NOT NULL, kop TEXT NOT NULL, bron TEXT NOT NULL, tekst TEXT NOT NULL DEFAULT '', nagekeken INTEGER NOT NULL DEFAULT 0, ai INTEGER NOT NULL DEFAULT 0, meldingen TEXT NOT NULL DEFAULT '[]');
             CREATE INDEX IF NOT EXISTS vertaaldeel_v ON vertaaldeel(vertaling, nr);
             CREATE TABLE IF NOT EXISTS artikel(id INTEGER PRIMARY KEY, titel TEXT NOT NULL, tekst TEXT NOT NULL DEFAULT '', bronnen TEXT NOT NULL DEFAULT '[]', nagekeken INTEGER NOT NULL DEFAULT 0, ai INTEGER NOT NULL DEFAULT 0, bestaat INTEGER NOT NULL DEFAULT 0, geplaatst TEXT NOT NULL DEFAULT '{}');
             CREATE TABLE IF NOT EXISTS bericht(id INTEGER PRIMARY KEY, artikel INTEGER NOT NULL, rol TEXT NOT NULL, tekst TEXT NOT NULL, voorstel TEXT NOT NULL DEFAULT '', basis TEXT NOT NULL DEFAULT '', status TEXT NOT NULL DEFAULT '', meldingen TEXT NOT NULL DEFAULT '[]', bronnen TEXT NOT NULL DEFAULT '[]');
             CREATE INDEX IF NOT EXISTS bericht_a ON bericht(artikel, id);
             CREATE TABLE IF NOT EXISTS plaatsing(id INTEGER PRIMARY KEY, vertaling INTEGER NOT NULL, titel TEXT NOT NULL, samenvatting TEXT NOT NULL, rev INTEGER, tijd TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
             CREATE TABLE IF NOT EXISTS vandaal(rev INTEGER PRIMARY KEY, titel TEXT NOT NULL, gebruiker TEXT NOT NULL, besluit TEXT NOT NULL, samenvatting TEXT NOT NULL DEFAULT '', nieuw INTEGER, tijd TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
             UPDATE pagina SET status='klaar' WHERE status='opslaan';
             CREATE TABLE IF NOT EXISTS instelling(sleutel TEXT PRIMARY KEY, waarde TEXT NOT NULL);",
        ).map_err(f)?;
        // Databases van versie 0.1.0 hebben deze kolom nog niet.
        if c.prepare("SELECT herkomst FROM item LIMIT 0").is_err() {
            c.execute("ALTER TABLE item ADD COLUMN herkomst TEXT NOT NULL DEFAULT ''", []).map_err(f)?;
        }
        // Kolommen die oudere versies nog niet hadden.
        const TEKST: &str = "TEXT NOT NULL DEFAULT ''";
        const LIJST: &str = "TEXT NOT NULL DEFAULT '[]'";
        const GETAL: &str = "INTEGER NOT NULL DEFAULT 0";
        for (tabel, kolom, soort) in [
            ("pagina", "dp", LIJST), ("pagina", "volgorde", GETAL), ("pagina", "oorzaken", LIJST), ("pagina", "aangepast", GETAL),
            ("pagina", "berekend", TEKST), ("pagina", "afkeurreden", TEKST), ("pagina", "concept", TEKST),
            ("vertaling", "artikel", "INTEGER"), ("vertaaldeel", "ingevoegd", GETAL), ("pagina", "notitie", TEKST), ("pagina", "van_lijst", GETAL), ("pagina", "is_lijst", GETAL), ("taak", "probleemlijst", TEKST), ("taak", "probleemkop", TEKST),
            ("item", "concept", TEKST), ("item", "ai_nieuw", TEKST), ("item", "afkeurreden", TEKST), ("taak", "wiki", TEKST), ("taak", "los", GETAL), ("plaatsing", "terug", GETAL),
        ] {
            if c.prepare(&format!("SELECT {kolom} FROM {tabel} LIMIT 0")).is_err() {
                c.execute(&format!("ALTER TABLE {tabel} ADD COLUMN {kolom} {soort}"), []).map_err(f)?;
            }
        }
        // Revisienummers zijn alleen uniek binnen één wiki.
        if c.prepare("SELECT wiki FROM vandaal LIMIT 0").is_err() {
            c.execute_batch("BEGIN; ALTER TABLE vandaal RENAME TO vandaal_oud;
                CREATE TABLE vandaal(wiki TEXT NOT NULL DEFAULT '', rev INTEGER NOT NULL, titel TEXT NOT NULL, gebruiker TEXT NOT NULL, besluit TEXT NOT NULL, samenvatting TEXT NOT NULL DEFAULT '', nieuw INTEGER, tijd TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, PRIMARY KEY(wiki,rev));
                INSERT INTO vandaal(rev,titel,gebruiker,besluit,samenvatting,nieuw,tijd) SELECT rev,titel,gebruiker,besluit,samenvatting,nieuw,tijd FROM vandaal_oud;
                DROP TABLE vandaal_oud; COMMIT;").map_err(f)?;
        }
        let db = Self(c);
        // Wat er al stond, hoort bij de wiki die toen was ingesteld.
        let host = db.instellingen()?.host();
        db.0.execute("UPDATE taak SET wiki=?1 WHERE wiki=''", [&host]).map_err(f)?;
        db.0.execute("UPDATE vandaal SET wiki=?1 WHERE wiki=''", [&host]).map_err(f)?;
        db.0.execute("UPDATE taak SET los=1 WHERE CAST(id AS TEXT)=(SELECT waarde FROM instelling WHERE sleutel='losse_taak')", []).map_err(f)?;
        Ok(db)
    }
    pub fn instellingen(&self) -> Res<Instellingen> {
        let s: Option<String> = self.0.query_row("SELECT waarde FROM instelling WHERE sleutel='alles'", [], |r| r.get(0)).optional().map_err(f)?;
        Ok(s.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default())
    }
    pub fn bewaar_instellingen(&self, i: &Instellingen) -> Res<()> {
        self.0.execute("INSERT OR REPLACE INTO instelling VALUES('alles',?1)", [serde_json::to_string(i).map_err(f)?]).map_err(f)?;
        Ok(())
    }
    /// Recente beoordelingen waar de AI uit kan leren.
    pub fn zinvoorbeelden(&self) -> Res<Vec<serde_json::Value>> {
        let mut q = self.0.prepare("SELECT zin,ai_nieuw,nieuw,status,afkeurreden FROM item WHERE (status='afgekeurd' AND nieuw<>'') OR (status IN ('proef','gepubliceerd') AND ai_nieuw<>'') ORDER BY gewijzigd DESC,id DESC LIMIT 6").map_err(f)?;
        let r = q.query_map([], |r| {
            let t = |i: usize| -> rusqlite::Result<String> { Ok(crate::regels::kort(&r.get::<_, String>(i)?, 400)) };
            Ok(if r.get::<_, String>(3)? == "afgekeurd" {
                serde_json::json!({"oude_zin": t(0)?, "voorstel": t(2)?, "beoordeling": "afgekeurd", "reden": t(4)?})
            } else {
                serde_json::json!({"oude_zin": t(0)?, "voorstel": t(1)?, "beoordeling": "aangepast", "definitief": t(2)?})
            })
        }).map_err(f)?.collect::<Result<_, _>>().map_err(f);
        r
    }
    pub fn waarde(&self, sleutel: &str) -> Res<Option<String>> {
        self.0.query_row("SELECT waarde FROM instelling WHERE sleutel=?1", [sleutel], |r| r.get(0)).optional().map_err(f)
    }
    pub fn zet_waarde(&self, sleutel: &str, w: &str) -> Res<()> {
        self.0.execute("INSERT OR REPLACE INTO instelling VALUES(?1,?2)", [sleutel, w]).map_err(f)?;
        Ok(())
    }
    /// Voegt alleen onbekende zinnen toe, zodat afgekeurde niet terugkomen.
    pub fn voeg_toe(&self, page_id: i64, titel: &str, cat: &str, v: &Vondst) -> Res<bool> {
        self.0.execute("INSERT OR IGNORE INTO item(page_id,titel,categorie,zin,alinea,signaal,anker,score) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            params![page_id, titel, cat, v.zin, v.alinea, v.signaal, v.anker, v.score]).map(|n| n > 0).map_err(f)
    }
    pub fn lijst(&self, status: &str, max: u32) -> Res<Vec<Item>> {
        let orde = if matches!(status, "gepubliceerd" | "afgekeurd" | "proef" | "teruggedraaid") { "gewijzigd DESC, id DESC" } else { "score DESC, id" };
        let mut s = self.0.prepare(&format!("SELECT {KOL} FROM item WHERE status=?1 ORDER BY {orde} LIMIT ?2")).map_err(f)?;
        let r = s.query_map(params![status, max], item).map_err(f)?.collect::<Result<_, _>>().map_err(f);
        r
    }
    pub fn haal(&self, id: i64) -> Res<Item> {
        self.0.query_row(&format!("SELECT {KOL} FROM item WHERE id=?1"), [id], item).map_err(f)
    }
    pub fn tellingen(&self) -> Res<HashMap<String, i64>> {
        let mut s = self.0.prepare("SELECT status,count(*) FROM item GROUP BY status").map_err(f)?;
        let r = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(f)?.collect::<Result<_, _>>().map_err(f);
        r
    }
    pub fn bewaar(&self, i: &Item) -> Res<()> {
        self.0.execute("UPDATE item SET toegevoegd=?2,status=?3,soort=?4,reden=?5,nieuw=?6,bron_url=?7,bron_titel=?8,bron_citaat=?9,bron_fout=?10,samenvatting=?11,melding=?12,revisie=?13,herkomst=?14,concept=?15,ai_nieuw=?16,afkeurreden=?17,gewijzigd=CURRENT_TIMESTAMP WHERE id=?1",
            params![i.id, i.toegevoegd, i.status, i.soort, i.reden, i.nieuw, i.bron_url, i.bron_titel, i.bron_citaat, i.bron_fout, i.samenvatting, i.melding, i.revisie, i.herkomst, i.concept, i.ai_nieuw, i.afkeurreden]).map_err(f)?;
        Ok(())
    }
}

#[cfg(test)]
mod wikitests {
    use super::*;
    #[test]
    fn alleen_wikimedia() {
        for (a, b) in [("en", "en.wikipedia.org"), (" FR ", "fr.wikipedia.org"), ("https://de.m.wikipedia.org/wiki/X?a=1", "de.wikipedia.org"), ("commons.wikimedia.org", "commons.wikimedia.org"), ("nl.wiktionary.org", "nl.wiktionary.org"), ("zh-min-nan", "zh-min-nan.wikipedia.org")] {
            assert_eq!(wikihost(a).as_deref(), Some(b), "{a}");
        }
        // Hier mag je wachtwoord nooit naartoe.
        for a in ["", "x", "wikipedia.org", "en.wikipedia.org.kwaad.com", "kwaad.com", "en.wikipedia.com", "https://kwaad.com/en.wikipedia.org", "https://en.wikipedia.org@kwaad.com/", "en wikipedia", "-a.wikipedia.org", "upload.wikimedia.org"] {
            assert_eq!(wikihost(a), None, "{a}");
        }
    }
    #[test]
    fn nooit_stil_naar_de_standaardwiki() {
        let i = Instellingen { botvlag: true, wikis: vec![WikiKeuze { host: "en.wikipedia.org".into(), taal: "en".into(), ..Default::default() }, WikiKeuze { host: "kwaad.com".into(), ..Default::default() }], ..Default::default() };
        assert_eq!((i.site(), i.voor("").unwrap().host()), ("nlwiki".into(), "nl.wikipedia.org".into()));
        let e = i.voor("en.wikipedia.org").unwrap();
        assert_eq!((e.host().as_str(), e.site().as_str(), e.wikitaal(), e.botvlag), ("en.wikipedia.org", "enwiki", "en", false));
        assert!(e.bot_mag().is_err() && i.bot_mag().is_ok() && Instellingen { hoofdgebruiker: "A@x".into(), ..e.clone() }.als_hoofd().bot_mag().is_ok());
        assert!(i.voor("fr.wikipedia.org").is_err() && i.voor("kwaad.com").is_err());
        let met = |h: &str| Instellingen { ander: Some(WikiKeuze { host: h.into(), ..Default::default() }), ..Default::default() }.site();
        assert_eq!([met("commons.wikimedia.org"), met("nl.wiktionary.org"), met("zh-min-nan.wikipedia.org")], ["commonswiki", "nlwiktionary", "zh_min_nanwiki"]);
    }
    #[test]
    fn oude_database_verhuist() {
        let pad = std::env::temp_dir().join(format!("wikimanitas-verhuis-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&pad);
        {
            let c = Connection::open(&pad).unwrap();
            c.execute_batch("CREATE TABLE taak(id INTEGER PRIMARY KEY, naam TEXT NOT NULL, config TEXT NOT NULL); INSERT INTO taak VALUES(1,'A','{}'),(2,'Los','{}');
                CREATE TABLE instelling(sleutel TEXT PRIMARY KEY, waarde TEXT NOT NULL); INSERT INTO instelling VALUES('losse_taak','2');
                CREATE TABLE vandaal(rev INTEGER PRIMARY KEY, titel TEXT NOT NULL, gebruiker TEXT NOT NULL, besluit TEXT NOT NULL, samenvatting TEXT NOT NULL DEFAULT '', nieuw INTEGER, tijd TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
                INSERT INTO vandaal(rev,titel,gebruiker,besluit) VALUES(7,'X','Y','teruggedraaid');").unwrap();
        }
        for _ in 0..2 {
            let d = Db::open(&pad).unwrap();
            let een = |q: &str| d.0.query_row(q, [], |r| r.get::<_, String>(0)).unwrap();
            assert_eq!(een("SELECT group_concat(naam||los||wiki) FROM taak"), "A0nl.wikipedia.org,Los1nl.wikipedia.org");
            assert_eq!(een("SELECT group_concat(rev||titel||wiki) FROM vandaal"), "7Xnl.wikipedia.org");
        }
        let _ = std::fs::remove_file(&pad);
    }
}
