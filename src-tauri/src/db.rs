use crate::error::Error;
use crate::scan::Find;
use crate::{customs, signals};
use rusqlite::{functions::FunctionFlags, params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

pub type Res<T> = crate::Res<T>;

/// For `.map_err(db_error)`: turns an error of the database into a message for the user.
pub fn db_error(e: impl std::fmt::Display) -> Error {
    format!("Database: {e}").into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub categories: Vec<String>,
    pub depth: u32,
    pub max_articles: usize,
    pub words: Vec<String>,
    /// The same three for the other wikis, by the name of their server. What is missing here follows the language of the wiki.
    pub sentences: BTreeMap<String, SentenceChoice>,
    pub per_round: u32,
    #[serde(default = "first_model")]
    pub model: String,
    pub searches: u32,
    pub api_url: String,
    pub user: String,
    pub botflag: bool,
    /// Account for what you do by hand: vandalism and single pages. Empty means the bot account.
    pub mainuser: String,
    /// Login names of all accounts you logged in with. The passwords are in the keychain.
    pub accounts: Vec<String>,
    /// Client ID of your own OAuth app on Meta-Wiki; empty uses that of WikiManitas.
    pub oauth_client: String,
    /// The welcome screens have been completed.
    pub welcomed: bool,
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
    /// In memory only: the wiki these settings apply to. None is the Dutch Wikipedia, whose names are built in, or a test server.
    #[serde(skip)]
    pub other: Option<WikiChoice>,
    /// In memory only: another wiki than the default one.
    #[serde(skip)]
    pub away: bool,
    /// In memory only: the user has not confirmed that the bot may work on this wiki.
    #[serde(skip)]
    pub bot_unconfirmed: bool,
    /// Look on GitHub once a day for a newer version.
    pub updates: bool,
    /// Download a newer version, and install it when the app closes.
    pub auto_update: bool,
    pub testmode: bool,
    /// Minimum number of seconds between two saved edits.
    pub pause: u64,
    /// What happens to your watchlist when you save: "preferences", "nochange" or "watch".
    pub watch: String,
    /// Name WikiManitas in the edit summaries.
    pub name_app: bool,
    /// Stop saving when there is a new message on the account's talk page.
    pub stopswitch: bool,
    /// Single letters as shortcuts while reviewing.
    pub letters: bool,
    /// Shortcuts that the user changed: the action and its keys; an empty list is off. The names are in src/keys.js.
    pub shortcuts: BTreeMap<String, Vec<String>>,
    /// Keep the computer and the screen on while a task runs.
    pub awake: bool,
    /// Colours for templates, links and footnotes in wikitext.
    pub colours: bool,
    /// Show the tabs in a column at the side instead of in a row at the top.
    pub vertical_tabs: bool,
    /// Look for new versions of software once a day.
    pub versions_daily: bool,
    /// Install newer versions of extensions from the catalog by itself.
    pub extensions_update: bool,
    /// What is in the bar at the top, in order; empty is how the app comes. The names are in src/bar.js.
    pub toolbar: Vec<String>,
    /// What the user took out of that bar. Anything else that is missing there is new, and gets its usual place.
    pub toolbar_off: Vec<String>,
    /// What is on the start screen, in order, and what the user hid there. The same way; the names are in src/startparts.js.
    pub start_parts: Vec<String>,
    pub start_off: Vec<String>,
    pub dump_path: String,
    /// Dollars per million tokens for the API route; zero is not filled in.
    pub price_in: f64,
    pub price_out: f64,
    /// Limits per run; zero is no limit.
    pub max_tokens: u64,
    pub max_cost: f64,
    pub ai_learn: bool,
    /// "copilot", "openrouter", "ollama", "claude_code", "codex", "api" (of Anthropic), "openai", or "none": no AI at all
    #[serde(default = "first_route")]
    pub ai_route: String,
    pub claude_path: String,
    pub codex_path: String,
    pub copilot_path: String,
    /// Where Ollama runs; empty is this computer.
    pub ollama_url: String,
    /// Search the web with a free model of OpenRouter too, which costs credit.
    pub openrouter_search: bool,
    /// What the AI must keep to on a wiki, by the name of its server.
    pub agreements: BTreeMap<String, String>,
    /// Continue with the paid API when a limit is reached.
    pub fallback_api: bool,
}
/// Categories and signal words to start with, in English or for the Dutch Wikipedia.
fn starters(dutch: bool) -> (Vec<String>, Vec<String>) {
    let (categories, language) = if dutch {
        (["Informatica", "Mobiliteit"], "nl")
    } else {
        (["Computing", "Transport"], "en")
    };
    (
        categories.map(String::from).to_vec(),
        signals::words(language),
    )
}

/// The AI a new user starts with, and its model: one that costs nothing. GitHub Copilot does not exist for Android.
const FREE_AI: (&str, &str) = if cfg!(mobile) {
    ("openrouter", "z-ai/glm-5.3:free")
} else {
    ("copilot", "auto")
};
/// What it was before 0.23. Settings from then that do not name an AI keep it.
fn first_route() -> String {
    "claude_code".into()
}
fn first_model() -> String {
    "claude-sonnet-5-6".into()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            categories: starters(false).0,
            depth: 2,
            max_articles: 1000,
            words: starters(false).1,
            sentences: BTreeMap::new(),
            agreements: BTreeMap::new(),
            per_round: 10,
            model: FREE_AI.1.into(),
            searches: 3,
            api_url: "https://en.wikipedia.org/w/api.php".into(),
            user: String::new(),
            botflag: false,
            mainuser: String::new(),
            accounts: vec![],
            oauth_client: String::new(),
            watch: "preferences".into(),
            name_app: true,
            welcomed: false,
            main: false,
            wikidata_query: "https://query.wikidata.org/sparql".into(),
            language: String::new(),
            risk_url: "https://api.wikimedia.org/service/lw/inference/v1/models/revertrisk-language-agnostic:predict".into(),
            wikis: vec![],
            other: None,
            away: false,
            bot_unconfirmed: false,
            updates: true,
            auto_update: true,
            testmode: true,
            pause: 5,
            stopswitch: true,
            letters: true,
            shortcuts: BTreeMap::new(),
            awake: true,
            colours: true,
            vertical_tabs: false,
            versions_daily: false,
            extensions_update: true,
            toolbar: vec![],
            toolbar_off: vec![],
            start_parts: vec![],
            start_off: vec![],
            dump_path: String::new(),
            price_in: 0.0,
            price_out: 0.0,
            max_tokens: 0,
            max_cost: 0.0,
            ai_learn: true,
            ai_route: FREE_AI.0.into(),
            claude_path: String::new(),
            codex_path: String::new(),
            copilot_path: String::new(),
            ollama_url: String::new(),
            openrouter_search: false,
            fallback_api: false,
        }
    }
}

