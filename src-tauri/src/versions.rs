//! New versions of software on Wikidata, from the feed of Tweakers Downloads (the "Meuktracker").
//! The app only proposes, unless you schedule it to publish (`workbench/software.rs`). What it cannot be sure about,
//! such as an item with several current versions, it leaves to you.
use crate::days;
use crate::error::{Error, Kind};
use crate::{
    db::{Db, Settings},
    progress::report,
    release::{self, Release},
    rules::fixes::first_upper,
    source,
    state::AppState,
    wdlang, wdwrite,
    wiki::Wiki,
    wikidata, Res,
};
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use tauri::{AppHandle, State};

const FEED: &str = "https://tweakers.net/feeds/meuktracker.xml";
pub(crate) const SITE: &str = "https://tweakers.net/";
/// Software version identifier.
const VERSION: &str = "P348";
const STABLE: &str = "Q2804309";
/// Items with every version since the first one are large, so a few at a time.
const AT_ONCE: usize = 10;

lazy!(ITEM, r"(?s)<item>(.*?)</item>");
lazy!(NUMBER, r"(?i)^v?\d[\w.+-]*$");
lazy!(DOTTED, r"(?i)^v?\d+(?:\.\d+)+");
lazy!(PIECE, r"\d+|\p{L}+");
lazy!(
    TRIAL,
    r"(?i)(?:^|[^\p{L}])(?:alpha|beta|rc|preview|pre|dev|nightly|canary|insider|test|snapshot|milestone)(?:[^\p{L}]|$)|\d[ab]\d"
);
// Words that belong to a version. Any other word means that the title says something more.
lazy!(
    PART,
    r"(?i)^\(?(?:v|version|build|update|hotfix|patch|sp|r|rev|revision|release|final|stable|lts|esr|alpha|beta|rc|preview|pre|dev|nightly|canary|insider|test|snapshot|milestone|[a-z])\d*[.)]?$"
);

/// One article in the feed.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Article {
    url: String,
    title: String,
    /// When Tweakers wrote about it. That is not always the day of the release.
    day: String,
}
/// An item, and what it says now.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Found {
    id: String,
    label: String,
    description: String,
    /// The versions that count as current there.
    now: Vec<String>,
    /// Its repository on GitHub, or empty.
    repo: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Row {
    name: String,
    version: String,
    article: Article,
    item: Option<Found>,
    state: Standing,
    /// The day of the release, or empty, and the page where the app looked for it.
    released: String,
    maker: Option<Release>,
    /// The app has looked for that day by itself. After that it only looks again when you ask for it.
    #[serde(default)]
    tried: bool,
}
impl Row {
    pub(crate) fn found(&mut self, r: Release) {
        self.released.clone_from(&r.day);
        self.maker = Some(r);
    }
    pub(crate) fn tried(&mut self) {
        self.tried = true;
    }
}
/// The list as it was the last time the app looked.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Saved {
    /// Seconds since 1970.
    looked: i64,
    rows: Vec<Row>,
}
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Standing {
    /// Newer than what Wikidata has.
    New,
    /// Wikidata has this one already.
    There,
    /// Wikidata has a newer one.
    Older,
    /// The item has several current versions, for example per system.
    Several,
    /// A version to try out.
    Trial,
    /// The title is about more than one version.
    Unclear,
    /// No item found.
    Unknown,
}

/// The value of a tag in the feed, without the escapes.
fn tag(item: &str, name: &str) -> Option<String> {
    let v = item
        .split_once(&format!("<{name}>"))?
        .1
        .split_once(&format!("</{name}>"))?
        .0
        .trim();
    let v = v
        .strip_prefix("<![CDATA[")
        .and_then(|v| v.strip_suffix("]]>"))
        .unwrap_or(v);
    Some(html_escape::decode_html_entities(v).trim().to_string())
}
/// "Software-update - qBittorrent 5.3.2" is qBittorrent, version 5.3.2.
fn split(title: &str) -> Option<(String, String)> {
    let t = title.split_once(" - ").map_or(title, |x| x.1);
    let words: Vec<&str> = t.split_whitespace().collect();
    let mut at = (1..words.len()).find(|i| NUMBER.is_match(words[*i]))?;
    // In "Visual Studio 2026 18.1" and "Paint 3D 6.2" the first number belongs to the name.
    if !DOTTED.is_match(words[at]) && words.get(at + 1).is_some_and(|w| DOTTED.is_match(w)) {
        at += 1;
    }
    let version = words[at..].join(" ");
    let version = version.strip_prefix(['v', 'V']).unwrap_or(&version);
    Some((words[..at].join(" "), version.into()))
}
/// Whether this is one version, and nothing more.
fn single(version: &str) -> bool {
    version
        .split_whitespace()
        .all(|w| NUMBER.is_match(w) || PART.is_match(w))
        && version.chars().any(|c| c.is_ascii_digit())
        && version.chars().count() <= 60
}
/// The newest version of each program in the feed.
fn feed(xml: &str) -> Vec<Row> {
    let mut out: Vec<Row> = vec![];
    for c in ITEM.captures_iter(xml) {
        let (Some(title), Some(url)) = (tag(&c[1], "title"), tag(&c[1], "link")) else {
            continue;
        };
        let Some((name, version)) = split(&title).filter(|_| url.starts_with(SITE)) else {
            continue;
        };
        let day = tag(&c[1], "pubDate")
            .and_then(|d| jiff::fmt::rfc2822::parse(&d).ok())
            .map_or(String::new(), |d| d.date().to_string());
        let state = if !single(&version) {
            Standing::Unclear
        } else if TRIAL.is_match(&version) {
            Standing::Trial
        } else {
            Standing::Unknown
        };
        let row = Row {
            name,
            version,
            article: Article { url, title, day },
            item: None,
            state,
            released: String::new(),
            maker: None,
            tried: false,
        };
        let same = out
            .iter_mut()
            .find(|r| r.name == row.name && r.state == row.state);
        match same {
            Some(r) if numbers(&row.version) > numbers(&r.version) => *r = row,
            Some(_) => {}
            None => out.push(row),
        }
    }
    out
}

