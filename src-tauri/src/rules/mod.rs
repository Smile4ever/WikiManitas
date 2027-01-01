//! Edit rules in the style of AutoWikiBrowser. Pure text in, text out: no network.
pub mod archives;
pub mod categories;
pub mod examples;
pub mod fixes;
pub mod importing;
pub mod pattern;
pub mod phrases;
mod phrases_further;
mod phrases_more;
pub mod replace;
pub mod samerefs;
pub mod skip;
pub mod summary;
#[cfg(test)]
mod tests;
pub mod unlink;
use self::categories::{
    cat_link, cat_name, cat_re, categories, category_added, category_removed, CAT,
};
pub use self::fixes::first_upper;
use self::fixes::{apply_fix, replace, FIXES};
use self::pattern::compile;
use self::replace::{apply_rule, replacing, Guard};
use crate::{scan, templates};
use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    pub find: String,
    /// What the hit is replaced by. "door" is Dutch for "by"; the name is in the saved tasks of users.
    pub door: String,
    pub regex: bool,
    pub casesensitive: bool,
    pub on: bool,
    /// Only minor rules hit? Then the page can be skipped.
    pub minor: bool,
    pub problem_note: String,
    /// Conditions on the text the rule works on: the page, the template or the hit above it.
    pub asif_contains: String,
    pub asif_not_contains: String,
    /// Only inside this template; * is any template.
    pub in_template: String,
    /// Only the first hit on the page (or in each template), such as for a link.
    pub once: bool,
    /// Works after everything else in the task, instead of before it.
    pub after: bool,
    /// Whether it leaves templates, footnotes and the like alone: "yes", "no", or "" for what the task or the rule above it says.
    pub protect: String,
    /// Repeat as long as something changes.
    #[serde(deserialize_with = "number")]
    pub repeat: u32,
    /// Rules that only work on the text that was found.
    pub sub: Vec<Rule>,
    /// What should come out of a text, to check the rule while you write it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub examples: Vec<examples::Example>,
}

