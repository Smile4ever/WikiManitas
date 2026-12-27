//! Looks over a text while somebody edits it: mistakes in the markup, and links that lead nowhere or to a disambiguation page.
//! Nothing here changes the text.
use crate::{
    customs,
    disambig::{self, Choice, LINK},
    rules::fixes::first_upper,
    scan,
    state::AppState,
    templatepage, templates,
    wiki::Wiki,
    Res,
};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use tauri::State;

/// Something to look at. Positions count in UTF-16, like a text field in the browser.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Remark {
    pub text: String,
    pub at: usize,
    pub long: usize,
    /// What can take its place, if there is one obvious solution.
    pub instead: Option<String>,
}
/// A page the text refers to.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Reference {
    pub title: String,
    /// Text of a link, or empty for a template, file or category.
    pub label: String,
    pub at: usize,
    pub long: usize,
}
#[derive(Serialize, Debug, Default)]
pub struct Checked {
    /// Mistakes in the markup.
    pub errors: Vec<Remark>,
    /// No mistakes, but worth a look in an article.
    pub hints: Vec<Remark>,
    /// Links to a page that was already linked.
    pub again: Vec<Remark>,
    pub references: Vec<Reference>,
    /// Is this the page of a template?
    pub template: bool,
}
#[derive(Serialize, Debug, Default)]
pub struct Target {
    pub missing: bool,
    /// Number of the namespace.
    pub space: i64,
    /// Title of the disambiguation page it leads to.
    pub disambiguation: String,
    pub choices: Vec<Choice>,
}

const NO_FOOTNOTE: &str = "There is no footnote called ";

lazy!(
    TAG,
    r#"(?is)<ref\b((?:"[^"]*"|'[^']*'|[^<>"'])*)>|</ref\s*>"#
);
lazy!(
    NAME,
    r#"(?i)\bname\s*=\s*(?:"([^"]+)"|'([^']+)'|([^\s"'/>]+))"#
);
lazy!(
    HEADING,
    r"(?m)^(=+)[ \t]*([^\n]*?)[ \t]*(=+)[ \t]*(?:<!--[^\n]*)?\r?$"
);
lazy!(
    ISBN,
    r"(?i)\bisbn[ \t]*[:=|]?[ \t]*([\d][\d \-–]{7,16}[\dx])\b"
);
lazy!(EXTERNAL, r"(?:^|[^\[])(\[https?://[^\]\n]*)(?:\n|$)");
lazy!(
    HTML,
    r"(?i)<(/?)(small|big|sup|sub|div|span|center|blockquote|gallery|nowiki|includeonly|noinclude|s|u|b|i|del|ins|code|math|poem)\b[^<>]*>"
);
lazy!(
    SORT,
    &format!(r"(?i)\{{\{{\s*(?:{})\s*[:：]", crate::customs::SORT_NAMES)
);
lazy!(
    PIPES,
    r"\[\[([^\[\]|\n{}<>:]+)\|[^\[\]\n|{}]*\|[^\[\]\n{}]*\]\]"
);
lazy!(HERE, &format!(r"\A{}", LINK.as_str()));
lazy!(OPENING, r"\[\[\s*:?\s*([^\[\]|#\n{}<>]+)");

