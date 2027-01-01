//! Five small things: improvements where a newcomer can see and undo a mistake easily. It finds them, and later tells
//! what became of them. It never publishes: each edit goes the same way as every other edit by hand.
use crate::{
    check, claims, customs,
    db::{db_error, Db, Settings},
    disambig::{self, Choice, LINK},
    links,
    progress::report,
    rules::{fixes::first_upper, phrases},
    scan,
    state::AppState,
    templates, wdlang,
    wiki::Wiki,
    wikidata, Res,
};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use tauri::{AppHandle, State};

/// The easiest one first.
const KINDS: [&str; 5] = ["description", "meaning", "orphan", "deadlink", "markup"];
const GOAL: usize = 5;
const ROUNDS: usize = 4;
/// Of one kind, so that the five differ. Only when there would be fewer than five otherwise, there are more.
const SAME: usize = 2;
/// Rounds in all, when the first ones did not give five.
const LONGEST: usize = 10;
/// Whether a search is going on, so that another window does not take it for one that was interrupted.
static SEARCHING: AtomicBool = AtomicBool::new(false);
/// Links that are visited in one round. Every one is a request to another website.
const VISITS: usize = 40;
/// Days after which an edit is no longer looked up.
const DAYS: i64 = 90;

/// One improvement.
#[derive(Serialize, Clone, Debug, Default)]
pub struct Small {
    pub kind: String,
    /// The page that changes. For a description it is the article that the item is about.
    pub title: String,
    /// The text it was found in.
    pub old: String,
    /// The text with the improvement, if there is only one way.
    pub updated: String,
    /// Where it is, as a reader sees it.
    pub context: String,
    /// In the language of the wiki.
    pub summary: String,
    /// A link that leads to a list of meanings: as it is in the text, and which one among the same.
    pub raw: String,
    pub nr: usize,
    pub label: String,
    pub choices: Vec<Choice>,
    pub url: String,
    pub archive: String,
    /// The article that nothing links to, or the item on Wikidata.
    pub target: String,
    /// What that article is about.
    pub about: String,
    /// The line with the mistake, and what is wrong.
    pub line: String,
    pub remark: String,
}

/// One that is on your screen already.
#[derive(Deserialize)]
pub struct Known {
    kind: String,
    title: String,
}

struct Article {
    title: String,
    text: String,
}

/// Mistakes that you can see and repair within one line.
fn easy(remark: &str) -> bool {
    [
        "Bold text is not",
        "Italic text is not",
        "[[ is not closed",
        "]] has no",
        "This footnote is empty",
    ]
    .iter()
    .any(|s| remark.starts_with(s))
}
/// A mistake in an ordinary line of text.
fn markup(a: &Article, language: &str) -> Option<Small> {
    let units: Vec<u16> = a.text.encode_utf16().collect();
    let hidden = scan::mask(&a.text);
    let c = check::check(&a.text);
    c.errors.iter().filter(|e| easy(&e.text)).find_map(|e| {
        let at = String::from_utf16_lossy(units.get(..e.at)?).len();
        if hidden.get(at) == Some(&true) {
            return None;
        }
        let begin = a.text[..at].rfind('\n').map_or(0, |i| i + 1);
        let end = a.text[at..].find('\n').map_or(a.text.len(), |i| at + i);
        let line = &a.text[begin..end];
        // Another line like this one would make the place unclear, and a long one is no small thing.
        let fits = line.chars().count() <= 700 && a.text.matches(line).count() == 1;
        (fits && !line.starts_with(['|', '!', '{'])).then(|| Small {
            kind: "markup".into(),
            title: a.title.clone(),
            old: a.text.clone(),
            line: line.into(),
            remark: e.text.clone(),
            summary: phrases::translate("repaired wiki syntax", language),
            ..Default::default()
        })
    })
}
/// The first place where a text mentions a title without a link, and the text with that link.
fn linked(text: &str, title: &str) -> Option<(String, usize)> {
    let mut first = title.chars();
    let c = first.next()?;
    let rest = first.as_str();
    let linked_already = LINK
        .captures_iter(text)
        .any(|l| first_upper(l[1].trim()) == title);
    if linked_already {
        return None;
    }
    let m = scan::mask(text);
    let links: Vec<std::ops::Range<usize>> = LINK
        .find_iter(text)
        .map(|l| l.range())
        .chain(
            text.match_indices('[')
                .filter_map(|(i, _)| Some(i..i + text[i..].find([']', '\n'])?)),
        )
        .collect();
    text.match_indices(rest).find_map(|(i, _)| {
        let begin = text[..i]
            .char_indices()
            .next_back()
            .filter(|(_, x)| x.to_lowercase().eq(c.to_lowercase()))?
            .0;
        let end = i + rest.len();
        let word = |x: Option<char>| x.is_some_and(|x| x.is_alphanumeric() || x == '-');
        let line = text[..begin].rfind('\n').map_or(0, |n| n + 1);
        let bold = text[..begin].ends_with("'''");
        let free = !m[begin]
            && !word(text[..begin].chars().next_back())
            && !word(text[end..].chars().next())
            && !text[line..].starts_with(['=', '|', '!', '{'])
            && !links.iter().any(|l| l.contains(&begin))
            && !bold;
        free.then(|| {
            (
                format!(
                    "{}[[{}]]{}",
                    &text[..begin],
                    &text[begin..end],
                    &text[end..]
                ),
                begin,
            )
        })
    })
}
/// The sentence around a place, or the paragraph if it is in no sentence.
fn around(text: &str, at: usize, language: &str) -> String {
    let units = text[..at].encode_utf16().count();
    claims::at(text, units, language).map_or(String::new(), |c| c.sentence)
}
/// The first sentences of an article.
fn intro(text: &str, language: &str, n: usize) -> String {
    let all = claims::sentences(text, language).into_iter().take(n);
    all.map(|c| c.sentence).collect::<Vec<_>>().join(" ")
}
/// Whether a title is clear enough to look for in another text: no "Mercury (planet)", year or word of three letters.
fn searchable(title: &str) -> bool {
    title.chars().count() > 5
        && title.contains(' ')
        && !title.contains(['(', '"', ':', '/'])
        && !title.chars().next().is_some_and(|c| c.is_ascii_digit())
}

