//! The preferences that go along in a backup for another place, and what is taken over from such a file.
//!
//! Only what is named here goes along; a setting that is new in the app stays out until somebody adds it. Never add
//! a password, key or token, an address that something is sent to, a path on this computer, or a switch that lets the
//! app do more by itself: the file can be read by others, and can come from somebody else.
use crate::db::{wikihost, Db, SentenceChoice, Settings, WikiChoice};
use crate::{wording, Res};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Kept in the storage of the window, not in the database: notifications, sound and your own pieces of text.
const WINDOW: &str = "window";
/// More, or longer, is not something you made by hand.
const MOST: usize = 500;
const LONGEST: usize = 5000;

/// A wiki without "my bot is approved here".
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Wiki {
    host: String,
    language: String,
    cat: Vec<String>,
    file: Vec<String>,
}
/// Part of the settings, with the same names. A missing one leaves what is there.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Plain {
    /// Only to know which wiki the lists below are for. Your default wiki stays as it is.
    api_url: Option<String>,
    language: Option<String>,
    letters: Option<bool>,
    shortcuts: Option<BTreeMap<String, Vec<String>>>,
    colours: Option<bool>,
    vertical_tabs: Option<bool>,
    awake: Option<bool>,
    toolbar: Option<Vec<String>>,
    toolbar_off: Option<Vec<String>>,
    start_parts: Option<Vec<String>>,
    start_off: Option<Vec<String>>,
    watch: Option<String>,
    pause: Option<u64>,
    stopswitch: Option<bool>,
    categories: Option<Vec<String>>,
    depth: Option<u32>,
    words: Option<Vec<String>>,
    sentences: BTreeMap<String, SentenceChoice>,
    max_articles: Option<usize>,
    per_round: Option<u32>,
    searches: Option<u32>,
    ai_learn: Option<bool>,
    agreements: BTreeMap<String, String>,
    wikis: Vec<Wiki>,
}
/// The place of a tab, as `favouriteOf` in src/tabs.svelte.js makes it.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Favourite {
    kind: String,
    host: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    s: Place,
    key: String,
}
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Place {
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    task: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    chat: Option<String>,
}

#[derive(Default)]
pub struct Carried {
    plain: Option<Plain>,
    wording: BTreeMap<String, wording::Own>,
    favourites: Vec<Favourite>,
    pub window: BTreeMap<String, String>,
}

fn known(host: &str) -> bool {
    wikihost(host).as_deref() == Some(host)
}
/// Texts of a sensible number and length.
fn few(mut v: Vec<String>) -> Vec<String> {
    v.retain(|t| !t.trim().is_empty() && t.len() <= LONGEST);
    v.truncate(MOST);
    v
}
/// Only the three values of the window that this file knows, if they are what they should be.
pub fn of_window(mut values: BTreeMap<String, String>) -> BTreeMap<String, String> {
    values.retain(|key, value| match key.as_str() {
        "notify" | "sound" => ["", "0", "1"].contains(&value.as_str()),
        "snippets" => match serde_json::from_str(value) {
            Ok(v) => {
                let v = few(v);
                *value = serde_json::json!(v).to_string();
                !v.is_empty()
            }
            Err(_) => false,
        },
        _ => false,
    });
    values
}
fn favourites(text: &str) -> Vec<Favourite> {
    let all: Vec<serde_json::Value> = serde_json::from_str(text).unwrap_or_default();
    let mut out: Vec<Favourite> = vec![];
    for f in all {
        let Ok(f) = serde_json::from_value::<Favourite>(f) else {
            continue;
        };
        let plain = f.s.id.as_ref().is_none_or(|i| i.is_i64() || i.is_string());
        // A page of an extension stays out: that extension may not be there.
        let good = plain && f.kind != "extension" && (f.host.is_empty() || known(&f.host));
        if good && !f.key.is_empty() && !out.iter().any(|x| x.key == f.key) {
            out.push(f);
        }
    }
    out.truncate(MOST);
    out
}