/// Opening brackets without closing ones, and the other way round.
fn brackets(t: &str, m: &[bool]) -> Vec<(usize, usize, String)> {
    let b = t.as_bytes();
    let (mut open, mut out): (Vec<(usize, &str, &str)>, Vec<_>) = (vec![], vec![]);
    // How many of each kind are open, so that a lonely }} does not look through all of them.
    let mut count: HashMap<&str, usize> = HashMap::new();
    let lonely = |at: usize, a: &str, z: &str| (at, 2, format!("{a} is not closed with {z}."));
    let (mut i, mut first) = (0, 0);
    while i + 1 < b.len() {
        if b[i] == b'\n' {
            first = i + 1;
        }
        if m[i] {
            i += 1;
            continue;
        }
        // A table stands at the start of a line, possibly indented.
        let starts = || b[first..i].iter().all(|c| b" \t:*#".contains(c));
        let (a, z) = match &b[i..i + 2] {
            b"{{" => {
                open.push((i, "{{", "}}"));
                *count.entry("{{").or_default() += 1;
                i += 2;
                continue;
            }
            b"[[" => {
                open.push((i, "[[", "]]"));
                *count.entry("[[").or_default() += 1;
                i += 2;
                continue;
            }
            b"{|" if starts() => {
                open.push((i, "{|", "|}"));
                *count.entry("{|").or_default() += 1;
                i += 2;
                continue;
            }
            b"}}" => ("{{", "}}"),
            b"]]" => ("[[", "]]"),
            b"|}" if starts() && b.get(i + 2) != Some(&b'}') => ("{|", "|}"),
            _ => {
                i += 1;
                continue;
            }
        };
        match count
            .get(a)
            .filter(|n| **n > 0)
            .and_then(|_| open.iter().rposition(|o| o.1 == a))
        {
            // What was opened inside it in the meantime, was not closed.
            Some(n) => out.extend(
                open.drain(n..)
                    .inspect(|o| *count.get_mut(o.1).unwrap() -= 1)
                    .skip(1)
                    .map(|o| lonely(o.0, o.1, o.2)),
            ),
            // "[http://a.be Site [nl]]" closes two single brackets.
            None if a == "[[" && {
                let line = &b[first..i];
                let n = |x: u8| line.iter().filter(|c| **c == x).count();
                n(b'[') >= n(b']') + 2
            } => {}
            // A template can open a table.
            None if a == "{|" => {}
            None => out.push((i, 2, format!("{z} has no {a} before it."))),
        }
        i += 2;
    }
    out.extend(open.into_iter().map(|o| lonely(o.0, o.1, o.2)));
    out
}

fn named(tag: &str) -> Option<&str> {
    NAME.captures(tag)
        .and_then(|c| c.iter().skip(1).flatten().next())
        .map(|m| m.as_str().trim())
}

fn footnotes(t: &str, m: &[bool]) -> Vec<(usize, usize, String)> {
    let mut out = vec![];
    let mut open: Option<regex::Captures> = None;
    // Content per name, and the uses without content.
    let (mut content, mut uses): (HashMap<&str, &str>, Vec<(usize, usize, &str)>) =
        Default::default();
    for c in TAG.captures_iter(t) {
        let g = c.get(0).unwrap();
        if m[g.start()] {
            continue;
        }
        let Some(inside) = c.get(1) else {
            match open.take() {
                None => out.push((
                    g.start(),
                    g.len(),
                    "This footnote is closed, but was never opened.".into(),
                )),
                Some(o) => {
                    let (whole, text) = (
                        o.get(0).unwrap(),
                        t[o.get(0).unwrap().end()..g.start()].trim(),
                    );
                    if let Some(n) = named(o.get(1).map_or("", |x| x.as_str())) {
                        if text.is_empty() {
                            uses.push((whole.start(), g.end() - whole.start(), n));
                        } else if let Some(earlier) = content.insert(n, text).filter(|e| *e != text)
                        {
                            content.insert(n, earlier);
                            out.push((
                                whole.start(),
                                g.end() - whole.start(),
                                format!("Two different footnotes are called \"{n}\"."),
                            ));
                        }
                    } else if text.is_empty() {
                        out.push((
                            whole.start(),
                            g.end() - whole.start(),
                            "This footnote is empty.".into(),
                        ));
                    }
                }
            }
            continue;
        };
        let own = inside.as_str().trim_end();
        if own.ends_with('/') {
            if let Some(n) = named(own) {
                uses.push((g.start(), g.len(), n));
            }
            continue;
        }
        if let Some(o) = open.replace(c) {
            let o = o.get(0).unwrap();
            out.push((o.start(), o.len(), "This footnote is not closed.".into()));
        }
    }
    if let Some(o) = open {
        let o = o.get(0).unwrap();
        out.push((o.start(), o.len(), "This footnote is not closed.".into()));
    }
    let mut seen = HashSet::new();
    for (at, long, n) in uses {
        if !content.contains_key(n) && seen.insert(n) {
            out.push((at, long, format!("{NO_FOOTNOTE}\"{n}\".")));
        }
    }
    out
}

