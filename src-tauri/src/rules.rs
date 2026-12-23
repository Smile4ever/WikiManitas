//! Edit rules in the style of AutoWikiBrowser. Pure text in, text out: no network.
use crate::{scan, templates};
use regex::{Captures, Regex};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    pub find: String,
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
    /// Only inside this template.
    pub in_template: String,
    /// Repeat as long as something changes.
    pub repeat: u32,
    /// Rules that only work on the text that was found.
    pub sub: Vec<Rule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Task {
    pub rules: Vec<Rule>,
    /// Leave templates, footnotes, link targets, files, quotes and URLs alone.
    pub protecting: bool,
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
    /// Give the AI examples of what you rejected or adjusted before.
    pub ai_learn: bool,
    pub templates: Vec<templates::Action>,
    /// "Old.jpg > New.jpg" per line; nothing after > removes the file.
    pub files: Vec<String>,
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
    pub recent_hours: u32,
    pub min_chars: usize,
    pub max_chars: usize,
    pub ai_instruction: String,
    pub must_containing: String,
    pub mag_not_containing: String,
    pub condition_regex: bool,
    pub redirects_skip: bool,
    pub only_minor_skip: bool,
    pub summary: String,
    pub minor_edit: bool,
    /// Names of namespaces on another wiki; not stored.
    #[serde(skip)]
    pub spaces: Option<Spaces>,
}
/// Fills in data per page, such as %%wikidata:P569%% or %%quarry:column%%. Edits without a value for this page are dropped.
pub fn fill_in(t: &Task, spot: &Regex, value: &dyn Fn(&regex::Captures) -> Option<String>) -> Task {
    let fill = |s: &str, adjust: &dyn Fn(String) -> String| -> Option<String> {
        let mut missed = false;
        let u = spot.replace_all(s, |c: &regex::Captures| value(c).filter(|w| !w.is_empty()).map_or_else(|| { missed = true; String::new() }, adjust)).into_owned();
        (!missed).then_some(u)
    };
    fn rules(v: &mut Vec<Rule>, fill: &dyn Fn(&str, &dyn Fn(String) -> String) -> Option<String>) {
        v.retain_mut(|r| {
            // In a regular expression a value is ordinary text.
            let find = fill(&r.find, &|w| if r.regex { regex::escape(&w) } else { w });
            let door = fill(&r.door, &|w| if r.regex { w.replace('$', "$$") } else { w });
            match (find, door) { (Some(z), Some(d)) => { (r.find, r.door) = (z, d); rules(&mut r.sub, fill); true } _ => false }
        });
    }
    let plain = |w: String| w;
    let mut t = t.clone();
    t.templates.retain_mut(|a| fill(&a.value, &plain).map(|w| a.value = w).is_some());
    rules(&mut t.rules, &fill);
    t.category_added.retain_mut(|c| fill(c, &plain).map(|w| *c = w).is_some());
    for v in [&mut t.prepend, &mut t.append, &mut t.ai_instruction] {
        *v = fill(v, &plain).unwrap_or_default();
    }
    t
}
/// What categories and files are called on another wiki.
#[derive(Debug, Clone)]
pub struct Spaces {
    cat: Regex,
    catname: String,
    file: Vec<String>,
}
impl Spaces {
    pub fn new(cat: &[String], file: &[String]) -> Self {
        let mut names: Vec<String> = cat.iter().filter(|c| !c.trim().is_empty()).map(|c| regex::escape(c.trim()).replace(' ', "[ _]")).collect();
        names.push("category".into());
        Self {
            cat: Regex::new(&format!(r"(?i)\[\[\s*(?:{})\s*:\s*([^\]|\n]+?)\s*(\|[^\]\n]*)?\]\]", names.join("|"))).unwrap_or_else(|_| CAT.clone()),
            catname: cat.first().filter(|c| !c.trim().is_empty()).cloned().unwrap_or_else(|| "Category".into()),
            file: file.iter().chain(cat).map(|b| format!("{}:", b.trim().to_lowercase())).collect(),
        }
    }
}
thread_local! { static HERE: std::cell::RefCell<Option<(Regex, String)>> = const { std::cell::RefCell::new(None) }; }
fn cat_re() -> Regex {
    HERE.with(|h| h.borrow().as_ref().map(|x| x.0.clone())).unwrap_or_else(|| CAT.clone())
}
fn cat_link(rest: &str) -> String {
    HERE.with(|h| format!("[[{}:{rest}]]", h.borrow().as_ref().map_or("Categorie", |x| &x.1)))
}
/// Prepares the names of the other wiki and cleans them up, also if something goes wrong along the way.
struct Temporary;
impl Temporary {
    fn set(r: Option<&Spaces>) -> Self {
        HERE.with(|h| *h.borrow_mut() = r.map(|r| (r.cat.clone(), r.catname.clone())));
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
/// Fixed corrections that do not depend on Dutch or on nlwiki.
pub const EVERYWHERE: &[&str] = &["external_link", "ref_gap", "duplicate_cat", "duplicate_refs", "br", "links", "headings", "template_spaces", "blanklines"];

impl Default for Task {
    fn default() -> Self {
        Self {
            rules: vec![], protecting: true, fixes: vec![], category_added: vec![], category_removed: vec![], cat_replace: vec![],
            prepend: String::new(), append: String::new(), dead_links: false, dead_links_plain: false, ai_learn: true,
            templates: vec![], files: vec![], typo_page: String::new(), dp: false, dp_ai: false, dp_only: vec![],
            skip_templates_over: ["Meebezig", "In gebruik", "Wiu", "Wiu2", "Nuweg"].map(String::from).to_vec(),
            recent_hours: 0, min_chars: 0, max_chars: 0, ai_instruction: String::new(),
            must_containing: String::new(), mag_not_containing: String::new(), condition_regex: false,
            redirects_skip: true, only_minor_skip: true, summary: String::new(), minor_edit: false, spaces: None,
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
}

pub struct Title<'a>(pub &'a str);
impl Title<'_> {
    /// AWB keywords, so that existing rules keep working.
    fn fill(&self, s: &str) -> String {
        if !s.contains("%%") {
            return s.into();
        }
        let (space, name) = match self.0.split_once(':') {
            Some((r, n)) if !n.starts_with(' ') => (r, n),
            _ => ("", self.0),
        };
        let today = crate::proposal::date_nl(chrono::Local::now().date_naive());
        [("title", self.0), ("fullpagename", self.0), ("pagename", name), ("namespace", space), ("titel", self.0), ("datum", today.as_str())]
            .iter().fold(s.to_string(), |t, (k, v)| t.replace(&format!("%%{k}%%"), v))
    }
}

/// Replacement text with the $ rules of .NET: "$1s" is group 1 followed by an s.
fn extend(door: &str, c: &fancy_regex::Captures) -> String {
    let mut out = String::new();
    let mut i = door.char_indices().peekable();
    while let Some((p, ch)) = i.next() {
        if ch != '$' {
            out.push(ch);
            continue;
        }
        let rest = &door[p + 1..];
        if rest.starts_with('$') {
            out.push('$');
            i.next();
        } else if rest.starts_with('&') {
            out.push_str(c.get(0).map_or("", |m| m.as_str()));
            i.next();
        } else if let Some((name, _)) = rest.strip_prefix('{').and_then(|r| r.split_once('}')) {
            let g = name.parse().ok().and_then(|n: usize| c.get(n)).or_else(|| c.name(name));
            out.push_str(g.map_or("", |m| m.as_str()));
            for _ in 0..name.chars().count() + 2 {
                i.next();
            }
        } else {
            let n = rest.bytes().take_while(u8::is_ascii_digit).count();
            // The longest number that refers to an existing group.
            match (1..=n.min(2)).rev().find_map(|l| rest[..l].parse::<usize>().ok().filter(|g| *g < c.len()).map(|g| (l, g))) {
                Some((l, g)) => {
                    out.push_str(c.get(g).map_or("", |m| m.as_str()));
                    for _ in 0..l {
                        i.next();
                    }
                }
                None => out.push('$'),
            }
        }
    }
    out
}

pub fn short(s: &str, max: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > max { format!("{}…", s.chars().take(max - 1).collect::<String>()) } else { s }
}

/// Short description for the summary, for example "definitif → definitief".
fn describe(old: &str, updated: &str) -> String {
    let short = |s: &str| short(s, 40);
    match (short(old), short(updated)) {
        (o, n) if n.is_empty() && !o.is_empty() => format!("'{o}' verwijderd"),
        (o, n) if o.is_empty() && !n.is_empty() => format!("'{n}' toegevoegd"),
        (o, n) if o == n => "witruimte aangepast".into(),
        (o, n) => format!("{o} → {n}"),
    }
}

fn escape(s: &str) -> String {
    s.replace("\\n", "\n").replace("\\t", "\t")
}

static CACHE: LazyLock<Mutex<HashMap<String, Arc<fancy_regex::Regex>>>> = LazyLock::new(Default::default);

fn regex_for(p: String) -> Result<Arc<fancy_regex::Regex>, String> {
    let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(r) = c.get(&p) {
        return Ok(r.clone());
    }
    // Spelling lists hold thousands of patterns; those should not be rebuilt for every page.
    if c.len() > 20_000 {
        c.clear();
    }
    let r = Arc::new(fancy_regex::RegexBuilder::new(&p).backtrack_limit(500_000).build().map_err(|e| e.to_string())?);
    c.insert(p, r.clone());
    Ok(r)
}

fn pattern(find: &str, regex: bool, casesensitive: bool, t: &Title) -> Result<Arc<fancy_regex::Regex>, String> {
    let find = t.fill(find);
    let p = if regex { find.clone() } else { fancy_regex::escape(&escape(&find)).into_owned() };
    regex_for(format!("{}{p}", if casesensitive { "" } else { "(?i)" })).map_err(|e| format!("Rule '{find}' is not a valid regular expression: {e}"))
}

pub fn compile(r: &Rule, t: &Title) -> Result<Arc<fancy_regex::Regex>, String> {
    pattern(&r.find, r.regex, r.casesensitive, t)
}

/// All errors in a rule, its conditions and its sub-rules.
pub fn errors(r: &Rule, deep: usize) -> Vec<String> {
    if !r.on {
        return vec![];
    }
    let t = Title("Preview");
    let mut v: Vec<String> = [&r.find, &r.asif_contains, &r.asif_not_contains].iter().filter(|p| !p.is_empty()).filter_map(|p| pattern(p, r.regex, r.casesensitive, &t).err()).collect();
    if deep >= 5 {
        v.push("Sub-rules can be at most five levels deep.".into());
    } else {
        v.extend(r.sub.iter().flat_map(|s| errors(s, deep + 1)));
    }
    v
}

fn apply_rule(text: &str, r: &Rule, t: &Title, strict: bool) -> Result<(String, usize, String), String> {
    if r.in_template.trim().is_empty() {
        return op_range(text, r, t, strict);
    }
    let (mut out, mut n, mut first) = (text.to_string(), 0, String::new());
    // Only outermost ones: nested ones are already inside.
    let mut range: Vec<std::ops::Range<usize>> = vec![];
    for s in templates::with_name(text, &r.in_template) {
        if range.last().is_none_or(|b| s.begin >= b.end) {
            range.push(s.begin..s.end);
        }
    }
    for b in range.into_iter().rev() {
        let (updated, k, e) = op_range(&text[b.clone()], r, t, false)?;
        if k > 0 {
            out.replace_range(b, &updated);
            n += k;
            first = e;
        }
    }
    Ok((out, n, first))
}

fn op_range(text: &str, r: &Rule, t: &Title, strict: bool) -> Result<(String, usize, String), String> {
    let heavy = || format!("Rule '{}' is too heavy for this page", r.find);
    let contains = |p: &str| -> Result<bool, String> { pattern(p, r.regex, r.casesensitive, t)?.is_match(text).map_err(|_| heavy()) };
    if (!r.asif_contains.is_empty() && !contains(&r.asif_contains)?) || (!r.asif_not_contains.is_empty() && contains(&r.asif_not_contains)?) {
        return Ok((text.into(), 0, String::new()));
    }
    let (mut out, mut n, mut first) = (text.to_string(), 0, String::new());
    for _ in 0..r.repeat.clamp(1, 50) {
        let (updated, k, e) = een_times(&out, r, t, strict)?;
        if k == 0 {
            break;
        }
        if n == 0 {
            first = e;
        }
        n += k;
        out = updated;
    }
    Ok((out, n, first))
}

/// Applies sub-rules to a piece of found text.
fn subrules(piece: String, r: &Rule, t: &Title) -> Result<String, String> {
    let mut s = piece;
    for sub in r.sub.iter().filter(|x| x.on && (!x.find.is_empty() || !x.sub.is_empty())) {
        s = apply_rule(&s, sub, t, false)?.0;
    }
    Ok(s)
}

fn een_times(text: &str, r: &Rule, t: &Title, strict: bool) -> Result<(String, usize, String), String> {
    if r.find.is_empty() {
        let updated = subrules(text.into(), r, t)?;
        let n = (updated != text) as usize;
        return Ok((updated, n, if n > 0 { "tekst aangepast".into() } else { String::new() }));
    }
    let re = compile(r, t)?;
    let door = escape(&t.fill(&r.door));
    // Without replacement text, sub-rules leave the hit itself.
    let preserve = door.is_empty() && r.sub.iter().any(|s| s.on);
    let mut m: Option<Vec<bool>> = None;
    let (mut out, mut last, mut n, mut first) = (String::new(), 0, 0, String::new());
    for c in re.captures_iter(text) {
        let c = c.map_err(|_| format!("Rule '{}' is too heavy for this page", r.find))?;
        let g = c.get(0).unwrap();
        // The mask is expensive and usually there is no hit.
        let m = m.get_or_insert_with(|| scan::edit_mask(text, strict));
        if m[g.start()..g.end()].iter().any(|x| *x) || (g.start() == g.end() && g.start() < m.len() && m[g.start()]) {
            continue;
        }
        let updated = if preserve { g.as_str().to_string() } else if r.regex { extend(&door, &c) } else { door.clone() };
        let updated = subrules(updated, r, t)?;
        if updated != g.as_str() {
            if n == 0 {
                first = describe(g.as_str(), &updated);
            }
            n += 1;
        }
        out.push_str(&text[last..g.start()]);
        out.push_str(&updated);
        last = g.end();
    }
    out.push_str(&text[last..]);
    Ok((out, n, first))
}

pub struct Fix {
    pub id: &'static str,
    pub name: &'static str,
    /// Text for the edit summary.
    pub short: &'static str,
    /// Only changes the wikitext, not what readers see.
    pub cosmetic: bool,
}
pub const FIXES: &[Fix] = &[
    Fix { id: "external_link", name: "Repair double brackets around external links", short: "externe links hersteld", cosmetic: false },
    Fix { id: "ref_gap", name: "Remove space between punctuation and footnote", short: "spatie voor voetnoot weg", cosmetic: false },
    Fix { id: "duplicate_cat", name: "Remove duplicate categories", short: "dubbele categorie weg", cosmetic: false },
    Fix { id: "duplicate_refs", name: "Merge identical footnotes", short: "dubbele voetnoten samengevoegd", cosmetic: false },
    Fix { id: "dates", name: "Dates: 03 Mei 2009 becomes 3 mei 2009", short: "datumnotatie", cosmetic: false },
    Fix { id: "citationdates", name: "English dates in Citeer templates: 3 May 2009 becomes 2009-05-03", short: "datums in bronvermelding", cosmetic: false },
    Fix { id: "sorting", name: "Replace identical sort keys in all categories with DEFAULTSORT", short: "DEFAULTSORT", cosmetic: true },
    Fix { id: "br", name: "Repair faulty line breaks such as </br>", short: "regeleinden hersteld", cosmetic: false },
    Fix { id: "duplicate_word", name: "Remove double words such as 'de de'", short: "dubbel woord weg", cosmetic: false },
    Fix { id: "links", name: "Simplify links: [[Gent|Gent]] becomes [[Gent]]", short: "links vereenvoudigd", cosmetic: true },
    Fix { id: "namespace", name: "Translate English namespaces (File, Image, Category)", short: "naamruimten vertaald", cosmetic: true },
    Fix { id: "headings", name: "Even out spaces around headings", short: "opmaak kopjes", cosmetic: true },
    Fix { id: "template_spaces", name: "Even out spaces in templates with one parameter per line", short: "spaties in sjablonen", cosmetic: true },
    Fix { id: "blanklines", name: "Remove superfluous blank lines and trailing spaces", short: "whitespace", cosmetic: true },
];

macro_rules! lazy {
    ($n:ident, $r:expr) => { static $n: LazyLock<Regex> = LazyLock::new(|| Regex::new($r).unwrap()); };
}
lazy!(EXT, r"\[\[\s*(https?://[^\s\[\]|]+)(?:[\s|]+([^\[\]]*))?\]\]");
lazy!(REFSP, r"([.,;:!?])[ \t]+(<ref[\s>])");
lazy!(BR, r"(?i)</br\s*/?>|<br\s*\\>|<br\.>|<\s+br\s*/?>");
lazy!(PIPE, r"\[\[([^\[\]|#:\n]+)\|([^\[\]|\n]+)\]\]");
lazy!(NS, r"(?i)\[\[\s*(file|image|afbeelding|category)\s*:\s*");
lazy!(HEADING, r"(?m)^(={2,6})[ \t]*([^=\n](?:[^\n]*?[^=\n])?)[ \t]*(={2,6})[ \t]*$");
lazy!(END, r"(?m)[ \t]+$");
lazy!(WHITE, r"\n{4,}");
lazy!(CAT, r"(?i)\[\[\s*(?:categorie|category)\s*:\s*([^\]|\n]+?)\s*(\|[^\]\n]*)?\]\]");
// Deliberately a short list: words such as 'dat dat' and 'die die' can be right.
/// Only words that are never right twice in a row: "omdat het het grootste is" and "komt voor voor 1900" are fine.
/// The first may not be the end of a longer word ("[[dorp]]en en"), the second not the start of one ("de de-escalatie").
static DUPLICATE: LazyLock<fancy_regex::Regex> = LazyLock::new(|| fancy_regex::Regex::new(r"(?<![\w\]}>'’/-])(de|een|en)[ \t]+\1(?![\w'’/-])").unwrap());

fn replace(t: &str, re: &Regex, strict: bool, f: impl Fn(&Captures) -> Option<String>) -> String {
    let m = scan::edit_mask(t, strict);
    re.replace_all(t, |c: &Captures| {
        let g = c.get(0).unwrap();
        if m[g.start()] { g.as_str().to_string() } else { f(c).unwrap_or_else(|| g.as_str().to_string()) }
    }).into_owned()
}

fn first_upper(s: &str) -> String {
    let s = s.replace('_', " ");
    let s = s.trim();
    let mut c = s.chars();
    c.next().map_or(String::new(), |e| e.to_uppercase().chain(c).collect())
}

fn simplify_link(c: &Captures) -> Option<String> {
    let (target, label) = (c[1].trim(), &c[2]);
    if first_upper(target) == first_upper(label) && label.trim() == label {
        return Some(format!("[[{label}]]"));
    }
    // The Dutch link trail glues lowercase letters after ]] to the link.
    let n = target.chars().count();
    let (heading, tail): (String, String) = (label.chars().take(n).collect(), label.chars().skip(n).collect());
    let trail = !tail.is_empty() && tail.chars().all(|x| x.is_ascii_lowercase() || "äöüïëéèà".contains(x));
    (trail && first_upper(target) == first_upper(&heading)).then(|| format!("[[{heading}]]{tail}"))
}

pub fn apply_fix(id: &str, t: &str) -> String {
    match id {
        "external_link" => replace(t, &EXT, false, |c| Some(match c.get(2).map(|m| m.as_str().trim()).filter(|s| !s.is_empty()) {
            Some(l) => format!("[{} {l}]", &c[1]),
            None => format!("[{}]", &c[1]),
        })),
        "ref_gap" => {
            // The mask hides footnotes themselves; not the punctuation before them.
            replace(t, &REFSP, false, |c| Some(format!("{}{}", &c[1], &c[2])))
        }
        "br" => replace(t, &BR, false, |_| Some("<br />".into())),
        "links" => replace(t, &PIPE, false, simplify_link),
        "namespace" => replace(t, &NS, false, |c| Some(if c[1].eq_ignore_ascii_case("category") { "[[Categorie:" } else { "[[Bestand:" }.into())),
        "template_spaces" => crate::templates::even_spaces(t),
        "headings" => replace(t, &HEADING, false, |c| (c[1] == c[3]).then(|| format!("{} {} {}", &c[1], c[2].trim(), &c[1]))),
        "blanklines" => {
            let t = replace(t, &END, false, |_| Some(String::new()));
            replace(&t, &WHITE, false, |_| Some("\n\n".into()))
        }
        "duplicate_word" => {
            let m = scan::edit_mask(t, true);
            DUPLICATE.replace_all(t, |c: &fancy_regex::Captures| {
                let g = c.get(0).unwrap();
                if m[g.start()] { g.as_str().to_string() } else { c[1].to_string() }
            }).into_owned()
        }
        "duplicate_refs" => duplicate_refs(t),
        "sorting" => sorting(t),
        "dates" => replace(t, &DATE, true, |c| {
            let month = c[2].to_lowercase();
            let day = c[1].parse::<u32>().ok().filter(|d| (1..=31).contains(d))?;
            Some(format!("{day} {month} {}", &c[3]))
        }),
        "citationdates" => citationdates(t),
        "duplicate_cat" => {
            let m = scan::edit_mask(t, false);
            let mut seen = HashSet::new();
            let mut out = String::new();
            let mut l = 0;
            for c in cat_re().captures_iter(t) {
                let g = c.get(0).unwrap();
                if m[g.start()] || seen.insert(first_upper(&c[1])) {
                    continue;
                }
                out.push_str(&t[l..g.start()]);
                l = g.end();
                if out.ends_with('\n') && t[l..].starts_with('\n') {
                    l += 1;
                }
            }
            out.push_str(&t[l..]);
            out
        }
        _ => t.into(),
    }
}

lazy!(DATE, r"(?i)\b(\d{1,2}) (januari|februari|maart|april|mei|juni|juli|augustus|september|oktober|november|december) (\d{4})\b");
lazy!(REF, r#"(?is)<ref(?:\s+name\s*=\s*("[^"]*"|'[^']*'|[^\s"'>/]+))?\s*>(.*?)</ref\s*>"#);
lazy!(REFNAME, r#"(?i)<ref\s+name\s*=\s*("[^"]*"|'[^']*'|[^\s"'>/]+)"#);
lazy!(REFBLOK, r"(?is)<references\b[^>]*[^/>]?>.*?</references\s*>");

/// Merges footnotes with exactly the same content. Footnotes with a group are left alone.
fn duplicate_refs(t: &str) -> String {
    let m = scan::edit_mask(t, false);
    let blocks: Vec<_> = REFBLOK.find_iter(t).map(|x| x.range()).collect();
    let plain = |s: &str| s.trim_matches(['"', '\'']).to_string();
    let mut names: HashSet<String> = REFNAME.captures_iter(t).map(|c| plain(&c[1])).collect();
    let mut groups: Vec<(String, Vec<(std::ops::Range<usize>, Option<String>)>)> = vec![];
    for c in REF.captures_iter(t) {
        let g = c.get(0).unwrap();
        let content = c[2].trim().to_string();
        let low = content.to_lowercase();
        if m[g.start()] || blocks.iter().any(|b| b.contains(&g.start())) || content.chars().count() < 15 || low.starts_with("idem") || low.starts_with("ibid") {
            continue;
        }
        let e = (g.range(), c.get(1).map(|n| plain(n.as_str())));
        match groups.iter_mut().find(|x| x.0 == content) {
            Some(x) => x.1.push(e),
            None => groups.push((content, vec![e])),
        }
    }
    let mut modify = vec![];
    for (content, spots) in groups.into_iter().filter(|g| g.1.len() > 1) {
        let name = spots[0].1.clone().or_else(|| spots.iter().find_map(|p| p.1.clone())).unwrap_or_else(|| {
            let n = (1..).map(|i| format!("Bron{i}")).find(|n| !names.contains(n)).unwrap();
            names.insert(n.clone());
            n
        });
        if name.contains('"') {
            continue;
        }
        modify.push((spots[0].0.clone(), format!("<ref name=\"{name}\">{content}</ref>")));
        for (r, n) in &spots[1..] {
            // Another name may be in use elsewhere.
            if n.as_ref().is_none_or(|n| *n == name) {
                modify.push((r.clone(), format!("<ref name=\"{name}\" />")));
            }
        }
    }
    if modify.len() < 2 {
        return t.into();
    }
    modify.sort_by_key(|w| std::cmp::Reverse(w.0.start));
    let mut out = t.to_string();
    for (r, n) in modify {
        out.replace_range(r, &n);
    }
    out
}

fn sorting(t: &str) -> String {
    let low = t.to_lowercase();
    if low.contains("{{defaultsort") || low.contains("{{standaardsortering") {
        return t.into();
    }
    let m = scan::edit_mask(t, false);
    let re = cat_re();
    let cats: Vec<_> = re.captures_iter(t).filter(|c| !m[c.get(0).unwrap().start()]).collect();
    let key = |c: &Captures| c.get(2).map(|x| x.as_str()[1..].trim().to_string()).unwrap_or_default();
    let Some(s) = cats.first().map(&key) else { return t.into() };
    if cats.len() < 2 || s.chars().filter(|c| c.is_alphabetic()).count() < 2 || cats.iter().any(|c| key(c) != s) {
        return t.into();
    }
    let out = replace(t, &re, false, |c| Some(cat_link(&c[1])));
    let b = cats[0].get(0).unwrap().start();
    format!("{}{{{{DEFAULTSORT:{s}}}}}\n{}", &out[..b], &out[b..])
}

fn citationdates(t: &str) -> String {
    lazy!(AND1, r"(?i)^(\d{1,2}) (january|february|march|april|may|june|july|august|september|october|november|december),? (\d{4})$");
    lazy!(AND2, r"(?i)^(january|february|march|april|may|june|july|august|september|october|november|december) (\d{1,2}),? (\d{4})$");
    const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
    let month = |s: &str| MONTHS.iter().position(|m| *m == s.to_lowercase()).map(|i| i as u32 + 1);
    let mut spots = vec![];
    for s in templates::every(t).iter().filter(|s| s.name.starts_with("Citeer")) {
        for p in s.params.iter().filter(|p| ["datum", "bezochtdatum", "archiefdatum"].contains(&p.name.as_str())) {
            let Some(b) = p.after_is else { continue };
            let raw = &t[b..p.end];
            let w = raw.trim();
            let d = AND1.captures(w).and_then(|c| Some((c[3].parse().ok()?, month(&c[2])?, c[1].parse().ok()?)))
                .or_else(|| AND2.captures(w).and_then(|c| Some((c[3].parse().ok()?, month(&c[1])?, c[2].parse().ok()?))));
            if let Some(d) = d.and_then(|(j, m, d)| chrono::NaiveDate::from_ymd_opt(j, m, d)) {
                let v = b + raw.len() - raw.trim_start().len();
                spots.push((v..v + w.len(), d.to_string()));
            }
        }
    }
    let mut out = t.to_string();
    spots.sort_by_key(|p| std::cmp::Reverse(p.0.start));
    for (r, n) in spots {
        out.replace_range(r, &n);
    }
    out
}

fn cat_name(s: &str) -> String {
    let s = s.trim().trim_start_matches("[[").trim_end_matches("]]");
    let heading = s.split_once(':').map(|(k, x)| (cat_re().is_match(&format!("[[{k}:x]]")) || k.trim().eq_ignore_ascii_case("categorie"), x));
    let plain = heading.filter(|k| k.0).map_or(s, |x| x.1);
    first_upper(plain)
}

fn categories(t: &str) -> Vec<String> {
    let m = scan::edit_mask(t, false);
    cat_re().captures_iter(t).filter(|c| !m[c.get(0).unwrap().start()]).map(|c| first_upper(&c[1])).collect()
}

fn category_removed(t: &str, name: &str) -> String {
    let m = scan::edit_mask(t, false);
    let (mut out, mut l) = (String::new(), 0);
    for c in cat_re().captures_iter(t) {
        let g = c.get(0).unwrap();
        if m[g.start()] || first_upper(&c[1]) != name {
            continue;
        }
        out.push_str(&t[l..g.start()]);
        l = g.end();
        if (out.is_empty() || out.ends_with('\n')) && t[l..].starts_with('\n') {
            l += 1;
        }
    }
    out.push_str(&t[l..]);
    out
}

fn category_added(t: &str, name: &str) -> String {
    let m = scan::edit_mask(t, false);
    let rule = cat_link(name);
    match cat_re().find_iter(t).filter(|g| !m[g.start()]).last() {
        Some(g) => format!("{}\n{rule}{}", &t[..g.end()], &t[g.end()..]),
        None => format!("{}\n\n{rule}", t.trim_end()),
    }
}

/// Why a page is not eligible, or None.
pub fn skip(t: &Task, text: &str) -> Result<Option<String>, String> {
    let n = text.chars().count();
    if t.min_chars > 0 && n < t.min_chars {
        return Ok(Some("Shorter than the minimum".into()));
    }
    if t.max_chars > 0 && n > t.max_chars {
        return Ok(Some("Longer than the maximum".into()));
    }
    if scan::is_redirect(text) && t.redirects_skip {
        return Ok(Some("Redirect".into()));
    }
    if scan::blocked(text) {
        return Ok(Some("Contains {{nobots}} or {{meebezig}}".into()));
    }
    let avoid: Vec<String> = t.skip_templates_over.iter().map(|s| templates::name_from(s)).filter(|s| !s.is_empty()).collect();
    if let Some(s) = templates::every(text).into_iter().find(|s| avoid.contains(&s.name)) {
        return Ok(Some(format!("Contains the template {}", s.name)));
    }
    let contains = |p: &str| -> Result<bool, String> {
        let r = Rule { find: p.into(), regex: t.condition_regex, ..Default::default() };
        compile(&r, &Title(""))?.is_match(text).map_err(|_| "The condition is too heavy for this page".into())
    };
    if !t.must_containing.is_empty() && !contains(&t.must_containing)? {
        return Ok(Some("Does not contain the required text".into()));
    }
    if !t.mag_not_containing.is_empty() && contains(&t.mag_not_containing)? {
        return Ok(Some("Contains excluded text".into()));
    }
    Ok(None)
}

pub fn apply(t: &Task, title: &str, text: &str, typos: &[Rule]) -> Outcome {
    let _spaces = Temporary::set(t.spaces.as_ref());
    let title = Title(title);
    let mut u = Outcome { text: text.into(), ..Default::default() };
    for r in t.rules.iter().filter(|r| r.on && (!r.find.is_empty() || !r.sub.is_empty())) {
        match apply_rule(&u.text, r, &title, t.protecting) {
            Ok((updated, n, first)) if n > 0 => {
                let name = if !r.problem_note.is_empty() { r.problem_note.clone() } else { first };
                u.actions.push(if n > 1 { format!("{name} ({n}×)") } else { name });
                u.substantive |= !r.minor;
                u.causes.push(format!("Rule: {}", if r.problem_note.is_empty() { short(&format!("{} → {}", r.find, r.door), 60) } else { r.problem_note.clone() }));
                u.text = updated;
            }
            Ok(_) => {}
            Err(e) => u.notes.push(e),
        }
    }
    let mut spelling = vec![];
    for r in typos {
        // If the "error" is in the title itself, it is probably a name.
        if compile(r, &title).is_ok_and(|x| x.is_match(title.0).unwrap_or(true)) {
            continue;
        }
        if let Ok((updated, n, first)) = apply_rule(&u.text, r, &title, true) {
            if n > 0 && updated != u.text {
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
    for f in FIXES.iter().filter(|f| t.fixes.iter().any(|x| x == f.id)) {
        let updated = apply_fix(f.id, &u.text);
        if updated != u.text {
            u.actions.push(f.short.into());
            u.causes.push(format!("Correction: {}", f.short));
            u.substantive |= !f.cosmetic;
            u.text = updated;
        }
    }
    let step = |u: &mut Outcome, updated: String, action: String, cause: &str| {
        if updated != u.text {
            u.text = updated;
            u.actions.push(action);
            if !u.causes.iter().any(|o| o == cause) {
                u.causes.push(cause.into());
            }
            u.substantive = true;
        }
    };
    for a in &t.templates {
        let (t2, s, p, w) = (templates::apply(&u.text, a), templates::name_from(&a.template), a.param.trim(), a.value.trim());
        let what = match a.action.as_str() {
            "rename" => format!("sjabloon {s} → {w}"),
            "remove" => format!("sjabloon {s} verwijderd"),
            "param_rename" => format!("{s}: {p} → {w}"),
            "param_dropped" => format!("{s}: {p} verwijderd"),
            _ => format!("{s}: {p} ingevuld"),
        };
        step(&mut u, t2, what, "Template actions");
    }
    for b in t.files.iter().filter(|b| !b.trim().is_empty()) {
        let Some((old, updated)) = b.split_once('>') else {
            u.notes.push(format!("File line without >: {b}"));
            continue;
        };
        let (old, updated) = (old.trim(), updated.trim());
        let t2 = templates::file(&u.text, old, updated);
        step(&mut u, t2, if updated.is_empty() { format!("bestand {old} verwijderd") } else { format!("bestand {old} → {updated}") }, "Files");
    }
    for r in &t.cat_replace {
        let Some((old, updated)) = r.split_once('>') else { continue };
        let (old, updated) = (cat_name(old), cat_name(updated));
        let now = categories(&u.text);
        if !now.contains(&old) || updated.is_empty() {
            continue;
        }
        let t2 = if now.contains(&updated) {
            category_removed(&u.text, &old)
        } else {
            replace(&u.text, &cat_re(), false, |c| (first_upper(&c[1]) == old).then(|| cat_link(&format!("{updated}{}", c.get(2).map_or("", |m| m.as_str())))))
        };
        step(&mut u, t2, format!("categorie {old} → {updated}"), "Categories");
    }
    for c in t.category_removed.iter().map(|c| cat_name(c)).filter(|c| !c.is_empty()) {
        let t2 = category_removed(&u.text, &c);
        step(&mut u, t2, format!("categorie {c} verwijderd"), "Categories");
    }
    for c in t.category_added.iter().map(|c| cat_name(c)).filter(|c| !c.is_empty()) {
        if !categories(&u.text).contains(&c) {
            let t2 = category_added(&u.text, &c);
            step(&mut u, t2, format!("categorie {c} toegevoegd"), "Categories");
        }
    }
    let before = title.fill(t.prepend.trim());
    if !before.is_empty() && !u.text.contains(&before) {
        let t2 = format!("{before}\n{}", u.text);
        step(&mut u, t2, "tekst vooraan toegevoegd".into(), "Fixed text");
    }
    let behind = title.fill(t.append.trim());
    if !behind.is_empty() && !u.text.contains(&behind) {
        let t2 = format!("{}\n\n{behind}", u.text.trim_end());
        step(&mut u, t2, "tekst achteraan toegevoegd".into(), "Fixed text");
    }
    u
}

/// Problems an edit can cause; only what is new compared with the old text.
pub fn notes(old: &str, updated: &str) -> Vec<String> {
    let mut v = vec![];
    for (a, b, name) in [("{{", "}}", "templates"), ("[[", "]]", "links"), ("{|", "|}", "tables")] {
        let askew = |t: &str| t.matches(a).count() as i64 - t.matches(b).count() as i64;
        if askew(updated) != askew(old) && askew(updated) != 0 {
            v.push(format!("Opening and closing brackets of {name} are no longer balanced."));
        }
    }
    let refs = |t: &str| (t.matches("<ref").count(), t.matches("</ref>").count());
    if refs(updated).0 < refs(old).0 {
        v.push(format!("{} footnotes have disappeared.", refs(old).0 - refs(updated).0));
    }
    if updated.len() * 10 < old.len() * 8 {
        v.push("The page becomes more than 20% shorter.".into());
    }
    if updated.trim().is_empty() {
        v.push("The page would become empty.".into());
    }
    v
}

/// What the app itself puts in a summary, in English for other wikis. Your own descriptions stay as they are.
fn english(a: &str) -> String {
    for (nl, en) in [("externe links hersteld", "fixed external links"), ("spatie voor voetnoot weg", "removed space before footnote"), ("dubbele categorie weg", "removed duplicate category"), ("dubbele voetnoten samengevoegd", "merged duplicate references"),
        ("regeleinden hersteld", "fixed line breaks"), ("links vereenvoudigd", "simplified links"), ("opmaak kopjes", "heading spacing"), ("whitespace", "whitespace"), ("tekst vooraan toegevoegd", "added text at the top"), ("tekst achteraan toegevoegd", "added text at the end"), ("AI-wijziging", "AI-assisted change")] {
        if a == nl { return en.into(); }
    }
    let heading = a.split(' ').next().unwrap_or(a);
    let rest = |r: &str| [(" verwijderd", " removed"), (" toegevoegd", " added")].iter().find_map(|(n, e)| r.strip_suffix(n).map(|x| format!("{x}{e}"))).unwrap_or_else(|| r.into());
    let r = a.strip_prefix(heading).unwrap_or("").trim_start();
    match heading {
        "sjabloon" => format!("template {}", rest(r)),
        "categorie" => format!("category {}", rest(r)),
        "bestand" => format!("file {}", rest(r)),
        "spelling:" => a.into(),
        _ => a.strip_suffix(" ingevuld").filter(|x| x.contains(": ")).map(|x| format!("{x} filled in")).unwrap_or_else(|| if a.contains(": ") { rest(a) } else { a.into() }),
    }
}

pub fn summary(t: &Task, title: &str, actions: &[String], other: bool) -> String {
    let list = if other { actions.iter().map(|a| english(a)).collect::<Vec<_>>().join("; ") } else { actions.join("; ") };
    let base = if t.summary.trim().is_empty() { "%%actions%%".to_string() } else { Title(title).fill(&t.summary) };
    let s = base.replace("%%actions%%", &list);
    s.trim().chars().take(480).collect()
}

/// Reads find-and-replace rules from an AWB settings file or a list of <Typo> rules.
pub fn importfile(text: &str) -> Vec<Rule> {
    lazy!(REPL, r"(?s)<Replacement>(.*?)</Replacement>");
    lazy!(TYPO, r#"<Typo\s+([^>]*?)/?>"#);
    lazy!(ATTR, r#"(\w+)\s*=\s*"([^"]*)""#);
    let un = |s: &str| html_escape::decode_html_entities(s).into_owned();
    let mut v = vec![];
    for r in REPL.captures_iter(text) {
        let field = |n: &str| {
            let b = &r[1];
            let (a, z) = (format!("<{n}>"), format!("</{n}>"));
            b.find(&a).and_then(|i| b[i + a.len()..].find(&z).map(|j| un(&b[i + a.len()..i + a.len() + j]))).unwrap_or_default()
        };
        let options = field("RegularExpressionOptions");
        let mut find = field("Find");
        let regex = field("IsRegex") == "true";
        // .NET options become inline flags.
        let flag: String = [("Singleline", 's'), ("Multiline", 'm')].iter().filter(|(n, _)| options.contains(n)).map(|x| x.1).collect();
        if regex && !flag.is_empty() {
            find = format!("(?{flag}){find}");
        }
        if !find.is_empty() {
            v.push(Rule { find, door: field("Replace"), regex, casesensitive: !options.contains("IgnoreCase"), on: field("Enabled") != "false", minor: field("Minor") == "true", problem_note: field("Comment"), ..Default::default() });
        }
    }
    for c in TYPO.captures_iter(text) {
        let a: std::collections::HashMap<String, String> = ATTR.captures_iter(&c[1]).map(|x| (x[1].to_lowercase(), un(&x[2]))).collect();
        if let (Some(z), Some(d)) = (a.get("find"), a.get("replace")) {
            v.push(Rule { find: z.clone(), door: d.clone(), regex: true, casesensitive: true, on: true, minor: false, ..Default::default() });
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn other_wiki() {
        let r = Some(Spaces::new(&["Catégorie".into(), "Category".into()], &["Fichier".into()]));
        let task = Task { spaces: r, category_added: vec!["Catégorie:Nouveau".into()], category_removed: vec!["Vieux".into()], cat_replace: vec!["a > b".into()], fixes: vec!["duplicate_cat".into()],
            rules: vec![Rule { find: "chat".into(), door: "chien".into(), on: true, casesensitive: true, ..Default::default() }], ..Default::default() };
        let u = apply(&task, "T", "Un chat. [[Fichier:chat.jpg|vignette|x]]\n\n[[Catégorie:A|tri]]\n[[catégorie:Vieux]]\n[[Category:A]]", &[]);
        assert_eq!(u.text, "Un chien. [[Fichier:chat.jpg|vignette|x]]\n\n[[Catégorie:B|tri]]\n[[Catégorie:Nouveau]]\n");
        assert_eq!(summary(&task, "T", &u.actions, true), "chat → chien; removed duplicate category; category A → B; category Vieux removed; category Nouveau added");
        // After that, the home wiki applies again.
        assert_eq!(category_added("x", "Y"), "x\n\n[[Categorie:Y]]");
    }
    fn r(find: &str, door: &str, regex: bool) -> Rule {
        Rule { find: find.into(), door: door.into(), regex, casesensitive: true, on: true, ..Default::default() }
    }
    fn t(rules: Vec<Rule>) -> Task {
        Task { rules, ..Default::default() }
    }

    #[test]
    fn protects_and_replaces() {
        let text = "Een pagina's {{x|fout}} en fout.<ref>fout</ref> [[fout|tekst]] https://a.be/fout <nowiki>fout</nowiki> „fout” [[a|fout]]";
        let u = apply(&t(vec![r("fout", "goed", false)]), "A", text, &[]);
        assert_eq!(u.text, "Een pagina's {{x|fout}} en goed.<ref>fout</ref> [[fout|tekst]] https://a.be/fout <nowiki>fout</nowiki> „fout” [[a|goed]]");
        assert_eq!(u.actions, ["fout → goed (2×)"]);
        let u = apply(&Task { protecting: false, ..t(vec![r("fout", "goed", false)]) }, "A", "{{x|fout}} <nowiki>fout</nowiki>", &[]);
        assert_eq!(u.text, "{{x|goed}} <nowiki>fout</nowiki>");
    }
    #[test]
    fn dotnet_groups_and_lookbehind() {
        assert_eq!(apply(&t(vec![r(r"(\w+)-(\w+)", "$2s ${1} $$ $&", true)]), "A", "aa-bb", &[]).text, "bbs aa $ aa-bb");
        assert_eq!(apply(&t(vec![r(r"(?<=nr )\d+", "%%title%%\\n", true)]), "Gent", "nr 12.", &[]).text, "nr Gent\n.");
        let u = apply(&t(vec![r("(", "", true)]), "A", "x", &[]);
        assert!(u.notes[0].contains("not a valid"));
        assert_eq!(u.text, "x");
        assert_eq!(apply(&t(vec![r("(", "[", false)]), "A", "é(", &[]).text, "é[");
        assert_eq!(apply(&t(vec![r("$", "kost $5", false)]), "A", "a $", &[]).text, "a kost $5");
    }
    #[test]
    fn safe_corrections() {
        for (id, a, b) in [
            ("external_link", "[[http://a.be tekst]] [[http://a.be]]", "[http://a.be tekst] [http://a.be]"),
            ("ref_gap", "Zin. <ref>a</ref> En <ref>b</ref>", "Zin.<ref>a</ref> En <ref>b</ref>"),
            ("br", "a</br>b<br\\>c<br>d", "a<br />b<br />c<br>d"),
            ("links", "[[Gent|Gent]] [[Gent|gent]] [[Auto|auto's]] [[Boom|bomen]] [[Fiets|fietsen]] [[A|B]] <nowiki>[[A|A]]</nowiki>", "[[Gent]] [[gent]] [[Auto|auto's]] [[Boom|bomen]] [[fiets]]en [[A|B]] <nowiki>[[A|A]]</nowiki>"),
            ("namespace", "[[File:a.jpg]] [[category: B]] [[Image:c.png]]", "[[Bestand:a.jpg]] [[Categorie:B]] [[Bestand:c.png]]"),
            ("headings", "==Kop==\n===  Sub ===\n== a = b ==\n==x===", "== Kop ==\n=== Sub ===\n== a = b ==\n==x==="),
            ("blanklines", "a  \n\n\n\n\nb", "a\n\nb"),
            ("duplicate_word", "in de de stad, de van der Berg, dat dat", "in de stad, de van der Berg, dat dat"),
            ("duplicate_word", "[[dorp]]en en [[boerderij]]en, ''dorp''en en, en en ook een een huis", "[[dorp]]en en [[boerderij]]en, ''dorp''en en, en ook een huis"),
            ("duplicate_word", "de de-escalatie, en en/of, omdat het het grootste is, komt voor voor 1900", "de de-escalatie, en en/of, omdat het het grootste is, komt voor voor 1900"),
            ("duplicate_cat", "x\n[[Categorie:A]]\n[[categorie:a|z]]\n[[Categorie:B]]", "x\n[[Categorie:A]]\n[[Categorie:B]]"),
        ] {
            assert_eq!(apply_fix(id, a), b, "{id}");
            assert_eq!(apply_fix(id, b), b, "{id} is stabiel");
        }
    }
    #[test]
    fn categories_editing() {
        let task = Task { category_added: vec!["Nieuw".into(), "B".into()], category_removed: vec!["Categorie:Weg".into()], cat_replace: vec!["a > Categorie:c".into()], ..Default::default() };
        let u = apply(&task, "T", "tekst\n\n[[Categorie:A|sort]]\n[[Categorie:Weg]]\n[[Categorie:B]]", &[]);
        assert_eq!(u.text, "tekst\n\n[[Categorie:C|sort]]\n[[Categorie:B]]\n[[Categorie:Nieuw]]");
        assert_eq!(apply(&task, "T", &u.text, &[]).actions.len(), 0);
        assert_eq!(apply(&Task { category_added: vec!["X".into()], ..Default::default() }, "T", "a", &[]).text, "a\n\n[[Categorie:X]]");
    }
    #[test]
    fn conditions_and_cosmetic() {
        let task = Task { must_containing: "Infobox".into(), ..Default::default() };
        assert!(skip(&task, "niets").unwrap().is_some());
        assert!(skip(&task, "{{infobox}}").unwrap().is_none());
        assert_eq!(skip(&Task::default(), "#DOORVERWIJZING [[A]]").unwrap().unwrap(), "Redirect");
        assert!(!apply(&Task { fixes: vec!["headings".into()], ..Default::default() }, "A", "==K==", &[]).substantive);
        assert!(!notes("{{a}}", "{{a}").is_empty());
        assert!(notes("{{a", "{{a b").is_empty() || notes("{{a", "{{a b").len() == 0);
    }
    #[test]
    fn imports_awb() {
        let v = importfile(r#"<Replacement><Find>a&lt;b</Find> <Replace>c</Replace><Comment /><IsRegex>true</IsRegex><Enabled>true</Enabled><Minor>true</Minor><RegularExpressionOptions>IgnoreCase Singleline</RegularExpressionOptions></Replacement>
            <Typo word="Definitief" find="\b([Dd])efinitif\b" replace="$1efinitief" />"#);
        assert_eq!((v[0].find.as_str(), v[0].casesensitive, v[0].minor), ("(?s)a<b", false, true));
        assert_eq!(apply(&t(v), "A", "Het is definitif.", &[]).text, "Het is definitief.");
    }
    #[test]
    fn advanced_rules() {
        let base = |z: &str, d: &str| Rule { find: z.into(), door: d.into(), casesensitive: true, on: true, ..Default::default() };
        let mut x = base("a", "b");
        x.in_template = "infobox".into();
        assert_eq!(apply(&t(vec![x.clone()]), "T", "a {{Infobox|k=a {{infobox|a}}}} {{x|a}}", &[]).text, "a {{Infobox|k=b {{infobox|b}}}} {{x|a}}");
        x.asif_contains = "k=".into();
        assert_eq!(apply(&t(vec![x]), "T", "{{infobox|k=a}} {{infobox|a}}", &[]).text, "{{infobox|k=b}} {{infobox|a}}");
        let outside = Rule { regex: true, sub: vec![base("x", "y")], ..base(r"\([^)]*\)", "") };
        assert_eq!(apply(&t(vec![outside]), "T", "x (x en x) x", &[]).text, "x (y en y) x");
        assert_eq!(apply(&t(vec![Rule { repeat: 10, ..base("aa", "a") }]), "T", "aaaaa", &[]).text, "a");
        assert_eq!(apply(&t(vec![Rule { asif_not_contains: "stop".into(), ..base("a", "b") }]), "T", "a stop", &[]).text, "a stop");
        assert_eq!(errors(&Rule { sub: vec![Rule { regex: true, ..base("(", "") }], ..base("a", "") }, 0).len(), 1);
    }
    #[test]
    fn new_corrections() {
        for (id, a, b) in [
            ("duplicate_refs", "a<ref>Een lange bron, blz. 3</ref> b<ref name=x>Een lange bron, blz. 3</ref> c<ref>Een lange bron, blz. 3</ref> d<ref>Idem, blz. 3 van dat</ref><ref>Idem, blz. 3 van dat</ref>",
             "a<ref name=\"x\">Een lange bron, blz. 3</ref> b<ref name=\"x\" /> c<ref name=\"x\" /> d<ref>Idem, blz. 3 van dat</ref><ref>Idem, blz. 3 van dat</ref>"),
            ("duplicate_refs", "a<ref name=\"Bron1\">iets anders dat lang is</ref><ref>Een lange bron, blz. 3</ref><ref>Een lange bron, blz. 3</ref>",
             "a<ref name=\"Bron1\">iets anders dat lang is</ref><ref name=\"Bron2\">Een lange bron, blz. 3</ref><ref name=\"Bron2\" />"),
            ("dates", "Op 03 Mei 2009 en 1 Mei, „3 Mei 2009”.", "Op 3 mei 2009 en 1 Mei, „3 Mei 2009”."),
            ("citationdates", "{{Citeer web|url=u|datum=2009-05-03|bezochtdatum = May 4, 2010 |archiefdatum=2009-13-01}} {{X|datum=2009-05-03}}", "{{Citeer web|url=u|datum=2009-05-03|bezochtdatum = 2010-05-04 |archiefdatum=2009-13-01}} {{X|datum=2009-05-03}}"),
            ("sorting", "x\n[[Categorie:A|Jansen, Jan]]\n[[Categorie:B|Jansen, Jan]]", "x\n{{DEFAULTSORT:Jansen, Jan}}\n[[Categorie:A]]\n[[Categorie:B]]"),
            ("sorting", "[[Categorie:A|Jansen]]\n[[Categorie:B]]", "[[Categorie:A|Jansen]]\n[[Categorie:B]]"),
        ] {
            assert_eq!(apply_fix(id, a), b, "{id}");
            assert_eq!(apply_fix(id, b), b, "{id} is stabiel");
        }
    }
    #[test]
    fn spelling_and_skipping() {
        let v = importfile(r#"<Typo word="x" find="\bdefinitif\b" replace="definitief" /><Typo word="y" find="\bgent\b" replace="Gent" />"#);
        let u = apply(&Task::default(), "gent", "gent is definitif", &v);
        assert_eq!((u.text.as_str(), u.actions[0].as_str()), ("gent is definitief", "spelling: definitif → definitief"));
        assert_eq!(skip(&Task::default(), "{{wiu|x}} a").unwrap().unwrap(), "Contains the template Wiu");
        assert!(skip(&Task { min_chars: 5, ..Default::default() }, "abc").unwrap().is_some());
    }
}