/// What one search needs, so that each kind can be looked for in the same way.
struct Search<'a> {
    settings: &'a Settings,
    wiki: &'a Wiki,
    language: &'a str,
    stop: &'a AtomicBool,
    choices: tokio::sync::Mutex<HashMap<String, Vec<Choice>>>,
    /// Pages that are left alone: you worked on them, or skipped them.
    done: HashSet<String>,
    /// The kinds you chose.
    kinds: Vec<&'static str>,
    /// How many of one kind are useful.
    most: usize,
    /// The first `known` are on your screen already, and only have a kind and a title here.
    found: Vec<Small>,
    known: usize,
    /// Keeps what there is so far, for when the app closes.
    save: &'a (dyn Fn(&[Small]) + Sync),
}
impl Search<'_> {
    fn stopped(&self) -> bool {
        self.stop.load(SeqCst)
    }
    fn add(&mut self, s: Small) {
        self.found.push(s);
        (self.save)(&five(&self.found, self.known));
    }
    /// Whether another one of this kind is useful.
    fn wants(&self, kind: &str) -> bool {
        !self.stopped()
            && self.kinds.contains(&kind)
            && self.found.iter().filter(|s| s.kind == kind).count() < self.most
    }
    fn free(&self, title: &str) -> bool {
        !self.done.contains(title) && !self.found.iter().any(|s| s.title == title)
    }
    /// One of each kind, or simply five once it has looked further than the first articles.
    fn enough(&self, round: usize) -> bool {
        self.found.len() >= GOAL
            && (round > 0
                || self
                    .kinds
                    .iter()
                    .all(|k| self.found.iter().any(|s| s.kind == *k)))
    }
    /// Articles where the rare kinds are more likely. The search engine may refuse this, and then there is only less to find.
    async fn likely(&self, subject: &str) -> Vec<String> {
        let mut out = vec![];
        let marked = match self.language {
            _ if !self.kinds.contains(&"orphan") => "",
            "en" => "hastemplate:Orphan",
            "fr" => "hastemplate:Orphelin",
            _ => "",
        };
        // A link that is still open at the end of the line.
        let open = if subject.is_empty() || !self.kinds.contains(&"markup") {
            ""
        } else {
            r"insource:/\[\[[^\[\]|]{2,40}\n/"
        };
        for (query, max) in [(marked, 30), (open, 20)] {
            if !query.is_empty() && !self.stopped() {
                let query = format!("{subject} {query}");
                out.extend(
                    self.wiki
                        .list("random_search", &query, "0", max, 0, || self.stopped())
                        .await
                        .unwrap_or_default(),
                );
            }
        }
        out
    }
    /// The titles to look at. About a subject these are the best results, in another order each time.
    async fn titles(&self, subject: &str) -> Res<Vec<String>> {
        let stop = || self.stopped();
        if subject.is_empty() {
            return self
                .wiki
                .list("random", "", "0", 50 * LONGEST, 0, stop)
                .await;
        }
        use std::hash::{BuildHasher, RandomState};
        let mut all = self.wiki.list("search", subject, "0", 400, 0, stop).await?;
        let dice = RandomState::new();
        all.sort_by_cached_key(|t| dice.hash_one(t));
        let mut out = self.likely(subject).await;
        out.extend(all);
        let mut seen = HashSet::new();
        out.retain(|t| seen.insert(t.clone()));
        Ok(out)
    }
    /// The articles of these titles that somebody can edit without getting in the way.
    async fn articles(&self, titles: &[String]) -> Res<Vec<Article>> {
        let locked = self.wiki.locked(titles).await?;
        let mut seen = HashSet::new();
        Ok(self
            .wiki
            .pages(titles)
            .await?
            .into_iter()
            .map(|(_, p)| Article {
                title: p.title,
                text: p.text,
            })
            .filter(|a| {
                !locked.contains(&a.title)
                    && !scan::is_redirect(&a.text)
                    && scan::in_use(&a.text).is_none()
                    && !templates::is_disambiguation(&a.text)
                    && !customs::is_deliberate(&a.title)
                    && seen.insert(a.title.clone())
            })
            .collect())
    }
    async fn descriptions(&mut self, all: &[Article]) -> Res<()> {
        if !self.wants("description") {
            return Ok(());
        }
        let titles: Vec<String> = all.iter().map(|a| a.title.clone()).collect();
        let ids = self.wiki.wikidata_ids(&titles).await?;
        let language = wdlang::of(self.settings);
        let list: Vec<String> = ids.values().cloned().collect();
        let site = self.settings.site();
        let items = wikidata::entities(
            &wikidata::client(self.settings)?,
            &list,
            "descriptions",
            &site,
            language,
        )
        .await?;
        for a in all {
            let Some((id, e)) = ids.get(&a.title).and_then(|id| Some((id, items.get(id)?))) else {
                continue;
            };
            if !self.wants("description")
                || !self.free(&a.title)
                || self.done.contains(id)
                || !wikidata::text(e, "descriptions", language).is_empty()
            {
                continue;
            }
            // Somebody has to be able to tell what it is about without knowing the subject.
            let first = intro(&a.text, self.language, 2);
            if first.is_empty() {
                continue;
            }
            self.add(Small {
                kind: "description".into(),
                title: a.title.clone(),
                context: first,
                target: id.clone(),
                ..Default::default()
            });
        }
        Ok(())
    }
    async fn meanings(&mut self, all: &[Article]) -> Res<()> {
        for a in all.iter().take(15) {
            if !self.wants("meaning") {
                break;
            }
            if !self.free(&a.title) {
                continue;
            }
            let v = disambig::find(self.wiki, &a.text, &a.title, &[], &self.choices, None).await?;
            // With one or very many meanings the choice is no small thing.
            let Some(l) = v.into_iter().find(|l| {
                (2..=15).contains(&l.choices.len())
                    && l.context.chars().count() > 50
                    && !l.context.contains("[[")
                    && !l.context.contains('|')
            }) else {
                continue;
            };
            self.add(Small {
                kind: "meaning".into(),
                title: a.title.clone(),
                old: a.text.clone(),
                context: l.context,
                raw: l.raw,
                nr: l.nr,
                label: l.label,
                target: l.target,
                choices: l.choices,
                ..Default::default()
            });
        }
        Ok(())
    }
    async fn orphans(&mut self, all: &[Article]) -> Res<()> {
        if !self.wants("orphan") {
            return Ok(());
        }
        let titles: Vec<String> = all
            .iter()
            .map(|a| a.title.clone())
            .filter(|t| searchable(t) && !self.done.contains(t))
            .collect();
        for lonely in self.wiki.orphans(&titles).await?.into_iter().take(12) {
            if !self.wants("orphan") {
                break;
            }
            let query = format!("\"{lonely}\" -linksto:\"{lonely}\"");
            let mut titles = self
                .wiki
                .list("search", &query, "0", 8, 0, || self.stopped())
                .await?;
            titles.retain(|t| *t != lonely && self.free(t));
            if titles.is_empty() {
                continue;
            }
            for a in self.articles(&titles).await? {
                let Some((updated, at)) = linked(&a.text, &lonely) else {
                    continue;
                };
                let context = around(&a.text, at, self.language);
                if context.is_empty() {
                    continue;
                }
                self.add(Small {
                    kind: "orphan".into(),
                    title: a.title,
                    old: a.text,
                    updated,
                    context,
                    summary: format!("+ [[{lonely}]]"),
                    about: all
                        .iter()
                        .find(|x| x.title == lonely)
                        .map_or(String::new(), |x| intro(&x.text, self.language, 1)),
                    target: lonely,
                    ..Default::default()
                });
                break;
            }
        }
        Ok(())
    }
    fn markups(&mut self, all: &[Article]) {
        for a in all {
            if self.wants("markup") && self.free(&a.title) {
                if let Some(s) = markup(a, self.language) {
                    self.add(s);
                }
            }
        }
    }
    async fn dead(&mut self, all: &[Article], local: bool) {
        let mut left = VISITS;
        for a in all {
            if left == 0 || !self.wants("deadlink") {
                break;
            }
            if !self.free(&a.title) {
                continue;
            }
            let Some(d) =
                links::first_dead(&self.settings.real_host(), &a.text, local, &mut left).await
            else {
                continue;
            };
            self.add(Small {
                kind: "deadlink".into(),
                title: a.title.clone(),
                old: a.text.clone(),
                updated: d.text,
                context: around(&a.text, d.at, self.language),
                url: d.url,
                archive: d.archive,
                summary: phrases::translate("archive link for 1 dead link", self.language),
                ..Default::default()
            });
        }
    }
    /// Looks at these articles. `visit`: also at the websites they lead to, which takes the longest.
    async fn round(&mut self, titles: &[String], visit: bool, local: bool) -> Res<()> {
        let all = self.articles(titles).await?;
        self.descriptions(&all).await?;
        self.meanings(&all).await?;
        self.markups(&all);
        self.orphans(&all).await?;
        if visit {
            self.dead(&all, local).await;
        }
        Ok(())
    }
    /// Goes through the titles until there are five, or nothing is left to look at.
    async fn all(&mut self, titles: &[String], local: bool, tell: impl Fn(usize)) -> Res<()> {
        let parts: Vec<&[String]> = titles.chunks(50).take(LONGEST).collect();
        let same = same(self.kinds.len());
        let mut failed = false;
        for (step, r) in plan(parts.len(), self.kinds.len()).into_iter().enumerate() {
            if self.stopped() || (!r.differ && self.found.len() >= GOAL) {
                break;
            }
            tell(step);
            self.most = if r.differ { same } else { GOAL };
            match self.round(parts[r.part], r.visit, local).await {
                // What was found before the wiki or the connection failed is still useful.
                Err(e) if self.found.len() == self.known => return Err(e),
                Err(_) if failed => break,
                r => failed = r.is_err(),
            }
            if r.differ && self.enough(r.part) {
                break;
            }
        }
        Ok(())
    }
}
/// The kinds to look for, the easiest one first. Without a choice that is all of them.
fn chosen(kinds: &[String]) -> Vec<&'static str> {
    let on = |k: &&str| kinds.is_empty() || kinds.iter().any(|x| x == k);
    let v: Vec<_> = KINDS.into_iter().filter(on).collect();
    if v.is_empty() {
        KINDS.into()
    } else {
        v
    }
}
/// How many of one kind there may be at first: with fewer kinds more, or there would never be five.
fn same(kinds: usize) -> usize {
    SAME.max(GOAL.div_ceil(kinds.max(1)))
}
/// One look at a part of the titles.
#[derive(Debug, PartialEq)]
struct Look {
    part: usize,
    /// Whether the five have to differ still.
    differ: bool,
    /// Whether to visit the websites that the articles lead to.
    visit: bool,
}
/// First five that differ. Then the same articles again and the next ones, now with more of one kind.
fn plan(parts: usize, kinds: usize) -> Vec<Look> {
    let first = parts.min(ROUNDS);
    // With one kind there could be five at once, so a second look gives nothing new.
    let from = if same(kinds) == GOAL { first } else { 0 };
    let begin = (0..first).map(|part| Look {
        part,
        differ: true,
        visit: true,
    });
    let more = (from..parts).map(|part| Look {
        part,
        differ: false,
        // It takes long, and with all kinds the others fill the gap.
        visit: part >= first && kinds < KINDS.len(),
    });
    begin.chain(more).collect()
}
/// One of each kind, then second ones, and so on until there are five. The first `known` count, but are left out.
fn five(found: &[Small], known: usize) -> Vec<Small> {
    let mut turns: Vec<(usize, usize, &Small)> = vec![];
    for (k, kind) in KINDS.iter().enumerate() {
        let of = found.iter().enumerate().filter(|(_, s)| s.kind == *kind);
        let new = of.enumerate().filter(|(_, (i, _))| *i >= known);
        turns.extend(new.map(|(turn, (_, s))| (turn, k, s)));
    }
    turns.sort_by_key(|(turn, k, _)| (*turn, *k));
    turns.truncate(GOAL.saturating_sub(known));
    turns.sort_by_key(|(turn, k, _)| (*k, *turn));
    turns.into_iter().map(|(.., s)| s.clone()).collect()
}