/// Bold or italics that go on until the end of the line, because the closing apostrophes are missing.
fn emphasis(t: &str, m: &[bool]) -> Vec<(usize, usize, String)> {
    let (mut out, mut pos) = (vec![], 0);
    for line in t.split_inclusive('\n') {
        let from = pos;
        pos += line.len();
        // Within templates and tables a line can go on in the next one.
        let b = line.as_bytes();
        let (mut i, mut bold, mut italic) = (0, None, None);
        while i < b.len() {
            if b[i] != b'\'' || m[from + i] {
                i += 1;
                continue;
            }
            let n = b[i..].iter().take_while(|c| **c == b'\'').count();
            let at = from + i + n;
            // With four or more than five, the first ones are ordinary apostrophes.
            let (b3, i2) = match n {
                0 | 1 => (false, false),
                2 => (false, true),
                3 | 4 => (true, false),
                _ => (true, true),
            };
            if b3 {
                bold = if bold.is_none() { Some(at - n) } else { None };
            }
            if i2 {
                italic = if italic.is_none() { Some(at - n) } else { None };
            }
            i += n;
        }
        // Both open is one that was closed with the wrong number.
        match (bold, italic) {
            (Some(at), Some(end)) => {
                // The wiki then takes the bold as an apostrophe and italics, which is what l'''Amour'' and ''Online'''s mean.
                // Only at the start of a line it is almost certainly bold that was closed with too few.
                let start = line[..at - from].trim_start_matches(['*', '#', ':', ';', ' ']);
                if start.is_empty() && end > at && !line[at - from + 3..end - from].contains('\'') {
                    out.push((at, 3, "Bold text is not closed on this line.".into()));
                }
            }
            (Some(at), _) => out.push((at, 3, "Bold text is not closed on this line.".into())),
            (None, Some(at)) => out.push((at, 2, "Italic text is not closed on this line.".into())),
            _ => {}
        }
    }
    out
}

/// HTML tags without the other half.
fn tags(t: &str, m: &[bool]) -> Vec<(usize, usize, String)> {
    let (mut open, mut out): (Vec<Option<(usize, usize, String)>>, Vec<_>) = (vec![], vec![]);
    // Per name the places in `open`.
    let mut places: HashMap<String, Vec<usize>> = HashMap::new();
    for c in HTML.captures_iter(t) {
        let g = c.get(0).unwrap();
        let name = c[2].to_lowercase();
        if m[g.start()] || g.as_str().ends_with("/>") {
            continue;
        }
        if c[1].is_empty() {
            places.entry(name.clone()).or_default().push(open.len());
            open.push(Some((g.start(), g.len(), name)));
        } else if let Some(n) = places.get_mut(&name).and_then(Vec::pop) {
            open[n] = None;
        } else {
            out.push((
                g.start(),
                g.len(),
                format!("</{name}> has no <{name}> before it."),
            ));
        }
    }
    out.extend(
        open.into_iter()
            .flatten()
            .map(|(a, l, n)| (a, l, format!("<{n}> is not closed with </{n}>."))),
    );
    out
}

fn valid_isbn(n: &str) -> bool {
    let d: Vec<u32> = n
        .chars()
        .filter_map(|c| {
            if c == 'x' || c == 'X' {
                Some(10)
            } else {
                c.to_digit(10)
            }
        })
        .collect();
    match d.len() {
        10 => {
            !d[..9].contains(&10)
                && d.iter()
                    .enumerate()
                    .map(|(i, x)| (10 - i as u32) * x)
                    .sum::<u32>()
                    .is_multiple_of(11)
        }
        13 => {
            !d.contains(&10)
                && d.iter()
                    .enumerate()
                    .map(|(i, x)| if i % 2 == 0 { *x } else { 3 * x })
                    .sum::<u32>()
                    .is_multiple_of(10)
        }
        _ => false,
    }
}

/// A mistake or a hint: where it begins in the text, how long it is, and what it is.
type Found = (usize, usize, String);

/// Rust counts bytes and the browser UTF-16 units. This looks up the place in the browser.
struct Places(Vec<usize>);
impl Places {
    fn new(t: &str) -> Self {
        let mut units = vec![0usize; t.len() + 1];
        let mut n = 0;
        for (i, c) in t.char_indices() {
            units[i..i + c.len_utf8()].fill(n);
            n += c.len_utf16();
        }
        units[t.len()] = n;
        Self(units)
    }
    fn of(&self, at: usize, long: usize) -> (usize, usize) {
        (self.0[at], self.0[at + long] - self.0[at])
    }
    fn remarks(&self, found: Vec<Found>) -> Vec<Remark> {
        let remark = |(a, l, text)| {
            let (at, long) = self.of(a, l);
            Remark {
                text,
                at,
                long,
                instead: None,
            }
        };
        found.into_iter().map(remark).collect()
    }
}