/// A version as numbers to compare: 1.1.1w is 1, 1, 1, 23. Zeros at the end mean nothing.
pub(crate) fn numbers(version: &str) -> Vec<u64> {
    let v = version.trim().to_lowercase();
    let v = v.strip_prefix('v').unwrap_or(&v);
    let mut out: Vec<u64> = PIECE
        .find_iter(v)
        .filter_map(|m| {
            let s = m.as_str();
            let b = s.as_bytes();
            if b[0].is_ascii_digit() {
                Some(s.parse().unwrap_or(u64::MAX))
            } else if b.len() == 1 && b[0].is_ascii_lowercase() && b[0] != b'v' {
                Some(u64::from(b[0] - b'a') + 1)
            } else {
                None
            }
        })
        .collect();
    while out.last() == Some(&0) {
        out.pop();
    }
    out
}
fn value(c: &Value) -> &str {
    c["mainsnak"]["datavalue"]["value"].as_str().unwrap_or("")
}
/// Whether a statement is about a version for everybody. Without a kind, the version itself tells.
fn is_stable(c: &Value) -> bool {
    let kinds = c["qualifiers"]["P548"].as_array();
    let kinds: Vec<_> = kinds
        .into_iter()
        .flatten()
        .map(|k| wikidata::raw(&k["datavalue"]))
        .collect();
    kinds.iter().any(|k| k == STABLE) || (kinds.is_empty() && !TRIAL.is_match(value(c)))
}
fn versions(claims: &Value) -> Vec<&Value> {
    claims[VERSION]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["rank"] != "deprecated" && !value(c).is_empty())
        .collect()
}
/// Where a version stands next to what the item has, and which statements it takes the place of.
fn compare<'a>(claims: &'a Value, version: &str) -> (Standing, Vec<&'a Value>) {
    let all = versions(claims);
    let own = numbers(version);
    if all.iter().any(|c| {
        value(c).eq_ignore_ascii_case(version)
            || (numbers(value(c)) == own && !TRIAL.is_match(value(c)))
    }) {
        return (Standing::There, vec![]);
    }
    let stable: Vec<_> = all.into_iter().filter(|c| is_stable(c)).collect();
    // "AIMP for Android v2.71 - build 559" cannot be compared.
    let readable = |c: &Value| single(value(c));
    if stable
        .iter()
        .any(|c| readable(c) && numbers(value(c)) > own)
    {
        return (Standing::Older, vec![]);
    }
    let now: Vec<_> = stable
        .into_iter()
        .filter(|c| c["rank"] == "preferred")
        .collect();
    // P400 is the platform and P306 the operating system: the others may still be on the old version.
    let bound = |c: &Value| {
        ["P400", "P306"]
            .iter()
            .any(|p| !c["qualifiers"][p].is_null())
    };
    if now.len() > 1 || now.iter().any(|c| bound(c) || !readable(c)) {
        return (Standing::Several, vec![]);
    }
    (Standing::New, now)
}
/// The versions to show: those with priority, or else the highest one.
fn current(claims: &Value) -> Vec<String> {
    let all = versions(claims);
    let first: Vec<String> = all
        .iter()
        .filter(|c| c["rank"] == "preferred")
        .map(|c| value(c).to_string())
        .collect();
    if first.is_empty() {
        let highest = all.iter().max_by_key(|c| numbers(value(c)));
        return highest.map(|c| value(c).to_string()).into_iter().collect();
    }
    first
}
/// Tweakers writes "5.40 build 2732" where the item may write 5.40.2726. The way of the item goes first.
fn styled(version: &str, claims: &Value) -> String {
    let now = current(claims);
    if !now.is_empty() && !now.iter().any(|v| v.contains(' ')) {
        return version.replace(" build ", ".");
    }
    version.into()
}
fn found(id: &str, e: &Value, language: &str) -> Found {
    Found {
        id: id.into(),
        label: wikidata::named(e, "labels", language),
        description: wikidata::named(e, "descriptions", language),
        now: current(&e["claims"]),
        repo: e["claims"]["P1324"]
            .as_array()
            .into_iter()
            .flatten()
            .map(value)
            .find(|u| release::repo(u).is_some())
            .unwrap_or("")
            .into(),
    }
}