/// Where to look for outdated sentences on a wiki, and by which words.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SentenceChoice {
    pub categories: Vec<String>,
    pub depth: u32,
    pub words: Vec<String>,
}

impl SentenceChoice {
    /// What a wiki starts with: signal words in its language, and no categories, because those are different everywhere.
    fn fresh(host: &str, language: &str) -> Self {
        if host == DUTCH {
            let (categories, words) = starters(true);
            return Self {
                categories,
                depth: 2,
                words,
            };
        }
        Self {
            categories: vec![],
            depth: 2,
            words: signals::words(language),
        }
    }
    pub fn tidy(mut self) -> Self {
        self.categories.retain(|c| !c.trim().is_empty());
        self.words.retain(|c| !c.trim().is_empty());
        self.depth = self.depth.min(5);
        self
    }
}

/// A wiki with what the app must know about its namespaces.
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
    let s = s
        .split_once("://")
        .map_or(s.as_str(), |x| x.1)
        .split(['/', '?', '#'])
        .next()?
        .replace(".m.", ".")
        .replace("www.", "");
    let code = |c: &str| {
        (2..=16).contains(&c.len())
            && c.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
            && !c.starts_with('-')
            && !c.ends_with('-')
    };
    if code(&s) && !s.contains("wiki") {
        return Some(format!("{}.wikipedia.org", s));
    }
    // This one has no name in front, and only answers with www.
    if s == "mediawiki.org" {
        return Some("www.mediawiki.org".into());
    }
    let d: Vec<&str> = s.split('.').collect();
    // Chapters have the two letters of their country or language.
    let chapter = |c: &str| c.len() == 2 && c.bytes().all(|b| b.is_ascii_lowercase());
    let good = d.len() == 3
        && d[2] == "org"
        && match d[1] {
            "wikipedia" | "wiktionary" | "wikiquote" | "wikibooks" | "wikisource" | "wikinews"
            | "wikivoyage" | "wikiversity" => code(d[0]),
            "wikimedia" => {
                chapter(d[0])
                    || [
                        "commons",
                        "meta",
                        "species",
                        "incubator",
                        "outreach",
                        "foundation",
                        "wikimania",
                    ]
                    .contains(&d[0])
            }
            _ => false,
        };
    good.then_some(s)
}

/// The wiki whose names and habits are built in.
pub const DUTCH: &str = "nl.wikipedia.org";

impl WikiChoice {
    /// What is certain without asking the wiki: every wiki also knows the English names.
    pub(crate) fn guess(host: &str) -> Self {
        let code = host.split('.').next().unwrap_or("");
        Self {
            host: host.into(),
            language: match code {
                "commons" | "meta" | "species" | "incubator" | "outreach" | "foundation"
                | "wikimania" | "www" | "test" | "test2" | "simple" => "en",
                c => c,
            }
            .into(),
            bot: true,
            cat: vec!["Category".into()],
            file: vec!["File".into(), "Image".into()],
        }
    }
}