/// Titles that need no second look: what you did or skipped here, and pages with a draft of yours.
fn finished(db: &Db, host: &str) -> Res<HashSet<String>> {
    let read = |sql: &str, value: &str| -> Res<Vec<String>> {
        let mut q = db.0.prepare(sql).map_err(db_error)?;
        let rows = q.query_map([value], |r| r.get(0)).map_err(db_error)?;
        rows.collect::<Result<_, _>>().map_err(db_error)
    };
    let mut out: HashSet<String> = read("SELECT title FROM small WHERE wiki=?1", host)?
        .into_iter()
        .collect();
    out.extend(read("SELECT title FROM page WHERE status IN ('ready','trial','saving') AND (draft<>'' OR updated<>old) AND task_id IN (SELECT id FROM task WHERE single=1 AND wiki=?1)", host)?);
    Ok(out)
}

/// Five small things about a subject, or about anything if it is empty. When you stop, you get what there is.
/// With `known` it fills those up to five, and gives only the new ones. `ai`: whether you wanted the AI to work them out.
#[tauri::command]
pub async fn five_find(
    app: AppHandle,
    state: State<'_, AppState>,
    wiki: String,
    subject: String,
    kinds: Vec<String>,
    known: Vec<Known>,
    ai: bool,
) -> Res<Vec<Small>> {
    let _busy = state.start()?;
    let _work = crate::running::long(crate::running::Kind::Five);
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let client = Wiki::new(&settings.api_url, &settings.user)?;
    let local = cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some();
    let done = finished(&state.db(), &settings.host())?;
    let kinds = chosen(&kinds);
    let key = found_key(&state.db(), &wiki)?;
    // An earlier search that was interrupted stays until this one finds something.
    let save = |list: &[Small]| {
        if !list.is_empty() {
            let part = json!({"subject": subject.trim(), "kinds": kinds, "ai": ai, "list": list});
            let _ = state.db().set_value(&key, &part.to_string());
        }
    };
    let mut s = Search {
        settings: &settings,
        wiki: &client,
        language: settings.wikilanguage(),
        stop: &state.stop,
        choices: Default::default(),
        done,
        kinds: kinds.clone(),
        most: SAME,
        known: known.len(),
        found: known
            .into_iter()
            .map(|k| Small {
                kind: k.kind,
                title: k.title,
                ..Default::default()
            })
            .collect(),
        save: &save,
    };
    // Most searches end within the first rounds; a longer one gets a longer bar.
    let tell = |n: usize| {
        let all = if n < ROUNDS { ROUNDS } else { ROUNDS + LONGEST };
        report(&app, "Looking for small things".into(), n, all)
    };
    tell(0);
    SEARCHING.store(true, SeqCst);
    let r = async {
        let titles = s.titles(subject.trim()).await?;
        s.all(&titles, local, tell).await
    }
    .await;
    SEARCHING.store(false, SeqCst);
    r?;
    Ok(five(&s.found, s.known))
}