/// Which item a program was found to be, or which one you chose.
fn key(name: &str) -> String {
    format!("software:{}", name.to_lowercase())
}
/// The item that you chose or saved yourself for a program: from then on the app no longer guesses.
fn sure_key(name: &str) -> String {
    format!("software-sure:{}", name.to_lowercase())
}
/// Tweakers writes an apostrophe as ’, and Wikidata often as '.
fn plain(name: &str) -> String {
    name.replace('’', "'")
}
/// Items of articles with these titles: one question for all of them.
async fn by_title(w: &Wiki, site: &str, names: &[String]) -> Res<HashMap<String, String>> {
    let mut out = HashMap::new();
    for part in names.chunks(50) {
        let titles: Vec<String> = part.iter().map(|n| first_upper(&plain(n))).collect();
        let v = w
            .query(&[
                ("action", "wbgetentities"),
                ("sites", site),
                ("titles", &titles.join("|")),
                ("props", "sitelinks"),
                ("sitefilter", site),
            ])
            .await?;
        for (id, e) in v["entities"].as_object().into_iter().flatten() {
            let title = e["sitelinks"][site]["title"].as_str().unwrap_or("");
            if let Some(i) = titles.iter().position(|t| t == title) {
                out.insert(part[i].clone(), id.clone());
            }
        }
    }
    Ok(out)
}
/// Items with exactly this name, in capitals or not.
async fn by_name(w: &Wiki, name: &str) -> Res<Vec<String>> {
    let name = plain(name);
    let v = w
        .query(&[
            ("action", "wbsearchentities"),
            ("search", &name),
            ("language", "en"),
            ("type", "item"),
            ("limit", "7"),
        ])
        .await?;
    Ok(v["search"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| {
            [&r["match"]["text"], &r["label"]]
                .iter()
                .any(|t| t.as_str().unwrap_or("").to_lowercase() == name.to_lowercase())
        })
        .filter_map(|r| r["id"].as_str().map(String::from))
        .collect())
}

/// Looks items up, and keeps what was read.
struct Search<'a> {
    app: Option<&'a AppHandle>,
    state: Option<&'a AppState>,
    wiki: Wiki,
    language: &'a str,
    items: HashMap<String, Value>,
}
impl Search<'_> {
    fn stopped(&self) -> bool {
        self.state.is_some_and(|s| s.stop.load(SeqCst))
    }
    fn tell(&self, n: usize, total: usize) {
        if let Some(a) = self.app {
            report(a, "Looking up items on Wikidata".into(), n, total);
        }
    }
    async fn read(&mut self, ids: &[String]) -> Res<()> {
        let mut seen = HashSet::new();
        let ids: Vec<String> = ids
            .iter()
            .filter(|i| !self.items.contains_key(*i) && seen.insert(*i))
            .cloned()
            .collect();
        for (n, part) in ids.chunks(AT_ONCE).enumerate() {
            if self.stopped() {
                break;
            }
            self.tell(n * AT_ONCE, ids.len());
            let props = "labels|descriptions|claims";
            let e = wikidata::entities(&self.wiki, part, props, "", self.language).await?;
            self.items.extend(e);
        }
        Ok(())
    }
    fn has_versions(&self, id: &str) -> bool {
        self.items
            .get(id)
            .is_some_and(|e| !versions(&e["claims"]).is_empty())
    }
    /// The item of each program. Only items that have a version already: "fish" is also an animal.
    async fn all(
        &mut self,
        names: &[String],
        mut known: HashMap<String, String>,
    ) -> Res<HashMap<String, String>> {
        let ids: Vec<String> = known.values().cloned().collect();
        self.read(&ids).await?;
        for site in ["enwiki", "nlwiki"] {
            let left: Vec<String> = names
                .iter()
                .filter(|n| !known.contains_key(*n))
                .cloned()
                .collect();
            let hits = by_title(&self.wiki, site, &left).await?;
            let ids: Vec<String> = hits.values().cloned().collect();
            self.read(&ids).await?;
            known.extend(hits.into_iter().filter(|(_, id)| self.has_versions(id)));
        }
        let left: Vec<&String> = names.iter().filter(|n| !known.contains_key(*n)).collect();
        let mut hits = vec![];
        for (i, n) in left.iter().enumerate() {
            if self.stopped() {
                break;
            }
            self.tell(i, left.len());
            hits.push(((*n).clone(), by_name(&self.wiki, n).await?));
        }
        let ids: Vec<String> = hits.iter().flat_map(|h| h.1.clone()).collect();
        self.read(&ids).await?;
        for (name, mut ids) in hits {
            ids.retain(|i| self.has_versions(i));
            // Two programs with one name: you choose.
            if let [id] = ids.as_slice() {
                known.insert(name, id.clone());
            }
        }
        Ok(known)
    }
}
fn fill(rows: &mut [Row], known: &HashMap<String, String>, s: &Search) {
    for r in rows.iter_mut().filter(|r| r.state == Standing::Unknown) {
        let Some((id, e)) = known.get(&r.name).and_then(|i| Some((i, s.items.get(i)?))) else {
            continue;
        };
        r.item = Some(found(id, e, s.language));
        r.version = styled(&r.version, &e["claims"]);
        r.state = compare(&e["claims"], &r.version).0;
    }
}
fn remembered(db: &Db, names: &[String]) -> Res<HashMap<String, String>> {
    let mut out = HashMap::new();
    for n in names {
        if let Some(id) = db.value(&key(n))?.filter(|i| wikidata::is_item(i)) {
            out.insert(n.clone(), id);
        }
    }
    Ok(out)
}
pub(crate) fn local() -> bool {
    cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some()
}
fn address() -> String {
    local()
        .then(|| std::env::var("WIKIMANITAS_VERSIONS").ok())
        .flatten()
        .unwrap_or_else(|| FEED.into())
}

fn unreachable() -> Error {
    Error::new(Kind::SourceAway, "Tweakers cannot be reached.")
}
const LIST: &str = "versions";
/// What nobody saved within this many days leaves the list.
const KEPT: i64 = 30;
/// Not quite a day, so that it can be at the same hour every day. Also in Versions.svelte.
const AGAIN: i64 = 20 * 3600;

