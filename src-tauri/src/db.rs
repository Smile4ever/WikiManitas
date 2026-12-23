use crate::scan::{Find, FALLBACK_WORDS};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub type Res<T> = Result<T, String>;
fn f<E: std::fmt::Display>(e: E) -> String {
    format!("Database: {e}")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub categories: Vec<String>,
    pub depth: u32,
    pub max_articles: usize,
    pub words: Vec<String>,
    pub per_round: u32,
    pub model: String,
    pub searches: u32,
    pub api_url: String,
    pub user: String,
    pub botflag: bool,
    /// Account for what you do by hand: vandalism and single pages. Empty means the bot account.
    pub mainuser: String,
    /// In memory only: these settings apply to the main account.
    #[serde(skip)]
    pub main: bool,
    /// Address of the model that estimates the chance of a revert.
    pub risk_url: String,
    /// Address of Wikidata's SPARQL service.
    pub wikidata_query: String,
    /// Language of the interface; empty follows the system.
    pub language: String,
    /// Other wikis you added yourself.
    pub wikis: Vec<WikiChoice>,
    /// In memory only: these settings apply to this other wiki.
    #[serde(skip)]
    pub other: Option<WikiChoice>,
    pub testmode: bool,
    /// Minimum number of seconds between two saved edits.
    pub pause: u64,
    /// Stop saving when there is a new message on the account's talk page.
    pub stopswitch: bool,
    /// Single letters as shortcuts while reviewing.
    pub letters: bool,
    pub dump_path: String,
    /// Dollars per million tokens for the API route; zero is not filled in.
    pub price_in: f64,
    pub price_out: f64,
    /// Limits per run; zero is no limit.
    pub max_tokens: u64,
    pub max_cost: f64,
    pub ai_learn: bool,
    /// "claude_code" or "api"
    pub ai_route: String,
    pub claude_path: String,
    /// Continue with the paid API when a limit is reached.
    pub fallback_api: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            categories: vec!["Informatica".into(), "Mobiliteit".into()],
            depth: 2,
            max_articles: 1000,
            words: FALLBACK_WORDS.iter().map(|s| s.to_string()).collect(),
            per_round: 10,
            model: "claude-sonnet-5-6".into(),
            searches: 3,
            api_url: "https://nl.wikipedia.org/w/api.php".into(),
            user: String::new(),
            botflag: false,
            mainuser: String::new(),
            main: false,
            wikidata_query: "https://query.wikidata.org/sparql".into(),
            language: String::new(),
            risk_url: "https://api.wikimedia.org/service/lw/inference/v1/models/revertrisk-language-agnostic:predict".into(),
            wikis: vec![],
            other: None,
            testmode: true,
            pause: 5,
            stopswitch: true,
            letters: true,
            dump_path: String::new(),
            price_in: 0.0,
            price_out: 0.0,
            max_tokens: 0,
            max_cost: 0.0,
            ai_learn: true,
            ai_route: "claude_code".into(),
            claude_path: String::new(),
            fallback_api: false,
        }
    }
}

/// A wiki besides the home wiki, with what the app must know about its namespaces.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WikiChoice {
    pub host: String,
    /// Content language of the wiki.
    pub language: String,
    /// The user confirmed that their bot has permission here.
    pub bot: bool,
    /// Namespace names for categories and files, the local name first.
    pub cat: Vec<String>,
    pub file: Vec<String>,
}

/// Turns "en", "en.wikipedia.org" or an address into the name of a Wikimedia wiki. Your login goes nowhere else.
pub fn wikihost(s: &str) -> Option<String> {
    let s = s.trim().to_lowercase();
    let s = s.split_once("://").map_or(s.as_str(), |x| x.1).split(['/', '?', '#']).next()?.replace(".m.", ".").replace("www.", "");
    let code = |c: &str| (2..=16).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') && !c.starts_with('-') && !c.ends_with('-');
    if code(&s) && !s.contains("wiki") {
        return Some(format!("{}.wikipedia.org", s));
    }
    let d: Vec<&str> = s.split('.').collect();
    let good = d.len() == 3 && d[2] == "org" && match d[1] {
        "wikipedia" | "wiktionary" | "wikiquote" | "wikibooks" | "wikisource" | "wikinews" | "wikivoyage" | "wikiversity" => code(d[0]),
        "wikimedia" => ["commons", "meta", "species", "incubator"].contains(&d[0]),
        _ => false,
    };
    good.then_some(s)
}