/// An emptied field in the screen gives null, and somebody can type 2.5 or -1.
fn number<'de, D: serde::Deserializer<'de>, T: TryFrom<u64> + Default>(
    d: D,
) -> Result<T, D::Error> {
    Ok(Option::<f64>::deserialize(d)?
        .and_then(|x| T::try_from(x.max(0.0).round() as u64).ok())
        .unwrap_or_default())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Task {
    pub rules: Vec<Rule>,
    /// Leave templates, footnotes, link targets, files, quotes and URLs alone.
    pub protecting: bool,
    /// Leave links to a web archive alone, also if the rest is not protected.
    pub archives: bool,
    pub fixes: Vec<String>,
    pub category_added: Vec<String>,
    pub category_removed: Vec<String>,
    /// "Old > New" per line.
    pub cat_replace: Vec<String>,
    pub prepend: String,
    pub append: String,
    pub dead_links: bool,
    /// Also plain external links and footnotes with only an address.
    pub dead_links_plain: bool,
    /// Only the links to this website, such as example.org: it is gone, also if something still responds there.
    pub gone_site: String,
    /// The last year that the website was still good, or empty.
    pub gone_until: String,
    /// Give the AI examples of what you rejected or adjusted before.
    pub ai_learn: bool,
    pub templates: Vec<templates::Action>,
    /// "Old.jpg > New.jpg" per line; nothing after > removes the file.
    pub files: Vec<String>,
    /// Sites to take the links to away, with their footnotes; one per line.
    pub unlink: Vec<String>,
    /// Wiki page with <Typo> rules.
    pub typo_page: String,
    /// Have links to disambiguation pages solved.
    pub dp: bool,
    pub dp_ai: bool,
    /// Only these disambiguation pages; empty is all of them.
    pub dp_only: Vec<String>,
    /// Skip pages with one of these templates.
    pub skip_templates_over: Vec<String>,
    /// Skip if somebody else edited the page this recently; 0 is off.
    #[serde(deserialize_with = "number")]
    pub recent_hours: u32,
    #[serde(deserialize_with = "number")]
    pub min_chars: usize,
    #[serde(deserialize_with = "number")]
    pub max_chars: usize,
    pub ai_instruction: String,
    pub must_containing: String,
    pub mag_not_containing: String,
    pub condition_regex: bool,
    pub redirects_skip: bool,
    /// Only on the Dutch Wikipedia: pages with {{dp}}.
    pub dp_skip: bool,
    pub only_minor_skip: bool,
    /// The texts above are case sensitive.
    pub condition_case: bool,
    /// The texts above are looked for in the result, not in the page as it was.
    pub condition_after: bool,
    /// Skip if find and replace, or the spelling list, changed nothing.
    pub need_rule: bool,
    pub need_typo: bool,
    pub skip_no_links: bool,
    /// Only pages in which Check text finds a mistake.
    pub need_remark: bool,
    /// Skip if only the standard corrections changed something.
    pub skip_fixes: bool,
    /// Skip if only spaces and line breaks, or only capitals, would change.
    pub skip_space: bool,
    pub skip_case: bool,
    /// Also edit pages with {{nobots}}.
    pub ignore_nobots: bool,
    /// Pages that do not exist: "" skips them, "too" makes them as well, "only" makes them and skips the others.
    pub missing: String,
    /// The text at the end comes before the categories.
    pub append_in_text: bool,
    /// Program or script that works on the text first, and its arguments. Never read from a file.
    pub program: String,
    pub program_args: String,
    /// C# or Visual Basic module for AutoWikiBrowser. From a file it comes in switched off.
    pub module: String,
    pub module_on: bool,
    pub summary: String,
    pub minor_edit: bool,
    /// Also move columns of = signs in templates that stand too far to the right. Only for one page at a time; not stored.
    #[serde(skip)]
    pub tight_columns: bool,
    /// Names of namespaces on another wiki; not stored.
    #[serde(skip)]
    pub spaces: Option<Spaces>,
    /// Address of the wiki, for %%server%%; not stored.
    #[serde(skip)]
    pub host: String,
}

/// Fills in data per page, such as %%wikidata:P569%%, %%quarry:column%% or %%csv:column%%. Edits without a value for this page are dropped.
pub fn fill_in(t: &Task, spot: &Regex, value: &dyn Fn(&regex::Captures) -> Option<String>) -> Task {
    let fill = |s: &str, adjust: &dyn Fn(String) -> String| -> Option<String> {
        let mut missed = false;
        let u = spot
            .replace_all(s, |c: &regex::Captures| {
                value(c).filter(|w| !w.is_empty()).map_or_else(
                    || {
                        missed = true;
                        String::new()
                    },
                    adjust,
                )
            })
            .into_owned();
        (!missed).then_some(u)
    };
    fn rules(v: &mut Vec<Rule>, fill: &dyn Fn(&str, &dyn Fn(String) -> String) -> Option<String>) {
        v.retain_mut(|r| {
            // In a regular expression a value is ordinary text.
            let find = fill(&r.find, &|w| if r.regex { regex::escape(&w) } else { w });
            let door = fill(&r.door, &|w| if r.regex { w.replace('$', "$$") } else { w });
            match (find, door) {
                (Some(z), Some(d)) => {
                    (r.find, r.door) = (z, d);
                    rules(&mut r.sub, fill);
                    true
                }
                _ => false,
            }
        });
    }
    let plain = |w: String| w;
    let mut t = t.clone();
    t.templates
        .retain_mut(|a| fill(&a.value, &plain).map(|w| a.value = w).is_some());
    rules(&mut t.rules, &fill);
    for v in [
        &mut t.category_added,
        &mut t.category_removed,
        &mut t.cat_replace,
        &mut t.files,
        &mut t.unlink,
    ] {
        v.retain_mut(|c| fill(c, &plain).map(|w| *c = w).is_some());
    }
    for v in [
        &mut t.prepend,
        &mut t.append,
        &mut t.ai_instruction,
        &mut t.summary,
    ] {
        *v = fill(v, &plain).unwrap_or_default();
    }
    t
}

/// What categories and files are called on another wiki.
#[derive(Debug, Clone)]
pub struct Spaces {
    cat: Regex,
    catname: String,
    filename: String,
    file: Vec<String>,
}

impl Spaces {
    pub fn new(cat: &[String], file: &[String]) -> Self {
        let mut names: Vec<String> = cat
            .iter()
            .filter(|c| !c.trim().is_empty())
            .map(|c| regex::escape(c.trim()).replace(' ', "[ _]"))
            .collect();
        names.push("category".into());
        Self {
            cat: Regex::new(&format!(
                r"(?i)\[\[\s*(?:{})\s*:\s*([^\]|\n]+?)\s*(\|[^\]\n]*)?\]\]",
                names.join("|")
            ))
            .unwrap_or_else(|_| CAT.clone()),
            catname: cat
                .first()
                .filter(|c| !c.trim().is_empty())
                .cloned()
                .unwrap_or_else(|| "Category".into()),
            filename: file
                .iter()
                .find(|c| !c.trim().is_empty())
                .cloned()
                .unwrap_or_else(|| "File".into()),
            file: file
                .iter()
                .chain(cat)
                .map(|b| format!("{}:", b.trim().to_lowercase()))
                .collect(),
        }
    }
    /// What this wiki calls categories and files.
    pub fn names(&self) -> (&str, &str) {
        (&self.catname, &self.filename)
    }
}

thread_local! { static HERE: std::cell::RefCell<Option<(Regex, String, String)>> = const { std::cell::RefCell::new(None) }; }

thread_local! { static HOST: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) }; }