fn saved(db: &Db) -> Res<Saved> {
    let old = db.value(LIST)?;
    Ok(old
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default())
}
fn save(db: &Db, s: &Saved) -> Res<()> {
    db.set_value(LIST, &serde_json::to_string(s).map_err(|e| e.to_string())?)
}
/// Changes one line of the list.
pub(crate) fn change(db: &Db, article: &str, how: impl FnOnce(&mut Row)) -> Res<()> {
    let mut s = saved(db)?;
    if let Some(r) = s.rows.iter_mut().find(|r| r.article.url == article) {
        how(r);
        save(db, &s)?;
    }
    Ok(())
}
fn count(s: &Saved) -> usize {
    s.rows.iter().filter(|r| r.state == Standing::New).count()
}
/// What is no longer in the feed and was not saved yet, to look at again.
fn waiting(old: &[Row], fresh: &[Row], today: Date) -> Vec<Row> {
    let recent =
        |r: &Row| days::read(&r.article.day).is_some_and(|d| days::between(d, today) <= KEPT);
    old.iter()
        .filter(|r| r.state == Standing::New && recent(r))
        .filter(|r| !fresh.iter().any(|f| f.name == r.name))
        .map(|r| Row {
            item: None,
            state: Standing::Unknown,
            ..r.clone()
        })
        .collect()
}
/// Keeps what is known about a line. `before` is the list from before the app looked, and `now` that of this moment:
/// what you saved in between is not new any more.
fn keep(rows: &mut [Row], before: &[Row], now: &[Row]) {
    let find = |all: &[Row], r: &Row| all.iter().find(|o| o.article.url == r.article.url).cloned();
    for r in rows {
        let Some(o) = find(now, r) else { continue };
        r.tried |= o.tried;
        if r.maker.is_none() {
            (r.maker, r.released) = (o.maker, o.released);
        }
        let was_new = find(before, r).is_some_and(|b| b.state == Standing::New);
        if was_new && o.state == Standing::There {
            (r.state, r.item) = (o.state, o.item);
        }
    }
}

/// What Tweakers wrote about lately, next to what Wikidata has.
#[tauri::command]
pub async fn versions_list(
    app: AppHandle,
    state: State<'_, AppState>,
    wiki: String,
) -> Res<Vec<Row>> {
    let _busy = state.start()?;
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    Ok(look_again(Some(&app), &state, &settings).await?.rows)
}
/// The list of the last time, for when you open the screen.
#[tauri::command]
pub fn versions_saved(state: State<AppState>) -> Res<Saved> {
    saved(&state.db())
}
/// How many new versions wait for you. With `look`, the app first looks again if that is due and you asked for it.
/// This runs beside your work: it is not a task that you see or stop, and it never saves anything on Wikidata.
#[tauri::command]
pub async fn versions_daily(state: State<'_, AppState>, look: bool) -> Res<usize> {
    static BUSY: AtomicBool = AtomicBool::new(false);
    let (settings, old) = {
        let db = state.db();
        (db.settings()?, saved(&db)?)
    };
    let since = days::seconds() - old.looked;
    let due = settings.versions_daily && !(0..AGAIN).contains(&since);
    if !look || !due || BUSY.swap(true, SeqCst) {
        return Ok(count(&old));
    }
    let r = look_again(None, &state, &settings).await;
    BUSY.store(false, SeqCst);
    r.map(|s| count(&s))
}
/// Makes the list again and keeps it. Without `app` nobody waits for it, so it shows no progress.
async fn look_again(app: Option<&AppHandle>, state: &AppState, settings: &Settings) -> Res<Saved> {
    let xml = source::fetch(&address(), local())
        .await
        .map_err(|_| unreachable())?;
    let mut rows = feed(&xml);
    if rows.is_empty() {
        return Err("Unreadable answer from Tweakers.".into());
    }
    let before = saved(&state.db())?.rows;
    let fresh = rows.len();
    let today = days::today();
    rows.extend(waiting(&before, &rows, today));
    let names: Vec<String> = rows
        .iter()
        .filter(|r| r.state == Standing::Unknown)
        .map(|r| r.name.clone())
        .collect();
    let old = remembered(&state.db(), &names)?;
    let mut s = Search {
        app,
        state: app.map(|_| state),
        wiki: wikidata::client(settings)?,
        language: wdlang::of(settings),
        items: HashMap::new(),
    };
    let known = s.all(&names, old.clone()).await?;
    for (n, id) in known.iter().filter(|(n, _)| !old.contains_key(*n)) {
        state.db().set_value(&key(n), id)?;
    }
    fill(&mut rows, &known, &s);
    // Of what left the feed, only what can still be added is of use.
    let mut nr = 0;
    rows.retain(|r| {
        nr += 1;
        nr <= fresh || r.state == Standing::New
    });
    keep(&mut rows, &before, &saved(&state.db())?.rows);
    for r in &mut rows {
        let repo = r.item.as_ref().map_or("", |i| &i.repo);
        if r.state == Standing::New && r.released.is_empty() && !repo.is_empty() {
            if let Some(d) = release::on_github(repo, &r.version).await {
                r.found(d);
            }
        }
    }
    let out = Saved {
        looked: days::seconds(),
        rows,
    };
    save(&state.db(), &out)?;
    Ok(out)
}