/// Everything that can be seen without asking the wiki.
pub fn check(t: &str) -> Checked {
    check_on(t, false)
}
/// `exact`: "gent" and "Gent" are two different pages, as in a Wiktionary.
fn check_on(t: &str, exact: bool) -> Checked {
    let code = scan::edit_mask(t, false);
    let aside = scan::mask(t);
    let places = Places::new(t);
    let all = templates::every(t);
    let mut errors = brackets(t, &code);
    errors.extend(footnotes(t, &code));
    errors.extend(tags(t, &code));
    errors.extend(emphasis(t, &aside));
    errors.extend(links_and_keys(t, &code));
    errors.extend(headings(t, &code, &aside));
    errors.extend(numbers(t, &code));
    errors.extend(parameters(t, &all));
    errors.sort_by_key(|e| e.0);
    let (again, mut references) = links(t, &code, &aside, &places, exact);
    references.extend(all.iter().filter_map(|s| template_reference(s, &places)));
    Checked {
        errors: places.remarks(errors),
        hints: places.remarks(hints(t, &code, &aside, &all)),
        again,
        references,
        template: false,
    }
}
/// The code of a template. Its pieces are put together on another page, so there only its brackets and tags have to be right.
pub fn check_template(t: &str) -> Checked {
    let code = scan::edit_mask(t, false);
    let places = Places::new(t);
    let (_, mut references) = links(t, &code, &scan::mask(t), &places, false);
    let all = templates::every(t);
    references.extend(all.iter().filter_map(|s| template_reference(s, &places)));
    let mut errors = templatepage::lonely(t);
    errors.extend(tags(t, &code));
    errors.extend(templatepage::always_true(t).into_iter().map(|(at, long, good)| {
        (
            at,
            long,
            format!("This condition always holds, also when the parameter is missing. This does work: {good}"),
        )
    }));
    errors.sort_by_key(|e| e.0);
    Checked {
        errors: places.remarks(errors),
        references,
        template: true,
        ..Default::default()
    }
}

/// Sort keys, links with more than one |, and external links without an end.
fn links_and_keys(t: &str, code: &[bool]) -> Vec<Found> {
    let mut errors = vec![];
    for g in SORT.find_iter(t).filter(|g| !code[g.start()]).skip(1) {
        errors.push((
            g.start(),
            g.len(),
            "The sort key is given more than once.".into(),
        ));
    }
    for g in PIPES.find_iter(t).filter(|g| !code[g.start()]) {
        errors.push((g.start(), g.len(), "This link has more than one |.".into()));
    }
    for c in EXTERNAL.captures_iter(t) {
        let g = c.get(1).unwrap();
        if !code[g.start()] {
            errors.push((
                g.start(),
                g.len(),
                "This external link has no ] at the end.".into(),
            ));
        }
    }
    errors
}

/// Headings with a mistake in their level.
fn headings(t: &str, code: &[bool], aside: &[bool]) -> Vec<Found> {
    let mut errors = vec![];
    let mut last = 1;
    for c in HEADING.captures_iter(t) {
        let g = c.get(0).unwrap();
        // A line of only = signs, or a parameter of a template.
        if aside[g.start()] || code[g.start()] || c[2].is_empty() {
            continue;
        }
        let (a, z) = (c[1].len(), c[3].len());
        if a != z {
            errors.push((
                g.start(),
                g.as_str().trim_end().len(),
                "This heading does not have the same number of = on both sides.".into(),
            ));
        } else if a == 1 {
            errors.push((
                g.start(),
                g.as_str().trim_end().len(),
                "A heading with one = is only for the title of the page.".into(),
            ));
        } else if a > last + 1 {
            errors.push((
                g.start(),
                g.as_str().trim_end().len(),
                "This heading skips a level.".into(),
            ));
        }
        last = a.max(2).min(z.max(2));
    }
    errors
}

/// ISBNs of which the check digit is wrong.
fn numbers(t: &str, code: &[bool]) -> Vec<Found> {
    let mut errors = vec![];
    for c in ISBN.captures_iter(t) {
        let g = c.get(1).unwrap();
        // "ISBN 90-274-1234-5 1999": a year can follow.
        let first = g.as_str().match_indices([' ', '-']);
        let valid =
            valid_isbn(g.as_str()) || first.clone().any(|(i, _)| valid_isbn(&g.as_str()[..i]));
        if !code[g.start()] && !valid {
            errors.push((
                g.start(),
                g.len(),
                format!(
                    "ISBN {} is not correct: the check digit or the length is wrong.",
                    g.as_str()
                ),
            ));
        }
    }
    errors
}