/// The wiki that %%server%% stands for. After waiting for something this can run in another thread, so it is set again each time.
pub fn at(host: &str) {
    HOST.with(|h| *h.borrow_mut() = host.into());
}

/// The wiki this thread works for; empty if nobody said so.
pub fn host() -> String {
    HOST.with(|h| h.borrow().clone())
}

/// Prepares the names of the other wiki and cleans them up, also if something goes wrong along the way.
pub struct Temporary;

impl Temporary {
    pub fn set(r: Option<&Spaces>, host: &str) -> Self {
        at(host);
        HERE.with(|h| {
            *h.borrow_mut() = r.map(|r| (r.cat.clone(), r.catname.clone(), r.filename.clone()))
        });
        scan::extra_media(r.map(|r| r.file.clone()).unwrap_or_default());
        Self
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        HERE.with(|h| *h.borrow_mut() = None);
        scan::extra_media(vec![]);
    }
}

/// Fixed corrections that do the same in every language. Whether one suits a wiki is in `customs::suits`.
pub const EVERYWHERE: &[&str] = &[
    "external_link",
    "web_address",
    "archive_links",
    "html_marks",
    "entities",
    "link_code",
    "ref_gap",
    "mark_gap",
    "duplicate_cat",
    "duplicate_refs",
    "br",
    "links",
    "headings",
    "template_spaces",
    "blanklines",
    "syntax",
    "self_links",
    "bold_title",
    "degrees",
    "hard_spaces",
    "dashes",
    "refs_after",
    "bullets",
    "order",
    "cat_space",
    "citations",
    "english_dates",
];

impl Task {
    /// What the task does: an example changes nothing on a page, so proposals and a trial stay right.
    pub fn without_examples(mut self) -> Self {
        self.rules.iter_mut().for_each(|r| r.examples.clear());
        self
    }
}

impl Default for Task {
    fn default() -> Self {
        Self {
            rules: vec![],
            protecting: true,
            archives: true,
            fixes: vec![],
            category_added: vec![],
            category_removed: vec![],
            cat_replace: vec![],
            prepend: String::new(),
            append: String::new(),
            dead_links: false,
            dead_links_plain: false,
            gone_site: String::new(),
            gone_until: String::new(),
            ai_learn: true,
            templates: vec![],
            files: vec![],
            unlink: vec![],
            typo_page: String::new(),
            dp: false,
            dp_ai: false,
            dp_only: vec![],
            skip_templates_over: ["In use", "Under construction"].map(String::from).to_vec(),
            recent_hours: 0,
            min_chars: 0,
            max_chars: 0,
            ai_instruction: String::new(),
            must_containing: String::new(),
            mag_not_containing: String::new(),
            condition_regex: false,
            redirects_skip: true,
            dp_skip: true,
            only_minor_skip: true,
            summary: String::new(),
            minor_edit: false,
            tight_columns: false,
            spaces: None,
            condition_case: false,
            condition_after: false,
            need_rule: false,
            need_typo: false,
            skip_no_links: false,
            need_remark: false,
            skip_fixes: false,
            skip_space: false,
            skip_case: false,
            ignore_nobots: false,
            missing: String::new(),
            append_in_text: false,
            program: String::new(),
            program_args: String::new(),
            module: String::new(),
            module_on: false,
            host: String::new(),
        }
    }
}

