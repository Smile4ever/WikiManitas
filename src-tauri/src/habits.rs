//! The customs of a wiki that are not built in. The app asks the wiki once for its names, and counts in fifty of its
//! articles how they write footnotes, dates and dashes. What the articles do not agree on is left out.
use crate::{
    customs, db::Db, scan, state::AppState, templates, translate::cites::Style, wiki::Wiki, Res,
};
use chrono::{Datelike, NaiveDate};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::sync::RwLock;
use tauri::State;

/// After this many days the app looks again.
const DAYS: i64 = 180;

/// What the database keeps per wiki.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Habits {
    learned: String,
    articles: usize,
    /// The names of the namespaces; the first one is what the wiki itself writes.
    files: Vec<String>,
    categories: Vec<String>,
    users: Vec<String>,
    templates: Vec<String>,
    /// Every name of DEFAULTSORT, and the one that articles use.
    sorts: Vec<String>,
    sort: String,
    /// The letters behind ]] that belong to the link, as a pattern for one letter.
    trail: String,
    /// What shows the footnotes, such as {{Viitteet}}. Empty if the articles do not agree.
    list: String,
    /// Names of the templates that do that, in lower case.
    lists: Vec<String>,
    heading: String,
    /// Chapters behind the footnotes.
    after: Vec<String>,
    refs_after: bool,
    dashes: bool,
    /// Twelve names as they are between a day and a year; empty if the articles do not agree.
    months: Vec<String>,
    /// What stands before and after the month.
    between: [String; 2],
    thousands: String,
    decimal: String,
    /// From how many digits there is a separator.
    grouped_from: usize,
    /// Template for a web page, and its names for address, title, publisher and date of visit.
    web: Option<[String; 5]>,
}

/// The same, ready for use.
pub struct Known {
    habits: Habits,
    trail: Option<Regex>,
    written: Option<Regex>,
    /// The same chapters as in the articles, and in lower case.
    chapters: Vec<&'static str>,
    after: Vec<&'static str>,
}

static KNOWN: RwLock<BTreeMap<String, &'static Known>> = RwLock::new(BTreeMap::new());

/// Whether the customs of this wiki are in the code of the app.
pub fn is_built_in(host: &str) -> bool {
    !host.ends_with(".org") || (customs::is_wikipedia(host) && customs::is_known(host))
}
/// What the app learned about a wiki.
pub fn of(host: &str) -> Option<&'static Known> {
    KNOWN
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(host)
        .copied()
}
/// What the app learned about the Wikipedia in a language.
pub fn of_language(language: &str) -> Option<&'static Known> {
    of(&format!("{language}.wikipedia.org"))
}
/// Whether a wiki that the app learned about has this name for one of its namespaces. `name` is in lower case.
fn any(name: &str, which: fn(&Habits) -> &Vec<String>) -> bool {
    KNOWN
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .values()
        .any(|k| which(&k.habits).iter().any(|n| n == name))
}
pub fn is_category(name: &str) -> bool {
    any(name, |h| &h.categories)
}
pub fn is_file(name: &str) -> bool {
    any(name, |h| &h.files)
}
pub fn is_user(name: &str) -> bool {
    any(name, |h| &h.users)
}
pub fn is_template(name: &str) -> bool {
    any(name, |h| &h.templates)
}
pub fn is_list(name: &str) -> bool {
    any(name, |h| &h.lists)
}