impl Settings {
    /// What applied before the English Wikipedia became the default wiki.
    pub(crate) fn dutch() -> Self {
        let (categories, words) = starters(true);
        Self {
            categories,
            words,
            api_url: format!("https://{DUTCH}/w/api.php"),
            ai_route: first_route(),
            model: first_model(),
            ..Default::default()
        }
    }
    /// Fills in what the app knows about the default wiki.
    fn at_home(mut self) -> Self {
        self.other = None;
        let host = self.host();
        if host != DUTCH && wikihost(&host).as_ref() == Some(&host) {
            let known = self.wikis.iter().find(|w| w.host == host).cloned();
            self.other = Some(known.unwrap_or_else(|| WikiChoice::guess(&host)));
        }
        self
    }
    /// The categories and signal words of the wiki these settings apply to.
    pub fn sentence_choice(&self) -> SentenceChoice {
        if !self.away {
            return SentenceChoice {
                categories: self.categories.clone(),
                depth: self.depth,
                words: self.words.clone(),
            };
        }
        let host = self.host();
        let own = self.sentences.get(&host).cloned();
        own.unwrap_or_else(|| SentenceChoice::fresh(&host, self.wikilanguage()))
    }
    /// Keeps them, for the wiki these settings apply to.
    pub fn set_sentence_choice(&mut self, wiki: &str, choice: SentenceChoice) {
        let choice = choice.tidy();
        if wiki.is_empty() || wiki == self.host() {
            (self.categories, self.depth, self.words) =
                (choice.categories, choice.depth, choice.words);
        } else {
            self.sentences.insert(wiki.into(), choice);
        }
    }
    /// With another default wiki than in `old`: every wiki keeps its own categories and signal words.
    pub fn move_sentences(&mut self, old: &Self) {
        let (was, host) = (old.host(), self.host());
        if was == host {
            return;
        }
        let new = self.sentences.remove(&host);
        // Lists that were changed together with the wiki are meant for the new one.
        let same =
            (&self.categories, self.depth, &self.words) == (&old.categories, old.depth, &old.words);
        if same {
            let known = self.wikis.iter().find(|w| w.host == host);
            let language = known.map_or(customs::language(&host), |w| &w.language);
            let choice = new.unwrap_or_else(|| SentenceChoice::fresh(&host, language));
            (self.categories, self.depth, self.words) =
                (choice.categories, choice.depth, choice.words);
        }
        self.sentences.insert(
            was,
            SentenceChoice {
                categories: old.categories.clone(),
                depth: old.depth,
                words: old.words.clone(),
            },
        );
    }
    /// What the search for outdated sentences and the assessment must know about this wiki.
    pub fn local(&self) -> signals::Local {
        let names = self.other.iter().flat_map(|w| w.file.iter().chain(&w.cat));
        signals::Local {
            host: self.host(),
            language: self
                .wikilanguage()
                .split('-')
                .next()
                .unwrap_or("")
                .to_lowercase(),
            words: self.sentence_choice().words,
            media: names
                .map(|n| format!("{}:", n.trim().to_lowercase()))
                .collect(),
        }
    }
    /// The wiki as a tab names it: empty for the default wiki.
    pub fn tab(&self) -> String {
        if self.away {
            self.host()
        } else {
            String::new()
        }
    }
    /// These settings with some values replaced.
    pub fn changed(&self, values: serde_json::Map<String, serde_json::Value>) -> Res<Self> {
        let mut all = serde_json::to_value(self).map_err(|e| e.to_string())?;
        all.as_object_mut()
            .ok_or("Invalid settings")?
            .extend(values);
        serde_json::from_value(all).map_err(|e| format!("Invalid settings: {e}").into())
    }
    /// What the AI must keep to on the wiki these settings apply to.
    pub fn agreement(&self) -> &str {
        self.agreements.get(&self.host()).map_or("", |a| a.trim())
    }
    /// Name of the wiki these settings apply to.
    pub fn host(&self) -> String {
        self.other.as_ref().map_or_else(
            || {
                url::Url::parse(&self.api_url)
                    .ok()
                    .and_then(|u| u.host_str().map(String::from))
                    .unwrap_or_default()
            },
            |a| a.host.clone(),
        )
    }
    /// Like host, but a test server counts as the Dutch Wikipedia.
    pub fn real_host(&self) -> String {
        Some(self.host())
            .filter(|h| h.ends_with(".org"))
            .unwrap_or_else(|| "nl.wikipedia.org".into())
    }
    /// Name of the wiki on Wikidata and in IABot, such as nlwiki.
    pub fn site(&self) -> String {
        let h = self.real_host();
        let (a, rest) = h.split_once('.').unwrap_or(("nl", ""));
        // Some Wikipedias have another address than when they started, but kept their old name here.
        let a = match a {
            "be-tarask" if rest == "wikipedia.org" => "be-x-old",
            "yue" => "zh-yue",
            "nan" => "zh-min-nan",
            "lzh" => "zh-classical",
            a => a,
        }
        .replace('-', "_");
        match rest.trim_end_matches(".org") {
            "mediawiki" => "mediawikiwiki".into(),
            "wikimedia" if a.len() == 2 => format!("{a}wikimedia"),
            "wikipedia" | "wikimedia" => format!("{a}wiki"),
            r => format!("{a}{r}"),
        }
    }
    /// How links between languages call this wiki, such as nl, simple or zh-yue.
    pub fn prefix(&self) -> String {
        let h = self.real_host();
        h.split('.').next().unwrap_or("nl").into()
    }
    /// Language of data that ends up in the wikitext.
    pub fn wikilanguage(&self) -> &str {
        self.other.as_ref().map_or("nl", |a| {
            if a.language.is_empty() {
                "en"
            } else {
                &a.language
            }
        })
    }
    /// The settings for a particular wiki. Empty is the home wiki. An unknown wiki is an error, never silently the home wiki.
    pub fn for_wiki(&self, wiki: &str) -> Res<Self> {
        if wiki.is_empty() || wiki == self.host() {
            return Ok(self.clone());
        }
        let a = self
            .wikis
            .iter()
            .find(|w| w.host == wiki && wikihost(&w.host).as_deref() == Some(wiki))
            .ok_or_else(|| {
                format!(
                    "{wiki} is not in your list of wikis. Add that wiki on the start screen first."
                )
            })?;
        Ok(Self {
            api_url: self.api_from(wiki),
            botflag: self.botflag && a.bot,
            other: Some(a.clone()).filter(|a| a.host != DUTCH),
            away: true,
            bot_unconfirmed: !a.bot,
            ..self.clone()
        })
    }
    pub fn api_from(&self, host: &str) -> String {
        if cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some() {
            return self
                .api_url
                .replace("/w/api.php", &format!("/ander/{host}/w/api.php"));
        }
        format!("https://{host}/w/api.php")
    }
    /// On another wiki the bot may only save once the user confirmed that it has permission there.
    pub fn bot_allowed(&self) -> Res<()> {
        if self.bot_unconfirmed && !self.main {
            return Err(format!(
                "Your bot is not approved on {} yet. Confirm it in Settings once it is.",
                self.host()
            )
            .into());
        }
        Ok(())
    }
    /// For edits by hand: never a bot flag, and the main account if it is filled in.
    pub fn as_main_account(&self) -> Self {
        let mut i = Self {
            botflag: false,
            ..self.clone()
        };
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
    pub reject_reason: String,
    /// Name of the server of the wiki it is on.
    pub wiki: String,
}

pub struct Db(pub(crate) Connection);

const COLS: &str = "id,page_id,title,category,sentence,paragraph,signal,anchor,score,added,status,kind,reason,updated,source_url,source_title,source_quote,source_error,summary,note,revision,origin,draft,ai_new,reject_reason,wiki";

fn item(r: &Row) -> rusqlite::Result<Item> {
    Ok(Item {
        id: r.get(0)?,
        page_id: r.get(1)?,
        title: r.get(2)?,
        category: r.get(3)?,
        sentence: r.get(4)?,
        paragraph: r.get(5)?,
        signal: r.get(6)?,
        anchor: r.get(7)?,
        score: r.get(8)?,
        added: r.get(9)?,
        status: r.get(10)?,
        kind: r.get(11)?,
        reason: r.get(12)?,
        updated: r.get(13)?,
        source_url: r.get(14)?,
        source_title: r.get(15)?,
        source_quote: r.get(16)?,
        source_error: r.get(17)?,
        summary: r.get(18)?,
        note: r.get(19)?,
        revision: r.get(20)?,
        origin: r.get(21)?,
        draft: r.get(22)?,
        ai_new: r.get(23)?,
        reject_reason: r.get(24)?,
        wiki: r.get(25)?,
    })
}

/// Something short that is different when the text is different.
pub fn mark(text: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    text.hash(&mut h);
    format!("{:x}", h.finish())
}
/// Version of the tables. Raise it when they change, and convert older databases in `open`.
const SCHEMA: i64 = 3;

/// Columns that came later: where an extension works, the title that the AI proposes and which model that was, who published something, the trial
/// of a task (sample.rs), its edits that others undid (undone.rs), and whether a run failed because something was away (schedule.rs). Without a new number for the
/// tables, because older versions can go on with these.
fn later_columns(c: &Connection) -> Res<()> {
    for (table, column, kind) in [
        ("extension", "places", "TEXT"),
        ("message", "title", "TEXT NOT NULL DEFAULT ''"),
        ("message", "model", "TEXT NOT NULL DEFAULT ''"),
        ("page", "account", "TEXT NOT NULL DEFAULT ''"),
        ("item", "account", "TEXT NOT NULL DEFAULT ''"),
        ("vandal", "account", "TEXT NOT NULL DEFAULT ''"),
        ("publication", "account", "TEXT NOT NULL DEFAULT ''"),
        ("task", "sample", "TEXT NOT NULL DEFAULT ''"),
        ("task", "undone", "TEXT NOT NULL DEFAULT ''"),
        ("page", "sample", "INTEGER NOT NULL DEFAULT 0"),
        ("run", "away", "INTEGER NOT NULL DEFAULT 0"),
    ] {
        let there: bool = c
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info(?1) WHERE name=?2)",
                [table, column],
                |r| r.get(0),
            )
            .map_err(db_error)?;
        if !there {
            c.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {column} {kind}"))
                .map_err(db_error)?;
            if (table, column) == ("run", "away") {
                runs_that_were_away(c)?;
            }
        }
    }
    Ok(())
}
/// Runs of older versions only have the sentence, so this is the one time that it decides. These are the sentences of
/// those versions: they stay as they are here, also when the messages change.
fn runs_that_were_away(c: &Connection) -> Res<()> {
    for sentence in [
        "No connection to Wikipedia. Check your internet connection.",
        "Tweakers cannot be reached.",
        "Quarry cannot be reached.",
        "PetScan cannot be reached.",
        "PagePile cannot be reached.",
    ] {
        c.execute("UPDATE run SET away=1 WHERE instr(text,?1)>0", [sentence])
            .map_err(db_error)?;
    }
    Ok(())
}
/// Older versions ended summaries with a mention of the AI; proposals that are still open lose it.
fn without_mention(c: &Connection) -> Res<()> {
    for (table, open) in [
        ("page", "'ready','trial','saving'"),
        ("item", "'proposal','doubt','trial','conflict'"),
    ] {
        for m in [
            " (AI-voorstel, nagekeken door mens)",
            " (AI-assisted, reviewed by a human)",
        ] {
            c.execute(&format!("UPDATE {table} SET summary=replace(summary,?1,''),draft=replace(draft,?1,'') WHERE status IN ({open}) AND (instr(summary,?1)>0 OR instr(draft,?1)>0)"), [m]).map_err(db_error)?;
        }
    }
    Ok(())
}
/// Every table as it is now. An older database gets its new columns after this.
const TABLES: &str = "PRAGMA trusted_schema=OFF; PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS item(
               id INTEGER PRIMARY KEY, page_id INTEGER NOT NULL, title TEXT NOT NULL, category TEXT NOT NULL,
               sentence TEXT NOT NULL, paragraph TEXT NOT NULL, signal TEXT NOT NULL, anchor TEXT NOT NULL, score INTEGER NOT NULL,
               added TEXT, status TEXT NOT NULL DEFAULT 'candidate', kind TEXT NOT NULL DEFAULT '', reason TEXT NOT NULL DEFAULT '',
               updated TEXT NOT NULL DEFAULT '', source_url TEXT NOT NULL DEFAULT '', source_title TEXT NOT NULL DEFAULT '', source_quote TEXT NOT NULL DEFAULT '',
               source_error TEXT, summary TEXT NOT NULL DEFAULT '', note TEXT NOT NULL DEFAULT '', revision INTEGER,
               changed TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
               origin TEXT NOT NULL DEFAULT '', draft TEXT NOT NULL DEFAULT '', ai_new TEXT NOT NULL DEFAULT '', reject_reason TEXT NOT NULL DEFAULT '', wiki TEXT NOT NULL DEFAULT '', UNIQUE(page_id, sentence));
             CREATE INDEX IF NOT EXISTS item_status ON item(status, score DESC);
             CREATE TABLE IF NOT EXISTS task(id INTEGER PRIMARY KEY, name TEXT NOT NULL, config TEXT NOT NULL,
               problemlist TEXT NOT NULL DEFAULT '', problem_heading TEXT NOT NULL DEFAULT '', wiki TEXT NOT NULL DEFAULT '', single INTEGER NOT NULL DEFAULT 0);
             CREATE TABLE IF NOT EXISTS page(
               id INTEGER PRIMARY KEY, task_id INTEGER NOT NULL, title TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'waiting',
               reason TEXT NOT NULL DEFAULT '', page_id INTEGER, revision INTEGER, old TEXT NOT NULL DEFAULT '', updated TEXT NOT NULL DEFAULT '',
               actions TEXT NOT NULL DEFAULT '[]', notes TEXT NOT NULL DEFAULT '[]', summary TEXT NOT NULL DEFAULT '', minor INTEGER NOT NULL DEFAULT 0,
               new_revision INTEGER, changed TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
               dp TEXT NOT NULL DEFAULT '[]', sequence INTEGER NOT NULL DEFAULT 0, causes TEXT NOT NULL DEFAULT '[]', adjusted INTEGER NOT NULL DEFAULT 0, computed TEXT NOT NULL DEFAULT '', reject_reason TEXT NOT NULL DEFAULT '', draft TEXT NOT NULL DEFAULT '', source_row TEXT NOT NULL DEFAULT '', problem_note TEXT NOT NULL DEFAULT '', from_list INTEGER NOT NULL DEFAULT 0, is_list INTEGER NOT NULL DEFAULT 0, UNIQUE(task_id, title));
             CREATE INDEX IF NOT EXISTS page_status ON page(task_id, status, id);
             CREATE INDEX IF NOT EXISTS page_order ON page(task_id, sequence, id);
             CREATE INDEX IF NOT EXISTS page_causes ON page(task_id, status, causes);
             CREATE TABLE IF NOT EXISTS usage(day TEXT NOT NULL DEFAULT (date('now','localtime')), route TEXT NOT NULL, model TEXT NOT NULL, input INTEGER NOT NULL, output INTEGER NOT NULL, find INTEGER NOT NULL, cost REAL NOT NULL);
             CREATE TABLE IF NOT EXISTS typolist(title TEXT PRIMARY KEY, rules TEXT NOT NULL, count INTEGER NOT NULL, refreshed TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS translation(id INTEGER PRIMARY KEY, language TEXT NOT NULL, source TEXT NOT NULL, rev INTEGER NOT NULL, title TEXT NOT NULL, existing TEXT NOT NULL DEFAULT '', wikidata TEXT NOT NULL DEFAULT '', losses TEXT NOT NULL DEFAULT '{}', categories TEXT NOT NULL DEFAULT '[]', placed TEXT NOT NULL DEFAULT '{}',
               article INTEGER, wiki TEXT NOT NULL DEFAULT '');
             CREATE TABLE IF NOT EXISTS section(id INTEGER PRIMARY KEY, translation INTEGER NOT NULL, nr INTEGER NOT NULL, heading TEXT NOT NULL, source TEXT NOT NULL, text TEXT NOT NULL DEFAULT '', checked INTEGER NOT NULL DEFAULT 0, ai INTEGER NOT NULL DEFAULT 0, notes TEXT NOT NULL DEFAULT '[]',
               inserted INTEGER NOT NULL DEFAULT 0);
             CREATE INDEX IF NOT EXISTS section_v ON section(translation, nr);
             CREATE TABLE IF NOT EXISTS article(id INTEGER PRIMARY KEY, title TEXT NOT NULL, text TEXT NOT NULL DEFAULT '', sources TEXT NOT NULL DEFAULT '[]', checked INTEGER NOT NULL DEFAULT 0, ai INTEGER NOT NULL DEFAULT 0, present INTEGER NOT NULL DEFAULT 0, placed TEXT NOT NULL DEFAULT '{}', wiki TEXT NOT NULL DEFAULT '');
             CREATE TABLE IF NOT EXISTS message(id INTEGER PRIMARY KEY, article INTEGER NOT NULL, role TEXT NOT NULL, text TEXT NOT NULL, proposal TEXT NOT NULL DEFAULT '', base TEXT NOT NULL DEFAULT '', status TEXT NOT NULL DEFAULT '', notes TEXT NOT NULL DEFAULT '[]', sources TEXT NOT NULL DEFAULT '[]');
             CREATE INDEX IF NOT EXISTS message_a ON message(article, id);
             CREATE TABLE IF NOT EXISTS publication(id INTEGER PRIMARY KEY, translation INTEGER NOT NULL, title TEXT NOT NULL, summary TEXT NOT NULL, rev INTEGER, time TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
               reverted INTEGER NOT NULL DEFAULT 0, wiki TEXT NOT NULL DEFAULT '');
             CREATE TABLE IF NOT EXISTS vandal(wiki TEXT NOT NULL DEFAULT '', rev INTEGER NOT NULL, title TEXT NOT NULL, user TEXT NOT NULL, decision TEXT NOT NULL, summary TEXT NOT NULL DEFAULT '', updated INTEGER, time TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, PRIMARY KEY(wiki,rev));
             CREATE TABLE IF NOT EXISTS thanked(account TEXT NOT NULL, wiki TEXT NOT NULL, rev INTEGER NOT NULL, PRIMARY KEY(account, wiki, rev));
             UPDATE page SET status='ready' WHERE status='saving';
             CREATE TABLE IF NOT EXISTS extension(id TEXT PRIMARY KEY, package BLOB NOT NULL, enabled INTEGER NOT NULL DEFAULT 1, failures INTEGER NOT NULL DEFAULT 0, data TEXT NOT NULL DEFAULT '{}', log TEXT NOT NULL DEFAULT '', places TEXT);
             CREATE TABLE IF NOT EXISTS chat(key TEXT PRIMARY KEY, wiki TEXT NOT NULL, name TEXT NOT NULL, page INTEGER NOT NULL, title TEXT NOT NULL, about TEXT NOT NULL DEFAULT '', turns TEXT NOT NULL, open INTEGER NOT NULL DEFAULT 0, changed TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
             CREATE TABLE IF NOT EXISTS chat_trash(id INTEGER PRIMARY KEY, key TEXT NOT NULL, wiki TEXT NOT NULL, name TEXT NOT NULL, page INTEGER NOT NULL, title TEXT NOT NULL, about TEXT NOT NULL, turns TEXT NOT NULL, open INTEGER NOT NULL, changed TEXT NOT NULL, deleted TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
             CREATE TABLE IF NOT EXISTS trash(kind TEXT NOT NULL, item INTEGER NOT NULL, deleted TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, PRIMARY KEY(kind,item));
             CREATE TABLE IF NOT EXISTS ruleset(id INTEGER PRIMARY KEY, name TEXT NOT NULL, config TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS claim(key TEXT PRIMARY KEY, verdict TEXT NOT NULL, made TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
             CREATE TABLE IF NOT EXISTS small(id INTEGER PRIMARY KEY, wiki TEXT NOT NULL, title TEXT NOT NULL, kind TEXT NOT NULL, rev INTEGER, made TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
             CREATE TABLE IF NOT EXISTS schedule(id INTEGER PRIMARY KEY, task_id INTEGER NOT NULL UNIQUE, plan TEXT NOT NULL, ai INTEGER NOT NULL DEFAULT 0, enabled INTEGER NOT NULL DEFAULT 1, next INTEGER);
             CREATE TABLE IF NOT EXISTS run(id INTEGER PRIMARY KEY, schedule_id INTEGER NOT NULL, started TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, finished TEXT, state TEXT NOT NULL DEFAULT 'running', account TEXT NOT NULL DEFAULT '', total INTEGER NOT NULL DEFAULT 0,
               saved INTEGER NOT NULL DEFAULT 0, ready INTEGER NOT NULL DEFAULT 0, skipped INTEGER NOT NULL DEFAULT 0, errors INTEGER NOT NULL DEFAULT 0, text TEXT NOT NULL DEFAULT '');
             CREATE INDEX IF NOT EXISTS run_s ON run(schedule_id, id);
             CREATE TABLE IF NOT EXISTS reminder(id INTEGER PRIMARY KEY, wiki TEXT NOT NULL, title TEXT NOT NULL, note TEXT NOT NULL DEFAULT '', due TEXT NOT NULL, done TEXT);
             CREATE TABLE IF NOT EXISTS tally(wiki TEXT NOT NULL, rev INTEGER NOT NULL, title TEXT NOT NULL, kind TEXT NOT NULL, time TEXT NOT NULL, own INTEGER NOT NULL DEFAULT 0, PRIMARY KEY(wiki,rev));
             CREATE TABLE IF NOT EXISTS fate(wiki TEXT NOT NULL, rev INTEGER NOT NULL, state TEXT NOT NULL, looked TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, PRIMARY KEY(wiki,rev));
             CREATE TABLE IF NOT EXISTS online(wiki TEXT NOT NULL, rev INTEGER NOT NULL, title TEXT NOT NULL, time TEXT NOT NULL, PRIMARY KEY(wiki,rev));
             CREATE TABLE IF NOT EXISTS online_until(wiki TEXT NOT NULL, account TEXT NOT NULL, time TEXT NOT NULL, PRIMARY KEY(wiki,account));
             CREATE TABLE IF NOT EXISTS setting(key TEXT PRIMARY KEY, value TEXT NOT NULL);";
impl Db {
    pub fn open(path: &std::path::Path) -> Res<Self> {
        let c = Connection::open(path).map_err(db_error)?;
        // The one of SQLite only knows a to z, so that searching "école" would not find "École".
        c.create_scalar_function(
            "lower",
            1,
            FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
            |x| Ok(x.get::<Option<String>>(0)?.map(|s| s.to_lowercase())),
        )
        .map_err(db_error)?;
        // A later version may have changed the tables; going on could damage your drafts and log.
        let v: i64 = c
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(db_error)?;
        if v > SCHEMA {
            return Err("This database was made by a newer version of WikiManitas. Install that version again.".into());
        }
        let used: bool = c
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='item')",
                [],
                |r| r.get(0),
            )
            .map_err(db_error)?;
        c.execute_batch(TABLES)
            .map_err(db_error)
            .and_then(|()| later_columns(&c))?;
        // 2: the values of a Quarry result per page.
        if v == 1 {
            c.execute_batch("ALTER TABLE page ADD COLUMN source_row TEXT NOT NULL DEFAULT ''")
                .map_err(db_error)?;
        }
        // 3: sentences, translations and articles belong to a wiki, by the name of its server.
        if (1..3).contains(&v) {
            for table in ["item", "translation", "article", "publication"] {
                c.execute_batch(&format!(
                    "ALTER TABLE {table} ADD COLUMN wiki TEXT NOT NULL DEFAULT ''"
                ))
                .map_err(db_error)?;
            }
        }
        without_mention(&c)?;
        c.pragma_update(None, "user_version", SCHEMA)
            .map_err(db_error)?;
        let db = Self(c);
        db.first_settings(used)?;
        if (1..3).contains(&v) {
            let home = db.settings()?.host();
            for table in ["item", "translation", "article", "publication"] {
                db.0.execute(&format!("UPDATE {table} SET wiki=?1"), [&home])
                    .map_err(db_error)?;
            }
            // An empty name meant the default wiki, which can now change.
            db.0.execute("UPDATE vandal SET wiki=?1 WHERE wiki=''", [&home])
                .map_err(db_error)?;
        }
        db.purge(false)?;
        crate::workbench::figures::begin(&db)?;
        Ok(db)
    }
    /// Whoever used the app without ever saving a setting was on the Dutch Wikipedia, and stays there.
    /// A new database records its settings right away, so that the two can be told apart.
    fn first_settings(&self, used: bool) -> Res<()> {
        let saved: bool = self
            .0
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM setting WHERE key='all')",
                [],
                |r| r.get(0),
            )
            .map_err(db_error)?;
        if saved {
            return Ok(());
        }
        self.save_settings(&if used {
            Settings::dutch()
        } else {
            Settings::default()
        })
    }
    pub fn settings(&self) -> Res<Settings> {
        let s: Option<String> = self
            .0
            .query_row("SELECT value FROM setting WHERE key='all'", [], |r| {
                r.get(0)
            })
            .optional()
            .map_err(db_error)?;
        Ok(s.and_then(|s| serde_json::from_str::<Settings>(&s).ok())
            .unwrap_or_default()
            .at_home())
    }
    pub fn save_settings(&self, settings: &Settings) -> Res<()> {
        self.0
            .execute(
                "INSERT OR REPLACE INTO setting VALUES('all',?1)",
                [serde_json::to_string(settings).map_err(db_error)?],
            )
            .map_err(db_error)?;
        crate::window::tell("settings");
        Ok(())
    }
    /// Recent reviews on this wiki the AI can learn from.
    pub fn sentence_examples(&self, wiki: &str) -> Res<Vec<serde_json::Value>> {
        let mut q = self.0.prepare("SELECT sentence,ai_new,updated,status,reject_reason FROM item WHERE wiki=?1 AND ((status='rejected' AND updated<>'') OR (status IN ('trial','published') AND ai_new<>'')) ORDER BY changed DESC,id DESC LIMIT 6").map_err(db_error)?;
        let r = q.query_map([wiki], |r| {
            let t = |i: usize| -> rusqlite::Result<String> { Ok(crate::rules::summary::short(&r.get::<_, String>(i)?, 400)) };
            Ok(if r.get::<_, String>(3)? == "rejected" {
                serde_json::json!({"old_sentence": t(0)?, "proposal": t(2)?, "assessment": "rejected", "reason": t(4)?})
            } else {
                serde_json::json!({"old_sentence": t(0)?, "proposal": t(1)?, "assessment": "adjusted", "final": t(2)?})
            })
        }).map_err(db_error)?.collect::<Result<_, _>>().map_err(db_error);
        r
    }
    pub fn value(&self, key: &str) -> Res<Option<String>> {
        self.0
            .query_row("SELECT value FROM setting WHERE key=?1", [key], |r| {
                r.get(0)
            })
            .optional()
            .map_err(db_error)
    }
    /// All values whose name begins like this.
    pub fn values(&self, begin: &str) -> Res<Vec<(String, String)>> {
        let mut q = self
            .0
            .prepare("SELECT key,value FROM setting WHERE substr(key,1,length(?1))=?1")
            .map_err(db_error)?;
        let r = q
            .query_map([begin], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db_error)?
            .collect::<Result<_, _>>()
            .map_err(db_error);
        r
    }
    pub fn set_value(&self, key: &str, w: &str) -> Res<()> {
        self.0
            .execute("INSERT OR REPLACE INTO setting VALUES(?1,?2)", [key, w])
            .map_err(db_error)?;
        Ok(())
    }
    /// Only adds unknown sentences, so that rejected ones do not come back.
    pub fn add_to(&self, wiki: &str, page_id: i64, title: &str, cat: &str, v: &Find) -> Res<bool> {
        self.0.execute("INSERT OR IGNORE INTO item(page_id,title,category,sentence,paragraph,signal,anchor,score,wiki) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![page_id, title, cat, v.sentence, v.paragraph, v.signal, v.anchor, v.score, wiki]).map(|n| n > 0).map_err(db_error)
    }
    pub fn list(&self, wiki: &str, status: &str, max: u32) -> Res<Vec<Item>> {
        let order = if matches!(status, "published" | "rejected" | "trial" | "reverted") {
            "changed DESC, id DESC"
        } else {
            "score DESC, id"
        };
        let mut s = self
            .0
            .prepare(&format!(
                "SELECT {COLS} FROM item WHERE status=?1 AND wiki=?3 ORDER BY {order} LIMIT ?2"
            ))
            .map_err(db_error)?;
        let r = s
            .query_map(params![status, max, wiki], item)
            .map_err(db_error)?
            .collect::<Result<_, _>>()
            .map_err(db_error);
        r
    }
    pub fn fetch(&self, id: i64) -> Res<Item> {
        self.0
            .query_row(&format!("SELECT {COLS} FROM item WHERE id=?1"), [id], item)
            .map_err(db_error)
    }
    pub fn counts(&self, wiki: &str) -> Res<HashMap<String, i64>> {
        let mut s = self
            .0
            .prepare("SELECT status,count(*) FROM item WHERE wiki=?1 GROUP BY status")
            .map_err(db_error)?;
        let r = s
            .query_map([wiki], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db_error)?
            .collect::<Result<_, _>>()
            .map_err(db_error);
        r
    }
    pub fn save(&self, i: &Item) -> Res<()> {
        self.0.execute("UPDATE item SET added=?2,status=?3,kind=?4,reason=?5,updated=?6,source_url=?7,source_title=?8,source_quote=?9,source_error=?10,summary=?11,note=?12,revision=?13,origin=?14,draft=?15,ai_new=?16,reject_reason=?17,changed=CURRENT_TIMESTAMP WHERE id=?1",
            params![i.id, i.added, i.status, i.kind, i.reason, i.updated, i.source_url, i.source_title, i.source_quote, i.source_error, i.summary, i.note, i.revision, i.origin, i.draft, i.ai_new, i.reject_reason]).map_err(db_error)?;
        Ok(())
    }
}

#[cfg(test)]
mod wikitests {
    use super::*;
    #[test]
    fn only_wikimedia() {
        for (a, b) in [
            ("en", "en.wikipedia.org"),
            (" FR ", "fr.wikipedia.org"),
            ("https://de.m.wikipedia.org/wiki/X?a=1", "de.wikipedia.org"),
            ("commons.wikimedia.org", "commons.wikimedia.org"),
            ("nl.wiktionary.org", "nl.wiktionary.org"),
            ("zh-min-nan", "zh-min-nan.wikipedia.org"),
            ("https://www.mediawiki.org/wiki/X", "www.mediawiki.org"),
            ("be.wikimedia.org", "be.wikimedia.org"),
        ] {
            assert_eq!(wikihost(a).as_deref(), Some(b), "{a}");
        }
        // Your password must never go here.
        for a in [
            "",
            "x",
            "wikipedia.org",
            "gerrit.wikimedia.org",
            "en.wikipedia.org.kwaad.com",
            "kwaad.com",
            "en.wikipedia.com",
            "https://kwaad.com/en.wikipedia.org",
            "https://en.wikipedia.org@kwaad.com/",
            "en wikipedia",
            "-a.wikipedia.org",
            "upload.wikimedia.org",
        ] {
            assert_eq!(wikihost(a), None, "{a}");
        }
    }
    #[test]
    fn never_silently_the_home_wiki() {
        let i = Settings {
            botflag: true,
            wikis: vec![
                WikiChoice {
                    host: "de.wikipedia.org".into(),
                    language: "de".into(),
                    ..Default::default()
                },
                WikiChoice {
                    host: "kwaad.com".into(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        assert_eq!(
            (i.site(), i.for_wiki("").unwrap().host()),
            ("enwiki".into(), "en.wikipedia.org".into())
        );
        let e = i.for_wiki("de.wikipedia.org").unwrap();
        assert_eq!(
            (
                e.host().as_str(),
                e.site().as_str(),
                e.wikilanguage(),
                e.botflag
            ),
            ("de.wikipedia.org", "dewiki", "de", false)
        );
        assert!(
            e.bot_allowed().is_err()
                && i.bot_allowed().is_ok()
                && Settings {
                    mainuser: "A@x".into(),
                    ..e.clone()
                }
                .as_main_account()
                .bot_allowed()
                .is_ok()
        );
        // Any wiki can be the default one, and then the Dutch Wikipedia is another wiki that keeps its built-in names.
        let french = Settings {
            api_url: "https://fr.wikipedia.org/w/api.php".into(),
            wikis: vec![WikiChoice::guess(DUTCH)],
            ..Default::default()
        }
        .at_home();
        assert_eq!((french.wikilanguage(), french.tab()), ("fr", String::new()));
        assert!(french.bot_allowed().is_ok() && french.for_wiki("").unwrap().other.is_some());
        let dutch = french.for_wiki(DUTCH).unwrap();
        assert!(dutch.other.is_none());
        assert_eq!((dutch.wikilanguage(), dutch.tab()), ("nl", DUTCH.into()));
        assert!(i.for_wiki("fr.wikipedia.org").is_err() && i.for_wiki("kwaad.com").is_err());
        let along = |h: &str| {
            Settings {
                other: Some(WikiChoice {
                    host: h.into(),
                    ..Default::default()
                }),
                ..Default::default()
            }
            .site()
        };
        assert_eq!(
            [
                along("commons.wikimedia.org"),
                along("nl.wiktionary.org"),
                along("zh-min-nan.wikipedia.org"),
                along("www.mediawiki.org"),
                along("be.wikimedia.org"),
                along("be-tarask.wikipedia.org"),
            ],
            [
                "commonswiki",
                "nlwiktionary",
                "zh_min_nanwiki",
                "mediawikiwiki",
                "bewikimedia",
                "be_x_oldwiki"
            ]
        );
    }
    #[test]
    fn sentences_per_wiki() {
        let mut i = Settings {
            wikis: vec![WikiChoice::guess("de.wikipedia.org")],
            words: vec!["nu".into()],
            ..Settings::dutch()
        };
        let de = |i: &Settings| i.for_wiki("de.wikipedia.org").unwrap().sentence_choice();
        assert_eq!(i.sentence_choice().words, ["nu"]);
        // Without a choice of your own: words in the language of the wiki, and none of the Dutch categories.
        assert!(de(&i).words.contains(&"derzeit".to_string()) && de(&i).categories.is_empty());
        let own = SentenceChoice {
            categories: vec!["Technik".into(), " ".into()],
            depth: 9,
            words: vec!["jetzt".into()],
        };
        i.set_sentence_choice("de.wikipedia.org", own.clone());
        assert_eq!(de(&i), own.clone().tidy());
        assert_eq!(
            (i.sentence_choice().words, own.tidy().depth),
            (vec!["nu".into()], 5)
        );
        // Another default wiki: both keep what they had.
        let mut moved = Settings {
            api_url: "https://de.wikipedia.org/w/api.php".into(),
            ..i.clone()
        };
        moved.wikis.push(WikiChoice::guess(DUTCH));
        moved.move_sentences(&i);
        let moved = moved.at_home();
        assert_eq!(moved.words, ["jetzt"]);
        assert!(!moved.sentences.contains_key("de.wikipedia.org"));
        assert_eq!(
            moved.for_wiki(DUTCH).unwrap().sentence_choice().words,
            ["nu"]
        );
        let local = moved.local();
        assert_eq!((local.language.as_str(), local.is_dutch()), ("de", false));
        // Settings of an older version have no such list.
        assert!(Settings::default().sentences.is_empty());
        assert!(serde_json::from_str::<Settings>("{\"words\":[]}").is_ok());
    }
    #[test]
    fn a_new_user_starts_with_a_free_ai() {
        let ai = |s: &Settings| (s.ai_route.clone(), s.model.clone());
        let d = Db::open(std::path::Path::new(":memory:")).unwrap();
        assert_eq!(
            ai(&d.settings().unwrap()),
            ("copilot".into(), "auto".into())
        );
        // Whoever already used the app keeps the AI of before.
        let before = ("claude_code".into(), "claude-sonnet-5-6".into());
        assert_eq!(ai(&Settings::dutch()), before);
        d.set_value("all", "{}").unwrap();
        assert_eq!(ai(&d.settings().unwrap()), before);
    }
    #[test]
    fn lists_belong_to_a_wiki() {
        let d = Db::open(std::path::Path::new(":memory:")).unwrap();
        let v = Find {
            sentence: "Zin".into(),
            paragraph: "Zin".into(),
            signal: "nu".into(),
            anchor: "nu".into(),
            score: 50,
        };
        let en = Find {
            sentence: "Sentence".into(),
            ..v.clone()
        };
        assert!(d.add_to(DUTCH, 1, "Gent", "A", &v).unwrap());
        assert!(!d.add_to(DUTCH, 1, "Gent", "A", &v).unwrap());
        assert!(d.add_to("en.wikipedia.org", 1, "Ghent", "A", &en).unwrap());
        let mut it = d
            .list("en.wikipedia.org", "candidate", 9)
            .unwrap()
            .remove(0);
        assert_eq!(
            (it.title.as_str(), it.wiki.as_str()),
            ("Ghent", "en.wikipedia.org")
        );
        (it.status, it.updated) = ("rejected".into(), "New".into());
        d.save(&it).unwrap();
        assert_eq!(d.sentence_examples("en.wikipedia.org").unwrap().len(), 1);
        assert!(d.sentence_examples(DUTCH).unwrap().is_empty());
        assert_eq!(
            d.counts(DUTCH).unwrap(),
            HashMap::from([("candidate".into(), 1)])
        );
        assert_eq!(d.fetch(it.id).unwrap().wiki, "en.wikipedia.org");
    }
    #[test]
    fn older_runs_keep_why_they_failed() {
        let d = Db::open(std::path::Path::new(":memory:")).unwrap();
        d.0.execute_batch("ALTER TABLE run DROP COLUMN away; INSERT INTO run(schedule_id,state,text) VALUES
            (1,'failed','Stopped. 3 pages saved automatically. No connection to Wikipedia. Check your internet connection.'),
            (1,'failed','Quarry cannot be reached. (HTTP 502)'),(1,'failed','This page is protected.')").unwrap();
        // The second time there is nothing left to do.
        for _ in 0..2 {
            later_columns(&d.0).unwrap();
            let away: String =
                d.0.query_row("SELECT group_concat(away,'') FROM run", [], |r| r.get(0))
                    .unwrap();
            assert_eq!(away, "110");
        }
    }
    #[test]
    fn opens_again_but_not_a_newer_one() {
        let path =
            std::env::temp_dir().join(format!("wikimanitas-schema-{}.db", std::process::id()));
        for _ in 0..2 {
            Db::open(&path).unwrap().set_value("a", "b").unwrap();
        }
        // A new database is English, and stays that.
        assert_eq!(
            Db::open(&path).unwrap().settings().unwrap().host(),
            "en.wikipedia.org"
        );
        let d = Db::open(&path).unwrap();
        assert_eq!(d.value("a").unwrap().as_deref(), Some("b"));
        let same: bool =
            d.0.query_row("SELECT lower('École')='école'", [], |r| r.get(0))
                .unwrap();
        assert!(same);
        // A database of version 1 gets the new column and keeps its pages.
        d.0.execute_batch("DELETE FROM setting WHERE key='all'; ALTER TABLE page DROP COLUMN source_row; ALTER TABLE item DROP COLUMN wiki; ALTER TABLE translation DROP COLUMN wiki; ALTER TABLE article DROP COLUMN wiki; ALTER TABLE publication DROP COLUMN wiki; ALTER TABLE extension DROP COLUMN places; INSERT INTO article(title) VALUES('Tram'); INSERT INTO page(task_id,title,status,summary) VALUES(1,'Gent','ready','x (AI-voorstel, nagekeken door mens)'); PRAGMA user_version=1").unwrap();
        drop(d);
        let d = Db::open(&path).unwrap();
        assert_eq!(
            d.0.query_row("SELECT title||source_row||summary FROM page", [], |r| {
                r.get::<_, String>(0)
            })
            .unwrap(),
            "Gentx"
        );
        let wiki: String =
            d.0.query_row("SELECT wiki FROM article", [], |r| r.get(0))
                .unwrap();
        assert_eq!(wiki, DUTCH);
        // Without saved settings, an older database was on the Dutch Wikipedia.
        let old = d.settings().unwrap();
        assert!(old.host() == DUTCH && old.words == starters(true).1);
        let mut new = Settings {
            api_url: Settings::default().api_url,
            ..old.clone()
        };
        new.move_sentences(&old);
        assert_eq!(new.words, starters(false).1);
        d.0.pragma_update(None, "user_version", SCHEMA + 1).unwrap();
        drop(d);
        assert!(Db::open(&path).err().unwrap().contains("newer version"));
        let _ = std::fs::remove_file(&path);
    }
}