/// The round you are in, as the screen wrote it; empty if there is none.
fn round_key(db: &Db, wiki: &str) -> Res<String> {
    Ok(format!("five {}", db.settings()?.for_wiki(wiki)?.host()))
}
/// What a search found that has not come to the screen yet.
fn found_key(db: &Db, wiki: &str) -> Res<String> {
    Ok(format!(
        "five found {}",
        db.settings()?.for_wiki(wiki)?.host()
    ))
}
/// `searched`: what the last search found is in this round, so it need not be kept apart any longer.
fn keep(db: &Db, wiki: &str, round: &str, searched: bool) -> Res<()> {
    db.set_value(&round_key(db, wiki)?, round)?;
    if searched {
        db.set_value(&found_key(db, wiki)?, "")?;
    }
    Ok(())
}
#[tauri::command]
pub fn five_keep(
    state: State<AppState>,
    wiki: String,
    round: String,
    searched: Option<bool>,
) -> Res<()> {
    keep(&state.db(), &wiki, &round, searched.unwrap_or(false))
}
/// What was kept of last time, both as JSON.
#[derive(Serialize)]
pub struct Kept {
    round: Option<String>,
    /// From a search that was interrupted.
    found: Option<String>,
}
#[tauri::command]
pub fn five_kept(state: State<AppState>, wiki: String) -> Res<Kept> {
    let db = state.db();
    Ok(Kept {
        round: db.value(&round_key(&db, &wiki)?)?,
        found: if SEARCHING.load(SeqCst) {
            None
        } else {
            db.value(&found_key(&db, &wiki)?)?
        },
    })
}