impl Carried {
    /// What there is to take along, from the database of the app or from a file. Also from a backup of before 0.22,
    /// and from a daily one: those have every setting, and the rest is not even read.
    pub fn read(db: &Db) -> Res<Self> {
        let mut plain: Option<Plain> = db.value("all")?.and_then(|s| serde_json::from_str(&s).ok());
        if let Some(p) = &mut plain {
            // An address outside Wikimedia is nobody's business, and could have a password in it.
            p.api_url = p.home().map(|host| format!("https://{host}/w/api.php"));
            p.sentences.retain(|host, _| known(host));
            p.agreements
                .retain(|host, text| known(host) && !text.trim().is_empty());
            p.wikis.retain(|w| known(&w.host));
        }
        let mut own = BTreeMap::new();
        for (key, value) in db.values("wording ")? {
            let language = key.trim_start_matches("wording ");
            let lines = serde_json::from_str(&value).unwrap_or_default();
            let lines = wording::checked(language, lines);
            if !lines.is_empty() {
                own.insert(language.to_string(), lines);
            }
        }
        let window = db.value(WINDOW)?;
        let window = window.and_then(|w| serde_json::from_str(&w).ok());
        Ok(Self {
            plain,
            wording: own,
            favourites: favourites(&db.value("favourites")?.unwrap_or_default()),
            window: of_window(window.unwrap_or_default()),
        })
    }
    /// Leaves nothing but these in the settings of a copy.
    pub fn only(&self, copy: &Db) -> Res<()> {
        let text = |v: serde_json::Result<String>| v.map_err(crate::db::db_error);
        copy.0
            .execute("DELETE FROM setting", [])
            .map_err(crate::db::db_error)?;
        if let Some(p) = &self.plain {
            copy.set_value("all", &text(serde_json::to_string(p))?)?;
        }
        for (language, lines) in &self.wording {
            let lines = text(serde_json::to_string(lines))?;
            copy.set_value(&format!("wording {language}"), &lines)?;
        }
        copy.set_value(
            "favourites",
            &text(serde_json::to_string(&self.favourites))?,
        )?;
        copy.set_value(WINDOW, &text(serde_json::to_string(&self.window))?)
    }
    /// What is in it, for the screen: the names are in src/Settings.svelte.
    pub fn parts(&self) -> Vec<&'static str> {
        let mut out = vec![];
        if let Some(p) = &self.plain {
            out.extend(["general", "publish", "sentences"]);
            if !p.agreements.is_empty() {
                out.push("agreements");
            }
            if !p.wikis.is_empty() {
                out.push("wikis");
            }
        }
        if !self.wording.is_empty() {
            out.push("wording");
        }
        if !self.favourites.is_empty() {
            out.push("favourites");
        }
        if self.window.contains_key("snippets") {
            out.push("snippets");
        }
        out
    }
    /// Takes them over in the database of the app. What is not in the file stays as it is here.
    pub fn put(&self, db: &Db) -> Res<()> {
        if let Some(p) = &self.plain {
            let mut settings = db.settings()?;
            p.put(&mut settings);
            db.save_settings(&settings)?;
        }
        for (language, lines) in &self.wording {
            let lines = serde_json::to_string(lines).map_err(crate::db::db_error)?;
            db.set_value(&format!("wording {language}"), &lines)?;
        }
        if !self.favourites.is_empty() {
            let mut all = self.favourites.clone();
            let here = favourites(&db.value("favourites")?.unwrap_or_default());
            all.extend(
                here.into_iter()
                    .filter(|f| !self.favourites.iter().any(|x| x.key == f.key)),
            );
            let all = serde_json::to_string(&all).map_err(crate::db::db_error)?;
            db.set_value("favourites", &all)?;
        }
        Ok(())
    }
}