/// Makes it available to the rest of the app. Once per wiki per half year, so it may stay in memory.
fn remember(host: &str, habits: Habits) {
    let fixed = |x: String| -> &'static str { Box::leak(x.into_boxed_str()) };
    let after = habits
        .after
        .iter()
        .map(|x| fixed(x.to_lowercase()))
        .collect();
    let chapters = habits.after.iter().map(|x| fixed(x.clone())).collect();
    let known: &'static Known = Box::leak(Box::new(Known {
        trail: Regex::new(&format!("^(?:{})$", habits.trail))
            .ok()
            .filter(|_| !habits.trail.is_empty()),
        written: habits.written(),
        after,
        chapters,
        habits,
    }));
    KNOWN
        .write()
        .unwrap_or_else(|e| e.into_inner())
        .insert(host.into(), known);
}
fn key(host: &str) -> String {
    format!("habits {host}")
}
/// What was learned earlier, when the app starts.
pub fn load(db: &Db) -> Res<()> {
    for (key, value) in db.values("habits ")? {
        if let Ok(h) = serde_json::from_str(&value) {
            remember(key.trim_start_matches("habits "), h);
        }
    }
    Ok(())
}

impl Known {
    pub fn suits(&self, fix: &str) -> Option<bool> {
        Some(match fix {
            "refs_after" => self.habits.refs_after,
            "dashes" => self.habits.dashes,
            "ref_list" => !self.habits.list.is_empty(),
            _ => return None,
        })
    }
    pub fn footnotes(&'static self) -> Option<customs::Footnotes> {
        let h = &self.habits;
        (!h.list.is_empty()).then(|| customs::Footnotes {
            heading: &h.heading,
            list: &h.list,
            before: &self.after,
        })
    }
    pub fn learned(&self) -> &str {
        &self.habits.learned
    }
    /// The chapters behind the footnotes, as they are written in articles.
    pub fn chapters(&'static self) -> &'static [&'static str] {
        &self.chapters
    }
    pub fn sort(&'static self) -> &'static str {
        &self.habits.sort
    }
    /// Whether this text has a sort key under a name of its own.
    pub fn has_sort(&self, t: &str) -> bool {
        let names = &self.habits.sorts;
        names.iter().any(|n| t.contains(&format!("{{{{{n}:")))
    }
    pub fn in_trail(&self, c: char) -> bool {
        let mut b = [0; 4];
        self.trail
            .as_ref()
            .is_some_and(|r| r.is_match(c.encode_utf8(&mut b)))
    }
    pub fn months(&'static self) -> Option<Vec<&'static str>> {
        let m = &self.habits.months;
        (m.len() == 12).then(|| m.iter().map(String::as_str).collect())
    }
    pub fn written(&self) -> Option<&Regex> {
        self.written.as_ref()
    }
    /// A day in words.
    pub fn day(&self, d: NaiveDate) -> Option<String> {
        self.habits.day(d)
    }
    pub fn signs(&self) -> Option<(char, char, usize)> {
        let h = &self.habits;
        let one = |s: &str| s.chars().next();
        Some((one(&h.thousands)?, one(&h.decimal)?, h.grouped_from))
    }
    pub fn web(&'static self) -> Option<[&'static str; 5]> {
        self.habits
            .web
            .as_ref()
            .map(|w| std::array::from_fn(|n| w[n].as_str()))
    }
    pub fn file(&'static self) -> &'static str {
        self.habits.files.first().map_or("File", |x| x)
    }
    pub fn category(&'static self) -> &'static str {
        self.habits.categories.first().map_or("Category", |x| x)
    }
    pub fn user(&'static self) -> &'static str {
        self.habits.users.first().map_or("User", |x| x)
    }
    /// What separates thousands, and what comes before decimals.
    pub fn numbers(&'static self) -> (&'static str, &'static str) {
        (&self.habits.thousands, &self.habits.decimal)
    }
}

impl Habits {
    fn day(&self, d: NaiveDate) -> Option<String> {
        let month = self.months.get(d.month0() as usize)?;
        let [a, b] = &self.between;
        Some(format!("{}{a}{month}{b}{}", d.day(), d.year()))
    }
    fn written(&self) -> Option<Regex> {
        if self.months.len() != 12 {
            return None;
        }
        let names: Vec<String> = self.months.iter().map(|m| regex::escape(m)).collect();
        let [a, b] = [0, 1].map(|n| regex::escape(&self.between[n]));
        Regex::new(&format!(
            r"(?i)\b(\d{{1,2}})({a})({})({b})(\d{{4}})\b",
            names.join("|")
        ))
        .ok()
    }

    /// The names that the wiki gives in its settings.
    fn names(&mut self, v: &Value) {
        let q = &v["query"];
        let space = |n: i64| {
            let own = &q["namespaces"][n.to_string().as_str()];
            let mut out: Vec<String> = [&own["name"], &own["canonical"]]
                .into_iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect();
            for a in q["namespacealiases"].as_array().into_iter().flatten() {
                if a["id"] == n {
                    out.extend(a["alias"].as_str().map(String::from));
                }
            }
            // The first one as the wiki writes it, all of them in lower case to compare with.
            let low: Vec<String> = out.iter().map(|x| x.to_lowercase()).collect();
            out.truncate(1);
            out.extend(low);
            out
        };
        (self.files, self.categories, self.users, self.templates) =
            (space(6), space(14), space(2), space(10));
        let magic = q["magicwords"].as_array().into_iter().flatten();
        self.sorts = magic
            .filter(|m| m["name"] == "defaultsort")
            .flat_map(|m| m["aliases"].as_array().into_iter().flatten())
            .filter_map(|x| Some(x.as_str()?.trim_end_matches([':', '：']).to_string()))
            .collect();
        self.trail = trail(q["general"]["linktrail"].as_str().unwrap_or(""));
    }
    /// 1234 and 1234567.5 as the wiki writes them, with a line between them.
    fn numbers(&mut self, shown: &str) {
        let Some((small, large)) = shown.trim().split_once('|') else {
            return;
        };
        let signs: Vec<char> = large.chars().filter(|c| !c.is_numeric()).collect();
        // Indian numbers have groups of two, and those of some wikis other digits.
        let Some(rest) = large.strip_prefix('1') else {
            return;
        };
        if let [a, b, c] = signs[..] {
            if a == b && rest == format!("{a}234{a}567{c}5") {
                (self.thousands, self.decimal) = (a.into(), c.into());
                self.grouped_from = if small.trim() == "1234" { 5 } else { 4 };
            }
        }
    }

    /// What the articles do. `one` and `two` are the months without and with a day before them.
    fn count(&mut self, articles: &[String], one: &[String], two: &[String]) {
        self.articles = articles.len();
        self.count_footnotes(articles);
        let whole = articles.join("\n");
        let count = |p: &str| Regex::new(p).map_or(0, |r| r.find_iter(&whole).count());
        let (after, before) = (
            count(r"(?i)[.,;]<ref[\s>]"),
            count(r"(?i)(?:</ref>|<ref[^<>]*/>)[.,;]"),
        );
        self.refs_after = mostly(after, after + before, 85, 30);
        let (dash, hyphen) = (
            count(r"\(\d{4}\s?–\s?\d{4}\)"),
            count(r"\(\d{4}\s?-\s?\d{4}\)"),
        );
        self.dashes = mostly(dash, dash + hyphen, 80, 15);
        let used = |n: &String| whole.matches(&format!("{{{{{n}:")).count();
        self.sort = self
            .sorts
            .iter()
            .max_by_key(|n| used(n))
            .filter(|n| used(n) > 0)
            .map_or("DEFAULTSORT", |n| n)
            .into();
        self.count_dates(articles, one, two);
    }
    fn count_footnotes(&mut self, articles: &[String]) {
        let (mut lists, mut heads) = (Votes::default(), Votes::default());
        let (mut behind, mut notes) = (Votes::default(), 0);
        for t in articles.iter().filter(|t| t.contains("<ref")) {
            notes += 1;
            let Some((at, end, name)) = self.list_in(t) else {
                continue;
            };
            lists.add(&name);
            let above = t[..at].trim_end().rsplit('\n').next().unwrap_or("");
            // Under a heading of another level the list is part of a larger chapter, which the app does not make.
            heads.add(match heading(above) {
                Some(name) => name,
                None if above.trim_end().ends_with("==") => "=",
                None => "",
            });
            for name in t[end..].lines().filter_map(heading) {
                behind.add(name);
            }
        }
        // If the list is often not found, the wiki has a template for it that the app does not know.
        if !mostly(lists.total, notes, 90, 10) {
            return;
        }
        let head = heads.winner(60).filter(|h| h != "=");
        if let (Some(list), Some(head)) = (lists.winner(60), head) {
            (self.list, self.heading) = (list, head);
            self.after = behind
                .seen
                .into_iter()
                .filter(|x| x.1 > 1)
                .map(|x| x.0)
                .collect();
            self.after.sort();
        }
    }
    /// Begin, end and form of the list of footnotes in an article.
    fn list_in(&self, t: &str) -> Option<(usize, usize, String)> {
        lazy!(TAG, r"(?i)<references\b[^<>]*>");
        let masked = scan::edit_mask(t, false);
        let template = templates::every(t).into_iter().find(|s| {
            let n = s.name.to_lowercase();
            !masked[s.begin]
                && (self.lists.contains(&n) || customs::FOOTNOTE_LIST.contains(&n.as_str()))
        });
        let template = template.map(|s| (s.begin, s.end, format!("{{{{{}}}}}", first_up(&s.name))));
        let tag = TAG
            .find(t)
            .map(|m| (m.start(), m.end(), "<references />".to_string()));
        template.into_iter().chain(tag).min_by_key(|x| x.0)
    }
    fn count_dates(&mut self, articles: &[String], one: &[String], two: &[String]) {
        if one.len() != 12 || two.len() != 12 {
            return;
        }
        let all: Vec<(usize, usize, &String)> = [two, one]
            .iter()
            .enumerate()
            .flat_map(|(form, list)| list.iter().enumerate().map(move |(n, m)| (form, n, m)))
            .filter(|x| !x.2.is_empty())
            .collect();
        let names: Vec<String> = all.iter().map(|x| regex::escape(x.2)).collect();
        // Finnish puts an ending behind the month, Vietnamese a word before the year.
        let Ok(date) = Regex::new(&format!(
            r"(?i)\b\d{{1,2}}(\.? (?:de )?)({})(\p{{L}}{{0,3}})( (?:\p{{L}}{{2,3}} )?)\d{{4}}\b",
            names.join("|")
        )) else {
            return;
        };
        let (mut forms, mut capitals) = (Votes::default(), 0);
        for t in articles {
            // One article with a long table of dates must not decide: each form counts once per article.
            let mut here = BTreeMap::new();
            for c in date.captures_iter(t) {
                let low = c[2].to_lowercase();
                // Where both lists have the same name, the first one counts.
                if let Some(m) = all.iter().find(|x| x.2.to_lowercase() == low) {
                    let form = format!("{}|{}|{}|{}", m.0, &c[1], &c[3], &c[4]);
                    *here.entry(form).or_insert(true) &= *m.2 == c[2];
                }
            }
            for (form, same) in here {
                forms.add(&form);
                capitals += usize::from(same);
            }
        }
        if !mostly(capitals, forms.total, 90, 10) {
            return;
        }
        let Some(form) = forms.winner(80) else { return };
        let parts: Vec<&str> = form.split('|').collect();
        let list = if parts[0] == "0" { two } else { one };
        self.months = list.iter().map(|m| format!("{m}{}", parts[2])).collect();
        self.between = [parts[1].into(), parts[3].into()];
    }
}

/// How often each form occurs.
#[derive(Default)]
struct Votes {
    seen: HashMap<String, usize>,
    total: usize,
}
impl Votes {
    fn add(&mut self, what: &str) {
        *self.seen.entry(what.into()).or_default() += 1;
        self.total += 1;
    }
    /// The form that at least this part of all agree on.
    fn winner(self, percent: usize) -> Option<String> {
        let total = self.total;
        let (what, n) = self.seen.into_iter().max_by_key(|x| x.1)?;
        (n * 100 >= percent * total).then_some(what)
    }
}
/// Whether enough of them do it, and enough were counted.
fn mostly(n: usize, total: usize, percent: usize, least: usize) -> bool {
    total >= least && n * 100 >= percent * total
}
/// The name of a chapter, if the line is a heading of the second level.
fn heading(line: &str) -> Option<&str> {
    let name = line.trim().strip_prefix("==")?.strip_suffix("==")?.trim();
    (!name.is_empty() && !name.starts_with('=')).then_some(name)
}
fn first_up(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or(String::new(), |x| x.to_uppercase().chain(c).collect())
}
/// The letters in a pattern such as /^([a-zäöü]+)(.*)$/sDu.
fn trail(pattern: &str) -> String {
    let letters = pattern
        .find('[')
        .and_then(|a| Some(&pattern[a..=a + pattern[a..].rfind(']')?]));
    letters
        .filter(|x| !x.contains("(?") && x.matches('[').count() == 1 && Regex::new(x).is_ok())
        .unwrap_or_default()
        .into()
}

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may_long",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

/// Asks the wiki for its names and fifty articles.
async fn learn(host: &str, wiki: &Wiki, english: &Wiki) -> Res<Habits> {
    let mut h = Habits {
        learned: chrono::Local::now().date_naive().to_string(),
        ..Habits::default()
    };
    let with_day = MONTHS.map(|m| format!("{}-gen", m.trim_end_matches("_long")));
    let messages = [MONTHS.join("|"), with_day.join("|")].join("|");
    let v = wiki
        .query(&[
            ("action", "query"),
            ("meta", "siteinfo|allmessages"),
            ("siprop", "general|namespaces|namespacealiases|magicwords"),
            ("ammessages", &messages),
            ("amlang", customs::language(host)),
        ])
        .await?;
    h.names(&v);
    let month = |name: &str| {
        let all = v["query"]["allmessages"].as_array().into_iter().flatten();
        let mut fits = all.filter(|m| m["name"] == name);
        let text = fits.next().and_then(|m| m["content"].as_str());
        text.unwrap_or("").to_string()
    };
    let one = MONTHS.map(month);
    let two: Vec<String> = with_day.iter().map(|m| month(m)).collect();
    let v = wiki
        .query(&[
            ("action", "expandtemplates"),
            ("prop", "wikitext"),
            ("text", "{{formatnum:1234}}|{{formatnum:1234567.5}}"),
        ])
        .await?;
    h.numbers(v["expandtemplates"]["wikitext"].as_str().unwrap_or(""));
    h.lists = lists(host, wiki, english).await?;
    let style = Style::learn(wiki).await.unwrap_or_default();
    h.web = style.web();
    h.count(&wiki.sample().await?, &one, &two);
    Ok(h)
}
/// The names of the template that shows the footnotes: what the English one is called here, and its redirects.
async fn lists(host: &str, wiki: &Wiki, english: &Wiki) -> Res<Vec<String>> {
    let mut names = vec!["Template:Reflist".to_string()];
    if customs::is_wikipedia(host) {
        let code = host.split('.').next().unwrap_or("");
        let there = english.in_language(&names, code).await.unwrap_or_default();
        names.extend(there.into_iter().map(|x| x.1));
    }
    let v = wiki
        .query(&[
            ("action", "query"),
            ("titles", &names.join("|")),
            ("redirects", "1"),
            ("prop", "redirects"),
            ("rdlimit", "max"),
        ])
        .await?;
    let mut out = vec![];
    for p in v["query"]["pages"].as_array().into_iter().flatten() {
        let more = p["redirects"].as_array().into_iter().flatten();
        for title in std::iter::once(p).chain(more) {
            if let Some((_, name)) = title["title"].as_str().and_then(|x| x.split_once(':')) {
                if title.get("missing").is_none() {
                    out.push(name.to_lowercase());
                }
            }
        }
    }
    Ok(out)
}

/// What the screens show about it.
#[derive(Serialize)]
pub struct Shown {
    built_in: bool,
    /// Empty if the app has not looked yet.
    learned: String,
    articles: usize,
    footnotes: String,
    date: String,
}
fn shown(host: &str) -> Shown {
    let known = of(host);
    let h = known.map(|k| k.habits.clone()).unwrap_or_default();
    let day = NaiveDate::from_ymd_opt(2009, 5, 3).expect("a real day");
    Shown {
        built_in: is_built_in(host),
        date: h.day(day).unwrap_or_default(),
        footnotes: match h.heading.as_str() {
            "" => h.list,
            x => format!("== {x} == {}", h.list),
        },
        learned: h.learned,
        articles: h.articles,
    }
}
fn is_old(learned: &str) -> bool {
    learned.parse::<NaiveDate>().map_or(true, |d| {
        (chrono::Local::now().date_naive() - d).num_days() > DAYS
    })
}

/// The customs of a wiki. The app learns them the first time, and `again` when you ask for it.
#[tauri::command]
pub async fn habits(state: State<'_, AppState>, wiki: String, again: bool) -> Res<Shown> {
    let (settings, english) = {
        let all = state.db().settings()?;
        let english = all.api_from("en.wikipedia.org");
        (all.for_wiki(&wiki)?, english)
    };
    let host = settings.real_host();
    let old = of(&host).is_none_or(|k| is_old(&k.habits.learned));
    if !is_built_in(&host) && (again || old) {
        let wiki = Wiki::new(&settings.api_url, &settings.user)?;
        let h = learn(&host, &wiki, &Wiki::new(&english, &settings.user)?).await?;
        let text = serde_json::to_string(&h).map_err(crate::db::db_error)?;
        state.db().set_value(&key(&host), &text)?;
        remember(&host, h);
    }
    Ok(shown(&host))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn months(s: &str) -> Vec<String> {
        s.split(' ').map(String::from).collect()
    }
    const FINNISH: &str = "tammikuu helmikuu maaliskuu huhtikuu toukokuu kesäkuu heinäkuu elokuu syyskuu lokakuu marraskuu joulukuu";

    #[test]
    fn learns_from_articles() {
        let text =
            "Alku.<ref>A</ref> 3. toukokuuta 2009 ja 14. elokuuta 2010 (1900–1950).<ref>B</ref>

== Lähteet ==
{{viitteet|2}}

== Aiheesta muualla ==
* X"
            .to_string();
        let mut h = Habits {
            lists: vec!["viitteet".into()],
            sorts: vec!["AAKKOSTUS".into(), "DEFAULTSORT".into()],
            ..Habits::default()
        };
        let genitive: Vec<String> = months(FINNISH).iter().map(|m| format!("{m}n")).collect();
        h.count(&vec![text; 20], &months(FINNISH), &genitive);
        assert_eq!(
            (h.list.as_str(), h.heading.as_str()),
            ("{{Viitteet}}", "Lähteet")
        );
        assert_eq!(h.after, ["Aiheesta muualla"]);
        assert!(h.refs_after && h.dashes && h.sort == "DEFAULTSORT");
        let d = NaiveDate::from_ymd_opt(2009, 5, 3).unwrap();
        assert_eq!(h.day(d).unwrap(), "3. toukokuuta 2009");
        assert!(h.written().unwrap().is_match("3. Toukokuuta 2009"));
    }

    /// Half of the articles do it in another way, or there are only a few.
    #[test]
    fn leaves_out_what_is_not_certain() {
        let a = "A.<ref>A</ref> 3 mai 2009 (1900–1950)
== N ==
<references />"
            .to_string();
        let b = "A<ref>A</ref>. 3. Mai 2009 (1900-1950)
{{Reflist}}"
            .to_string();
        let names = months("jan feb mar apr mai jun jul aug sep okt nov des");
        let mut h = Habits::default();
        h.count(&[vec![a.clone(); 20], vec![b; 20]].concat(), &names, &names);
        assert!(!h.refs_after && !h.dashes && h.list.is_empty() && h.months.is_empty());
        h = Habits::default();
        h.count(&vec![a; 5], &names, &names);
        assert!(!h.refs_after && !h.dashes && h.list.is_empty() && h.months.is_empty());
    }

    #[test]
    fn settings_of_a_wiki() {
        assert_eq!(trail("/^([a-zäöå]+)(.*)$/sDu"), "[a-zäöå]");
        assert_eq!(trail("/^((?:[a-zàè]|'(?!'))+)(.*)$/sDu"), "[a-zàè]");
        assert_eq!(trail(""), "");
        let numbers = |s: &str| {
            let mut h = Habits::default();
            h.numbers(s);
            (h.thousands, h.decimal, h.grouped_from)
        };
        assert_eq!(
            numbers("1234|1\u{a0}234\u{a0}567,5"),
            ("\u{a0}".into(), ",".into(), 5)
        );
        assert_eq!(numbers("1.234|1.234.567,5"), (".".into(), ",".into(), 4));
        assert_eq!(numbers("1,234|12,34,567.5").2, 0);
    }

    /// Reads a real wiki: WIKIMANITAS_LIVE is its server, such as fi.wikipedia.org.
    #[tokio::test]
    #[ignore = "reads a real wiki"]
    async fn live() {
        let host = std::env::var("WIKIMANITAS_LIVE").unwrap();
        let wiki = |h: &str| Wiki::new(&format!("https://{h}/w/api.php"), "").unwrap();
        let h = learn(&host, &wiki(&host), &wiki("en.wikipedia.org")).await;
        println!("{:#?}", h.unwrap());
    }

    /// On answers of real wikis: WIKIMANITAS_HABITS is a folder with <code>.si.json and <code>.pg.json.
    #[test]
    #[ignore = "needs a folder with answers"]
    fn real_wikis() {
        let folder = std::env::var("WIKIMANITAS_HABITS").unwrap();
        for f in std::fs::read_dir(folder).unwrap() {
            let path = f.unwrap().path();
            let Some(code) = path.to_str().unwrap().strip_suffix(".pg.json") else {
                continue;
            };
            let read = |x: &str| -> Value {
                let t = std::fs::read_to_string(format!("{code}.{x}.json")).unwrap();
                serde_json::from_str(&t).unwrap()
            };
            let (si, pg) = (read("si"), read("pg"));
            let all = si["query"]["allmessages"].as_array().unwrap();
            let text = |m: &Value| m["content"].as_str().unwrap_or("").to_string();
            let (one, two): (Vec<_>, Vec<_>) = (
                all[..12].iter().map(text).collect(),
                all[12..].iter().map(text).collect(),
            );
            let mut h = Habits::default();
            h.names(&si);
            let Some(pages) = pg["query"]["pages"].as_array() else {
                continue;
            };
            let texts: Vec<String> = pages
                .iter()
                .filter_map(|p| {
                    Some(
                        p["revisions"][0]["slots"]["main"]["content"]
                            .as_str()?
                            .into(),
                    )
                })
                .collect();
            h.count(&texts, &one, &two);
            let day = h.day(NaiveDate::from_ymd_opt(2009, 5, 3).unwrap());
            println!(
                "{} {} | {} == {} | {:?} | after {} dash {} | {day:?} | {} | {}",
                &code[code.len() - 2..],
                h.articles,
                h.list,
                h.heading,
                h.after,
                h.refs_after,
                h.dashes,
                h.sort,
                h.trail
            );
        }
    }
}