/// Parameters that a template has twice.
fn parameters(t: &str, all: &[templates::Template]) -> Vec<Found> {
    let mut errors = vec![];
    for s in all {
        let mut later = HashSet::new();
        for p in s.params.iter().rev() {
            // Only the last one counts; an earlier one without a value does no harm.
            if !later.insert(&p.name) && p.after_is.is_some_and(|a| !t[a..p.end].trim().is_empty())
            {
                errors.push((p.begin, t[p.begin..p.end].trim_end().len(), format!("Template {} has the parameter \"{}\" more than once; only the last one counts.", s.name, p.name)));
            }
        }
    }
    errors
}

/// The links in the text: which target was linked before, and where they all lead to.
fn links(
    t: &str,
    code: &[bool],
    aside: &[bool],
    places: &Places,
    exact: bool,
) -> (Vec<Remark>, Vec<Reference>) {
    let (mut again, mut references) = (vec![], vec![]);
    let mut earlier: HashSet<String> = HashSet::new();
    for c in OPENING.captures_iter(t) {
        let (g, title) = (c.get(0).unwrap(), c[1].trim());
        if code[g.start()] || title.is_empty() || title.starts_with('/') {
            continue;
        }
        let title = if exact {
            title.replace('_', " ")
        } else {
            first_upper(title)
        };
        let link = HERE.captures(&t[g.start()..]);
        let whole = link.as_ref().map_or(g.len(), |l| l.get(0).unwrap().len());
        let label = link
            .as_ref()
            .filter(|_| !aside[g.start()] || !title.contains(':'))
            .map(|l| l.get(2).map_or(c[1].trim(), |x| x.as_str()).to_string())
            .unwrap_or_default();
        let (at, long) = places.of(g.start(), whole);
        // A link to a section is another place on that page.
        let section = link.as_ref().is_some_and(|l| {
            l.get(0)
                .unwrap()
                .as_str()
                .split('|')
                .next()
                .unwrap_or("")
                .contains('#')
        });
        if !aside[g.start()]
            && !label.is_empty()
            && !title.contains(':')
            && !section
            && !earlier.insert(title.clone())
        {
            again.push(Remark {
                text: format!("{title} was already linked."),
                at,
                long,
                instead: Some(label.clone()),
            });
        }
        references.push(Reference {
            title,
            label,
            at,
            long,
        });
    }
    (again, references)
}

/// The page of a template. Magic words and parser functions are not templates.
fn template_reference(s: &templates::Template, places: &Places) -> Option<Reference> {
    let magic = s.name.starts_with(['#', ':', '/', '!', '='])
        || s.name.contains([':', '{', '<', '\n'])
        || s.name.chars().all(|c| c.is_uppercase()) && s.name.len() > 4;
    if s.name.is_empty() || magic {
        return None;
    }
    let (at, long) = places.of(s.begin, s.name_end - s.begin);
    Some(Reference {
        title: format!("Template:{}", s.name),
        label: String::new(),
        at,
        long,
    })
}

/// What AutoWikiBrowser calls alerts, as far as it is no mistake in the markup.
fn hints(
    t: &str,
    code: &[bool],
    aside: &[bool],
    all: &[templates::Template],
) -> Vec<(usize, usize, String)> {
    lazy!(NAMED, r"\[\[\s*:?\s*([^:\[\]|\n]+:)[^\[\]\n]*\]\]");
    lazy!(LINKED, r"(?m)^={2,6}[^\n]*\[\[[^\n]*=[ \t]*\r?$");
    lazy!(NOWHERE, r"\[\[[ \t]*\|[^\[\]\n]*\]\]");
    lazy!(
        BARE,
        r"(?i)<ref\b[^<>/]*>\s*(?:\[\s*)?https?://[^\s<\]]+\s*\]?\s*</ref\s*>"
    );
    let mut out = vec![];
    for (re, why) in [
        (&*LINKED, "There is a link in this heading."),
        (&*NOWHERE, "This link has no target."),
        (&*BARE, "This footnote is only an address."),
    ] {
        // A bare address in a footnote is masked as an address; only code and comments count there.
        out.extend(
            re.find_iter(t)
                .filter(|g| !code[g.start()])
                .map(|g| (g.start(), g.as_str().trim_end().len(), why.to_string())),
        );
    }
    out.extend(
        NAMED
            .captures_iter(t)
            .filter(|c| customs::is_user(&c[1]))
            .filter_map(|c| c.get(0))
            .filter(|g| !code[g.start()])
            .map(|g| (g.start(), g.len(), "This link leads to a user page.".into())),
    );
    out.extend(template_hints(t, all));
    out.extend(late_footnote(t, code, all));
    if let Some(g) = HEADING.find(t).filter(|g| {
        g.as_str().starts_with("==") && t[..g.start()].trim().is_empty() && !aside[g.start()]
    }) {
        out.push((
            g.start(),
            g.as_str().trim_end().len(),
            "The text starts with a heading, without an introduction.".into(),
        ));
    }
    if !t.trim().is_empty() && !scan::is_redirect(t)
        && !OPENING.captures_iter(t).any(|c| customs::is_category(&c[1]))
        // The template of a disambiguation page adds the category.
        && !templates::is_disambiguation(t)
        && !customs::categories_by_template(&crate::rules::host())
    {
        out.push((t.len(), 0, "There is no category in the text.".into()));
    }
    out.sort_by_key(|h| h.0);
    out
}