#[derive(Serialize)]
pub struct Look {
    version: String,
    item: Found,
    state: Standing,
}
/// You chose the item of a program yourself. The app remembers it for the next version.
#[tauri::command]
pub async fn versions_item(
    state: State<'_, AppState>,
    wiki: String,
    name: String,
    version: String,
    id: String,
    article: String,
) -> Res<Look> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    if !wikidata::is_item(&id) {
        return Err("First choose an item.".into());
    }
    let e = wdwrite::read(&settings, &id, "labels|descriptions|claims").await?;
    state.db().set_value(&key(&name), &id)?;
    state.db().set_value(&sure_key(&name), &id)?;
    let l = Look {
        version: styled(&version, &e["claims"]),
        item: found(&id, &e, wdlang::of(&settings)),
        state: compare(&e["claims"], &version).0,
    };
    change(&state.db(), &article, |r| {
        r.version.clone_from(&l.version);
        r.item = Some(l.item.clone());
        r.state = l.state;
        (r.maker, r.released, r.tried) = (None, String::new(), false);
    })?;
    Ok(l)
}

fn day(d: Date) -> Value {
    json!({"type": "time", "value": {"time": format!("+{:04}-{:02}-{:02}T00:00:00Z", d.year(), d.month(), d.day()), "timezone": 0, "before": 0, "after": 0, "precision": 11, "calendarmodel": "http://www.wikidata.org/entity/Q1985727"}})
}
/// A source: address, title, the language of the title, and the day it was written.
struct Page<'a> {
    url: &'a str,
    title: &'a str,
    language: &'a str,
    written: Option<Date>,
}
/// The new version with its sources. It gets priority, and the version it replaces becomes a normal one; its sources stay.
fn statements(
    version: &str,
    released: Option<Date>,
    sources: &[Page],
    today: Date,
    replaced: &[&Value],
) -> Vec<Value> {
    let snak = |p: &str, w: &Value| json!([wdwrite::snak(p, w)]);
    let text = |s: &str| json!({"type": "string", "value": s});
    let mut c = json!({"mainsnak": wdwrite::snak(VERSION, &text(version)), "type": "statement", "rank": "preferred"});
    c["qualifiers"] = json!({"P548": snak("P548", &json!({"type": "wikibase-entityid", "value": {"entity-type": "item", "id": STABLE}}))});
    if let Some(d) = released {
        c["qualifiers"]["P577"] = snak("P577", &day(d));
    }
    let reference = |p: &Page| {
        let mut s = json!({"P854": snak("P854", &text(p.url)), "P813": snak("P813", &day(today))});
        let title: String = p.title.trim().chars().take(250).collect();
        if !title.is_empty() {
            s["P1476"] = snak(
                "P1476",
                &json!({"type": "monolingualtext", "value": {"text": title, "language": p.language}}),
            );
        }
        if let Some(d) = p.written {
            s["P577"] = snak("P577", &day(d));
        }
        json!({"snaks": s})
    };
    c["references"] = sources.iter().map(reference).collect();
    replaced
        .iter()
        .map(|x| {
            let mut x = (*x).clone();
            x["rank"] = json!("normal");
            x
        })
        .chain([c])
        .collect()
}
fn date(s: &str) -> Res<Option<Date>> {
    if s.trim().is_empty() {
        return Ok(None);
    }
    days::read(s.trim())
        .map(Some)
        .ok_or("This date is unreadable. Write for example 1950-05-03, 1950-05 or 1950.".into())
}
/// What is wrong with this version next to what the item has now.
fn refusal(state: Standing) -> Option<&'static str> {
    match state {
        Standing::New => None,
        Standing::There => Some("This value is already on Wikidata."),
        Standing::Older => Some("Wikidata already has a newer version."),
        _ => {
            Some("This item has several current versions. Open the item and add the version there.")
        }
    }
}

/// Adds one version, after a click. `released` is the day of the release, or empty. `maker` is the page where that day was found.
#[tauri::command]
pub async fn versions_add(
    state: State<'_, AppState>,
    wiki: String,
    id: String,
    version: String,
    released: String,
    url: String,
    title: String,
    written: String,
    maker: String,
    maker_title: String,
) -> Res<String> {
    let settings: Settings = state.db().settings()?.for_wiki(&wiki)?.as_main_account();
    let a = Addition {
        id: &id,
        version: version.trim(),
        released: &released,
        url: &url,
        title: &title,
        written: &written,
        maker: &maker,
        maker_title: &maker_title,
    };
    add(&state, &settings, &a).await?;
    if settings.testmode {
        return Ok(format!("Test mode: {id} was not changed."));
    }
    let db = state.db();
    if let Some(r) = saved(&db)?.rows.iter().find(|r| r.article.url == url) {
        db.set_value(&sure_key(&r.name), &id)?;
    }
    Ok(format!("{id}: saved on Wikidata."))
}