impl Settings {
    /// Name of the wiki these settings apply to.
    pub fn host(&self) -> String {
        self.other.as_ref().map_or_else(|| url::Url::parse(&self.api_url).ok().and_then(|u| u.host_str().map(String::from)).unwrap_or_default(), |a| a.host.clone())
    }
    /// Like host, but a test server counts as the Dutch Wikipedia.
    pub fn real_host(&self) -> String {
        Some(self.host()).filter(|h| h.ends_with(".org")).unwrap_or_else(|| "nl.wikipedia.org".into())
    }
    /// Name of the wiki on Wikidata and in IABot, such as nlwiki.
    pub fn site(&self) -> String {
        let h = self.real_host();
        let (a, rest) = h.split_once('.').unwrap_or(("nl", ""));
        let a = a.replace('-', "_");
        match rest.trim_end_matches(".org") { "wikipedia" | "wikimedia" => format!("{a}wiki"), r => format!("{a}{r}") }
    }
    /// Language of data that ends up in the wikitext.
    pub fn wikilanguage(&self) -> &str {
        self.other.as_ref().map_or("nl", |a| if a.language.is_empty() { "en" } else { &a.language })
    }
    /// The settings for a particular wiki. Empty is the home wiki. An unknown wiki is an error, never silently the home wiki.
    pub fn before(&self, wiki: &str) -> Res<Self> {
        if wiki.is_empty() || wiki == self.host() {
            return Ok(self.clone());
        }
        let a = self.wikis.iter().find(|w| w.host == wiki && wikihost(&w.host).as_deref() == Some(wiki)).ok_or_else(|| format!("{wiki} is not in your list of wikis. Add that wiki on the start screen first."))?;
        Ok(Self { api_url: self.api_from(wiki), botflag: self.botflag && a.bot, other: Some(a.clone()), ..self.clone() })
    }
    pub fn api_from(&self, host: &str) -> String {
        if cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some() {
            return self.api_url.replace("/w/api.php", &format!("/ander/{host}/w/api.php"));
        }
        format!("https://{host}/w/api.php")
    }
    /// On another wiki the bot may only save once the user confirmed that it has permission there.
    pub fn bot_mag(&self) -> Res<()> {
        match &self.other {
            Some(a) if !a.bot && !self.main => Err(format!("Your bot is not approved on {} yet. Confirm it in Settings once it is.", a.host)),
            _ => Ok(()),
        }
    }
    /// For edits by hand: never a bot flag, and the main account if it is filled in.
    pub fn asif_main(&self) -> Self {
        let mut i = Self { botflag: false, ..self.clone() };
        if !i.mainuser.trim().is_empty() {
            i.user = i.mainuser.clone();
            i.main = true;
            // The stop switch is meant to stop a bot; a message on your own talk page is normal.
            i.stopswitch = false;
        }
        i
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub id: i64,
    pub page_id: i64,
    pub title: String,
    pub category: String,
    pub sentence: String,
    pub paragraph: String,
    pub signal: String,
    pub anchor: String,
    pub score: i64,
    pub added: Option<String>,
    pub status: String,
    pub kind: String,
    pub reason: String,
    pub updated: String,
    pub source_url: String,
    pub source_title: String,
    pub source_quote: String,
    /// Empty = quote confirmed; otherwise the reason why not.
    pub source_error: Option<String>,
    pub summary: String,
    pub note: String,
    pub revision: Option<i64>,
    /// The AI route the proposal came from.
    pub origin: String,
    /// Your own text that is not approved yet (JSON), or empty.
    pub draft: String,
    /// The AI proposal, if you adjusted it before approving.
    pub ai_new: String,
    pub rejectreason: String,
}

pub struct Db(pub(crate) Connection);

const COLS: &str = "id,page_id,title,category,sentence,paragraph,signal,anchor,score,added,status,kind,reason,updated,source_url,source_title,source_quote,source_error,summary,note,revision,origin,draft,ai_new,rejectreason";

fn item(r: &Row) -> rusqlite::Result<Item> {
    Ok(Item {
        id: r.get(0)?, page_id: r.get(1)?, title: r.get(2)?, category: r.get(3)?, sentence: r.get(4)?, paragraph: r.get(5)?, signal: r.get(6)?,
        anchor: r.get(7)?, score: r.get(8)?, added: r.get(9)?, status: r.get(10)?, kind: r.get(11)?, reason: r.get(12)?, updated: r.get(13)?,
        source_url: r.get(14)?, source_title: r.get(15)?, source_quote: r.get(16)?, source_error: r.get(17)?, summary: r.get(18)?, note: r.get(19)?, revision: r.get(20)?, origin: r.get(21)?, draft: r.get(22)?, ai_new: r.get(23)?, rejectreason: r.get(24)?,
    })
}

impl Db {
    pub fn open(path: &std::path::Path) -> Res<Self> {
        let c = Connection::open(path).map_err(f)?;
        c.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS item(
               id INTEGER PRIMARY KEY, page_id INTEGER NOT NULL, title TEXT NOT NULL, category TEXT NOT NULL,
               sentence TEXT NOT NULL, paragraph TEXT NOT NULL, signal TEXT NOT NULL, anchor TEXT NOT NULL, score INTEGER NOT NULL,
               added TEXT, status TEXT NOT NULL DEFAULT 'candidate', kind TEXT NOT NULL DEFAULT '', reason TEXT NOT NULL DEFAULT '',
               updated TEXT NOT NULL DEFAULT '', source_url TEXT NOT NULL DEFAULT '', source_title TEXT NOT NULL DEFAULT '', source_quote TEXT NOT NULL DEFAULT '',
               source_error TEXT, summary TEXT NOT NULL DEFAULT '', note TEXT NOT NULL DEFAULT '', revision INTEGER,
               changed TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, UNIQUE(page_id, sentence));
             CREATE INDEX IF NOT EXISTS item_status ON item(status, score DESC);
             CREATE TABLE IF NOT EXISTS task(id INTEGER PRIMARY KEY, name TEXT NOT NULL, config TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS page(
               id INTEGER PRIMARY KEY, task_id INTEGER NOT NULL, title TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'waiting',
               reason TEXT NOT NULL DEFAULT '', page_id INTEGER, revision INTEGER, old TEXT NOT NULL DEFAULT '', updated TEXT NOT NULL DEFAULT '',
               actions TEXT NOT NULL DEFAULT '[]', notes TEXT NOT NULL DEFAULT '[]', summary TEXT NOT NULL DEFAULT '', minor INTEGER NOT NULL DEFAULT 0,
               new_revision INTEGER, changed TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, UNIQUE(task_id, title));
             CREATE INDEX IF NOT EXISTS page_status ON page(task_id, status, id);
             CREATE TABLE IF NOT EXISTS usage(day TEXT NOT NULL DEFAULT (date('now','localtime')), route TEXT NOT NULL, model TEXT NOT NULL, input INTEGER NOT NULL, output INTEGER NOT NULL, find INTEGER NOT NULL, cost REAL NOT NULL);
             CREATE TABLE IF NOT EXISTS typolist(title TEXT PRIMARY KEY, rules TEXT NOT NULL, count INTEGER NOT NULL, refreshed TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS translation(id INTEGER PRIMARY KEY, language TEXT NOT NULL, source TEXT NOT NULL, rev INTEGER NOT NULL, title TEXT NOT NULL, existing TEXT NOT NULL DEFAULT '', wikidata TEXT NOT NULL DEFAULT '', losses TEXT NOT NULL DEFAULT '{}', categories TEXT NOT NULL DEFAULT '[]', placed TEXT NOT NULL DEFAULT '{}');
             CREATE TABLE IF NOT EXISTS section(id INTEGER PRIMARY KEY, translation INTEGER NOT NULL, nr INTEGER NOT NULL, heading TEXT NOT NULL, source TEXT NOT NULL, text TEXT NOT NULL DEFAULT '', checked INTEGER NOT NULL DEFAULT 0, ai INTEGER NOT NULL DEFAULT 0, notes TEXT NOT NULL DEFAULT '[]');
             CREATE INDEX IF NOT EXISTS section_v ON section(translation, nr);
             CREATE TABLE IF NOT EXISTS article(id INTEGER PRIMARY KEY, title TEXT NOT NULL, text TEXT NOT NULL DEFAULT '', sources TEXT NOT NULL DEFAULT '[]', checked INTEGER NOT NULL DEFAULT 0, ai INTEGER NOT NULL DEFAULT 0, present INTEGER NOT NULL DEFAULT 0, placed TEXT NOT NULL DEFAULT '{}');
             CREATE TABLE IF NOT EXISTS message(id INTEGER PRIMARY KEY, article INTEGER NOT NULL, role TEXT NOT NULL, text TEXT NOT NULL, proposal TEXT NOT NULL DEFAULT '', base TEXT NOT NULL DEFAULT '', status TEXT NOT NULL DEFAULT '', notes TEXT NOT NULL DEFAULT '[]', sources TEXT NOT NULL DEFAULT '[]');
             CREATE INDEX IF NOT EXISTS message_a ON message(article, id);
             CREATE TABLE IF NOT EXISTS publication(id INTEGER PRIMARY KEY, translation INTEGER NOT NULL, title TEXT NOT NULL, summary TEXT NOT NULL, rev INTEGER, time TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
             CREATE TABLE IF NOT EXISTS vandal(rev INTEGER PRIMARY KEY, title TEXT NOT NULL, user TEXT NOT NULL, decision TEXT NOT NULL, summary TEXT NOT NULL DEFAULT '', updated INTEGER, time TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
             UPDATE page SET status='ready' WHERE status='saving';
             CREATE TABLE IF NOT EXISTS setting(key TEXT PRIMARY KEY, value TEXT NOT NULL);",
        ).map_err(f)?;
        // Databases of version 0.1.0 do not have this column yet.
        if c.prepare("SELECT origin FROM item LIMIT 0").is_err() {
            c.execute("ALTER TABLE item ADD COLUMN origin TEXT NOT NULL DEFAULT ''", []).map_err(f)?;
        }
        // Columns that older versions did not have yet.
        const TEXT: &str = "TEXT NOT NULL DEFAULT ''";
        const LIST: &str = "TEXT NOT NULL DEFAULT '[]'";
        const NUMBER: &str = "INTEGER NOT NULL DEFAULT 0";
        for (table, column, kind) in [
            ("page", "dp", LIST), ("page", "sequence", NUMBER), ("page", "causes", LIST), ("page", "adjusted", NUMBER),
            ("page", "computed", TEXT), ("page", "rejectreason", TEXT), ("page", "draft", TEXT),
            ("translation", "article", "INTEGER"), ("section", "inserted", NUMBER), ("page", "noteblob", TEXT), ("page", "from_list", NUMBER), ("page", "is_list", NUMBER), ("task", "problemlist", TEXT), ("task", "problemheading", TEXT),
            ("item", "draft", TEXT), ("item", "ai_new", TEXT), ("item", "rejectreason", TEXT), ("task", "wiki", TEXT), ("task", "single", NUMBER), ("publication", "back", NUMBER),
        ] {
            if c.prepare(&format!("SELECT {column} FROM {table} LIMIT 0")).is_err() {
                c.execute(&format!("ALTER TABLE {table} ADD COLUMN {column} {kind}"), []).map_err(f)?;
            }
        }
        // Revision numbers are only unique within one wiki.
        if c.prepare("SELECT wiki FROM vandal LIMIT 0").is_err() {
            c.execute_batch("BEGIN; ALTER TABLE vandal RENAME TO vandal_old;
                CREATE TABLE vandal(wiki TEXT NOT NULL DEFAULT '', rev INTEGER NOT NULL, title TEXT NOT NULL, user TEXT NOT NULL, decision TEXT NOT NULL, summary TEXT NOT NULL DEFAULT '', updated INTEGER, time TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, PRIMARY KEY(wiki,rev));
                INSERT INTO vandal(rev,title,user,decision,summary,updated,time) SELECT rev,title,user,decision,summary,updated,time FROM vandal_old;
                DROP TABLE vandal_old; COMMIT;").map_err(f)?;
        }
        let db = Self(c);
        // What was already there belongs to the wiki that was configured then.
        let host = db.settings()?.host();
        db.0.execute("UPDATE task SET wiki=?1 WHERE wiki=''", [&host]).map_err(f)?;
        db.0.execute("UPDATE vandal SET wiki=?1 WHERE wiki=''", [&host]).map_err(f)?;
        db.0.execute("UPDATE task SET single=1 WHERE CAST(id AS TEXT)=(SELECT value FROM setting WHERE key='single_task')", []).map_err(f)?;
        Ok(db)
    }
    pub fn settings(&self) -> Res<Settings> {
        let s: Option<String> = self.0.query_row("SELECT value FROM setting WHERE key='all'", [], |r| r.get(0)).optional().map_err(f)?;
        Ok(s.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default())
    }
    pub fn save_settings(&self, i: &Settings) -> Res<()> {
        self.0.execute("INSERT OR REPLACE INTO setting VALUES('all',?1)", [serde_json::to_string(i).map_err(f)?]).map_err(f)?;
        Ok(())
    }
    /// Recent reviews the AI can learn from.
    pub fn sentenceexamples(&self) -> Res<Vec<serde_json::Value>> {
        let mut q = self.0.prepare("SELECT sentence,ai_new,updated,status,rejectreason FROM item WHERE (status='rejected' AND updated<>'') OR (status IN ('trial','published') AND ai_new<>'') ORDER BY changed DESC,id DESC LIMIT 6").map_err(f)?;
        let r = q.query_map([], |r| {
            let t = |i: usize| -> rusqlite::Result<String> { Ok(crate::rules::short(&r.get::<_, String>(i)?, 400)) };
            Ok(if r.get::<_, String>(3)? == "rejected" {
                serde_json::json!({"old_sentence": t(0)?, "proposal": t(2)?, "assessment": "rejected", "reason": t(4)?})
            } else {
                serde_json::json!({"old_sentence": t(0)?, "proposal": t(1)?, "assessment": "adjusted", "final": t(2)?})
            })
        }).map_err(f)?.collect::<Result<_, _>>().map_err(f);
        r
    }
    pub fn value(&self, key: &str) -> Res<Option<String>> {
        self.0.query_row("SELECT value FROM setting WHERE key=?1", [key], |r| r.get(0)).optional().map_err(f)
    }
    pub fn set_value(&self, key: &str, w: &str) -> Res<()> {
        self.0.execute("INSERT OR REPLACE INTO setting VALUES(?1,?2)", [key, w]).map_err(f)?;
        Ok(())
    }
    /// Only adds unknown sentences, so that rejected ones do not come back.
    pub fn add_to(&self, page_id: i64, title: &str, cat: &str, v: &Find) -> Res<bool> {
        self.0.execute("INSERT OR IGNORE INTO item(page_id,title,category,sentence,paragraph,signal,anchor,score) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            params![page_id, title, cat, v.sentence, v.paragraph, v.signal, v.anchor, v.score]).map(|n| n > 0).map_err(f)
    }
    pub fn list(&self, status: &str, max: u32) -> Res<Vec<Item>> {
        let order = if matches!(status, "published" | "rejected" | "trial" | "reverted") { "changed DESC, id DESC" } else { "score DESC, id" };
        let mut s = self.0.prepare(&format!("SELECT {COLS} FROM item WHERE status=?1 ORDER BY {order} LIMIT ?2")).map_err(f)?;
        let r = s.query_map(params![status, max], item).map_err(f)?.collect::<Result<_, _>>().map_err(f);
        r
    }
    pub fn fetch(&self, id: i64) -> Res<Item> {
        self.0.query_row(&format!("SELECT {COLS} FROM item WHERE id=?1"), [id], item).map_err(f)
    }
    pub fn counts(&self) -> Res<HashMap<String, i64>> {
        let mut s = self.0.prepare("SELECT status,count(*) FROM item GROUP BY status").map_err(f)?;
        let r = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(f)?.collect::<Result<_, _>>().map_err(f);
        r
    }
    pub fn save(&self, i: &Item) -> Res<()> {
        self.0.execute("UPDATE item SET added=?2,status=?3,kind=?4,reason=?5,updated=?6,source_url=?7,source_title=?8,source_quote=?9,source_error=?10,summary=?11,note=?12,revision=?13,origin=?14,draft=?15,ai_new=?16,rejectreason=?17,changed=CURRENT_TIMESTAMP WHERE id=?1",
            params![i.id, i.added, i.status, i.kind, i.reason, i.updated, i.source_url, i.source_title, i.source_quote, i.source_error, i.summary, i.note, i.revision, i.origin, i.draft, i.ai_new, i.rejectreason]).map_err(f)?;
        Ok(())
    }
}

#[cfg(test)]
mod wikitests {
    use super::*;
    #[test]
    fn only_wikimedia() {
        for (a, b) in [("en", "en.wikipedia.org"), (" FR ", "fr.wikipedia.org"), ("https://de.m.wikipedia.org/wiki/X?a=1", "de.wikipedia.org"), ("commons.wikimedia.org", "commons.wikimedia.org"), ("nl.wiktionary.org", "nl.wiktionary.org"), ("zh-min-nan", "zh-min-nan.wikipedia.org")] {
            assert_eq!(wikihost(a).as_deref(), Some(b), "{a}");
        }
        // Your password must never go here.
        for a in ["", "x", "wikipedia.org", "en.wikipedia.org.kwaad.com", "kwaad.com", "en.wikipedia.com", "https://kwaad.com/en.wikipedia.org", "https://en.wikipedia.org@kwaad.com/", "en wikipedia", "-a.wikipedia.org", "upload.wikimedia.org"] {
            assert_eq!(wikihost(a), None, "{a}");
        }
    }
    #[test]
    fn never_quiet_to_the_homewiki() {
        let i = Settings { botflag: true, wikis: vec![WikiChoice { host: "en.wikipedia.org".into(), language: "en".into(), ..Default::default() }, WikiChoice { host: "kwaad.com".into(), ..Default::default() }], ..Default::default() };
        assert_eq!((i.site(), i.before("").unwrap().host()), ("nlwiki".into(), "nl.wikipedia.org".into()));
        let e = i.before("en.wikipedia.org").unwrap();
        assert_eq!((e.host().as_str(), e.site().as_str(), e.wikilanguage(), e.botflag), ("en.wikipedia.org", "enwiki", "en", false));
        assert!(e.bot_mag().is_err() && i.bot_mag().is_ok() && Settings { mainuser: "A@x".into(), ..e.clone() }.asif_main().bot_mag().is_ok());
        assert!(i.before("fr.wikipedia.org").is_err() && i.before("kwaad.com").is_err());
        let along = |h: &str| Settings { other: Some(WikiChoice { host: h.into(), ..Default::default() }), ..Default::default() }.site();
        assert_eq!([along("commons.wikimedia.org"), along("nl.wiktionary.org"), along("zh-min-nan.wikipedia.org")], ["commonswiki", "nlwiktionary", "zh_min_nanwiki"]);
    }
    #[test]
    fn old_database_moved() {
        let path = std::env::temp_dir().join(format!("wikimanitas-verhuis-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        {
            let c = Connection::open(&path).unwrap();
            c.execute_batch("CREATE TABLE task(id INTEGER PRIMARY KEY, name TEXT NOT NULL, config TEXT NOT NULL); INSERT INTO task VALUES(1,'A','{}'),(2,'Single','{}');
                CREATE TABLE setting(key TEXT PRIMARY KEY, value TEXT NOT NULL); INSERT INTO setting VALUES('single_task','2');
                CREATE TABLE vandal(rev INTEGER PRIMARY KEY, title TEXT NOT NULL, user TEXT NOT NULL, decision TEXT NOT NULL, summary TEXT NOT NULL DEFAULT '', updated INTEGER, time TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
                INSERT INTO vandal(rev,title,user,decision) VALUES(7,'X','Y','reverted');").unwrap();
        }
        for _ in 0..2 {
            let d = Db::open(&path).unwrap();
            let een = |q: &str| d.0.query_row(q, [], |r| r.get::<_, String>(0)).unwrap();
            assert_eq!(een("SELECT group_concat(name||single||wiki) FROM task"), "A0nl.wikipedia.org,Single1nl.wikipedia.org");
            assert_eq!(een("SELECT group_concat(rev||title||wiki) FROM vandal"), "7Xnl.wikipedia.org");
        }
        let _ = std::fs::remove_file(&path);
    }
}