/// Takes over your own shortcuts. Not those that publish: with a file of somebody else, an innocent key could then
/// approve an edit. The screen leaves out keys that cannot be used.
fn put_shortcuts(here: &mut BTreeMap<String, Vec<String>>, all: &BTreeMap<String, Vec<String>>) {
    const PUBLISH: [&str; 3] = ["approve", "approveany", "revert"];
    here.retain(|action, _| PUBLISH.contains(&action.as_str()));
    for (action, keys) in all.iter().take(MOST) {
        let short = action.len() <= 30 && keys.len() <= 5 && keys.iter().all(|k| k.len() <= 30);
        if short && !PUBLISH.contains(&action.as_str()) {
            here.insert(action.clone(), keys.clone());
        }
    }
}

impl Plain {
    fn home(&self) -> Option<String> {
        let url = url::Url::parse(self.api_url.as_deref()?).ok()?;
        Some(url.host_str()?.to_string()).filter(|h| known(h))
    }
    fn put(&self, s: &mut Settings) {
        self.put_window(s);
        self.put_limits(s);
        // The wikis first: the lists and tasks of the file are about them.
        self.put_wikis(s);
        self.put_sentences(s);
        for (host, text) in &self.agreements {
            if known(host) && !text.trim().is_empty() {
                s.agreements
                    .insert(host.clone(), text.chars().take(4000).collect());
            }
        }
    }

    /// How the app looks and works: shortcuts, language, buttons and the start screen.
    fn put_window(&self, s: &mut Settings) {
        let set = |to: &mut bool, from: Option<bool>| *to = from.unwrap_or(*to);
        set(&mut s.letters, self.letters);
        set(&mut s.colours, self.colours);
        set(&mut s.vertical_tabs, self.vertical_tabs);
        set(&mut s.awake, self.awake);
        set(&mut s.ai_learn, self.ai_learn);
        if let Some(all) = &self.shortcuts {
            put_shortcuts(&mut s.shortcuts, all);
        }
        if let Some(l) = self.language.as_ref().filter(|l| l.len() <= 3) {
            s.language = l.clone();
        }
        // The number of a task means another task on another computer.
        let no_task = |id: &String| !id.starts_with("task:");
        let set =
            |to: &mut Vec<String>, from: &Option<Vec<String>>, keep: &dyn Fn(&String) -> bool| {
                if let Some(from) = from {
                    *to = few(from.clone());
                    to.retain(keep);
                    to.truncate(200);
                }
            };
        set(&mut s.toolbar, &self.toolbar, &|_| true);
        set(&mut s.toolbar_off, &self.toolbar_off, &|_| true);
        set(&mut s.start_parts, &self.start_parts, &no_task);
        set(&mut s.start_off, &self.start_off, &|_| true);
        if let Some(w) = &self.watch {
            if ["preferences", "nochange", "watch"].contains(&w.as_str()) {
                s.watch = w.clone();
            }
        }
    }

    fn put_limits(&self, s: &mut Settings) {
        // A file can make the app more careful, never less.
        s.pause = s.pause.max(self.pause.unwrap_or(0).min(300));
        s.stopswitch |= self.stopswitch.unwrap_or(false);
        if let Some(n) = self.max_articles {
            s.max_articles = n.clamp(1, 50_000);
        }
        if let Some(n) = self.per_round {
            s.per_round = n.clamp(1, 100);
        }
        if let Some(n) = self.searches {
            s.searches = n.min(10);
        }
    }

    /// Adds the wikis that are not there yet. For the bot they start without approval.
    fn put_wikis(&self, s: &mut Settings) {
        let here = s.host();
        let own = self.home().map(|h| WikiChoice {
            bot: false,
            ..WikiChoice::guess(&h)
        });
        let listed = self.wikis.iter().map(|w| WikiChoice {
            host: w.host.clone(),
            language: w.language.clone(),
            bot: false,
            cat: few(w.cat.clone()),
            file: few(w.file.clone()),
        });
        for w in listed.chain(own) {
            if known(&w.host) && w.host != here && !s.wikis.iter().any(|x| x.host == w.host) {
                s.wikis.push(w);
            }
        }
    }