/// One version to add, with its sources.
struct Addition<'a> {
    id: &'a str,
    version: &'a str,
    released: &'a str,
    url: &'a str,
    title: &'a str,
    written: &'a str,
    maker: &'a str,
    maker_title: &'a str,
}
/// In test mode this checks everything and changes nothing.
async fn add(state: &AppState, settings: &Settings, a: &Addition<'_>) -> Res<()> {
    let (id, version, url) = (a.id, a.version, a.url);
    if !wikidata::is_item(id) {
        return Err("First choose an item.".into());
    }
    if !single(version) || TRIAL.is_match(version) {
        return Err("Enter one finished version, for example 5.3.2.".into());
    }
    if !url.starts_with(SITE) {
        return Err("The source is not a web address.".into());
    }
    wdwrite::check_source(a.maker)?;
    let today = days::today();
    let released = date(a.released)?;
    if released.is_some_and(|d| d > today) {
        return Err("The day of the release is in the future.".into());
    }
    let _slot = state.saving.lock().await;
    // Somebody else may have been first since the list was made.
    let item = wdwrite::read(settings, id, "info|claims").await?;
    let (standing, replaced) = compare(&item["claims"], version);
    if let Some(e) = refusal(standing) {
        return Err(e.into());
    }
    if settings.testmode {
        return Ok(());
    }
    let mut sources = vec![Page {
        url,
        title: a.title,
        language: "nl",
        written: date(a.written).unwrap_or(None),
    }];
    if !a.maker.is_empty() {
        // The maker goes first. In which language that page is, is unknown.
        let page = Page {
            url: a.maker,
            title: a.maker_title,
            language: "und",
            written: None,
        };
        sources.insert(0, page);
    }
    let claims = statements(version, released, &sources, today, &replaced);
    wdwrite::edit(
        state,
        settings,
        id,
        item["lastrevid"].as_i64().unwrap_or(0),
        &json!({"claims": claims}),
        &logged(version),
        "",
    )
    .await?;
    change(&state.db(), url, |r| {
        r.version = version.into();
        r.state = Standing::There;
        if let Some(i) = &mut r.item {
            i.now = vec![version.into()];
        }
    })
}
/// What the log says about this edit.
fn logged(version: &str) -> String {
    format!("software version identifier ({VERSION}): {version}")
}