/// Links marked as dead, and dates in a template that can be read in two ways.
fn template_hints(t: &str, all: &[templates::Template]) -> Vec<Found> {
    lazy!(VAGUE, r"^\s*(\d{1,2})[-/](\d{1,2})[-/](\d{4}|\d{2})\s*$");
    let vague = customs::dates_can_be_vague(&crate::rules::host());
    let mut out = vec![];
    for s in all {
        if customs::DEAD_LINK.contains(&s.name.to_lowercase().as_str()) {
            out.push((
                s.begin,
                s.end - s.begin,
                "This link is marked as dead.".into(),
            ));
        }
        for p in &s.params {
            let Some(a) = p.after_is else { continue };
            // 03-04-2020 is another day in another country. With full stops the day always comes first.
            let Some(c) = VAGUE
                .captures(&t[a..p.end])
                .filter(|_| p.name.contains("dat") && vague)
            else {
                continue;
            };
            let n = |k: usize| c[k].parse::<u32>().unwrap_or(99);
            if n(1) <= 12 && n(2) <= 12 && n(1) != n(2) {
                out.push((
                    p.begin,
                    t[p.begin..p.end].trim_end().len(),
                    "This date can be read in two ways.".into(),
                ));
            }
        }
    }
    out
}

/// The first footnote after the list of footnotes: it does not show up in that list.
fn late_footnote(t: &str, code: &[bool], all: &[templates::Template]) -> Option<Found> {
    lazy!(NOTES, r"(?i)<references\b[^>]*>");
    lazy!(END, r"(?i)</references\s*>");
    let list = NOTES
        .find_iter(t)
        .filter(|g| !code[g.start()] && !g.as_str().contains("group"))
        .map(|g| {
            // The list itself can contain the footnotes.
            let inside = !g.as_str().ends_with("/>");
            let end = inside.then(|| END.find_at(t, g.end())).flatten();
            end.map_or(g.end(), |e| e.end())
        })
        .chain(
            all.iter()
                .filter(|s| customs::FOOTNOTE_LIST.contains(&s.name.to_lowercase().as_str()))
                .map(|s| s.end),
        )
        .max();
    if let Some(g) = list.and_then(|from| {
        TAG.captures_iter(t)
            .filter_map(|c| c.get(1).and(c.get(0)))
            .find(|g| g.start() >= from && !code[g.start()])
    }) {
        return Some((
            g.start(),
            g.len(),
            "This footnote stands after the list of footnotes.".into(),
        ));
    }
    None
}

/// `old` is the text as it is on the wiki. A template can contain a footnote with a name; then it was already missing there.
#[tauri::command]
pub fn check_text(
    state: State<AppState>,
    title: String,
    text: String,
    old: String,
    wiki: String,
) -> Checked {
    // A subpage of a template has its documentation, which is ordinary text.
    if customs::is_template(&title) && !templatepage::is_doc(&title) {
        return check_template(&text);
    }
    let other = state.db().settings().and_then(|s| s.for_wiki(&wiki));
    let spaces = other
        .ok()
        .and_then(|s| s.other)
        .map(|a| crate::rules::Spaces::new(&a.cat, &a.file));
    // Files and categories have other names there.
    let _names = crate::rules::Temporary::set(spaces.as_ref(), &wiki);
    let mut c = check_on(&text, wiki.ends_with("wiktionary.org"));
    if c.errors.iter().any(|e| e.text.starts_with(NO_FOOTNOTE)) {
        let before = check(&old).errors;
        c.errors.retain(|e| {
            !e.text.starts_with(NO_FOOTNOTE) || !before.iter().any(|b| b.text == e.text)
        });
    }
    c
}