    /// Where to look for outdated sentences, per wiki.
    fn put_sentences(&self, s: &mut Settings) {
        let home = self.home();
        let tidy = |c: &SentenceChoice| SentenceChoice {
            categories: few(c.categories.clone()),
            depth: c.depth,
            words: few(c.words.clone()),
        };
        for (host, choice) in &self.sentences {
            if known(host) && Some(host) != home.as_ref() {
                s.set_sentence_choice(host, tidy(choice));
            }
        }
        if let (Some(home), Some(categories), Some(words)) = (home, &self.categories, &self.words) {
            let choice = SentenceChoice {
                categories: categories.clone(),
                depth: self.depth.unwrap_or(2),
                words: words.clone(),
            };
            s.set_sentence_choice(&home, tidy(&choice));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn db() -> Db {
        Db::open(std::path::Path::new(":memory:")).unwrap()
    }
    fn rows(d: &Db) -> BTreeMap<String, String> {
        d.values("").unwrap().into_iter().collect()
    }
    /// Every setting there is, each with a value of its own, and some that the app does not know.
    fn full() -> Db {
        let d = db();
        let mut all = serde_json::to_value(Settings {
            user: "Secret@bot".into(),
            mainuser: "Secret".into(),
            accounts: vec!["Secret".into()],
            oauth_client: "Secret".into(),
            risk_url: "https://secret.example".into(),
            wikidata_query: "https://secret.example".into(),
            ollama_url: "https://secret.example".into(),
            dump_path: "C:/Users/Secret".into(),
            claude_path: "C:/Users/Secret".into(),
            codex_path: "C:/Users/Secret".into(),
            copilot_path: "C:/Users/Secret".into(),
            ai_route: "secret".into(),
            model: "secret".into(),
            testmode: false,
            botflag: true,
            auto_update: false,
            versions_daily: true,
            fallback_api: true,
            openrouter_search: true,
            colours: false,
            shortcuts: [("next", "N"), ("approve", "J")]
                .map(|(a, k)| (a.to_string(), vec![k.to_string()]))
                .into(),
            pause: 30,
            categories: vec!["Coffee".into()],
            words: vec!["currently".into()],
            agreements: [("fr.wikipedia.org".to_string(), "Be short".to_string())].into(),
            wikis: vec![WikiChoice::guess("fr.wikipedia.org")],
            ..Default::default()
        })
        .unwrap();
        all["future_token"] = json!("secret");
        all["wikis"][0]["token"] = json!("secret");
        d.set_value("all", &all.to_string()).unwrap();
        d.set_value("future secret", "secret").unwrap();
        d.set_value("tabs", "secret").unwrap();
        d.set_value("favourites", r#"[{"kind":"page","host":"fr.wikipedia.org","s":{"title":"Café","token":"secret"},"key":"page Café","x":"secret"},{"kind":"page","host":"evil.example","s":{},"key":"y"}]"#).unwrap();
        d.set_value("wording fr", r#"{"undid the edit of {0} by {1}":"annulé {0} par {1}","unlinked {0}":"no place","secret":"secret"}"#).unwrap();
        d
    }
    #[test]
    fn only_what_is_named_goes_along() {
        let d = full();
        let mut c = Carried::read(&d).unwrap();
        c.window = of_window(
            [
                ("sound", "1"),
                ("snippets", r#"["{{Coffee}}"," "]"#),
                ("token", "secret"),
                ("notify", "secret"),
            ]
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .into(),
        );
        c.only(&d).unwrap();
        let rows = rows(&d);
        let names: Vec<&str> = rows.keys().map(String::as_str).collect();
        assert_eq!(names, ["all", "favourites", "window", "wording fr"]);
        let text = format!("{rows:?}");
        assert!(!text.to_lowercase().contains("secret"), "{text}");
        assert!(!text.contains("evil") && !text.contains("no place"));
        assert_eq!(
            rows["window"],
            r#"{"snippets":"[\"{{Coffee}}\"]","sound":"1"}"#
        );
        // A name that is added here has to be looked at: may others read it, and may a file of somebody else set it?
        let all: BTreeMap<String, serde_json::Value> = serde_json::from_str(&rows["all"]).unwrap();
        let names: Vec<&str> = all.keys().map(String::as_str).collect();
        assert_eq!(names.join(" "), "agreements ai_learn api_url awake categories colours depth language letters max_articles pause per_round searches sentences shortcuts start_off start_parts stopswitch toolbar toolbar_off vertical_tabs watch wikis words");
        // The copy says the same when it is read again.
        let again = Carried::read(&d).unwrap();
        assert_eq!(again.parts(), c.parts());
        assert_eq!(again.parts().len(), 8);
    }
    #[test]
    fn takes_over_preferences_but_no_powers() {
        // Straight from a database with everything in it, as in a backup of before.
        let c = Carried::read(&full()).unwrap();
        let d = db();
        c.put(&d).unwrap();
        let s = d.settings().unwrap();
        assert!(s.testmode && !s.botflag && s.auto_update && !s.versions_daily);
        assert!(!s.fallback_api && !s.openrouter_search && s.user.is_empty());
        let plain = Settings::default();
        assert_eq!(
            (&s.ai_route, &s.risk_url, &s.model, &s.ollama_url),
            (
                &plain.ai_route,
                &plain.risk_url,
                &plain.model,
                &plain.ollama_url
            )
        );
        assert!(!s.colours && s.pause == 30 && s.categories == ["Coffee"]);
        assert_eq!(s.agreements["fr.wikipedia.org"], "Be short");
        // Another key for the next page, but none for approving.
        assert!(s.shortcuts["next"] == ["N"] && s.shortcuts.len() == 1);
        assert!(s.for_wiki("fr.wikipedia.org").unwrap().bot_unconfirmed);
        assert!(rows(&d)["wording fr"].contains("annulé"));
        assert!(rows(&d)["favourites"].contains("Café"));
        // Less careful than here: that stays.
        let mut p = c.plain.clone().unwrap();
        (p.pause, p.stopswitch) = (Some(0), Some(false));
        let mut s = d.settings().unwrap();
        s.wikis[0].bot = true;
        p.put(&mut s);
        assert!(s.pause == 30 && s.stopswitch && s.wikis[0].bot && s.wikis.len() == 1);
    }
    #[test]
    fn lists_stay_with_their_wiki() {
        let d = db();
        d.set_value("all", r#"{"api_url":"https://user:secret@de.wikipedia.org/w/api.php","categories":["Kaffee"],"words":["derzeit"],"depth":9,"sentences":{"en.wikipedia.org":{"categories":["Coffee"],"words":["now"],"depth":1},"evil.example":{}}}"#).unwrap();
        let c = Carried::read(&d).unwrap();
        c.only(&d).unwrap();
        assert!(!rows(&d)["all"].contains("secret") && !rows(&d)["all"].contains("evil"));
        let mut s = Settings::default();
        c.plain.unwrap().put(&mut s);
        assert_eq!(s.host(), "en.wikipedia.org");
        assert_eq!((s.categories, s.depth), (vec!["Coffee".to_string()], 1));
        let german = &s.sentences["de.wikipedia.org"];
        assert_eq!((&german.categories[0][..], german.depth), ("Kaffee", 5));
        assert!(s
            .wikis
            .iter()
            .any(|w| w.host == "de.wikipedia.org" && !w.bot));
    }
    #[test]
    fn a_file_without_or_with_strange_preferences() {
        let d = db();
        d.0.execute("DELETE FROM setting", []).unwrap();
        assert!(Carried::read(&d).unwrap().parts().is_empty());
        d.set_value("all", r#"{"colours":"yes"}"#).unwrap();
        d.set_value("favourites", "{").unwrap();
        d.set_value("window", "[]").unwrap();
        d.set_value("wording fr", "7").unwrap();
        assert!(Carried::read(&d).unwrap().parts().is_empty());
    }
}