#[derive(Debug, Default)]
pub struct Outcome {
    pub text: String,
    pub actions: Vec<String>,
    /// Which parts of the task changed something, for the overview of your reviews.
    pub causes: Vec<String>,
    /// More changed than layout or minor rules.
    pub substantive: bool,
    pub notes: Vec<String>,
    /// Hits of find and replace that were left alone. No note: that would hold up saving automatically.
    pub skipped: replace::Skipped,
}

pub struct Title<'a>(pub &'a str);

impl Title<'_> {
    /// AWB keywords, so that existing rules keep working.
    pub fn fill(&self, s: &str) -> String {
        self.fill_as(s, |v| v.into())
    }
    /// `safe` prepares a value for the place where it lands, such as a regular expression.
    fn fill_as(&self, s: &str, safe: fn(&str) -> String) -> String {
        if !s.contains("%%") {
            return s.into();
        }
        let (space, name) = match self.0.split_once(':') {
            Some((r, n)) if !n.starts_with(' ') => (r, n),
            _ => ("", self.0),
        };
        let host = host();
        let today = crate::wikidate::full(crate::customs::language(&host), crate::days::today());
        let (server, sub) = (
            format!("https://{host}"),
            name.rsplit_once('/').filter(|x| !x.1.is_empty()),
        );
        let key = if s.contains("%%key%%") {
            crate::tidy::human_key(self.0)
        } else {
            String::new()
        };
        [
            ("key", key.as_str()),
            ("subpagename", sub.map_or(name, |x| x.1)),
            ("basepagename", sub.map_or(name, |x| x.0)),
            ("server", if host.is_empty() { "" } else { server.as_str() }),
            ("servername", host.as_str()),
            ("scriptpath", "/w"),
            ("title", self.0),
            ("fullpagename", self.0),
            ("pagename", name),
            ("namespace", space),
            ("titel", self.0),
            ("datum", today.as_str()),
        ]
        .iter()
        .fold(s.to_string(), |t, (k, v)| {
            let k = format!("%%{k}%%");
            if t.contains(&k) {
                t.replace(&k, &safe(v))
            } else {
                t
            }
        })
    }
}

lazy!(TWICE, r"(?i)\bhttps?://(https?://)");

lazy!(
    COLON,
    r"(?i)([\[=|>\s])(https?)(?://|:/)([a-z0-9][a-z0-9-]*\.[a-z])"
);

lazy!(
    MISSPELT,
    r"(?i)([\[=|>\s])(?:htp|hhtp|htttp|httpp|ttp)(s?)://"
);

lazy!(
    OWN,
    r"(?i)\[https?://([a-z][a-z-]*)\.(?:m\.)?wikipedia\.org/wiki/([^\s\[\]|?]+)[ \t]+([^\[\]\n|]+)\]"
);

lazy!(
    ISBN,
    r"(^|[^/=:?&\w])ISBN(?:-1[03])?[ \t]*:?[ \t]*((?:97[89][ -]?)?\d[\d -]{7,14}[\dXx])"
);

lazy!(BOLD, r"(?i)<(b|i)>([^<>'\n]+)</(b|i)\s*>");

lazy!(ENTITY, r"&[A-Za-z]+;");

lazy!(
    CODED,
    r"\[\[([^\[\]|\n#:]*(?:_|%[0-9A-Fa-f]{2})[^\[\]|\n#:]*)(\||\]\]|#)"
);

lazy!(ADDRESS, r"(?i)https?://[^\s\]|<>}]+");

impl Outcome {
    /// One step of the work: counts only if the text changed.
    fn step(&mut self, updated: String, action: String, cause: &str) {
        if updated != self.text {
            self.text = updated;
            self.actions.push(action);
            if !self.causes.iter().any(|o| o == cause) {
                self.causes.push(cause.into());
            }
            self.substantive = true;
        }
    }
}

