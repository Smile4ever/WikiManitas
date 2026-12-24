//! Edit rules in the style of AutoWikiBrowser. Pure text in, text out: no network.
use crate::{scan, templates};
use regex::{Captures, Regex};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::collections::HashSet;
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
    /// Only inside this template; * is any template.
    pub in_template: String,
    /// Only the first hit on the page (or in each template), such as for a link.
    pub once: bool,
    /// Works after everything else in the task, instead of before it.
    pub after: bool,
    /// Repeat as long as something changes.
    #[serde(deserialize_with = "number")]
    pub repeat: u32,
    /// Rules that only work on the text that was found.
    pub sub: Vec<Rule>,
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
    /// Names of namespaces on another wiki; not stored.
    #[serde(skip)]
    pub spaces: Option<Spaces>,
    /// Address of the wiki, for %%server%%; not stored.
    #[serde(skip)]
    pub host: String,
}
/// Fills in data per page, such as %%wikidata:P569%% or %%quarry:column%%. Edits without a value for this page are dropped.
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
    t.category_added
        .retain_mut(|c| fill(c, &plain).map(|w| *c = w).is_some());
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
            file: file
                .iter()
                .chain(cat)
                .map(|b| format!("{}:", b.trim().to_lowercase()))
                .collect(),
        }
    }
}
thread_local! { static HERE: std::cell::RefCell<Option<(Regex, String)>> = const { std::cell::RefCell::new(None) }; }
thread_local! { static HOST: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) }; }
fn cat_re() -> Regex {
    HERE.with(|h| h.borrow().as_ref().map(|x| x.0.clone()))
        .unwrap_or_else(|| CAT.clone())
}
fn cat_link(rest: &str) -> String {
    HERE.with(|h| {
        format!(
            "[[{}:{rest}]]",
            h.borrow().as_ref().map_or("Categorie", |x| &x.1)
        )
    })
}
/// The wiki that %%server%% stands for. After waiting for something this can run in another thread, so it is set again each time.
pub fn at(host: &str) {
    HOST.with(|h| *h.borrow_mut() = host.into());
}
/// Prepares the names of the other wiki and cleans them up, also if something goes wrong along the way.
struct Temporary;
impl Temporary {
    fn set(r: Option<&Spaces>, host: &str) -> Self {
        at(host);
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
pub const EVERYWHERE: &[&str] = &[
    "external_link",
    "web_address",
    "html_marks",
    "entities",
    "link_code",
    "ref_gap",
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

impl Default for Task {
    fn default() -> Self {
        Self {
            rules: vec![],
            protecting: true,
            fixes: vec![],
            category_added: vec![],
            category_removed: vec![],
            cat_replace: vec![],
            prepend: String::new(),
            append: String::new(),
            dead_links: false,
            dead_links_plain: false,
            ai_learn: true,
            templates: vec![],
            files: vec![],
            typo_page: String::new(),
            dp: false,
            dp_ai: false,
            dp_only: vec![],
            skip_templates_over: ["Meebezig", "In gebruik", "Wiu", "Wiu2", "Nuweg"]
                .map(String::from)
                .to_vec(),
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
        let today = crate::proposal::date_nl(chrono::Local::now().date_naive());
        let host = HOST.with(|h| h.borrow().clone());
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

/// Replacement text with the $ rules of .NET: "$1s" is group 1 followed by an s.
fn extend(door: &str, c: &fancy_regex::Captures<str>) -> String {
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
            let g = name
                .parse()
                .ok()
                .and_then(|n: usize| c.get(n))
                .or_else(|| c.name(name));
            out.push_str(g.map_or("", |m| m.as_str()));
            for _ in 0..name.chars().count() + 2 {
                i.next();
            }
        } else {
            let n = rest.bytes().take_while(u8::is_ascii_digit).count();
            // The longest number that refers to an existing group.
            match (1..=n.min(2)).rev().find_map(|l| {
                rest[..l]
                    .parse::<usize>()
                    .ok()
                    .filter(|g| *g < c.len())
                    .map(|g| (l, g))
            }) {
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
    if s.chars().count() > max {
        format!("{}…", s.chars().take(max - 1).collect::<String>())
    } else {
        s
    }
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

/// A pattern, with a wider one that is hundreds of times faster: where that finds nothing, the pattern itself finds nothing either.
pub struct Pattern {
    re: fancy_regex::Regex,
    wider: Option<Regex>,
}
impl Pattern {
    pub fn new(p: &str, limit: usize) -> Result<Self, String> {
        let re = fancy_regex::RegexBuilder::new(p)
            .backtrack_limit(limit)
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self {
            re,
            wider: wider(p),
        })
    }
    fn possible(&self, text: &str) -> bool {
        self.wider.as_ref().is_none_or(|w| w.is_match(text))
    }
    pub fn is_match(&self, text: &str) -> Result<bool, String> {
        if self.possible(text) {
            self.re.is_match(text).map_err(|e| e.to_string())
        } else {
            Ok(false)
        }
    }
}
/// The pattern without the parts that only look around, such as \b and (?!x). With those, fancy_regex tries every place in the text one by one.
fn wider(p: &str) -> Option<Regex> {
    use fancy_regex::{
        Assertion::*,
        Expr::{self, *},
    };
    fn strip(e: &Expr, less: &mut bool) -> Option<Expr> {
        let all = |v: &[Expr], less: &mut bool| {
            v.iter().map(|x| strip(x, less)).collect::<Option<Vec<_>>>()
        };
        let one = |x: &Expr, less: &mut bool| strip(x, less).map(Box::new);
        Some(match e {
            // to_str panics on some other assertions, such as \Z.
            Empty
            | Any { .. }
            | Assertion(StartText | EndText | StartLine { .. } | EndLine { .. })
            | Literal { .. }
            | Delegate { .. } => e.clone(),
            Assertion(_) | LookAround(..) | KeepOut => {
                *less = true;
                Group(Arc::new(Empty))
            }
            // Anything can stand where a group is repeated.
            Backref { .. } => {
                *less = true;
                Repeat {
                    child: Box::new(Any {
                        newline: true,
                        crlf: false,
                    }),
                    lo: 0,
                    hi: usize::MAX,
                    greedy: true,
                }
            }
            AtomicGroup(x) => {
                *less = true;
                *one(x, less)?
            }
            Concat(v) => Concat(all(v, less)?),
            Alt(v) => Alt(all(v, less)?),
            Group(x) => Group(Arc::new(strip(x, less)?)),
            Repeat {
                child,
                lo,
                hi,
                greedy,
            } => Repeat {
                child: one(child, less)?,
                lo: *lo,
                hi: *hi,
                greedy: *greedy,
            },
            _ => return None,
        })
    }
    let (mut less, mut s) = (false, String::new());
    strip(&Expr::parse_tree(p).ok()?.expr, &mut less)
        .filter(|_| less)?
        .to_str(&mut s, 0);
    Regex::new(&s).ok()
}

static CACHE: LazyLock<Mutex<HashMap<String, Arc<Pattern>>>> = LazyLock::new(Default::default);

fn regex_for(p: String) -> Result<Arc<Pattern>, String> {
    let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(r) = c.get(&p) {
        return Ok(r.clone());
    }
    // Spelling lists hold thousands of patterns; those should not be rebuilt for every page.
    if c.len() > 20_000 {
        c.clear();
    }
    let r = Arc::new(Pattern::new(&p, 500_000)?);
    c.insert(p, r.clone());
    Ok(r)
}

fn pattern(
    find: &str,
    regex: bool,
    casesensitive: bool,
    t: &Title,
) -> Result<Arc<Pattern>, String> {
    // "C++ (taal)" is a title and no pattern.
    let p = if regex {
        t.fill_as(find, |v| fancy_regex::escape(v).into_owned())
    } else {
        fancy_regex::escape(&t.fill(&escape(find))).into_owned()
    };
    regex_for(format!("{}{p}", if casesensitive { "" } else { "(?i)" }))
        .map_err(|e| format!("Rule '{find}' is not a valid regular expression: {e}"))
}

pub fn compile(r: &Rule, t: &Title) -> Result<Arc<Pattern>, String> {
    pattern(&r.find, r.regex, r.casesensitive, t)
}

/// All errors in a rule, its conditions and its sub-rules.
pub fn errors(r: &Rule, deep: usize) -> Vec<String> {
    if !r.on {
        return vec![];
    }
    let t = Title("Preview");
    let mut v: Vec<String> = [&r.find, &r.asif_contains, &r.asif_not_contains]
        .iter()
        .filter(|p| !p.is_empty())
        .filter_map(|p| pattern(p, r.regex, r.casesensitive, &t).err())
        .collect();
    if deep >= 10 {
        v.push("Sub-rules can be at most ten levels deep.".into());
    } else {
        v.extend(r.sub.iter().flat_map(|s| errors(s, deep + 1)));
    }
    v
}

fn apply_rule(
    text: &str,
    r: &Rule,
    t: &Title,
    strict: bool,
) -> Result<(String, usize, String), String> {
    if r.in_template.trim().is_empty() {
        return op_range(text, r, t, strict);
    }
    let (mut out, mut n, mut first) = (text.to_string(), 0, String::new());
    // Only outermost ones: nested ones are already inside.
    let mut range: Vec<std::ops::Range<usize>> = vec![];
    let any = r.in_template.trim() == "*";
    for s in if any {
        templates::every(text)
    } else {
        templates::with_name(text, &r.in_template)
    } {
        // Any template: one that does not meet the conditions can hold one that does.
        if range.last().is_none_or(|b| s.begin >= b.end)
            && (!any || conditions(&text[s.begin..s.end], r, t)?)
        {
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

fn conditions(text: &str, r: &Rule, t: &Title) -> Result<bool, String> {
    let contains = |p: &str| -> Result<bool, String> {
        pattern(p, r.regex, r.casesensitive, t)?
            .is_match(text)
            .map_err(|_| format!("Rule '{}' is too heavy for this page", r.find))
    };
    Ok((r.asif_contains.is_empty() || contains(&r.asif_contains)?)
        && (r.asif_not_contains.is_empty() || !contains(&r.asif_not_contains)?))
}

fn op_range(
    text: &str,
    r: &Rule,
    t: &Title,
    strict: bool,
) -> Result<(String, usize, String), String> {
    if !conditions(text, r, t)? {
        return Ok((text.into(), 0, String::new()));
    }
    let (mut out, mut n, mut first) = (text.to_string(), 0, String::new());
    for _ in 0..if r.once { 1 } else { r.repeat.clamp(1, 50) } {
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
fn subrules(piece: String, r: &Rule, t: &Title, strict: bool) -> Result<String, String> {
    let mut s = piece;
    for sub in r
        .sub
        .iter()
        .filter(|x| x.on && (!x.find.is_empty() || !x.sub.is_empty()))
    {
        s = apply_rule(&s, sub, t, strict)?.0;
    }
    Ok(s)
}

fn een_times(
    text: &str,
    r: &Rule,
    t: &Title,
    strict: bool,
) -> Result<(String, usize, String), String> {
    if r.find.is_empty() {
        // A group of rules without a text to find: what is protected stays protected.
        let updated = subrules(text.into(), r, t, strict)?;
        let n = (updated != text) as usize;
        return Ok((
            updated,
            n,
            if n > 0 {
                "tekst aangepast".into()
            } else {
                String::new()
            },
        ));
    }
    let re = compile(r, t)?;
    if !re.possible(text) {
        // Without a hit nobody looks at the text.
        return Ok((String::new(), 0, String::new()));
    }
    let door = if r.regex {
        t.fill_as(&escape(&r.door), |v| v.replace('$', "$$"))
    } else {
        t.fill(&escape(&r.door))
    };
    // Without replacement text, sub-rules leave the hit itself.
    let preserve = door.is_empty() && r.sub.iter().any(|s| s.on);
    let mut m: Option<Vec<bool>> = None;
    let (mut out, mut last, mut n, mut first) = (String::new(), 0, 0, String::new());
    for c in re.re.captures_iter(text) {
        let c = c.map_err(|_| format!("Rule '{}' is too heavy for this page", r.find))?;
        let g = c.get(0).unwrap();
        // The mask is expensive and usually there is no hit.
        let m = m.get_or_insert_with(|| scan::edit_mask(text, strict));
        if m[g.start()..g.end()].iter().any(|x| *x)
            || (g.start() == g.end() && g.start() < m.len() && m[g.start()])
        {
            continue;
        }
        let updated = if preserve {
            g.as_str().to_string()
        } else if r.regex {
            extend(&door, &c)
        } else {
            door.clone()
        };
        let updated = subrules(updated, r, t, false)?;
        if updated != g.as_str() {
            if n == 0 {
                first = describe(g.as_str(), &updated);
            }
            n += 1;
        }
        out.push_str(&text[last..g.start()]);
        out.push_str(&updated);
        last = g.end();
        if r.once && n > 0 {
            break;
        }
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
    Fix {
        id: "external_link",
        name: "Repair double brackets around external links",
        short: "externe links hersteld",
        cosmetic: false,
    },
    Fix {
        id: "web_address",
        name: "Repair web addresses such as http//a.org and http://http://a.org",
        short: "webadressen hersteld",
        cosmetic: false,
    },
    Fix {
        id: "wiki_address",
        name: "Turn full Wikipedia addresses in the text into ordinary links",
        short: "Wikipedia-adres als gewone link",
        cosmetic: false,
    },
    Fix {
        id: "isbn",
        name: "Write ISBN so that it becomes a link: ISBN-13: 978… becomes ISBN 978…",
        short: "ISBN-notatie",
        cosmetic: false,
    },
    Fix {
        id: "ref_gap",
        name: "Remove space between punctuation and footnote",
        short: "spatie voor voetnoot weg",
        cosmetic: false,
    },
    Fix {
        id: "duplicate_cat",
        name: "Remove duplicate categories",
        short: "dubbele categorie weg",
        cosmetic: false,
    },
    Fix {
        id: "duplicate_refs",
        name: "Merge identical footnotes",
        short: "dubbele voetnoten samengevoegd",
        cosmetic: false,
    },
    Fix {
        id: "dates",
        name: "Dates: 03 Mei 2009 becomes 3 mei 2009",
        short: "datumnotatie",
        cosmetic: false,
    },
    Fix {
        id: "citationdates",
        name: "English dates in Citeer templates: 3 May 2009 becomes 2009-05-03",
        short: "datums in bronvermelding",
        cosmetic: false,
    },
    Fix {
        id: "sorting",
        name: "Replace identical sort keys in all categories with DEFAULTSORT",
        short: "DEFAULTSORT",
        cosmetic: true,
    },
    Fix {
        id: "br",
        name: "Repair faulty line breaks such as </br>",
        short: "regeleinden hersteld",
        cosmetic: false,
    },
    Fix {
        id: "duplicate_word",
        name: "Remove double words such as 'de de'",
        short: "dubbel woord weg",
        cosmetic: false,
    },
    Fix {
        id: "html_marks",
        name: "Bold and italics in wikitext instead of <b> and <i>",
        short: "HTML-opmaak als wikitekst",
        cosmetic: true,
    },
    Fix {
        id: "entities",
        name: "Ordinary characters instead of codes: &eacute; becomes é",
        short: "tekencodes vervangen",
        cosmetic: true,
    },
    Fix {
        id: "link_code",
        name: "Readable links: [[Gent_(stad)]] becomes [[Gent (stad)]]",
        short: "links leesbaar gemaakt",
        cosmetic: true,
    },
    Fix {
        id: "links",
        name: "Simplify links: [[Gent|Gent]] becomes [[Gent]]",
        short: "links vereenvoudigd",
        cosmetic: true,
    },
    Fix {
        id: "namespace",
        name: "Translate English namespaces (File, Image, Category)",
        short: "naamruimten vertaald",
        cosmetic: true,
    },
    Fix {
        id: "headings",
        name: "Even out spaces around headings",
        short: "opmaak kopjes",
        cosmetic: true,
    },
    Fix {
        id: "template_spaces",
        name: "Even out spaces in templates with one parameter per line",
        short: "spaties in sjablonen",
        cosmetic: true,
    },
    Fix {
        id: "syntax",
        name:
            "Repair links and tags: [[Gent||stad]], [[ Gent ]], empty links and templates, <strike>",
        short: "wikisyntaxis hersteld",
        cosmetic: false,
    },
    Fix {
        id: "self_links",
        name: "Remove links of a page to itself",
        short: "link naar zichzelf weg",
        cosmetic: false,
    },
    Fix {
        id: "bold_title",
        name: "Title in bold in the first sentence",
        short: "titel vet",
        cosmetic: false,
    },
    Fix {
        id: "refs_after",
        name: "Footnotes after the full stop or comma",
        short: "voetnoten na leesteken",
        cosmetic: false,
    },
    Fix {
        id: "ref_list",
        name: "Add {{Appendix}} if there are footnotes without a list",
        short: "voetnotenlijst toegevoegd",
        cosmetic: false,
    },
    Fix {
        id: "citations",
        name: "Citation templates: remove empty double parameters, complete www. addresses",
        short: "bronsjablonen hersteld",
        cosmetic: false,
    },
    Fix {
        id: "degrees",
        name: "Degree signs: 20 ºC becomes 20 °C",
        short: "gradentekens",
        cosmetic: false,
    },
    Fix {
        id: "bullets",
        name: "External links as a list",
        short: "externe links als lijst",
        cosmetic: false,
    },
    Fix {
        id: "dashes",
        name: "Periods with a dash: 1990-1995 becomes 1990–1995",
        short: "liggende streepjes",
        cosmetic: false,
    },
    Fix {
        id: "hard_spaces",
        name: "No line break between a number and its unit: 5&nbsp;km",
        short: "harde spaties",
        cosmetic: true,
    },
    Fix {
        id: "english_dates",
        name: "English dates: 3rd of March 2009 becomes 3 March 2009",
        short: "Engelse datums",
        cosmetic: false,
    },
    Fix {
        id: "cat_space",
        name: "Tidy categories: spaces, capitals, and sort keys that DEFAULTSORT already gives",
        short: "opmaak categorieën",
        cosmetic: true,
    },
    Fix {
        id: "order",
        name: "Sort key and categories at the end of the page",
        short: "categorieën onderaan",
        cosmetic: true,
    },
    Fix {
        id: "blanklines",
        name: "Remove superfluous blank lines and trailing spaces",
        short: "whitespace",
        cosmetic: true,
    },
];

macro_rules! lazy {
    ($n:ident, $r:expr) => {
        static $n: LazyLock<Regex> = LazyLock::new(|| Regex::new($r).unwrap());
    };
}
lazy!(
    EXT,
    r"\[\[\s*(https?://[^\s\[\]|]+)(?:[\s|]+([^\[\]]*))?\]\]"
);
lazy!(REFSP, r"([.,;:!?])[ \t]+(<ref[\s>])");
lazy!(BR, r"(?i)</br\s*/?>|<br\s*\\>|<br\.>|<\s+br\s*/?>");
lazy!(PIPE, r"\[\[([^\[\]|#:\n]+)\|([^\[\]|\n]+)\]\]");
lazy!(NS, r"(?i)\[\[\s*(file|image|afbeelding|category)\s*:\s*");
lazy!(
    HEADING,
    r"(?m)^(={2,6})[ \t]*([^=\n](?:[^\n]*?[^=\n])?)[ \t]*(={2,6})[ \t]*$"
);
lazy!(END, r"(?m)[ \t]+$");
lazy!(WHITE, r"\n{4,}");
lazy!(
    CAT,
    r"(?i)\[\[\s*(?:categorie|category)\s*:\s*([^\]|\n]+?)\s*(\|[^\]\n]*)?\]\]"
);
// Deliberately a short list: words such as 'dat dat' and 'die die' can be right.
/// Only words that are never right twice in a row: "omdat het het grootste is" and "komt voor voor 1900" are fine.
/// The first may not be the end of a longer word ("[[dorp]]en en"), the second not the start of one ("de de-escalatie").
static DUPLICATE: LazyLock<fancy_regex::Regex> = LazyLock::new(|| {
    fancy_regex::Regex::new(r"(?<![\w\]}>'’/-])(de|een|en)[ \t]+\1(?![\w'’/-])").unwrap()
});

fn replace(t: &str, re: &Regex, strict: bool, f: impl Fn(&Captures) -> Option<String>) -> String {
    let m = scan::edit_mask(t, strict);
    re.replace_all(t, |c: &Captures| {
        let g = c.get(0).unwrap();
        if m[g.start()] {
            g.as_str().to_string()
        } else {
            f(c).unwrap_or_else(|| g.as_str().to_string())
        }
    })
    .into_owned()
}

pub fn first_upper(s: &str) -> String {
    let s = s.replace('_', " ");
    let s = s.trim();
    let mut c = s.chars();
    c.next()
        .map_or(String::new(), |e| e.to_uppercase().chain(c).collect())
}

fn simplify_link(c: &Captures) -> Option<String> {
    let (target, label) = (c[1].trim(), &c[2]);
    if first_upper(target) == first_upper(label) && label.trim() == label {
        return Some(format!("[[{label}]]"));
    }
    // The Dutch link trail glues lowercase letters after ]] to the link.
    let n = target.chars().count();
    let (heading, tail): (String, String) = (
        label.chars().take(n).collect(),
        label.chars().skip(n).collect(),
    );
    let trail = !tail.is_empty()
        && tail
            .chars()
            .all(|x| x.is_ascii_lowercase() || "äöüïëéèà".contains(x));
    (trail && first_upper(target) == first_upper(&heading)).then(|| format!("[[{heading}]]{tail}"))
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

/// "Caf%C3%A9_X" as people write it; None if it is no valid text or cannot be the target of a link.
fn readable(s: &str) -> Option<String> {
    let (b, mut out, mut i) = (s.as_bytes(), vec![], 0);
    while i < b.len() {
        match (
            b[i],
            s.get(i + 1..i + 3)
                .and_then(|h| u8::from_str_radix(h, 16).ok()),
        ) {
            (b'%', Some(n)) => {
                out.push(n);
                i += 3;
            }
            (c, _) => {
                out.push(if c == b'_' { b' ' } else { c });
                i += 1;
            }
        }
    }
    let out = String::from_utf8(out).ok()?;
    (!out.trim().is_empty() && !out.contains(|c: char| "[]{}|<>".contains(c) || c.is_control()))
        .then(|| out.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn cat_space(t: &str) -> String {
    lazy!(
        KEY,
        r"(?i)\{\{\s*(?:DEFAULTSORT|STANDAARDSORTERING)\s*:\s*([^{}\n]*?)\s*\}\}"
    );
    let given = KEY.captures(t).map(|c| c[1].to_string());
    replace(t, &cat_re(), false, |c| {
        let raw = c.get(0).unwrap().as_str();
        let space = raw[2..].split(':').next().unwrap_or("").trim();
        let key = c
            .get(2)
            .map(|k| k.as_str()[1..].to_string())
            .filter(|k| given.as_ref() != Some(&k.trim().to_string()));
        // One space as sort key means the front of the list.
        let key = key.map(|k| {
            if k.trim().is_empty() {
                k
            } else {
                k.trim().to_string()
            }
        });
        Some(format!(
            "[[{space}:{}{}]]",
            first_upper(&c[1]),
            key.map_or(String::new(), |k| format!("|{k}"))
        ))
    })
}

pub fn apply_fix(id: &str, t: &str, title: &str) -> String {
    use crate::tidy;
    match id {
        "syntax" => tidy::syntax(t),
        "self_links" => tidy::self_links(t, title),
        "bold_title" => tidy::bold_title(t, title),
        "degrees" => tidy::degrees(t),
        "hard_spaces" => tidy::hard_spaces(t),
        "dashes" => tidy::dashes(t),
        "refs_after" => tidy::refs_after(t),
        "ref_list" => tidy::reference_list(t, &cat_re()),
        "bullets" => tidy::bullets(t),
        "english_dates" => tidy::english_dates(t),
        "citations" => tidy::citations(t),
        "order" => tidy::order(t, &cat_re()),
        "cat_space" => cat_space(t),
        "web_address" => {
            let t = replace(t, &TWICE, false, |c| Some(c[1].to_string()));
            let t = replace(&t, &COLON, false, |c| {
                Some(format!("{}{}://{}", &c[1], &c[2], &c[3]))
            });
            replace(&t, &MISSPELT, false, |c| {
                Some(format!("{}http{}://", &c[1], c[2].to_lowercase()))
            })
        }
        // Not in templates and footnotes: there an address can be a source.
        "wiki_address" => {
            let m = scan::mask(t);
            OWN.replace_all(t, |c: &Captures| {
                let as_it_was = || c[0].to_string();
                if m[c.get(0).unwrap().start()] {
                    return as_it_was();
                }
                let (language, Some(target), label) =
                    (c[1].to_lowercase(), readable(&c[2]), c[3].trim())
                else {
                    return as_it_was();
                };
                let prefix = if language == "nl" {
                    if target.contains(':') {
                        ":".to_string()
                    } else {
                        String::new()
                    }
                } else {
                    format!(":{language}:")
                };
                if language == "www" {
                    as_it_was()
                } else if prefix.is_empty() && target == label {
                    format!("[[{label}]]")
                } else {
                    format!("[[{prefix}{target}|{label}]]")
                }
            })
            .into_owned()
        }
        "isbn" => replace(t, &ISBN, false, |c| {
            Some(format!("{}ISBN {}", &c[1], &c[2]))
        }),
        "html_marks" => {
            let quote = |i: usize| t.as_bytes().get(i) == Some(&b'\'');
            let m = scan::edit_mask(t, false);
            BOLD.replace_all(t, |c: &Captures| {
                let g = c.get(0).unwrap();
                // Next to other quotes the marks would run together.
                if m[g.start()]
                    || !c[1].eq_ignore_ascii_case(&c[3])
                    || c[2].trim().is_empty()
                    || (g.start() > 0 && quote(g.start() - 1))
                    || quote(g.end())
                {
                    return g.as_str().to_string();
                }
                let q = if c[1].eq_ignore_ascii_case("b") {
                    "'''"
                } else {
                    "''"
                };
                format!("{q}{}{q}", &c[2])
            })
            .into_owned()
        }
        "entities" => {
            let addresses: Vec<_> = ADDRESS.find_iter(t).map(|x| x.range()).collect();
            let m = scan::edit_mask(t, false);
            ENTITY.replace_all(t, |c: &Captures| {
                let g = c.get(0).unwrap();
                let plain = html_escape::decode_html_entities(g.as_str());
                let mut l = plain.chars();
                // Spaces and characters with a meaning in wikitext stay as they are.
                let ok = matches!((l.next(), l.next()), (Some(x), None) if x.is_alphabetic() || "–—…“”‘’„«»€£°×½¼¾²³·•§†".contains(x));
                if ok && !m[g.start()] && !addresses.get(addresses.partition_point(|a| a.end <= g.start())).is_some_and(|a| a.contains(&g.start())) { plain.into_owned() } else { g.as_str().to_string() }
            }).into_owned()
        }
        // Without a label the target is on the page as well, and a name such as mod_python is meant that way.
        "link_code" => replace(t, &CODED, false, |c| {
            if &c[2] != "]]" || c[1].contains("_(") || c[1].contains('%') {
                Some(format!("[[{}{}", readable(&c[1])?, &c[2]))
            } else {
                None
            }
        }),
        "external_link" => replace(t, &EXT, false, |c| {
            Some(
                match c
                    .get(2)
                    .map(|m| m.as_str().trim())
                    .filter(|s| !s.is_empty())
                {
                    Some(l) => format!("[{} {l}]", &c[1]),
                    None => format!("[{}]", &c[1]),
                },
            )
        }),
        "ref_gap" => {
            // The mask hides footnotes themselves; not the punctuation before them.
            replace(t, &REFSP, false, |c| Some(format!("{}{}", &c[1], &c[2])))
        }
        "br" => replace(t, &BR, false, |_| Some("<br />".into())),
        "links" => replace(t, &PIPE, false, simplify_link),
        "namespace" => replace(t, &NS, false, |c| {
            Some(
                if c[1].eq_ignore_ascii_case("category") {
                    "[[Categorie:"
                } else {
                    "[[Bestand:"
                }
                .into(),
            )
        }),
        "template_spaces" => crate::templates::even_spaces(t),
        "headings" => replace(t, &HEADING, false, |c| {
            (c[1] == c[3]).then(|| format!("{} {} {}", &c[1], c[2].trim(), &c[1]))
        }),
        "blanklines" => {
            let t = replace(t, &END, false, |_| Some(String::new()));
            replace(&t, &WHITE, false, |_| Some("\n\n".into()))
        }
        "duplicate_word" => {
            let m = scan::edit_mask(t, true);
            DUPLICATE
                .replace_all(t, |c: &fancy_regex::Captures<str>| {
                    let g = c.get(0).unwrap();
                    if m[g.start()] {
                        g.as_str().to_string()
                    } else {
                        c[1].to_string()
                    }
                })
                .into_owned()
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

lazy!(
    DATE,
    r"(?i)\b(\d{1,2}) (januari|februari|maart|april|mei|juni|juli|augustus|september|oktober|november|december) (\d{4})\b"
);
lazy!(
    REF,
    r#"(?is)<ref(?:\s+name\s*=\s*("[^"]*"|'[^']*'|[^\s"'>/]+))?\s*>(.*?)</ref\s*>"#
);
lazy!(
    REFNAME,
    r#"(?i)<ref\s+name\s*=\s*("[^"]*"|'[^']*'|[^\s"'>/]+)"#
);
lazy!(
    REFBLOK,
    r"(?is)<references\b[^>]*[^/>]?>.*?</references\s*>"
);

/// Merges footnotes with exactly the same content. Footnotes with a group are left alone.
fn duplicate_refs(t: &str) -> String {
    let m = scan::edit_mask(t, false);
    let blocks: Vec<_> = REFBLOK.find_iter(t).map(|x| x.range()).collect();
    let plain = |s: &str| s.trim_matches(['"', '\'']).to_string();
    let names: HashSet<String> = REFNAME.captures_iter(t).map(|c| plain(&c[1])).collect();
    let mut fresh = (1..)
        .map(|i| format!("Bron{i}"))
        .filter(|n| !names.contains(n));
    let mut groups: Vec<(String, Vec<(std::ops::Range<usize>, Option<String>)>)> = vec![];
    let mut known: HashMap<String, usize> = HashMap::new();
    for c in REF.captures_iter(t) {
        let g = c.get(0).unwrap();
        let content = c[2].trim().to_string();
        let low = content.to_lowercase();
        if m[g.start()]
            || blocks.iter().any(|b| b.contains(&g.start()))
            || content.chars().count() < 15
            || low.starts_with("idem")
            || low.starts_with("ibid")
        {
            continue;
        }
        let e = (g.range(), c.get(1).map(|n| plain(n.as_str())));
        match known.get(&content) {
            Some(n) => groups[*n].1.push(e),
            None => {
                known.insert(content.clone(), groups.len());
                groups.push((content, vec![e]));
            }
        }
    }
    let mut modify = vec![];
    for (content, spots) in groups.into_iter().filter(|g| g.1.len() > 1) {
        let name = spots[0]
            .1
            .clone()
            .or_else(|| spots.iter().find_map(|p| p.1.clone()))
            .unwrap_or_else(|| fresh.next().unwrap());
        if name.contains('"') {
            continue;
        }
        modify.push((
            spots[0].0.clone(),
            format!("<ref name=\"{name}\">{content}</ref>"),
        ));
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
    let cats: Vec<_> = re
        .captures_iter(t)
        .filter(|c| !m[c.get(0).unwrap().start()])
        .collect();
    let key = |c: &Captures| {
        c.get(2)
            .map(|x| x.as_str()[1..].trim().to_string())
            .unwrap_or_default()
    };
    let Some(s) = cats.first().map(&key) else {
        return t.into();
    };
    if cats.len() < 2
        || s.chars().filter(|c| c.is_alphabetic()).count() < 2
        || cats.iter().any(|c| key(c) != s)
    {
        return t.into();
    }
    let out = replace(t, &re, false, |c| Some(cat_link(&c[1])));
    let b = cats[0].get(0).unwrap().start();
    format!("{}{{{{DEFAULTSORT:{s}}}}}\n{}", &out[..b], &out[b..])
}

fn citationdates(t: &str) -> String {
    lazy!(
        AND1,
        r"(?i)^(\d{1,2}) (january|february|march|april|may|june|july|august|september|october|november|december),? (\d{4})$"
    );
    lazy!(
        AND2,
        r"(?i)^(january|february|march|april|may|june|july|august|september|october|november|december) (\d{1,2}),? (\d{4})$"
    );
    const MONTHS: [&str; 12] = [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ];
    let month = |s: &str| {
        MONTHS
            .iter()
            .position(|m| *m == s.to_lowercase())
            .map(|i| i as u32 + 1)
    };
    let mut spots = vec![];
    for s in templates::every(t)
        .iter()
        .filter(|s| s.name.starts_with("Citeer"))
    {
        for p in s
            .params
            .iter()
            .filter(|p| ["datum", "bezochtdatum", "archiefdatum"].contains(&p.name.as_str()))
        {
            let Some(b) = p.after_is else { continue };
            let raw = &t[b..p.end];
            let w = raw.trim();
            let d = AND1
                .captures(w)
                .and_then(|c| Some((c[3].parse().ok()?, month(&c[2])?, c[1].parse().ok()?)))
                .or_else(|| {
                    AND2.captures(w)
                        .and_then(|c| Some((c[3].parse().ok()?, month(&c[1])?, c[2].parse().ok()?)))
                });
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
    let heading = s.split_once(':').map(|(k, x)| {
        (
            cat_re().is_match(&format!("[[{k}:x]]")) || k.trim().eq_ignore_ascii_case("categorie"),
            x,
        )
    });
    let plain = heading.filter(|k| k.0).map_or(s, |x| x.1);
    first_upper(plain)
}

fn categories(t: &str) -> Vec<String> {
    let m = scan::edit_mask(t, false);
    cat_re()
        .captures_iter(t)
        .filter(|c| !m[c.get(0).unwrap().start()])
        .map(|c| first_upper(&c[1]))
        .collect()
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
pub fn skip(t: &Task, title: &str, text: &str) -> Result<Option<String>, String> {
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
    if t.dp_skip && templates::is_disambiguation(text) {
        return Ok(Some("Disambiguation page".into()));
    }
    if if t.ignore_nobots {
        scan::in_use(text)
    } else {
        scan::blocked(text)
    } {
        return Ok(Some("Contains {{nobots}} or {{meebezig}}".into()));
    }
    let avoid: Vec<String> = t
        .skip_templates_over
        .iter()
        .map(|s| templates::name_from(s))
        .filter(|s| !s.is_empty())
        .collect();
    if let Some(s) = templates::every(text)
        .into_iter()
        .find(|s| avoid.contains(&s.name))
    {
        return Ok(Some(format!("Contains the template {}", s.name)));
    }
    if t.skip_no_links && !text.contains("[[") {
        return Ok(Some("Contains no links".into()));
    }
    if t.need_remark && crate::check::check(text).errors.is_empty() {
        return Ok(Some("Check text finds no mistakes".into()));
    }
    if t.condition_after {
        Ok(None)
    } else {
        texts(t, title, text)
    }
}
/// The texts a page must or may not contain.
pub fn texts(t: &Task, title: &str, text: &str) -> Result<Option<String>, String> {
    at(&t.host);
    let contains = |p: &str| -> Result<bool, String> {
        let r = Rule {
            find: p.into(),
            regex: t.condition_regex,
            casesensitive: t.condition_case,
            ..Default::default()
        };
        compile(&r, &Title(title))?
            .is_match(text)
            .map_err(|_| "The condition is too heavy for this page".into())
    };
    if !t.must_containing.is_empty() && !contains(&t.must_containing)? {
        return Ok(Some("Does not contain the required text".into()));
    }
    if !t.mag_not_containing.is_empty() && contains(&t.mag_not_containing)? {
        return Ok(Some("Contains excluded text".into()));
    }
    Ok(None)
}

/// Corrections that depend on the page or on taste: not in the button that cleans up everything.
pub const BY_CHOICE: &[&str] = &[
    "bold_title",
    "hard_spaces",
    "dashes",
    "english_dates",
    "order",
    "ref_list",
    "cat_space",
];

/// Why the result is not worth an edit, or None.
pub fn skip_result(
    t: &Task,
    title: &str,
    old: &str,
    u: &Outcome,
) -> Result<Option<String>, String> {
    let bare = |s: &str| s.split_whitespace().collect::<String>();
    let why = if t.need_rule && !u.causes.iter().any(|c| c.starts_with("Rule:")) {
        "Find and replace changed nothing"
    } else if t.need_typo && !u.causes.iter().any(|c| c == "Spelling list") {
        "The spelling list changed nothing"
    } else if t.skip_fixes && u.causes.iter().all(|c| c.starts_with("Correction:")) {
        "Only standard corrections"
    } else if t.skip_space && bare(old) == bare(&u.text) {
        "Only spaces and line breaks would change"
    } else if t.skip_case && old.to_lowercase() == u.text.to_lowercase() {
        "Only capitals would change"
    } else {
        return if t.condition_after {
            texts(t, title, &u.text)
        } else {
            Ok(None)
        };
    };
    Ok(Some(why.into()))
}

fn replacing(t: &Task, title: &Title, after: bool, u: &mut Outcome) {
    for r in t
        .rules
        .iter()
        .filter(|r| r.on && r.after == after && (!r.find.is_empty() || !r.sub.is_empty()))
    {
        match apply_rule(&u.text, r, title, t.protecting) {
            Ok((updated, n, first)) if n > 0 => {
                let name = if !r.problem_note.is_empty() {
                    r.problem_note.clone()
                } else {
                    first
                };
                u.actions.push(if n > 1 {
                    format!("{name} ({n}×)")
                } else {
                    name
                });
                u.substantive |= !r.minor;
                u.causes.push(format!(
                    "Rule: {}",
                    if r.problem_note.is_empty() {
                        short(&format!("{} → {}", r.find, r.door), 60)
                    } else {
                        r.problem_note.clone()
                    }
                ));
                u.text = updated;
            }
            Ok(_) => {}
            Err(e) => u.notes.push(e),
        }
    }
}

pub fn apply(t: &Task, title: &str, text: &str, typos: &[Rule]) -> Outcome {
    let _spaces = Temporary::set(t.spaces.as_ref(), &t.host);
    let title = Title(title);
    let mut u = Outcome {
        text: text.into(),
        ..Default::default()
    };
    replacing(t, &title, false, &mut u);
    let mut spelling = vec![];
    for r in typos {
        if let Ok((updated, n, first)) = apply_rule(&u.text, r, &title, true) {
            // If the "error" is in the title itself, it is probably a name.
            if n > 0
                && updated != u.text
                && !compile(r, &title).is_ok_and(|x| x.is_match(title.0).unwrap_or(true))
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
    for f in FIXES.iter().filter(|f| t.fixes.iter().any(|x| x == f.id)) {
        let updated = apply_fix(f.id, &u.text, title.0);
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
        let a = &templates::Action {
            value: title.fill(&a.value),
            ..a.clone()
        };
        let (t2, s, p, w) = (
            templates::apply(&u.text, a),
            templates::name_from(&a.template),
            a.param.trim(),
            a.value.trim(),
        );
        let what = match a.action.as_str() {
            "rename" => format!("sjabloon {s} → {w}"),
            "remove" => format!("sjabloon {s} verwijderd"),
            "subst" => format!("sjabloon {s} gesubstitueerd"),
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
        step(
            &mut u,
            t2,
            if updated.is_empty() {
                format!("bestand {old} verwijderd")
            } else if updated == "<!--" {
                format!("bestand {old} in commentaar gezet")
            } else {
                format!("bestand {old} → {updated}")
            },
            "Files",
        );
    }
    for r in &t.cat_replace {
        let Some((old, updated)) = r.split_once('>') else {
            continue;
        };
        let (old, updated) = (cat_name(old), cat_name(updated));
        let now = categories(&u.text);
        if !now.contains(&old) || updated.is_empty() {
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
        step(
            &mut u,
            t2,
            format!("categorie {old} → {updated}"),
            "Categories",
        );
    }
    for c in t
        .category_removed
        .iter()
        .map(|c| cat_name(c))
        .filter(|c| !c.is_empty())
    {
        let t2 = category_removed(&u.text, &c);
        step(
            &mut u,
            t2,
            format!("categorie {c} verwijderd"),
            "Categories",
        );
    }
    for c in t.category_added.iter() {
        // Behind | comes the sort key: Schrijver|%%key%%
        let (c, key) = match title.fill(c).trim_end_matches("]]").split_once('|') {
            Some((c, k)) => (cat_name(c), format!("|{k}")),
            None => (cat_name(c), String::new()),
        };
        if !c.is_empty() && !categories(&u.text).contains(&c) {
            let t2 = category_added(&u.text, &format!("{c}{key}"));
            step(
                &mut u,
                t2,
                format!("categorie {c} toegevoegd"),
                "Categories",
            );
        }
    }
    let before = title.fill(t.prepend.trim());
    if !before.is_empty() && !u.text.contains(&before) {
        let t2 = format!("{before}\n{}", u.text);
        step(&mut u, t2, "tekst vooraan toegevoegd".into(), "Fixed text");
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
        step(
            &mut u,
            t2,
            "tekst achteraan toegevoegd".into(),
            "Fixed text",
        );
    }
    replacing(t, &title, true, &mut u);
    u
}

const ONE_FOOTNOTE_LESS: &str = "A footnote has disappeared.";
const FOOTNOTES_LESS: &str = " footnotes have disappeared.";
fn footnotes(t: &str) -> usize {
    t.matches("<ref").count()
}
/// The same for text you edited yourself: whoever removes a footnote knows that. What the app or the AI removed is reported with their proposal.
pub fn notes_by_hand(old: &str, updated: &str) -> Vec<String> {
    notes(old, updated)
        .into_iter()
        .filter(|n| n != ONE_FOOTNOTE_LESS && !n.ends_with(FOOTNOTES_LESS))
        .collect()
}
/// Problems an edit can cause; only what is new compared with the old text.
pub fn notes(old: &str, updated: &str) -> Vec<String> {
    let mut v = vec![];
    for (a, b, name) in [
        ("{{", "}}", "templates"),
        ("[[", "]]", "links"),
        ("{|", "|}", "tables"),
    ] {
        let askew = |t: &str| t.matches(a).count() as i64 - t.matches(b).count() as i64;
        if askew(updated) != askew(old) && askew(updated) != 0 {
            v.push(format!(
                "Opening and closing brackets of {name} are no longer balanced."
            ));
        }
    }
    match footnotes(old).saturating_sub(footnotes(updated)) {
        0 => {}
        1 => v.push(ONE_FOOTNOTE_LESS.into()),
        n => v.push(format!("{n}{FOOTNOTES_LESS}")),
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
    for (nl, en) in [
        ("externe links hersteld", "fixed external links"),
        ("spatie voor voetnoot weg", "removed space before footnote"),
        ("dubbele categorie weg", "removed duplicate category"),
        (
            "dubbele voetnoten samengevoegd",
            "merged duplicate references",
        ),
        ("webadressen hersteld", "repaired web addresses"),
        ("HTML-opmaak als wikitekst", "HTML to wikitext"),
        ("tekencodes vervangen", "replaced character codes"),
        ("links leesbaar gemaakt", "readable links"),
        ("regeleinden hersteld", "fixed line breaks"),
        ("links vereenvoudigd", "simplified links"),
        ("opmaak kopjes", "heading spacing"),
        ("whitespace", "whitespace"),
        ("bewerkt met een script", "edited with a script"),
        ("voetnotenlijst toegevoegd", "added list of footnotes"),
        ("wikisyntaxis hersteld", "repaired wiki syntax"),
        ("link naar zichzelf weg", "removed link to itself"),
        ("titel vet", "title in bold"),
        ("voetnoten na leesteken", "footnotes after punctuation"),
        ("bronsjablonen hersteld", "repaired citation templates"),
        ("gradentekens", "degree signs"),
        ("externe links als lijst", "external links as a list"),
        ("liggende streepjes", "en dashes"),
        ("harde spaties", "non-breaking spaces"),
        ("Engelse datums", "date format"),
        ("opmaak categorieën", "category layout"),
        ("categorieën onderaan", "categories at the end"),
        ("tekst vooraan toegevoegd", "added text at the top"),
        ("tekst achteraan toegevoegd", "added text at the end"),
        ("AI-wijziging", "AI-assisted change"),
    ] {
        if a == nl {
            return en.into();
        }
    }
    let heading = a.split(' ').next().unwrap_or(a);
    let rest = |r: &str| {
        [
            (" verwijderd", " removed"),
            (" gesubstitueerd", " substituted"),
            (" in commentaar gezet", " commented out"),
            (" toegevoegd", " added"),
        ]
        .iter()
        .find_map(|(n, e)| r.strip_suffix(n).map(|x| format!("{x}{e}")))
        .unwrap_or_else(|| r.into())
    };
    let r = a.strip_prefix(heading).unwrap_or("").trim_start();
    match heading {
        "sjabloon" => format!("template {}", rest(r)),
        "categorie" => format!("category {}", rest(r)),
        "bestand" => format!("file {}", rest(r)),
        "spelling:" => a.into(),
        _ => a
            .strip_suffix(" ingevuld")
            .filter(|x| x.contains(": "))
            .map(|x| format!("{x} filled in"))
            .unwrap_or_else(|| if a.contains(": ") { rest(a) } else { a.into() }),
    }
}

pub fn summary(t: &Task, title: &str, actions: &[String], other: bool) -> String {
    at(&t.host);
    let list = if other {
        actions
            .iter()
            .map(|a| english(a))
            .collect::<Vec<_>>()
            .join("; ")
    } else {
        actions.join("; ")
    };
    let base = if t.summary.trim().is_empty() {
        "%%actions%%".to_string()
    } else {
        Title(title).fill(&t.summary)
    };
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
            b.find(&a)
                .and_then(|i| {
                    b[i + a.len()..]
                        .find(&z)
                        .map(|j| un(&b[i + a.len()..i + a.len() + j]))
                })
                .unwrap_or_default()
        };
        let options = field("RegularExpressionOptions");
        let mut find = field("Find");
        let regex = field("IsRegex") == "true";
        // .NET options become inline flags.
        let flag: String = [("Singleline", 's'), ("Multiline", 'm')]
            .iter()
            .filter(|(n, _)| options.contains(n))
            .map(|x| x.1)
            .collect();
        if regex && !flag.is_empty() {
            find = format!("(?{flag}){find}");
        }
        if !find.is_empty() {
            v.push(Rule {
                find,
                door: field("Replace"),
                regex,
                casesensitive: !options.contains("IgnoreCase"),
                on: field("Enabled") != "false",
                minor: field("Minor") == "true",
                problem_note: field("Comment"),
                after: field("BeforeOrAfter") == "true",
                ..Default::default()
            });
        }
    }
    for c in TYPO.captures_iter(text) {
        let a: std::collections::HashMap<String, String> = ATTR
            .captures_iter(&c[1])
            .map(|x| (x[1].to_lowercase(), un(&x[2])))
            .collect();
        if let (Some(z), Some(d)) = (a.get("find"), a.get("replace")) {
            v.push(Rule {
                find: z.clone(),
                door: d.clone(),
                regex: true,
                casesensitive: true,
                on: true,
                minor: false,
                ..Default::default()
            });
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Without the wider pattern this takes minutes. Rules on a big page are the slowest part of a task.
    #[test]
    fn many_rules_stay_fast() {
        let r = |i: usize| Rule {
            find: format!(r"\b([Ww]oord{i})en(?!s)\b"),
            door: "$1".into(),
            regex: true,
            casesensitive: true,
            on: true,
            ..Default::default()
        };
        let text =
            "Een café in de [[stad]] met woord7en, woord8ens en {{sjabloon|a=b}}.\n".repeat(4000);
        let since = std::time::Instant::now();
        let u = apply(
            &Task::default(),
            "T",
            &text,
            &(0..500).map(r).collect::<Vec<_>>(),
        );
        assert!(u
            .text
            .starts_with("Een café in de [[stad]] met woord7, woord8ens en"));
        assert!(since.elapsed().as_secs() < 30, "{:?}", since.elapsed());
    }
    #[test]
    fn the_wider_pattern_misses_nothing() {
        for (p, text) in [
            (r"(?<!x)a\b", "xa a"),
            (r"(?i)\bk(?=s)", "KS"),
            (r"(\w)\1", "abb"),
            (r"(?>a+)b", "aab"),
            (r"(?m)^\bb$", "a\nb"),
            (r"a\Kb", "ab"),
            (r"\b(?:|c)\b", "c"),
            (r"a\Z", "a"),
        ] {
            let p = Pattern::new(p, 1000).unwrap();
            assert!(
                p.wider.is_some() && p.is_match(text).unwrap(),
                "{:?}",
                p.wider
            );
        }
        assert!(!Pattern::new(r"\ba\b", 1000)
            .unwrap()
            .is_match("ab")
            .unwrap());
        // Nothing to leave out, or something that cannot be made wider.
        assert!(["abc", r"(a)?(?(1)b|c)"]
            .iter()
            .all(|p| Pattern::new(p, 1000).unwrap().wider.is_none()));
    }
    #[test]
    fn keywords_and_order() {
        let t = Task {
            host: "nl.wikipedia.org".into(),
            append_in_text: true,
            append: "{{Bron}}".into(),
            category_added: vec!["Schrijver|%%key%%".into()],
            rules: vec![Rule {
                find: "{{Bron}}".into(),
                door: "%%server%% %%servername%% %%subpagename%%".into(),
                on: true,
                casesensitive: true,
                after: true,
                ..Default::default()
            }],
            templates: vec![templates::Action {
                action: "subst".into(),
                template: "welkom".into(),
                ..Default::default()
            }],
            protecting: false,
            ..Default::default()
        };
        let u = apply(
            &t,
            "Jan Jansen",
            "Tekst {{Welkom|x}}\n\n[[Categorie:Man]]",
            &[],
        );
        assert_eq!(u.text, "Tekst {{subst:Welkom|x}}\n\nhttps://nl.wikipedia.org nl.wikipedia.org Jan Jansen\n\n[[Categorie:Man]]\n[[Categorie:Schrijver|Jansen, Jan]]");
        assert_eq!(
            apply(&t, "Jan Jansen", &u.text, &[])
                .text
                .matches("subst:")
                .count(),
            1
        );
    }
    #[test]
    fn skips_by_result() {
        let r = |a: &str, b: &str| Rule {
            find: a.into(),
            door: b.into(),
            on: true,
            casesensitive: true,
            ..Default::default()
        };
        let why = |t: &Task, old: &str| {
            let u = apply(t, "T", old, &[]);
            skip_result(t, "T", old, &u).unwrap()
        };
        assert_eq!(
            why(
                &Task {
                    skip_case: true,
                    rules: vec![r("a", "A")],
                    ..Default::default()
                },
                "a"
            )
            .as_deref(),
            Some("Only capitals would change")
        );
        assert_eq!(
            why(
                &Task {
                    skip_space: true,
                    rules: vec![r("a", "a ")],
                    ..Default::default()
                },
                "ab"
            )
            .as_deref(),
            Some("Only spaces and line breaks would change")
        );
        assert_eq!(
            why(
                &Task {
                    need_rule: true,
                    append: "x".into(),
                    rules: vec![r("q", "p")],
                    ..Default::default()
                },
                "a"
            )
            .as_deref(),
            Some("Find and replace changed nothing")
        );
        assert_eq!(
            why(
                &Task {
                    skip_fixes: true,
                    fixes: vec!["syntax".into()],
                    ..Default::default()
                },
                "[[]]a"
            )
            .as_deref(),
            Some("Only standard corrections")
        );
        let after = Task {
            condition_after: true,
            condition_case: true,
            mag_not_containing: "B".into(),
            rules: vec![r("a", "B")],
            ..Default::default()
        };
        assert_eq!(
            (
                skip(&after, "T", "a").unwrap(),
                why(&after, "a").as_deref(),
                why(&after, "b")
            ),
            (None, Some("Contains excluded text"), None)
        );
        assert!(skip(
            &Task {
                ignore_nobots: true,
                ..Default::default()
            },
            "T",
            "{{nobots}}"
        )
        .unwrap()
        .is_none());
        assert!(skip(
            &Task {
                ignore_nobots: true,
                ..Default::default()
            },
            "T",
            "{{meebezig}}"
        )
        .unwrap()
        .is_some());
        assert!(skip(
            &Task {
                skip_no_links: true,
                ..Default::default()
            },
            "T",
            "x"
        )
        .unwrap()
        .is_some());
    }
    #[test]
    fn categories_and_files_aside() {
        assert_eq!(apply_fix("cat_space", "{{DEFAULTSORT:Jansen}}\n[[ categorie : man |Jansen]] [[Categorie:X| ]] [[Categorie:Y|z]]", "T"), "{{DEFAULTSORT:Jansen}}\n[[categorie:Man]] [[Categorie:X| ]] [[Categorie:Y|z]]");
        assert_eq!(
            templates::file("a [[Bestand:X.jpg|thumb|b]] c", "X.jpg", "<!--"),
            "a <!-- [[Bestand:X.jpg|thumb|b]] --> c"
        );
    }
    #[test]
    fn other_wiki() {
        let r = Some(Spaces::new(
            &["Catégorie".into(), "Category".into()],
            &["Fichier".into()],
        ));
        let task = Task {
            spaces: r,
            category_added: vec!["Catégorie:Nouveau".into()],
            category_removed: vec!["Vieux".into()],
            cat_replace: vec!["a > b".into()],
            fixes: vec!["duplicate_cat".into()],
            rules: vec![Rule {
                find: "chat".into(),
                door: "chien".into(),
                on: true,
                casesensitive: true,
                ..Default::default()
            }],
            ..Default::default()
        };
        let u = apply(&task, "T", "Un chat. [[Fichier:chat.jpg|vignette|x]]\n\n[[Catégorie:A|tri]]\n[[catégorie:Vieux]]\n[[Category:A]]", &[]);
        assert_eq!(u.text, "Un chien. [[Fichier:chat.jpg|vignette|x]]\n\n[[Catégorie:B|tri]]\n[[Catégorie:Nouveau]]\n");
        assert_eq!(summary(&task, "T", &u.actions, true), "chat → chien; removed duplicate category; category A → B; category Vieux removed; category Nouveau added");
        // After that, the home wiki applies again.
        assert_eq!(category_added("x", "Y"), "x\n\n[[Categorie:Y]]");
    }
    fn r(find: &str, door: &str, regex: bool) -> Rule {
        Rule {
            find: find.into(),
            door: door.into(),
            regex,
            casesensitive: true,
            on: true,
            ..Default::default()
        }
    }
    fn t(rules: Vec<Rule>) -> Task {
        Task {
            rules,
            ..Default::default()
        }
    }

    #[test]
    fn protects_and_replaces() {
        let text = "Een pagina's {{x|fout}} en fout.<ref>fout</ref> [[fout|tekst]] https://a.be/fout <nowiki>fout</nowiki> „fout” [[a|fout]]";
        let u = apply(&t(vec![r("fout", "goed", false)]), "A", text, &[]);
        assert_eq!(u.text, "Een pagina's {{x|fout}} en goed.<ref>fout</ref> [[fout|tekst]] https://a.be/fout <nowiki>fout</nowiki> „fout” [[a|goed]]");
        assert_eq!(u.actions, ["fout → goed (2×)"]);
        let u = apply(
            &Task {
                protecting: false,
                ..t(vec![r("fout", "goed", false)])
            },
            "A",
            "{{x|fout}} <nowiki>fout</nowiki>",
            &[],
        );
        assert_eq!(u.text, "{{x|goed}} <nowiki>fout</nowiki>");
    }
    #[test]
    fn dotnet_groups_and_lookbehind() {
        assert_eq!(
            apply(
                &t(vec![r(r"(\w+)-(\w+)", "$2s ${1} $$ $&", true)]),
                "A",
                "aa-bb",
                &[]
            )
            .text,
            "bbs aa $ aa-bb"
        );
        assert_eq!(
            apply(
                &t(vec![r(r"(?<=nr )\d+", "%%title%%\\n", true)]),
                "Gent",
                "nr 12.",
                &[]
            )
            .text,
            "nr Gent\n."
        );
        let u = apply(&t(vec![r("(", "", true)]), "A", "x", &[]);
        assert!(u.notes[0].contains("not a valid"));
        assert_eq!(u.text, "x");
        assert_eq!(
            apply(&t(vec![r("(", "[", false)]), "A", "é(", &[]).text,
            "é["
        );
        assert_eq!(
            apply(&t(vec![r("$", "kost $5", false)]), "A", "a $", &[]).text,
            "a kost $5"
        );
    }
    #[test]
    fn safe_corrections() {
        for (id, a, b) in [
            ("external_link", "[[http://a.be tekst]] [[http://a.be]]", "[http://a.be tekst] [http://a.be]"),
            ("web_address", "[http//a.org x] |url=http:/a.org/b http://https://b.org htp://c.org https://web.archive.org/web/2009/http:/d.org", "[http://a.org x] |url=http://a.org/b https://b.org http://c.org https://web.archive.org/web/2009/http:/d.org"),
            ("web_address", "https://web.archive.org/web/2009/http://a.org/ en http//www", "https://web.archive.org/web/2009/http://a.org/ en http//www"),
            ("wiki_address", "[https://nl.wikipedia.org/wiki/Gent Gent] [http://nl.m.wikipedia.org/wiki/Gent_(stad)#Kop de stad] [https://en.wikipedia.org/wiki/Caf%C3%A9 het café]", "[[Gent]] [[Gent (stad)#Kop|de stad]] [[:en:Café|het café]]"),
            ("wiki_address", "[https://nl.wikipedia.org/wiki/Categorie:Gent cat] <ref>[https://nl.wikipedia.org/wiki/Gent Gent]</ref> [https://nl.wikipedia.org/wiki/Gent?x=1 y]", "[[:Categorie:Gent|cat]] <ref>[https://nl.wikipedia.org/wiki/Gent Gent]</ref> [https://nl.wikipedia.org/wiki/Gent?x=1 y]"),
            ("isbn", "ISBN: 90-284-2697-8, ISBN-13: 978 90 284 2697 8 en ISBN 9028426978 |isbn=90-284-2697-8 http://a.org/ISBN:9028426978", "ISBN 90-284-2697-8, ISBN 978 90 284 2697 8 en ISBN 9028426978 |isbn=90-284-2697-8 http://a.org/ISBN:9028426978"),
            ("html_marks", "<b>vet</b> en <I>schuin</I>, '<b>x</b>' <b>a</i> <nowiki><b>y</b></nowiki>", "'''vet''' en ''schuin'', '<b>x</b>' <b>a</i> <nowiki><b>y</b></nowiki>"),
            ("entities", "Caf&eacute; 1940&ndash;1945 &nbsp;&lt;b&gt; &amp; http://a.org/?a&copy;b &onzin;", "Café 1940–1945 &nbsp;&lt;b&gt; &amp; http://a.org/?a&copy;b &onzin;"),
            ("link_code", "[[Gent_(stad)]] [[Caf%C3%A9|x]] [[A_b#c_d]] [[Bestand:a_b.jpg]] [[100%]] [[a%5Bb]] [[mod_python]]", "[[Gent (stad)]] [[Café|x]] [[A b#c_d]] [[Bestand:a_b.jpg]] [[100%]] [[a%5Bb]] [[mod_python]]"),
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
            assert_eq!(apply_fix(id, a, "T"), b, "{id}");
            assert_eq!(apply_fix(id, b, "T"), b, "{id} is stabiel");
        }
    }
    #[test]
    fn categories_editing() {
        let task = Task {
            category_added: vec!["Nieuw".into(), "B".into()],
            category_removed: vec!["Categorie:Weg".into()],
            cat_replace: vec!["a > Categorie:c".into()],
            ..Default::default()
        };
        let u = apply(
            &task,
            "T",
            "tekst\n\n[[Categorie:A|sort]]\n[[Categorie:Weg]]\n[[Categorie:B]]",
            &[],
        );
        assert_eq!(
            u.text,
            "tekst\n\n[[Categorie:C|sort]]\n[[Categorie:B]]\n[[Categorie:Nieuw]]"
        );
        assert_eq!(apply(&task, "T", &u.text, &[]).actions.len(), 0);
        assert_eq!(
            apply(
                &Task {
                    category_added: vec!["X".into()],
                    ..Default::default()
                },
                "T",
                "a",
                &[]
            )
            .text,
            "a\n\n[[Categorie:X]]"
        );
    }
    #[test]
    fn conditions_and_cosmetic() {
        let task = Task {
            must_containing: "Infobox".into(),
            ..Default::default()
        };
        assert!(skip(&task, "T", "niets").unwrap().is_some());
        assert!(skip(&task, "T", "{{infobox}}").unwrap().is_none());
        assert_eq!(
            skip(&Task::default(), "T", "#DOORVERWIJZING [[A]]")
                .unwrap()
                .unwrap(),
            "Redirect"
        );
        assert!(
            !apply(
                &Task {
                    fixes: vec!["headings".into()],
                    ..Default::default()
                },
                "A",
                "==K==",
                &[]
            )
            .substantive
        );
        assert!(!notes("{{a}}", "{{a}").is_empty());
        assert!(notes("{{a", "{{a b").is_empty());
    }
    #[test]
    fn imports_awb() {
        let v = importfile(
            r#"<Replacement><Find>a&lt;b</Find> <Replace>c</Replace><Comment /><IsRegex>true</IsRegex><Enabled>true</Enabled><Minor>true</Minor><RegularExpressionOptions>IgnoreCase Singleline</RegularExpressionOptions></Replacement>
            <Typo word="Definitief" find="\b([Dd])efinitif\b" replace="$1efinitief" />"#,
        );
        assert_eq!(
            (v[0].find.as_str(), v[0].casesensitive, v[0].minor),
            ("(?s)a<b", false, true)
        );
        assert_eq!(
            apply(&t(v), "A", "Het is definitif.", &[]).text,
            "Het is definitief."
        );
    }
    #[test]
    fn advanced_rules() {
        let base = |z: &str, d: &str| Rule {
            find: z.into(),
            door: d.into(),
            casesensitive: true,
            on: true,
            ..Default::default()
        };
        let mut x = base("a", "b");
        x.in_template = "infobox".into();
        assert_eq!(
            apply(
                &t(vec![x.clone()]),
                "T",
                "a {{Infobox|k=a {{infobox|a}}}} {{x|a}}",
                &[]
            )
            .text,
            "a {{Infobox|k=b {{infobox|b}}}} {{x|a}}"
        );
        x.asif_contains = "k=".into();
        assert_eq!(
            apply(&t(vec![x]), "T", "{{infobox|k=a}} {{infobox|a}}", &[]).text,
            "{{infobox|k=b}} {{infobox|a}}"
        );
        let outside = Rule {
            regex: true,
            sub: vec![base("x", "y")],
            ..base(r"\([^)]*\)", "")
        };
        assert_eq!(
            apply(&t(vec![outside]), "T", "x (x en x) x", &[]).text,
            "x (y en y) x"
        );
        assert_eq!(
            apply(
                &t(vec![Rule {
                    repeat: 10,
                    ..base("aa", "a")
                }]),
                "T",
                "aaaaa",
                &[]
            )
            .text,
            "a"
        );
        assert_eq!(
            apply(
                &t(vec![Rule {
                    asif_not_contains: "stop".into(),
                    ..base("a", "b")
                }]),
                "T",
                "a stop",
                &[]
            )
            .text,
            "a stop"
        );
        assert_eq!(
            errors(
                &Rule {
                    sub: vec![Rule {
                        regex: true,
                        ..base("(", "")
                    }],
                    ..base("a", "")
                },
                0
            )
            .len(),
            1
        );
    }
    #[test]
    fn links_the_first_mention() {
        // As newtask.js writes it.
        let link = Rule {
            once: true,
            asif_not_contains: r"\[\[\s*[Gg]ent \(stad\)\s*[|\]#]|'''[Gg]ent'''".into(),
            ..r(
                r"(?m)(?<![\p{L}\p{N}-])[Gg]ent(?![\p{L}\p{N}-])(?![^\[\]\n]*\])(?!.*==\s*$)",
                "[[Gent (stad)|$&]]",
                true,
            )
        };
        let go = |text: &str| apply(&t(vec![link.clone()]), "T", text, &[]).text;
        assert_eq!(go("== Gent ==\n{{x|Gent}} [[A|in Gent]] Gentse en Oud-Gent. In Gent, ja Gent."), "== Gent ==\n{{x|Gent}} [[A|in Gent]] Gentse en Oud-Gent. In [[Gent (stad)|Gent]], ja Gent.");
        for same in [
            "Gent en [[Gent (stad)|G]]",
            "'''Gent''' is een stad. Gent",
            "[http://a.be Uit Gent]",
        ] {
            assert_eq!(go(same), same);
        }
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
            assert_eq!(apply_fix(id, a, "T"), b, "{id}");
            assert_eq!(apply_fix(id, b, "T"), b, "{id} is stabiel");
        }
    }
    #[test]
    fn spelling_and_skipping() {
        let v = importfile(
            r#"<Typo word="x" find="\bdefinitif\b" replace="definitief" /><Typo word="y" find="\bgent\b" replace="Gent" />"#,
        );
        let u = apply(&Task::default(), "gent", "gent is definitif", &v);
        assert_eq!(
            (u.text.as_str(), u.actions[0].as_str()),
            ("gent is definitief", "spelling: definitif → definitief")
        );
        assert_eq!(
            skip(&Task::default(), "T", "{{wiu|x}} a").unwrap().unwrap(),
            "Contains the template Wiu"
        );
        let t: Task = serde_json::from_str(
            r#"{"min_chars":null,"max_chars":2.6,"recent_hours":-1,"rules":[{"repeat":null}]}"#,
        )
        .unwrap();
        assert_eq!(
            (t.min_chars, t.max_chars, t.recent_hours, t.rules[0].repeat),
            (0, 3, 0, 0)
        );
        // The title is text in a pattern, also with signs that mean something there.
        let r = Rule {
            find: r"%%title%%(\d)".into(),
            door: "%%title%%-$1".into(),
            regex: true,
            on: true,
            ..Default::default()
        };
        assert_eq!(
            apply(
                &Task {
                    rules: vec![r],
                    ..Default::default()
                },
                "C++ ($1)",
                "x C++ ($1)5 x",
                &[]
            )
            .text,
            "x C++ ($1)-5 x"
        );
        assert!(skip(
            &Task {
                must_containing: "%%title%%".into(),
                ..Default::default()
            },
            "Gent",
            "Gent"
        )
        .unwrap()
        .is_none());
        assert!(skip(
            &Task {
                min_chars: 5,
                ..Default::default()
            },
            "T",
            "abc"
        )
        .unwrap()
        .is_some());
    }
    #[test]
    fn skips_disambiguation_pages() {
        // Tasks from before this option skip them too.
        let t: Task = serde_json::from_str("{}").unwrap();
        for x in [
            "X kan zijn:\n* [[A]]\n{{dp}}",
            "{{Dp|naam}}",
            "{{Sjabloon:dp}}",
            "{{disambig}}",
            "{{DP}}",
        ] {
            assert_eq!(
                skip(&t, "T", x).unwrap().as_deref(),
                Some("Disambiguation page"),
                "{x}"
            );
        }
        for x in [
            "{{Zie dp}} tekst",
            "<nowiki>{{dp}}</nowiki>",
            "[[X (doorverwijspagina)]]",
        ] {
            assert_eq!(skip(&t, "T", x).unwrap(), None, "{x}");
        }
        assert_eq!(
            skip(
                &Task {
                    dp_skip: false,
                    ..t
                },
                "T",
                "{{dp}}"
            )
            .unwrap(),
            None
        );
    }
    #[test]
    fn a_footnote_you_remove_yourself_is_no_problem() {
        let old = "a<ref>x</ref> b<ref>y</ref> c";
        assert_eq!(
            notes(old, "a<ref>x</ref> b, and more c"),
            ["A footnote has disappeared."]
        );
        assert_eq!(
            notes(old, "a, b and c, a bit longer now"),
            ["2 footnotes have disappeared."]
        );
        assert!(notes_by_hand(old, "a<ref>x</ref> b, and more c").is_empty());
        assert!(notes_by_hand(old, "a, b and c, a bit longer now").is_empty());
        assert_eq!(
            notes_by_hand(old, "a [[b and c, a bit longer now"),
            ["Opening and closing brackets of links are no longer balanced."]
        );
    }
}