/// Whether pages exist, and what a disambiguation page offers. Titles of other wikis are left out.
#[tauri::command]
pub async fn check_titles(
    state: State<'_, AppState>,
    wiki: String,
    titles: Vec<String>,
) -> Res<BTreeMap<String, Target>> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let w = Wiki::new(&settings.api_url, &settings.user)?;
    let mut out = w.targets(&titles).await?;
    let mut dp: Vec<String> = out
        .values()
        .map(|t| t.disambiguation.clone())
        .filter(|d| !d.is_empty())
        .collect();
    dp.sort();
    dp.dedup();
    let mut choices: HashMap<String, Vec<Choice>> = HashMap::new();
    for part in dp.chunks(50) {
        for (_, p) in w.pages(part).await? {
            choices.insert(p.title.clone(), disambig::choices(&p.text, &p.title));
        }
    }
    for t in out.values_mut() {
        t.choices = choices.get(&t.disambiguation).cloned().unwrap_or_default();
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// What the wiki shows as it was meant is no mistake.
    #[test]
    fn no_false_alarms() {
        for t in [
            "l'''Amour'' is een film",
            "de ''Mr. Driller Online'''s modus",
            "C., '''Goed werk': de collectie'' (1985)",
            "[http://a.be Site [nl]]",
            "ISBN 90-274-3964-8 1999",
            "{{!}} {{/kop}}",
        ] {
            let c = check(t);
            assert!(
                c.errors.is_empty() && c.references.is_empty(),
                "{t} {:?}",
                c.errors
            );
        }
        for t in ["'''Gent'' is een stad", "a]]", "ISBN 90-274-3964-9 1999"] {
            assert_eq!(check(t).errors.len(), 1, "{t}");
        }
        assert_eq!(check("[[Sjabloon:x]]").references[0].title, "Sjabloon:x");
    }

    /// Text in which nothing is closed may not take a time that grows with its square.
    #[test]
    fn broken_and_long_texts_stay_fast() {
        let since = std::time::Instant::now();
        for (a, b) in [
            ("[[a", ""),
            ("[[", "}}"),
            ("[[File:a|", "]]"),
            ("<b>", "</i>"),
            ("{{cite web|", ""),
            ("a.", ""),
            ("{{a|b=c}} ", ""),
        ] {
            let t = a.repeat(12_000) + &b.repeat(12_000);
            check(&t);
            scan::find(&t, &crate::signals::Local::dutch(&["nu"]), 2026);
            crate::links::locate(&t, "");
            templates::file(&t, "A.jpg", "B.jpg");
            let set = templates::Action {
                template: "a".into(),
                action: "param_set".into(),
                param: "b".into(),
                value: "d".into(),
            };
            assert_eq!(templates::apply(&t, &set), t.replace("b=c", "b=d"));
        }
        assert!(since.elapsed().as_secs() < 40, "{:?}", since.elapsed());
    }

    fn errors(t: &str) -> Vec<(String, String)> {
        let u: Vec<u16> = t.encode_utf16().collect();
        check(t)
            .errors
            .into_iter()
            .map(|r| (String::from_utf16(&u[r.at..r.at + r.long]).unwrap(), r.text))
            .collect()
    }

    #[test]
    fn markup_mistakes_have_a_place() {
        for good in [
            "",
            "é𝄞 [[A|b]] {{x|[[y]]|z={{q}}}} [https://x.be a]\n{|\n| a || {{x|}}\n|}\n",
            "<nowiki>[[ {{</nowiki><!-- ]] -->",
            "== A ==\n=== B ===\n== C ==",
            "a<ref name=\"x\">b</ref> c<ref name=x /> d<ref name='x'>b</ref>",
            "ISBN 978-90-284-2697-9 {{Citeer boek|isbn=0-306-40615-2}}",
            "{{x|a=|a=1}}",
            "[[Bestand:A.jpg|thumb|x [http://a.be y]]]",
            "<ref name=\"a/b\">c</ref><ref name=\"a/b\"/>",
            "{{Tabel\n| a = 1\n|}}",
            "'''''a''' b'' <br /> <span id=x />",
        ] {
            assert_eq!(errors(good), vec![], "{good}");
        }
        let one = |t: &str| {
            let e = errors(t);
            assert_eq!(e.len(), 1, "{t}: {e:?}");
            e.into_iter().next().unwrap()
        };
        assert_eq!(
            one("é𝄞 {{a|[[b}} c"),
            ("[[".into(), "[[ is not closed with ]].".into())
        );
        assert_eq!(one("a]] b").1, "]] has no [[ before it.");
        assert_eq!(one("x\n{| class=a\n| b\n").0, "{|");
        assert_eq!(
            one("𝄞<ref>a <ref>b</ref>"),
            ("<ref>".into(), "This footnote is not closed.".into())
        );
        assert_eq!(one("a</ref>").0, "</ref>");
        assert_eq!(
            one("a<ref name=\"q r\" /> <ref name=\"q r\" />").1,
            "There is no footnote called \"q r\"."
        );
        assert_eq!(
            one("<ref name=a>x</ref><ref name=a>y</ref>").0,
            "<ref name=a>y</ref>"
        );
        assert_eq!(one("== A =\nb").0, "== A =");
        assert_eq!(one("== A ==\n==== B ====").1, "This heading skips a level.");
        assert_eq!(one("zie [https://x.be hier\nb").0, "[https://x.be hier");
        assert_eq!(one("ISBN 978-90-284-2697-8").0, "978-90-284-2697-8");
        assert_eq!(one("{{x|a=1|b=2|a=3}}").0, "a=1");
        assert_eq!(
            one("'''a b\n''c'' d'''e'''"),
            ("'''".into(), "Bold text is not closed on this line.".into())
        );
        assert_eq!(one("a ''b").0, "''");
        assert_eq!(one("a <small>b").1, "<small> is not closed with </small>.");
        assert_eq!(one("a b</div>").1, "</div> has no <div> before it.");
        assert_eq!(
            one("{{DEFAULTSORT:a}} {{DEFAULTSORT:b}}").0,
            "{{DEFAULTSORT:"
        );
        assert_eq!(one("[[a|b|c]]").0, "[[a|b|c]]");
    }

    #[test]
    fn worth_a_look() {
        let hints = |t: &str| {
            check(t)
                .hints
                .into_iter()
                .map(|h| h.text)
                .collect::<Vec<_>>()
        };
        assert!(hints(
            "'''A''' is [[b]].<ref>[http://a.be B]</ref>\n\n== C ==\n{{Appendix}}\n[[Categorie:X]]"
        )
        .is_empty());
        for t in [
            "A.<ref name=\"b\" />\n<references>\n<ref name=\"b\">C D</ref>\n</references>\n[[Catégorie:X]]",
            "A ist:\n* [[B]]\n{{Begriffsklärung}}",
        ] {
            assert_eq!(hints(t), Vec::<String>::new());
        }
        assert_eq!(hints("== [[A]] ==\n[[|b]] [[Gebruiker:X|x]]<ref>http://a.be/c</ref> {{Dode link}} {{Citeer web|datum=03-04-2020|bezochtdatum=13-04-2020}}\n<references />\nx<ref>y</ref>"), [
            "There is a link in this heading.", "The text starts with a heading, without an introduction.", "This link has no target.", "This link leads to a user page.", "This footnote is only an address.",
            "This link is marked as dead.", "This date can be read in two ways.", "This footnote stands after the list of footnotes.", "There is no category in the text."]);
    }

    #[test]
    fn links_and_what_they_refer_to() {
        let c = check("é [[gent|stad]] en [[Gent]] en [[Gent#Haven|haven]] {{Info|p=[[Gent]]}}<ref>[[Gent]]</ref> [[Bestand:A b.jpg|x [[Brugge]]]] [[:Categorie:X]] {{DEFAULTSORT:a}} {{PAGENAME}} [[Categorie:Y|z]]");
        assert_eq!(check_on("[[gent]] en [[Gent]]", true).again.len(), 0);
        assert_eq!(c.again.len(), 1);
        assert_eq!(
            (c.again[0].at, c.again[0].instead.as_deref()),
            (19, Some("Gent"))
        );
        assert_eq!(
            c.references
                .iter()
                .map(|r| r.title.as_str())
                .collect::<Vec<_>>(),
            [
                "Gent",
                "Gent",
                "Gent",
                "Gent",
                "Gent",
                "Bestand:A b.jpg",
                "Brugge",
                "Categorie:X",
                "Categorie:Y",
                "Template:Info"
            ]
        );
        assert_eq!(
            (
                c.references[0].label.as_str(),
                c.references[0].at,
                c.references[0].long
            ),
            ("stad", 2, 13)
        );
    }
}