fn spelling(typos: &[Rule], title: &Title, u: &mut Outcome) {
    let mut spelling = vec![];
    let guard = Guard::new(true, true);
    for r in typos {
        if let Ok((updated, n, first)) = apply_rule(&u.text, r, title, guard) {
            // If the "error" is in the title itself, it is probably a name.
            if n > 0
                && updated != u.text
                && !compile(r, title).is_ok_and(|x| x.is_match(title.0).unwrap_or(true))
            {
                u.text = updated;
                spelling.push(first);
            }
        }
    }
    if !spelling.is_empty() {
        u.substantive = true;
        u.causes.push("Spelling list".into());
        u.actions.push(format!("spelling: {}", spelling.join(", ")));
    }
}
/// The standard corrections of the task.
fn corrections(t: &Task, title: &Title, u: &mut Outcome) {
    for f in FIXES.iter().filter(|f| t.fixes.iter().any(|x| x == f.id)) {
        let updated = if t.tight_columns && f.id == "template_spaces" {
            templates::tight_columns(&u.text)
        } else {
            apply_fix(f.id, &u.text, title.0)
        };
        if f.id == "archive_links" {
            u.notes.extend(archives::notes(&u.text, &updated));
        }
        if updated != u.text {
            u.actions.push(f.short.into());
            u.causes.push(format!("Correction: {}", f.short));
            u.substantive |= !f.cosmetic;
            u.text = updated;
        }
    }
}
fn template_actions(t: &Task, title: &Title, u: &mut Outcome) {
    for a in &t.templates {
        let a = &templates::Action {
            value: title.fill(&a.value),
            ..a.clone()
        };
        let (t2, s, p, w) = (
            if a.action == "add" {
                templates::add(&u.text, a, crate::customs::is_talk(title.0))
            } else {
                templates::apply(&u.text, a)
            },
            templates::name_from(a.template.split('|').next().unwrap_or("")),
            a.param.trim(),
            a.value.trim(),
        );
        let what = match a.action.as_str() {
            "rename" => format!("template {s} → {w}"),
            "remove" => format!("template {s} removed"),
            // The template can be there already, and only get more parameters.
            "add" if templates::with_name(&u.text, &a.template).is_empty() => {
                format!("template {s} added")
            }
            "add" => format!("template {s} completed"),
            "subst" => format!("template {s} substituted"),
            "param_rename" => format!("{s}: {p} → {w}"),
            "param_dropped" => format!("{s}: {p} removed"),
            _ => format!("{s}: {p} filled in"),
        };
        u.step(t2, what, "Template actions");
    }
}
/// Links to sites that do not belong on the wiki.
fn sites(t: &Task, u: &mut Outcome) {
    if t.unlink.iter().any(|s| !s.trim().is_empty()) {
        let (t2, found) = unlink::unlink(&u.text, &t.unlink);
        u.step(
            t2,
            format!("removed links to {}", found.join(", ")),
            "Links to a site",
        );
    }
}
fn files(t: &Task, u: &mut Outcome) {
    for b in t.files.iter().filter(|b| !b.trim().is_empty()) {
        let Some((old, updated)) = b.split_once('>') else {
            u.notes.push(format!("File line without >: {b}"));
            continue;
        };
        let (old, updated) = (old.trim(), updated.trim());
        let t2 = templates::file(&u.text, old, updated);
        u.step(
            t2,
            if updated.is_empty() {
                format!("file {old} removed")
            } else if updated == "<!--" {
                format!("file {old} commented out")
            } else {
                format!("file {old} → {updated}")
            },
            "Files",
        );
    }
}
/// Replaces, removes and adds categories.
fn edit_categories(t: &Task, title: &Title, u: &mut Outcome) {
    let before = u.text.clone();
    let mut dropped = t.category_removed.clone();
    for r in &t.cat_replace {
        let (old, updated) = match (discussed(r), r.split_once('>')) {
            (Some((old, Some(updated))), _) => (old, updated),
            (Some((old, None)), None) => {
                dropped.push(old);
                continue;
            }
            (_, Some((old, updated))) => {
                let plain = |s: &str| cat_name(&s.replace("[[:", "[["));
                (plain(old), plain(updated))
            }
            (None, None) => continue,
        };
        let now = categories(&u.text);
        if !now.contains(&old) || updated.is_empty() || old == updated {
            continue;
        }
        let t2 = if now.contains(&updated) {
            category_removed(&u.text, &old)
        } else {
            replace(&u.text, &cat_re(), false, |c| {
                (first_upper(&c[1]) == old)
                    .then(|| cat_link(&format!("{updated}{}", c.get(2).map_or("", |m| m.as_str()))))
            })
        };
        u.step(t2, format!("category {old} → {updated}"), "Categories");
    }
    for c in dropped
        .iter()
        .map(|c| cat_name(c))
        .filter(|c| !c.is_empty())
    {
        let t2 = category_removed(&u.text, &c);
        u.step(t2, format!("category {c} removed"), "Categories");
    }
    for c in t.category_added.iter() {
        // Behind | comes the sort key: Schrijver|%%key%%
        let (c, key) = match title.fill(c).trim_end_matches("]]").split_once('|') {
            Some((c, k)) => (cat_name(c), format!("|{k}")),
            None => (cat_name(c), String::new()),
        };
        if !c.is_empty() && !categories(&u.text).contains(&c) {
            let t2 = category_added(&u.text, &format!("{c}{key}"));
            u.step(t2, format!("category {c} added"), "Categories");
        }
    }
    // In a template, the category could be all there was in it.
    lazy!(NOTHING, r"(?i)<includeonly>\s*</includeonly>");
    if u.text != before && !NOTHING.is_match(&before) {
        u.text = NOTHING.replace_all(&u.text, "").into_owned();
    }
}
/// A line from a page where categories are discussed: "* [[:Category:Old]] to [[:Category:New]]", or only the old one to remove it.
fn discussed(line: &str) -> Option<(String, Option<String>)> {
    lazy!(
        LINK,
        r"\[\[\s*:\s*([^\[\]|:\n]+:[^\[\]|\n]+)(?:\|[^\[\]\n]*)?\]\]"
    );
    let names: Vec<String> = LINK
        .captures_iter(line)
        .filter(|c| cat_re().is_match(&format!("[[{}]]", &c[1])))
        .map(|c| cat_name(&c[1]))
        .collect();
    let mut names = names.into_iter();
    Some((names.next()?, names.next()))
}
/// Text at the beginning and at the end.
fn fixed_text(t: &Task, title: &Title, u: &mut Outcome) {
    let before = title.fill(t.prepend.trim());
    if !before.is_empty() && !u.text.contains(&before) {
        let t2 = format!("{before}\n{}", u.text);
        u.step(t2, "added text at the top".into(), "Fixed text");
    }
    let behind = title.fill(t.append.trim());
    if !behind.is_empty() && !u.text.contains(&behind) {
        let at = if t.append_in_text {
            crate::tidy::before_categories(&u.text, &cat_re())
        } else {
            u.text.trim_end().len()
        };
        let (front, rest) = (&u.text[..at], u.text[at..].trim());
        let t2 = format!(
            "{front}{}{behind}{}{rest}",
            if front.is_empty() { "" } else { "\n\n" },
            if rest.is_empty() { "" } else { "\n\n" }
        );
        u.step(t2, "added text at the end".into(), "Fixed text");
    }
}

/// Does everything a task says, except what needs the internet. The order matters: each step gets the text of the one before.
pub fn apply(t: &Task, title: &str, text: &str, typos: &[Rule]) -> Outcome {
    let _spaces = Temporary::set(t.spaces.as_ref(), &t.host);
    let title = Title(title);
    let mut u = Outcome {
        text: text.into(),
        ..Default::default()
    };
    replacing(t, &title, false, &mut u);
    spelling(typos, &title, &mut u);
    corrections(t, &title, &mut u);
    sites(t, &mut u);
    template_actions(t, &title, &mut u);
    files(t, &mut u);
    edit_categories(t, &title, &mut u);
    fixed_text(t, &title, &mut u);
    replacing(t, &title, true, &mut u);
    u
}