/// Remembers what you did with one: `published` gives the revision to look up later. Without that it was skipped, or only tried.
#[tauri::command]
pub fn five_done(
    state: State<AppState>,
    wiki: String,
    title: String,
    kind: String,
    item: String,
    published: bool,
) -> Res<()> {
    let db = state.db();
    let host = db.settings()?.for_wiki(&wiki)?.host();
    let rev = if published {
        revision(&db, &host, &title, &item)?
    } else {
        None
    };
    let name = if item.is_empty() { &title } else { &item };
    db.0.execute(
        "INSERT INTO small(wiki,title,kind,rev) VALUES(?1,?2,?3,?4)",
        params![host, name, kind, rev],
    )
    .map_err(db_error)?;
    Ok(())
}
/// The revision that was just made.
fn revision(db: &Db, host: &str, title: &str, item: &str) -> Res<Option<i64>> {
    let r = if item.is_empty() {
        db.0.query_row("SELECT new_revision FROM page WHERE title=?1 AND status='published' AND task_id IN (SELECT id FROM task WHERE single=1 AND wiki=?2)", [title, host], |r| r.get(0))
    } else {
        db.0.query_row("SELECT rev FROM publication WHERE translation=-1 AND title=?1 ORDER BY id DESC LIMIT 1", [item], |r| r.get(0))
    };
    Ok(r.optional().map_err(db_error)?.flatten())
}