/// A version that Wikidata does not have yet, for a scheduled task.
pub(crate) struct New {
    row: Row,
    item: Found,
}
impl New {
    pub(crate) fn title(&self) -> String {
        format!("{} {}", self.row.name, self.row.version)
    }
    pub(crate) fn item(&self) -> &str {
        &self.item.id
    }
}
/// How many versions wait for you.
pub(crate) fn waiting_for_you(db: &Db) -> Res<usize> {
    Ok(count(&saved(db)?))
}
/// Looks at Tweakers and Wikidata again, and gives what is new.
pub(crate) async fn look(app: &AppHandle, state: &AppState, settings: &Settings) -> Res<Vec<New>> {
    let rows = look_again(Some(app), state, settings).await?.rows;
    let new = rows.into_iter().filter(|r| r.state == Standing::New);
    Ok(new
        .filter_map(|row| {
            let item = row.item.clone()?;
            Some(New { row, item })
        })
        .collect())
}
/// Why this version waits for you and is not published by itself. The item was found by its name, and that can be wrong.
pub(crate) fn doubt(db: &Db, v: &New) -> Res<Option<&'static str>> {
    let New { row, item } = v;
    // Somebody took it away again: a bot that puts it back starts an edit war.
    let before: bool = db
        .0
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM publication WHERE translation=-1 AND title=?1 AND summary=?2)",
            [&item.id, &logged(&row.version)],
            |r| r.get(0),
        )
        .map_err(|e| format!("Database: {e}"))?;
    if before {
        return Ok(Some(
            "The app added this version before, and it was removed.",
        ));
    }
    if row.version.contains(' ') {
        return Ok(Some("Check first how Wikidata writes this version."));
    }
    // The item itself names the repository that has this release, so it is about the same program.
    let of = |u: &str| release::repo(&u.to_lowercase());
    let same = row
        .maker
        .as_ref()
        .is_some_and(|m| !m.day.is_empty() && of(&m.url).is_some() && of(&m.url) == of(&item.repo));
    if same || db.value(&sure_key(&row.name))?.as_ref() == Some(&item.id) {
        return Ok(None);
    }
    Ok(Some("The app is not sure that this is the right program. Save it yourself once, and the next versions go by themselves."))
}
pub(crate) async fn publish(state: &AppState, settings: &Settings, v: &New) -> Res<()> {
    let New { row, item } = v;
    let maker = row.maker.as_ref().filter(|m| !m.day.is_empty());
    let a = Addition {
        id: &item.id,
        version: &row.version,
        released: &row.released,
        url: &row.article.url,
        title: &row.article.title,
        written: &row.article.day,
        maker: maker.map_or("", |m| &m.url),
        maker_title: maker.map_or("", |m| &m.title),
    };
    add(state, settings, &a).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim(version: &str, rank: &str, kind: &str) -> Value {
        let mut c = json!({"id": format!("Q1${version}"), "rank": rank, "mainsnak": {"snaktype": "value", "datavalue": {"type": "string", "value": version}}, "references": [{"hash": "x"}]});
        if !kind.is_empty() {
            c["qualifiers"] = json!({"P548": [{"datavalue": {"type": "wikibase-entityid", "value": {"id": kind}}}]});
        }
        c
    }
    fn item(all: &[(&str, &str, &str)]) -> Value {
        json!({"P348": all.iter().map(|c| claim(c.0, c.1, c.2)).collect::<Vec<_>>()})
    }

    #[test]
    fn names_and_versions() {
        for (title, name, version) in [
            (
                "Software-update - qBittorrent 5.3.2",
                "qBittorrent",
                "5.3.2",
            ),
            (
                "Software-update - foobar2000 2.26.5",
                "foobar2000",
                "2.26.5",
            ),
            ("Software-update - 7-Zip 26.01", "7-Zip", "26.01"),
            ("Software-update - The Bat! 12.5", "The Bat!", "12.5"),
            (
                "Firmware-update - QNAP QTS 5.2.11.3715",
                "QNAP QTS",
                "5.2.11.3715",
            ),
            (
                "Software-update - AIMP 5.40 build 2732",
                "AIMP",
                "5.40 build 2732",
            ),
            (
                "Software-update - System Cleanup 2026-12-23",
                "System Cleanup",
                "2026-12-23",
            ),
            (
                "Software-update - Visual Studio 2026 18.1",
                "Visual Studio 2026",
                "18.1",
            ),
            ("Software-update - Fan Control v290", "Fan Control", "290"),
        ] {
            assert_eq!(split(title), Some((name.into(), version.into())));
            assert!(single(version), "{version}");
        }
        assert_eq!(split("Software-update - Windows"), None);
        for v in ["6.7 / Web 6.6.2 / FTL 6.9.1", "7.5 for Android", "x"] {
            assert!(!single(v), "{v}");
        }
        for v in ["163.0b7", "27.2 Beta1", "6.0 RC 2", "4.0-rc1", "1.0 alpha"] {
            assert!(TRIAL.is_match(v), "{v}");
        }
        for v in ["5.40 build 2732", "1.1.1w", "3.0 Update 2"] {
            assert!(!TRIAL.is_match(v), "{v}");
        }
    }
    #[test]
    fn order_of_versions() {
        for (a, b) in [
            ("5.3.10", "5.3.9"),
            ("1.1.1w", "1.1.1"),
            ("2026.4", "2026.3"),
            ("5.40 build 2732", "5.40 build 2731"),
        ] {
            assert!(numbers(a) > numbers(b), "{a} {b}");
        }
        assert_eq!(numbers("16.0"), numbers("v16"));
        assert_eq!(numbers("5.40 build 2732"), numbers("5.40.2732"));
    }
    #[test]
    fn the_feed() {
        let item = |t: &str, u: &str| {
            format!("<item><title>{t}</title><link>{u}</link><pubDate>Mon, 28 Dec 2026 00:30:00 +0100</pubDate></item>")
        };
        let xml = [
            item(
                "Software-update - Tom &amp; Co 1.2",
                "https://tweakers.net/downloads/1/a.html",
            ),
            item(
                "Software-update - Tom &amp; Co 1.10",
                "https://tweakers.net/downloads/2/b.html",
            ),
            item("Software-update - Elsewhere 1.0", "https://example.org/"),
            item(
                "Software-update - Firefox 163.0 beta 7",
                "https://tweakers.net/downloads/3/c.html",
            ),
        ]
        .concat();
        let r = feed(&xml);
        assert_eq!(r.len(), 2);
        assert_eq!(
            (r[0].name.as_str(), r[0].version.as_str()),
            ("Tom & Co", "1.10")
        );
        // The day in the Netherlands, not in Greenwich.
        assert_eq!(r[0].article.day, "2026-12-28");
        assert_eq!(r[1].state, Standing::Trial);
    }
    #[test]
    fn next_to_the_item() {
        let of = |c: &[(&str, &str, &str)], v: &str| compare(&item(c), v).0;
        let one = [("5.3.1", "preferred", STABLE), ("5.3.0", "normal", STABLE)];
        assert_eq!(of(&one, "5.3.2"), Standing::New);
        assert_eq!(of(&one, "5.3"), Standing::There);
        assert_eq!(of(&one, "5.2.9"), Standing::Older);
        assert_eq!(of(&[], "1.0"), Standing::New);
        // LibreOffice: a long-term version and a beta stand beside it, and stay.
        let office = [
            ("26.2.7", "preferred", "Q6736813"),
            ("27.2 Beta1", "preferred", "Q3295609"),
            ("26.8.4", "preferred", STABLE),
        ];
        let (c, v) = (item(&office), "26.8.5");
        let (state, replaced) = compare(&c, v);
        assert_eq!(state, Standing::New);
        assert_eq!(
            replaced.iter().map(|c| value(c)).collect::<Vec<_>>(),
            ["26.8.4"]
        );
        assert_eq!(of(&office, "26.2.8"), Standing::Older);
        // The finished version is not there because its beta is.
        assert_eq!(of(&office, "27.2"), Standing::New);
        // Nobody gave the newer one priority yet.
        let behind = [("2.0", "preferred", STABLE), ("3.0", "normal", STABLE)];
        assert_eq!(of(&behind, "2.5"), Standing::Older);
        let two = [("7.1", "preferred", STABLE), ("6.9", "preferred", STABLE)];
        assert_eq!(of(&two, "7.2"), Standing::Several);
        let mut phone = item(&[("7.1", "preferred", STABLE)]);
        phone["P348"][0]["qualifiers"]["P400"] = json!([{}]);
        assert_eq!(compare(&phone, "7.2").0, Standing::Several);
        let aimp = [
            ("AIMP for Android v2.71 - build 559", "normal", STABLE),
            ("5.40.2726", "preferred", STABLE),
        ];
        assert_eq!(of(&aimp, "5.40 build 2732"), Standing::New);
        assert_eq!(styled("5.40 build 2732", &item(&aimp)), "5.40.2732");
        assert_eq!(styled("5.40 build 2732", &item(&[])), "5.40 build 2732");
    }
    #[test]
    fn what_is_saved() {
        let c = item(&[("5.3.1", "preferred", STABLE)]);
        let replaced = compare(&c, "5.3.2").1;
        let d = |s| date(s).unwrap();
        let article = [Page {
            url: "https://tweakers.net/downloads/1/a.html",
            title: "Titel",
            language: "nl",
            written: d("2026-12-27"),
        }];
        let s = statements("5.3.2", None, &article, d("2026-12-28").unwrap(), &replaced);
        // The old one keeps its id and sources, and loses only its priority.
        assert_eq!(s[0]["rank"], "normal");
        assert_eq!(
            (&s[0]["id"], &s[0]["references"]),
            (&c["P348"][0]["id"], &c["P348"][0]["references"])
        );
        assert_eq!(
            (value(&s[1]), &s[1]["rank"]),
            ("5.3.2", &json!("preferred"))
        );
        // The day of the article belongs to the source. It is not the day of the release.
        assert!(s[1]["qualifiers"]["P577"].is_null());
        let source = &s[1]["references"][0]["snaks"];
        assert_eq!(wikidata::raw(&source["P577"][0]["datavalue"]), "2026-12-27");
        assert_eq!(source["P1476"][0]["datavalue"]["value"]["language"], "nl");
        let s = statements(
            "5.3.2",
            d("2026-12-26"),
            &article,
            d("2026-12-28").unwrap(),
            &[],
        );
        assert_eq!(
            wikidata::raw(&s[0]["qualifiers"]["P577"][0]["datavalue"]),
            "2026-12-26"
        );
    }
    #[test]
    fn from_day_to_day() {
        let row = |name: &str, day: &str, state| Row {
            name: name.into(),
            version: "1.0".into(),
            article: Article {
                url: format!("{SITE}{name}"),
                title: String::new(),
                day: day.into(),
            },
            item: None,
            state,
            released: String::new(),
            maker: None,
            tried: false,
        };
        let (new, there) = (Standing::New, Standing::There);
        let old = [
            row("waits", "2026-12-20", new),
            row("saved", "2026-12-20", there),
            row("again", "2026-12-20", new),
            row("forgotten", "2026-10-20", new),
        ];
        let feed = [row("again", "2026-12-28", new)];
        let w = waiting(&old, &feed, "2026-12-28".parse().unwrap());
        assert_eq!(
            w.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(),
            ["waits"]
        );
        // Saved while the app was looking; and one that was there before and was reverted since.
        let before = [row("a", "", new), row("b", "", there)];
        let mut now = [row("a", "", there), row("b", "", there)];
        now[1].released = "2026-12-24".into();
        now[1].tried = true;
        let mut rows = [row("a", "", new), row("b", "", new)];
        keep(&mut rows, &before, &now);
        assert_eq!((rows[0].state, rows[1].state), (there, new));
        assert_eq!(rows[1].released, "2026-12-24");
        assert!(rows[1].tried && !rows[0].tried);
        // The list survives a restart, and a newer app that knows more.
        let db = Db::open(std::path::Path::new(":memory:")).unwrap();
        assert_eq!(count(&saved(&db).unwrap()), 0);
        let s = Saved {
            looked: 5,
            rows: rows.to_vec(),
        };
        save(&db, &s).unwrap();
        change(&db, &rows[1].article.url, |r| r.state = there).unwrap();
        let s = saved(&db).unwrap();
        assert_eq!((s.looked, count(&s)), (5, 0));
        db.set_value(LIST, "[]").unwrap();
        assert_eq!(saved(&db).unwrap().rows.len(), 0);
    }
    #[test]
    fn publishes_only_what_is_certain() {
        let db = Db::open(std::path::Path::new(":memory:")).unwrap();
        let new = |version: &str, repo: &str, maker: &str| New {
            row: Row {
                name: "Tool".into(),
                version: version.into(),
                article: Article {
                    url: format!("{SITE}1"),
                    title: String::new(),
                    day: String::new(),
                },
                item: None,
                state: Standing::New,
                released: String::new(),
                maker: Some(Release {
                    day: "2026-12-24".into(),
                    url: maker.into(),
                    title: String::new(),
                }),
                tried: false,
            },
            item: Found {
                id: "Q1".into(),
                label: String::new(),
                description: String::new(),
                now: vec![],
                repo: repo.into(),
            },
        };
        let (repo, page) = (
            "https://github.com/a/Tool",
            "https://github.com/A/tool/releases/tag/v2",
        );
        let sure = |v: &New| doubt(&db, v).unwrap().is_none();
        assert!(sure(&new("2.0", repo, page)));
        // The page of Tweakers led to another program than the item is about.
        assert!(!sure(&new(
            "2.0",
            repo,
            "https://github.com/b/tool/releases"
        )));
        assert!(!sure(&new("2.0", "", "https://tool.example/news")));
        assert!(!sure(&new("2.0 build 7", repo, page)));
        // You chose this item yourself, and not another one.
        db.set_value(&sure_key("tool"), "Q2").unwrap();
        assert!(!sure(&new("2.0", "", page)));
        db.set_value(&sure_key("tool"), "Q1").unwrap();
        assert!(sure(&new("2.0", "", page)));
        // It was there before, so somebody removed it.
        db.0.execute(
            "INSERT INTO publication(translation,title,summary) VALUES(-1,'Q1',?1)",
            [logged("2.0")],
        )
        .unwrap();
        assert!(!sure(&new("2.0", repo, page)) && sure(&new("2.1", repo, page)));
    }
    /// Reads the real feed and the real Wikidata, and changes nothing: `cargo test --lib versions_live -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "uses the network"]
    async fn versions_live() {
        let mut rows = feed(&source::fetch(FEED, false).await.unwrap());
        let names: Vec<String> = rows
            .iter()
            .filter(|r| r.state == Standing::Unknown)
            .map(|r| r.name.clone())
            .collect();
        let mut s = Search {
            app: None,
            state: None,
            wiki: Wiki::new(&wikidata::api(), "").unwrap(),
            language: "en",
            items: HashMap::new(),
        };
        let known = s.all(&names, HashMap::new()).await.unwrap();
        fill(&mut rows, &known, &s);
        for r in rows {
            println!("{:?}\t{} {}\t{:?}", r.state, r.name, r.version, r.item);
        }
    }
}