/// An improvement that is no longer there.
#[derive(Serialize, Debug)]
pub struct Undone {
    title: String,
    kind: String,
    rev: i64,
    user: String,
    comment: String,
}
#[derive(Serialize, Debug, Default)]
pub struct Fate {
    total: usize,
    standing: usize,
    undone: Vec<Undone>,
}
/// What became of the improvements you published here. A page that is gone does not count.
#[tauri::command]
pub async fn five_fate(state: State<'_, AppState>, wiki: String) -> Res<Fate> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let rows: Vec<(String, String, i64)> = {
        let db = state.db();
        let mut q = db.0.prepare("SELECT title,kind,rev FROM small WHERE wiki=?1 AND rev IS NOT NULL AND made > date('now', ?2) ORDER BY id DESC LIMIT 200").map_err(db_error)?;
        let r = q
            .query_map(params![settings.host(), format!("-{DAYS} days")], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .map_err(db_error)?;
        r.collect::<Result<_, _>>().map_err(db_error)?
    };
    let mut out = Fate::default();
    let (items, pages): (Vec<_>, Vec<_>) = rows.into_iter().partition(|r| r.1 == "description");
    for (list, client) in [
        (pages, Wiki::new(&settings.api_url, &settings.user)?),
        (items, wikidata::client(&settings)?),
    ] {
        if list.is_empty() {
            continue;
        }
        let revs: Vec<i64> = list.iter().map(|r| r.2).collect();
        let now = client.fates(&revs).await?;
        for (title, kind, rev) in list {
            match now.get(&rev) {
                None => continue,
                Some(false) => out.standing += 1,
                Some(true) => {
                    let (user, comment) = client.undone_by(&title, rev).await.unwrap_or_default();
                    out.undone.push(Undone {
                        title,
                        kind,
                        rev,
                        user,
                        comment,
                    });
                }
            }
            out.total += 1;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn links_the_first_mention() {
        let of = |t: &str| linked(t, "Night train").map(|x| x.0);
        assert_eq!(
            of("A night train and a Night train.").as_deref(),
            Some("A [[night train]] and a Night train.")
        );
        // Not in a heading, a template, a file, another link or a longer word.
        let t = "== Night train ==\n{{x|night train}} [[Night trains|night train]] [http://a.b night train] night trains, [[File:a.jpg|thumb|night train]]";
        assert_eq!(of(t), None);
        assert_eq!(
            of(&format!("{t}\nThe night train.")),
            Some(format!("{t}\nThe [[night train]]."))
        );
        assert_eq!(of("A [[night train]] and a night train."), None);
        assert_eq!(linked("Een é.", "É"), Some(("Een [[é]].".into(), 4)));
        assert!(
            searchable("Night train")
                && !searchable("Mercury (planet)")
                && !searchable("Coffee")
                && !searchable("1999 in music")
        );
    }
    #[test]
    fn only_easy_mistakes_in_one_line() {
        let find = |t: &str| {
            markup(
                &Article {
                    title: "A".into(),
                    text: t.into(),
                },
                "en",
            )
        };
        let s = find("É first.\n\nThis is '''bold text.\nEnd.").unwrap();
        assert_eq!(
            (s.line.as_str(), s.remark.as_str()),
            (
                "This is '''bold text.",
                "Bold text is not closed on this line."
            )
        );
        assert_eq!(s.summary, "repaired wiki syntax");
        // The same line twice, a table, and a mistake that needs more than one line.
        assert!(find("An ''x.\nAn ''x.").is_none());
        assert!(find("{|\n| An ''x\n|}").is_none());
        assert!(find("Text.<ref name=\"a\" />").is_none());
        assert!(find("All is '''well'''.").is_none());
    }
    #[test]
    fn five_of_different_kinds() {
        let s = |kind: &str, title: &str| Small {
            kind: kind.into(),
            title: title.into(),
            ..Default::default()
        };
        let v = five(
            &[
                s("markup", "a"),
                s("markup", "b"),
                s("meaning", "c"),
                s("meaning", "d"),
                s("description", "e"),
                s("description", "f"),
                s("orphan", "g"),
            ],
            0,
        );
        assert_eq!(
            v.iter().map(|x| x.title.as_str()).collect::<Vec<_>>(),
            ["e", "f", "c", "g", "a"]
        );
        assert!(five(&[], 0).is_empty());
        // With only two kinds there are five too.
        let v = five(
            &[
                s("orphan", "a"),
                s("description", "b"),
                s("description", "c"),
                s("orphan", "d"),
                s("description", "e"),
                s("description", "f"),
            ],
            0,
        );
        assert_eq!(
            v.iter().map(|x| x.title.as_str()).collect::<Vec<_>>(),
            ["b", "c", "e", "a", "d"]
        );
        // What you have already counts, and does not come again. Other kinds go first.
        let v = five(
            &[
                s("description", "a"),
                s("orphan", "b"),
                s("description", "c"),
                s("orphan", "d"),
                s("markup", "e"),
                s("description", "f"),
            ],
            2,
        );
        assert_eq!(
            v.iter().map(|x| x.title.as_str()).collect::<Vec<_>>(),
            ["c", "d", "e"]
        );
        assert!(five(&v, 3).is_empty());
    }
    #[test]
    fn fewer_kinds_still_give_five() {
        let of = |v: &[&str]| chosen(&v.iter().map(|x| x.to_string()).collect::<Vec<_>>());
        assert_eq!(of(&[]), KINDS);
        assert_eq!(of(&["unknown"]), KINDS);
        assert_eq!(of(&["markup", "description"]), ["description", "markup"]);
        for n in 1..=KINDS.len() {
            assert!(same(n) * n >= GOAL);
        }
        // With all kinds: four looks with websites, and then all ten without.
        let v = plan(LONGEST, 5);
        assert_eq!(v.len(), ROUNDS + LONGEST);
        assert!(v.iter().enumerate().all(|(i, r)| r.visit == (i < ROUNDS)));
        // With one kind nothing is looked at twice, and the later articles are searched for dead links too.
        let v = plan(LONGEST, 1);
        assert_eq!(
            v.iter().map(|r| r.part).collect::<Vec<_>>(),
            (0..LONGEST).collect::<Vec<_>>()
        );
        assert!(v.iter().all(|r| r.visit));
        assert_eq!(plan(2, 1).len(), 2);
        assert!(plan(0, 5).is_empty());
    }
    #[test]
    fn a_search_keeps_what_it_finds() {
        let settings = Settings::default();
        let wiki = Wiki::new(&settings.api_url, "").unwrap();
        let stop = AtomicBool::new(false);
        let kept = std::sync::Mutex::new(vec![]);
        let save = |list: &[Small]| {
            *kept.lock().unwrap() = list.iter().map(|s| s.title.clone()).collect::<Vec<_>>()
        };
        let mut s = Search {
            settings: &settings,
            wiki: &wiki,
            language: "en",
            stop: &stop,
            choices: Default::default(),
            done: HashSet::new(),
            kinds: vec!["markup"],
            most: GOAL,
            known: 1,
            found: vec![Small {
                kind: "markup".into(),
                title: "A".into(),
                ..Default::default()
            }],
            save: &save,
        };
        let all = ["A", "B", "C"].map(|t| Article {
            title: t.into(),
            text: "This is '''bold text.".into(),
        });
        s.markups(&all);
        assert_eq!(*kept.lock().unwrap(), ["B", "C"]);
        assert!(s.wants("markup") && !s.wants("deadlink") && !s.enough(1));
        // Of a kind that is off nothing is looked for.
        s.kinds = vec!["deadlink"];
        s.markups(&[Article {
            title: "E".into(),
            text: "This is '''bold text.".into(),
        }]);
        assert_eq!(s.found.len(), 3);
    }
    #[test]
    fn keeps_a_round_per_wiki() {
        let db = Db::open(std::path::Path::new(":memory:")).unwrap();
        // No name is the wiki of the settings.
        let key = round_key(&db, "").unwrap();
        let host = db.settings().unwrap().host();
        assert_eq!(key, round_key(&db, &host).unwrap());
        assert!(key.ends_with(&host) && !host.is_empty());
        assert_eq!(db.value(&key).unwrap(), None);
        db.set_value(&key, "a").unwrap();
        db.set_value(&key, "b").unwrap();
        assert_eq!(db.value(&key).unwrap().as_deref(), Some("b"));
        // What a search found stays until it is in a round.
        let found = found_key(&db, "").unwrap();
        assert_ne!(found, key);
        db.set_value(&found, "c").unwrap();
        keep(&db, "", "", false).unwrap();
        assert_eq!(db.value(&found).unwrap().as_deref(), Some("c"));
        keep(&db, "", "d", true).unwrap();
        assert_eq!(db.value(&found).unwrap().as_deref(), Some(""));
        assert_eq!(db.value(&key).unwrap().as_deref(), Some("d"));
        // The settings themselves stay readable next to it.
        assert_eq!(db.settings().unwrap().host(), host);
    }
    #[test]
    fn what_was_done_does_not_come_back() {
        let db = Db::open(std::path::Path::new(":memory:")).unwrap();
        db.0.execute_batch("INSERT INTO small(wiki,title,kind) VALUES('en.wikipedia.org','Coffee','meaning'),('nl.wikipedia.org','Thee','meaning');
            INSERT INTO task(id,name,config,single,wiki) VALUES(1,'x','{}',1,'en.wikipedia.org');
            INSERT INTO page(task_id,title,status,old,updated,new_revision) VALUES(1,'Tea','ready','a','b',NULL),(1,'Milk','ready','a','a',NULL),(1,'Water','published','a','b',7);
            INSERT INTO publication(translation,title,summary,rev) VALUES(-1,'Q1','x',8),(-1,'Q1','y',9);").unwrap();
        let v = finished(&db, "en.wikipedia.org").unwrap();
        assert_eq!(v, ["Coffee", "Tea"].map(String::from).into());
        assert_eq!(
            revision(&db, "en.wikipedia.org", "Water", "").unwrap(),
            Some(7)
        );
        assert_eq!(revision(&db, "en.wikipedia.org", "Milk", "").unwrap(), None);
        assert_eq!(
            revision(&db, "en.wikipedia.org", "Milk", "Q1").unwrap(),
            Some(9)
        );
    }

    /// Reads a real wiki: FIVE is its server, and FIVE_ABOUT the subject. Or test/mock_server.py, if FIVE is a whole address.
    #[tokio::test]
    #[ignore = "reads a real wiki and other websites"]
    async fn live() {
        let host = std::env::var("FIVE").unwrap();
        let local = host.starts_with("http://127.0.0.1:");
        let settings = Settings {
            api_url: if local {
                host.clone()
            } else {
                format!("https://{host}/w/api.php")
            },
            other: (!local).then(|| crate::db::WikiChoice {
                language: host.split('.').next().unwrap().into(),
                host: host.clone(),
                ..Default::default()
            }),
            ..Default::default()
        };
        let stop = AtomicBool::new(false);
        let wiki = Wiki::new(&settings.api_url, "").unwrap();
        let mut s = Search {
            settings: &settings,
            wiki: &wiki,
            language: settings.wikilanguage(),
            stop: &stop,
            choices: Default::default(),
            done: HashSet::new(),
            kinds: KINDS.into(),
            most: SAME,
            known: 0,
            found: vec![],
            save: &|_| {},
        };
        let subject = std::env::var("FIVE_ABOUT").unwrap_or_default();
        let titles = s.titles(&subject).await.unwrap();
        let begin = std::time::Instant::now();
        s.all(&titles, local, |n| {
            println!("round {n} after {:?}", begin.elapsed())
        })
        .await
        .unwrap();
        for x in five(&s.found, 0) {
            println!(
                "{} | {} | {} | {} {} {} {} | {:?}",
                x.kind,
                x.title,
                x.context,
                x.target,
                x.remark,
                x.line,
                x.url,
                x.choices.iter().map(|c| &c.title).collect::<Vec<_>>()
            );
        }
    }
}
