//! Reads and changes templates and files without letting regular expressions guess at brackets.
use crate::scan;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    /// From right after the | to the next | or }}.
    pub begin: usize,
    pub end: usize,
    pub name: String,
    /// Start of the value; None for an unnamed parameter.
    pub after_is: Option<usize>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Template {
    pub begin: usize,
    pub end: usize,
    pub name_end: usize,
    pub name: String,
    pub params: Vec<Param>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Action {
    /// Other names of the same template can follow, with | between them.
    pub template: String,
    /// add, rename, remove, subst, param_rename, param_set, param_fill or param_dropped
    pub action: String,
    pub param: String,
    pub value: String,
}

pub fn name_from(s: &str) -> String {
    let s = s.replace('_', " ");
    let s = s.trim();
    let low = s.to_lowercase();
    let s = ["sjabloon:", "template:"]
        .iter()
        .find(|p| low.starts_with(**p))
        .map_or(s, |p| s[p.len()..].trim());
    let mut c = s.chars();
    c.next()
        .map_or(String::new(), |e| e.to_uppercase().chain(c).collect())
}

/// All templates, also nested ones, in order of their start.
pub fn every(t: &str) -> Vec<Template> {
    let m = scan::edit_mask(t, false);
    let b = t.as_bytes();
    let (mut batch, mut out, mut i) = (vec![], vec![], 0);
    while i + 1 < b.len() {
        if m[i] {
            i += 1;
        } else if &b[i..i + 2] == b"{{" {
            batch.push(i);
            i += 2;
        } else if &b[i..i + 2] == b"}}" {
            if let Some(s) = batch.pop() {
                out.push(parse(t, &m, s, i + 2));
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    out.sort_by_key(|s: &Template| s.begin);
    out
}

/// What `m` marks is code or a comment: a | in it separates nothing.
fn parse(t: &str, m: &[bool], begin: usize, end: usize) -> Template {
    let b = t.as_bytes();
    let (mut deep, mut i, slot) = (0i32, begin + 2, end - 2);
    let mut dashes = vec![];
    while i < slot {
        if m[i] {
            i += 1;
            continue;
        }
        match (b[i], b.get(i + 1)) {
            (b'{', Some(b'{')) | (b'[', Some(b'[')) => {
                deep += 1;
                i += 2
            }
            (b'}', Some(b'}')) | (b']', Some(b']')) => {
                deep -= 1;
                i += 2
            }
            (b'|', _) => {
                if deep <= 0 {
                    dashes.push(i)
                }
                i += 1
            }
            _ => i += 1,
        }
    }
    let name_end = dashes.first().copied().unwrap_or(slot);
    let mut nr = 0;
    let params = dashes
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let (p, e) = (s + 1, dashes.get(k + 1).copied().unwrap_or(slot));
            let is = t[p..e]
                .find('=')
                .filter(|x| !t[p..p + x].contains(['{', '[', '<']));
            let name = is.map_or_else(
                || {
                    nr += 1;
                    nr.to_string()
                },
                |x| t[p..p + x].trim().to_string(),
            );
            Param {
                begin: p,
                end: e,
                name,
                after_is: is.map(|x| p + x + 1),
            }
        })
        .collect();
    // No page has a name this long. Without a limit, {{{{…}}}} nested thousands deep would fill the memory.
    let name = &t[begin + 2..name_end];
    let name = name
        .char_indices()
        .nth(1000)
        .map_or(name, |(i, _)| &name[..i]);
    let without: String = name
        .char_indices()
        .filter(|(i, _)| !m[begin + 2 + i])
        .map(|x| x.1)
        .collect();
    Template {
        begin,
        end,
        name_end,
        name: name_from(&without),
        params,
    }
}

/// Writes `name = value` in templates with one parameter per line, and leaves the space in `name = ` without a value.
/// Around named parameters, MediaWiki ignores spaces. = signs that are lined up with spaces stay lined up.
pub fn even_spaces(t: &str) -> String {
    spaces_in(t, false)
}
/// The same, but a column of = signs that stands too far to the right moves to just behind the longest name.
pub fn tight_columns(t: &str) -> String {
    spaces_in(t, true)
}
fn spaces_in(t: &str, tight: bool) -> String {
    let mask = scan::edit_mask(t, false);
    let mut edits: Vec<Edit> = vec![];
    for template in every(t) {
        if keeps_its_spaces(t, &template) {
            continue;
        }
        let (mut own_line, mut in_a_line) = (vec![], vec![]);
        for param in &template.params {
            let Some(row) = row_of(t, &mask, &template, param) else {
                continue;
            };
            edits.extend(spaces_at_line_end(t, &mask, &row, param.end));
            if row.column > 0 {
                own_line.push(row);
            } else {
                in_a_line.push(row);
            }
        }
        if own_line.is_empty() {
            continue;
        }
        let layout = Layout::of(t, &own_line, tight);
        for row in &own_line {
            if !layout.same_indent {
                edits.push((row.begin, row.name_begin, " ".into()));
            }
            let spaces = " ".repeat(layout.spaces_before_is(t, row));
            edits.push((row.name_end, row.after_is - 1, spaces));
            edits.extend(one_space_before_value(row));
        }
        for row in &in_a_line {
            edits.push((row.name_end, row.after_is - 1, " ".into()));
            edits.extend(one_space_before_value(row));
        }
    }
    // From back to front, so that the places in front stay right.
    edits.sort();
    let mut out = t.to_string();
    for (begin, end, new) in edits.into_iter().rev() {
        out.replace_range(begin..end, &new);
    }
    out
}

/// A replacement in a text: from, to, and what comes there.
type Edit = (usize, usize, String);

/// Where the parts of `| name = value` are in the text.
struct Row {
    /// Right after the |.
    begin: usize,
    name_begin: usize,
    name_end: usize,
    /// Right after the =.
    after_is: usize,
    /// Where the value begins. None if there is no value, or if it starts on the next line.
    value: Option<usize>,
    /// How many characters the line has up to and including the =. 0 if the parameter has no line of its own.
    column: usize,
}

/// In {{#if:}} an = is ordinary text, and {{{name|}}} is not a template.
/// The German Wikipedia writes {{Personendaten}} without spaces.
fn keeps_its_spaces(t: &str, template: &Template) -> bool {
    template.name.contains(['#', ':', '{'])
        || t[..template.begin].ends_with('{')
        || template.name.eq_ignore_ascii_case("personendaten")
}

/// None for a parameter that has to stay as it is: without a name, in a comment, or with a name over several lines.
fn row_of(t: &str, mask: &[bool], template: &Template, param: &Param) -> Option<Row> {
    let after_is = param.after_is?;
    let bar = param.begin - 1;
    let name = &t[param.begin..after_is - 1];
    if mask[bar] || name.trim().is_empty() || name.contains('\n') {
        return None;
    }
    let raw = &t[after_is..param.end];
    let gap = blanks(raw);
    let has_value = !raw[gap..].is_empty() && !raw[gap..].starts_with(['\n', '\r']);
    let before = t[..bar].trim_end_matches(|c: char| c != '\n' && c.is_whitespace());
    let line = before.len();
    let own_line = line > template.begin && before.ends_with('\n');
    Some(Row {
        begin: param.begin,
        name_begin: param.begin + blanks(name),
        name_end: param.begin + name.trim_end_matches([' ', '\t']).len(),
        after_is,
        value: has_value.then_some(after_is + gap),
        column: if own_line {
            chars(t, line, after_is)
        } else {
            0
        },
    })
}

/// How many bytes of spaces and tabs a text starts with.
fn blanks(s: &str) -> usize {
    s.len() - s.trim_start_matches([' ', '\t']).len()
}

fn chars(t: &str, begin: usize, end: usize) -> usize {
    t[begin..end].chars().count()
}

/// Removes the spaces at the end of the line, but not those inside a comment.
fn spaces_at_line_end(t: &str, mask: &[bool], row: &Row, end: usize) -> Option<Edit> {
    row.value?;
    let raw = &t[row.after_is..end];
    let text_end = raw.trim_end().len();
    let rest = &raw[text_end..];
    let begin = row.after_is + text_end;
    (!mask[end] && rest.contains('\n')).then(|| (begin, begin + blanks(rest), String::new()))
}

fn one_space_before_value(row: &Row) -> Option<Edit> {
    row.value.map(|value| (row.after_is, value, " ".into()))
}

/// How the parameters with a line of their own are laid out in one template.
struct Layout {
    /// Every name has the same white space in front of it. If not, each gets one space.
    same_indent: bool,
    /// The = signs stand below each other, and have to stay that way.
    lined_up: bool,
    /// How many characters come in front of the = signs then.
    width: usize,
}

impl Layout {
    fn of(t: &str, rows: &[Row], tight: bool) -> Self {
        let indents: BTreeSet<&str> = rows.iter().map(|r| &t[r.begin..r.name_begin]).collect();
        let same_indent = indents.len() < 2;
        // Most = signs stand below each other, with different numbers of spaces in front: then the others join them.
        let mut columns: Vec<usize> = rows.iter().map(|r| r.column).collect();
        columns.sort();
        let column = columns.get(columns.len() / 2).copied().unwrap_or(0);
        let inside: Vec<&Row> = rows.iter().filter(|r| r.column == column).collect();
        let gaps: BTreeSet<usize> = inside.iter().map(|r| r.after_is - 1 - r.name_end).collect();
        let width_of = |r: &&Row| {
            let name = if tight {
                chars(t, r.name_begin, r.name_end) + 1
            } else {
                chars(t, r.name_begin, r.after_is - 1)
            };
            name_column(t, r, same_indent) + name
        };
        Layout {
            same_indent,
            lined_up: inside.len() * 3 > rows.len() * 2 && gaps.len() > 1,
            width: inside.iter().map(width_of).max().unwrap_or(0),
        }
    }

    fn spaces_before_is(&self, t: &str, row: &Row) -> usize {
        if !self.lined_up {
            return 1;
        }
        let name_ends =
            name_column(t, row, self.same_indent) + chars(t, row.name_begin, row.name_end);
        // A name that is too long for the column stands out, with one space.
        self.width.saturating_sub(name_ends).max(1)
    }
}

/// Where the name begins on its line, once the white space in front of it is even. The | can be indented too.
fn name_column(t: &str, row: &Row, same_indent: bool) -> usize {
    let indent = if same_indent {
        chars(t, row.begin, row.name_begin)
    } else {
        1
    };
    row.column.saturating_sub(chars(t, row.begin, row.after_is)) + indent
}

/// A disambiguation page: {{dp}} or one of its redirects, or the usual template on another large wiki.
pub fn is_disambiguation(t: &str) -> bool {
    every(t).iter().any(|s| {
        [
            "Dp",
            "DP",
            "Disambig",
            "Disambiguation",
            "Hndis",
            "Begriffsklärung",
            "Homonymie",
            "Personnes homonymes",
            "Patronymie",
            "Desambiguación",
            "Disambigua",
            "Desambiguação",
            "Ujednoznacznienie",
            "Неоднозначность",
            "Förgrening",
            "Disambiguasi",
            "توضيح",
            "Aimai",
            "曖昧さ回避",
            "人名の曖昧さ回避",
            "消歧义",
            "消歧義",
        ]
        .contains(&s.name.as_str())
    })
}
pub fn with_name(t: &str, name: &str) -> Vec<Template> {
    let n: Vec<String> = name.split('|').map(name_from).collect();
    every(t)
        .into_iter()
        .filter(|s| !s.name.is_empty() && n.contains(&s.name))
        .collect()
}

/// New value that keeps the whitespace around it.
fn value(raw: &str, w: &str) -> String {
    let heading = if raw.starts_with(' ') { " " } else { "" };
    let plain = raw.trim_end();
    let tail = if plain.is_empty() {
        raw.find('\n').map_or("", |i| &raw[i..])
    } else {
        &raw[plain.len()..]
    };
    format!("{heading}{w}{tail}")
}

/// Whether the text before `r` keeps the same templates when `new` takes the place of `r`. When in doubt: no.
/// `whole` is for a complete template, in which the brackets are balanced.
fn quiet(t: &str, r: &std::ops::Range<usize>, new: &str, whole: bool) -> bool {
    let marks = |s: &str| s.contains(['{', '}', '<', '>']);
    let (left, right) = (&t[..r.start], &t[r.end..]);
    // Not in the middle of a tag, and what comes together may not form a bracket or the end of a comment.
    let joined = if new.is_empty() { left } else { new }.ends_with(['{', '}', '-'])
        && right.starts_with(['{', '}', '-', '>']);
    !marks(new)
        && (whole || !marks(&t[r.clone()]))
        && !joined
        && !left.rfind('<').is_some_and(|i| !left[i..].contains('>'))
}

/// Fills in %%param:name%% with the value of another parameter of this template, and %%param:name:regex%% with the first
/// group of that pattern, or all it found. None if there is nothing to fill in.
fn from_others(t: &str, s: &Template, w: &str) -> Option<String> {
    static OTHER: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"%%param:([^:%\n]+)(?::(.+?))?%%").unwrap());
    let mut whole = true;
    let out = OTHER.replace_all(w, |c: &regex::Captures| {
        let raw = s
            .params
            .iter()
            .rev()
            .find(|p| p.name == c[1].trim())
            .map_or("", |p| t[p.after_is.unwrap_or(p.begin)..p.end].trim());
        let found = match c.get(2) {
            None => Some(raw.to_string()),
            Some(r) => fancy_regex::Regex::new(r.as_str())
                .ok()
                .and_then(|r| r.captures(raw).ok().flatten())
                .and_then(|m| m.get(1).or(m.get(0)).map(|x| x.as_str().trim().to_string())),
        };
        found.filter(|x| !x.is_empty()).unwrap_or_else(|| {
            whole = false;
            String::new()
        })
    });
    let out = out.into_owned();
    whole.then_some(out)
}

/// A new value for `p`. In a parameter without a name, an = would make what is before it the name.
fn fitting(p: &Param, w: &str) -> String {
    if p.after_is.is_some() {
        return w.into();
    }
    let (mut deep, mut out) = (0i32, String::new());
    for (i, c) in w.char_indices() {
        match c {
            '{' | '[' | '<' => deep += 1,
            '}' | ']' | '>' => deep -= 1,
            _ => {}
        }
        // {{=}} itself stays as it is.
        if c == '=' && deep <= 0 && !w[..i].ends_with("{{") {
            out.push_str("{{=}}");
        } else {
            out.push(c);
        }
    }
    out
}

/// Gives a parameter of the template with which `t` begins a value. Templates inside it stay as they are.
pub fn set_in_first(t: &str, param: &str, value: &str) -> String {
    let Some(first) = every(t).into_iter().next() else {
        return t.into();
    };
    let action = Action {
        template: first.name,
        action: "param_set".into(),
        param: param.into(),
        value: value.into(),
    };
    apply_once(t, &action, false, true)
}

pub fn apply(t: &str, a: &Action) -> String {
    let mut out = t.to_string();
    // Without the last one of a parameter that is there twice, the wiki would use the other one.
    for _ in 0..if a.action == "param_dropped" { 9 } else { 0 } {
        let next = apply_once(&out, a, true, false);
        if next == out {
            break;
        }
        out = next;
    }
    apply_once(&out, a, false, false)
}
/// With `twice` only in templates that have the parameter more than once, with `first` only in the first template.
fn apply_once(t: &str, a: &Action, twice: bool, first: bool) -> String {
    let mut out = t.to_string();
    if a.template.trim().is_empty() {
        return out;
    }
    let mut templates = with_reach(t, &a.template);
    let mut parse_again = false;
    let many = templates.len().min(if first { 1 } else { usize::MAX });
    for k in (0..many).rev() {
        // From back to front, so usually a step does not shift what is still to come.
        if std::mem::take(&mut parse_again) {
            templates = with_reach(&out, &a.template);
        }
        let Some((template, _)) = templates.get(k) else {
            continue;
        };
        // Of a parameter that is there twice, the wiki uses the last one.
        let mut same_name = template.params.iter().filter(|p| p.name == a.param.trim());
        let param = same_name.next_back();
        if twice && same_name.next().is_none() {
            continue;
        }
        let Some(new_value) = from_others(&out, template, a.value.trim()) else {
            continue;
        };
        if let Some((range, new)) = edit_for(&out, a, template, param, &new_value) {
            let whole = a.action == "remove";
            let overlaps = k > 0 && templates[k - 1].1 > range.start;
            parse_again = k > 0 && (overlaps || !quiet(&out, &range, &new, whole));
            out.replace_range(range, &new);
        }
    }
    out
}

/// The templates with this name, each with how far it and those before it reach.
fn with_reach(t: &str, name: &str) -> Vec<(Template, usize)> {
    let mut far = 0;
    with_name(t, name)
        .into_iter()
        .map(|template| {
            far = template.end.max(far);
            (template, far)
        })
        .collect()
}

/// What one action changes in one template: where, and what comes there. None if there is nothing to do.
fn edit_for(
    t: &str,
    a: &Action,
    template: &Template,
    param: Option<&Param>,
    new_value: &str,
) -> Option<(Range<usize>, String)> {
    let name = template.begin + 2..template.name_end;
    match a.action.as_str() {
        "rename" if !new_value.is_empty() => {
            let old = &t[name.clone()];
            let space = &old[old.trim_end().len()..];
            Some((name, format!("{new_value}{space}")))
        }
        "subst" => {
            let low = t[name.clone()].trim_start().to_lowercase();
            let already = low.starts_with("subst:") || low.starts_with("safesubst:");
            (!already).then(|| (name.start..name.start, "subst:".into()))
        }
        "remove" => {
            // A template with a line of its own takes that line along.
            let own_line = (template.begin == 0 || t[..template.begin].ends_with('\n'))
                && t[template.end..].starts_with('\n');
            let end = template.end + usize::from(own_line);
            Some((template.begin..end, String::new()))
        }
        "param_rename" if !new_value.is_empty() => {
            // If the new name already exists, renaming would hide data.
            if template.params.iter().any(|p| p.name == new_value) {
                return None;
            }
            let param = param?;
            let old = &t[param.begin..param.after_is? - 1];
            let begin = param.begin + old.len() - old.trim_start().len();
            let end = param.begin + old.trim_end().len();
            Some((begin..end, new_value.into()))
        }
        "param_dropped" => param.map(|p| without_param(t, template, p)),
        "param_set" | "param_fill" if !a.param.trim().is_empty() => {
            let Some(param) = param else {
                return Some(added_param(t, template, a.param.trim(), new_value));
            };
            let begin = param.after_is.unwrap_or(param.begin);
            let old = &t[begin..param.end];
            (a.action == "param_set" || old.trim().is_empty())
                .then(|| (begin..param.end, value(old, &fitting(param, new_value))))
        }
        _ => None,
    }
}

fn without_param(t: &str, template: &Template, param: &Param) -> (Range<usize>, String) {
    let bar = param.begin - 1;
    // With the last parameter, the line break before }} stays.
    let last = param.end == template.end - 2;
    let keep_line = last && t[param.begin..param.end].ends_with('\n') && !t[..bar].ends_with('\n');
    let rest = if keep_line { "\n" } else { "" };
    (bar..param.end, rest.into())
}

/// Adds a parameter at the end, on a line of its own if the template has several lines.
fn added_param(t: &str, template: &Template, name: &str, value: &str) -> (Range<usize>, String) {
    let closing = template.end - 2;
    let inside = &t[template.begin..closing];
    let new = if inside.contains('\n') {
        format!("\n| {name} = {value}\n")
    } else {
        format!(" |{name}={value}")
    };
    (template.begin + inside.trim_end().len()..closing, new)
}

/// Around the templates of WikiProjects on a talk page.
const SHELLS: &str = "WikiProject banner shell|WikiProjectBannerShell|WikiProject Banner Shell|WikiProjectBanners|WikiProject Banners|WikiProject shell|WPBS|WPB|WPBannerShell|Banner shell";

/// {{WikiProject banner shell}} or one of its other names.
pub fn is_shell(s: &Template) -> bool {
    SHELLS.split('|').any(|n| name_from(n) == s.name)
}

/// Puts a template on the page, or fills in the parameters that it does not have yet. `value` are the parameters: "class=stub|importance=low".
/// On a talk page it goes in the shell for WikiProjects, or else below the templates at the top.
pub fn add(t: &str, a: &Action, talk: bool) -> String {
    let name = a.template.split('|').next().unwrap_or("").trim();
    if name.is_empty() {
        return t.into();
    }
    let value = a.value.trim().trim_matches('|').trim();
    let new = if value.is_empty() {
        format!("{{{{{name}}}}}")
    } else {
        format!("{{{{{name}|{value}}}}}")
    };
    if !with_name(t, &a.template).is_empty() {
        let mut out = t.to_string();
        let given = every(&new).into_iter().next();
        for p in given.iter().flat_map(|s| &s.params) {
            let Some(at) = p.after_is else { continue };
            let one = Action {
                action: "param_fill".into(),
                param: p.name.clone(),
                value: new[at..p.end].trim().into(),
                ..a.clone()
            };
            // An empty value adds nothing.
            if !one.value.is_empty() {
                out = apply(&out, &one);
            }
        }
        return out;
    }
    let shell = with_name(t, SHELLS).into_iter().next().filter(|_| talk);
    if let Some(s) = shell {
        let within = s.params.iter().rev().find(|p| p.name == "1");
        let (at, new) = match within {
            Some(p) => {
                let from = p.after_is.unwrap_or(p.begin);
                (from + t[from..p.end].trim_end().len(), format!("\n{new}"))
            }
            None => (
                s.begin + t[s.begin..s.end - 2].trim_end().len(),
                format!("|1=\n{new}"),
            ),
        };
        let line = if t[at..].starts_with("}}") { "\n" } else { "" };
        return format!("{}{new}{line}{}", &t[..at], &t[at..]);
    }
    let mut at = 0;
    if talk {
        for s in every(t) {
            if s.begin >= at && t[at..s.begin].trim().is_empty() {
                at = s.end;
            }
        }
    }
    let (front, rest) = (t[..at].trim_end(), t[at..].trim_start_matches(['\n', '\r']));
    format!(
        "{front}{}{new}{}{rest}",
        if front.is_empty() { "" } else { "\n" },
        if rest.is_empty() {
            ""
        } else if talk {
            "\n\n"
        } else {
            "\n"
        }
    )
}

fn equal_file(a: &str, b: &str) -> bool {
    let n = |s: &str| {
        let l = s.trim().to_lowercase();
        let s = ["bestand:", "file:", "afbeelding:", "image:"]
            .iter()
            .find(|p| l.starts_with(**p))
            .map_or(s.trim(), |p| s.trim()[p.len()..].trim());
        name_from(&s.split_whitespace().collect::<Vec<_>>().join(" "))
    };
    n(a) == n(b)
}
fn plain_name(s: &str) -> String {
    let s = s.trim();
    let l = s.to_lowercase();
    ["bestand:", "file:", "afbeelding:", "image:"]
        .iter()
        .find(|p| l.starts_with(**p))
        .map_or(s, |p| s[p.len()..].trim())
        .to_string()
}

/// Where the link that begins at `s` ends; it can hold other links.
fn link_end(t: &str, s: usize) -> Option<usize> {
    let (b, mut deep, mut i) = (t.as_bytes(), 0, s);
    loop {
        if i + 1 >= b.len() {
            break None;
        }
        match &b[i..i + 2] {
            b"[[" => {
                deep += 1;
                i += 2
            }
            b"]]" => {
                deep -= 1;
                i += 2;
                if deep == 0 {
                    break Some(i);
                }
            }
            _ => i += 1,
        }
    }
}
/// [[Bestand:...]]. An empty `updated` removes the link, or with `aside` puts it in a comment.
fn file_links(t: &str, old: &str, updated: &str, aside: bool) -> String {
    let mut out = t.to_string();
    let mut from = out.len();
    let odd = old.contains('[');
    while let Some(s) = out[..from].rfind("[[") {
        from = s;
        let rest = &out[s + 2..];
        // At the next [ it cannot become the name any more, so no need to search the whole text for an end.
        let Some(n) = rest.find(|c| matches!(c, '|' | ']' | '\n') || (c == '[' && !odd)) else {
            continue;
        };
        let heading = &rest[..n];
        if rest[n..].starts_with('[')
            || !heading.contains(':')
            || plain_name(heading) == heading.trim()
            || !equal_file(heading, old)
        {
            continue;
        }
        // Last, because this goes through the whole text.
        if scan::edit_mask(&out, false)[s] {
            continue;
        }
        if !updated.is_empty() {
            let r = heading.split_once(':').unwrap().0.to_string();
            out.replace_range(s + 2..s + 2 + n, &format!("{r}:{updated}"));
            continue;
        }
        if let Some(e) = link_end(&out, s) {
            if aside {
                // A comment in the description would end this one too early.
                let hidden = format!(
                    "<!-- {} -->",
                    out[s..e].replace("<!--", "").replace("-->", "")
                );
                out.replace_range(s..e, &hidden);
                continue;
            }
            let only = (s == 0 || out[..s].ends_with('\n')) && out[e..].starts_with('\n');
            out.replace_range(s..e + only as usize, "");
        }
    }
    out
}
/// Lines in <gallery>.
fn file_gallery(out: String, old: &str, updated: &str, aside: bool) -> String {
    let low = out.to_ascii_lowercase();
    if !low.contains("<gallery") {
        return out;
    }
    let (mut r, mut in_g) = (String::new(), false);
    for rule in out.split_inclusive('\n') {
        let l = rule.to_ascii_lowercase();
        if in_g && !l.contains("</gallery") {
            let name = rule.trim_end_matches('\n').split('|').next().unwrap_or("");
            if equal_file(name, old) {
                if aside {
                    r.push_str(&format!(
                        "<!-- {} -->{}",
                        rule.trim_end_matches('\n'),
                        if rule.ends_with('\n') { "\n" } else { "" }
                    ));
                }
                if !updated.is_empty() {
                    let space = name
                        .split_once(':')
                        .map_or(String::new(), |x| format!("{}:", x.0));
                    r.push_str(&format!("{space}{updated}{}", &rule[name.len()..]));
                }
                continue;
            }
        }
        if l.contains("<gallery") {
            in_g = true
        }
        if l.contains("</gallery") {
            in_g = false
        }
        r.push_str(rule);
    }
    r
}
/// Parameters that consist of only the file name.
fn file_parameters(mut out: String, old: &str, updated: &str) -> String {
    let mut spots: Vec<(usize, usize)> = every(&out)
        .iter()
        .flat_map(|s| s.params.iter())
        .map(|p| (p.after_is.unwrap_or(p.begin), p.end))
        .filter(|(b, e)| equal_file(&out[*b..*e], old))
        .collect();
    spots.sort();
    for (b, e) in spots.into_iter().rev() {
        let raw = out[b..e].to_string();
        let space = raw
            .trim()
            .split_once(':')
            .filter(|_| plain_name(&raw) != raw.trim())
            .map_or(String::new(), |x| format!("{}:", x.0));
        out.replace_range(
            b..e,
            &value(
                &raw,
                &if updated.is_empty() {
                    String::new()
                } else {
                    format!("{space}{updated}")
                },
            ),
        );
    }
    out
}

/// Replaces a file in images, galleries and template parameters; an empty `updated` removes it.
pub fn file(t: &str, old: &str, updated: &str) -> String {
    let aside = updated.trim() == "<!--";
    let (old, updated) = (
        plain_name(old),
        if aside {
            String::new()
        } else {
            plain_name(updated)
        },
    );
    if old.is_empty() {
        return t.into();
    }
    let out = file_links(t, &old, &updated, aside);
    let out = file_gallery(out, &old, &updated, aside);
    file_parameters(out, &old, &updated)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn a(action: &str, param: &str, value: &str) -> Action {
        Action {
            template: "sjabloon:infobox_X".into(),
            action: action.into(),
            param: param.into(),
            value: value.into(),
        }
    }
    const T: &str = "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| oud = 1\n}}\ntekst {{infobox X|1}} <nowiki>{{Infobox X}}</nowiki>";

    #[test]
    fn a_comment_separates_nothing() {
        let t = "{{Infobox<!-- x|y -->|a=1<!-- |b=2 }} -->|c=<nowiki>|</nowiki>}}";
        let s = &every(t)[0];
        assert_eq!((s.name.as_str(), s.end), ("Infobox", t.len()));
        let names: Vec<_> = s.params.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["a", "c"]);
    }
    #[test]
    fn a_column_moves_to_the_longest_name() {
        let old = "{{Infobox bedrijf\n| bedrijfsnaam             = Instituut (VIM)\n| bedrijfslogo             = A b.jpg\n| locatie                  = [[Park]], [[Diepenbeek]]\n| leeg                     = \n}}";
        let new = "{{Infobox bedrijf\n| bedrijfsnaam = Instituut (VIM)\n| bedrijfslogo = A b.jpg\n| locatie      = [[Park]], [[Diepenbeek]]\n| leeg         = \n}}";
        assert_eq!(even_spaces(old), old);
        assert_eq!(tight_columns(old), new);
        assert_eq!(tight_columns(new), new);
        // Without a column there is one space, and no column is made.
        let plain = "{{A\n| a = 1\n| lang = 2\n| b = 3\n}}";
        assert_eq!(tight_columns(plain), plain);
        // All names equally long, and lines that are indented differently.
        assert_eq!(
            tight_columns("{{A\n| ab    = 1\n| cd    = 2\n}}"),
            "{{A\n| ab = 1\n| cd = 2\n}}"
        );
        assert_eq!(
            tight_columns("{{A\n |a      = 1\n  |lang  = 2\n |bc     = 3\n |d      = 4\n}}"),
            "{{A\n |a     = 1\n  |lang = 2\n |bc    = 3\n |d     = 4\n}}"
        );
    }
    #[test]
    fn spaces() {
        let e = |a: &str, b: &str| {
            assert_eq!(even_spaces(a), b);
            assert_eq!(even_spaces(b), b, "twice");
        };
        e("{{Infobox plaats in Nederland\n| locatie=\n| soort = Buurtschap\n| naam= Vriezelaar\n| provincie = {{NL-vlag|Gelderland}}\n| dichtheid= \n|web=x  \n}}",
          "{{Infobox plaats in Nederland\n| locatie =\n| soort = Buurtschap\n| naam = Vriezelaar\n| provincie = {{NL-vlag|Gelderland}}\n| dichtheid = \n| web = x\n}}");
        // Nested, a list as value, Windows line ends, and no space before the end.
        e(
            "{{A\n|a=1\n| b = {{B\n|c=2\n| d=é}}\n| lijst=\n* x\n* y\n}}",
            "{{A\n| a = 1\n| b = {{B\n| c = 2\n| d = é}}\n| lijst =\n* x\n* y\n}}",
        );
        e(
            "{{A\r\n|a=1 \r\n| b = 2\r\n}}",
            "{{A\r\n| a = 1\r\n| b = 2\r\n}}",
        );
        // The same everywhere, but without spaces around the =; also several on one line.
        e(
            "{{A\n|a=1\n|b= \n|c=3\n}}",
            "{{A\n|a = 1\n|b = \n|c = 3\n}}",
        );
        e(
            "{{A|x=1\n| a=1 |b= |c=3\n| d=\n}}",
            "{{A|x = 1\n| a = 1 |b = |c = 3\n| d =\n}}",
        );
        // Good already, lined up, on one line, unnamed, or not a template: nothing changes.
        for x in [
            "{{A\n| a = 1\n| b =\n}}",
            "{{A\n| a    = 1\n| lang = 2\n| b    =\n}}",
            "{{A\n|a    = 1\n|lang = 2\n|b    =\n}}",
            "{{Citeer web|url=x| titel = y}}",
            "{{A\n|een\n| twee \n}}",
            "{{#if:x\n|a=1\n| b = 2\n}}",
            "{{{a\n|b=1\n| c = 2}}}",
            "<nowiki>{{A\n|a=1\n| b = 2\n}}</nowiki>",
            "{{A\n| a = 1 <!-- \n|b=2  \n-->\n| c = 3\n}}",
            "{{A\n|a=1\n| b = 2",
        ] {
            assert_eq!(even_spaces(x), x);
        }
        // One line without its space: the = signs stay lined up.
        assert_eq!(
            even_spaces("{{A\n| a     = 1\n| lang  = 2\n|b      = 3\n}}"),
            "{{A\n| a      = 1\n| lang   = 2\n| b      = 3\n}}"
        );
        // Lines that are indented differently.
        let indented = "{{A\n |a     = 1\n  |lang = 2\n |bc    = 3\n |d     = 4\n}}";
        assert_eq!(even_spaces(indented), indented);
        // A name that is longer than the column does not undo the column.
        assert_eq!(
            even_spaces("{{A\n| a    = 1\n| lang = 2\n| b    = \n| zeer lang = 3\n| c   = 4\n| de   = 5\n| f    = 6\n| g    = 7\n}}"),
            "{{A\n| a    = 1\n| lang = 2\n| b    = \n| zeer lang = 3\n| c    = 4\n| de   = 5\n| f    = 6\n| g    = 7\n}}"
        );
    }
    #[test]
    fn parameters() {
        let s = &with_name(T, "infobox X");
        assert_eq!(s.len(), 2);
        assert_eq!(
            s[0].params
                .iter()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>(),
            ["naam", "leeg", "oud"]
        );
        for (x, expected) in [
            (a("param_rename", "oud", "nieuw"), "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| nieuw = 1\n}}\ntekst {{infobox X|1}}"),
            (a("param_rename", "oud", "naam"), "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| oud = 1\n}}\ntekst {{infobox X|1}}"),
            (a("param_fill", "leeg", "w"), "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = w\n| oud = 1\n}}\ntekst {{infobox X|1 |leeg=w}}"),
            (a("param_fill", "oud", "w"), "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| oud = 1\n}}\ntekst {{infobox X|1 |oud=w}}"),
            (a("param_set", "oud", "w"), "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| oud = w\n}}\ntekst {{infobox X|1 |oud=w}}"),
            (a("param_set", "bij", "w"), "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| oud = 1\n| bij = w\n}}\ntekst {{infobox X|1 |bij=w}}"),
            (a("param_dropped", "oud", ""), "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n}}\ntekst {{infobox X|1}}"),
            (a("param_dropped", "naam", ""), "{{Infobox X\n| leeg = \n| oud = 1\n}}\ntekst {{infobox X|1}}"),
            (a("rename", "", "Infobox Y"), "{{Infobox Y\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| oud = 1\n}}\ntekst {{Infobox Y|1}}"),
            (a("remove", "", ""), "tekst "),
        ] {
            assert_eq!(apply(T, &x), format!("{expected} <nowiki>{{{{Infobox X}}}}</nowiki>"), "{x:?}");
        }
    }
    #[test]
    fn adds_a_template() {
        let go = |t: &str, talk: bool| {
            let a = Action {
                template: "WikiProject Food|WP Food".into(),
                action: "add".into(),
                value: "class=stub|importance=".into(),
                ..Default::default()
            };
            add(t, &a, talk)
        };
        let new = "{{WikiProject Food|class=stub|importance=}}";
        for (t, talk, expected) in [
            ("", true, new.to_string()),
            ("Text", false, format!("{new}\nText")),
            (
                "{{Talk header}}\n{{x|{{y}}}}\n\n== A ==\n{{z}}",
                true,
                format!("{{{{Talk header}}}}\n{{{{x|{{{{y}}}}}}}}\n{new}\n\n== A ==\n{{{{z}}}}"),
            ),
            (
                "{{WPBS|class=C|1=\n{{WikiProject A}}\n}}\n== A ==",
                true,
                format!("{{{{WPBS|class=C|1=\n{{{{WikiProject A}}}}\n{new}\n}}}}\n== A =="),
            ),
            (
                "{{WikiProject banner shell|class=C}}",
                true,
                format!("{{{{WikiProject banner shell|class=C|1=\n{new}\n}}}}"),
            ),
            // Already there, under another name: what it has stays.
            (
                "{{WP Food|class=B}}",
                true,
                "{{WP Food|class=B}}".to_string(),
            ),
            (
                "{{wikiProject Food}}",
                true,
                "{{wikiProject Food |class=stub}}".to_string(),
            ),
        ] {
            let once = go(t, talk);
            assert_eq!(once, expected);
            assert_eq!(go(&once, talk), expected, "twice");
        }
    }
    #[test]
    fn values_from_other_parameters() {
        let go =
            |action: &str, param: &str, value: &str, t: &str| apply(t, &a(action, param, value));
        let t = "{{Infobox X|year=1990|month= May |date=3 May 2001}} {{Infobox X|year=1}}";
        assert_eq!(
            go("param_set", "born", "%%param:month%% %%param:year%%", t),
            "{{Infobox X|year=1990|month= May |date=3 May 2001 |born=May 1990}} {{Infobox X|year=1}}"
        );
        assert_eq!(
            go("param_set", "year", r"%%param:date:(\d{4})%%", t),
            "{{Infobox X|year=2001|month= May |date=3 May 2001}} {{Infobox X|year=1}}"
        );
        assert_eq!(go("param_fill", "a", "%%param:date:(%%", t), t);
    }
    #[test]
    fn a_parameter_that_is_there_twice() {
        let set = |action: &str, param: &str, t: &str| {
            let a = Action {
                template: "X".into(),
                action: action.into(),
                param: param.into(),
                value: "w".into(),
            };
            apply(t, &a)
        };
        assert_eq!(
            set("param_set", "a", "{{X|a=1|b=2|a=3}}"),
            "{{X|a=1|b=2|a=w}}"
        );
        assert_eq!(set("param_dropped", "a", "{{X|a=1|b=2|a=3}}"), "{{X|b=2}}");
        // The second one becomes the first, but it was not there twice.
        assert_eq!(
            set("param_dropped", "1", "{{X|a|b}} {{X|1=a|b}}"),
            "{{X|b}} {{X}}"
        );
    }
    #[test]
    fn files() {
        let t = "[[Bestand:oud_foto.jpg|mini|Een [[link]].]]\ntekst\n<gallery>\nBestand:Oud foto.jpg|x\nAnder.jpg|y\n</gallery>\n{{X|afbeelding=Oud foto.jpg|b=c}} [[Oud foto.jpg]]";
        assert_eq!(file(t, "Oud foto.jpg", "File:N.png"), "[[Bestand:N.png|mini|Een [[link]].]]\ntekst\n<gallery>\nBestand:N.png|x\nAnder.jpg|y\n</gallery>\n{{X|afbeelding=N.png|b=c}} [[Oud foto.jpg]]");
        assert_eq!(
            file(t, "Bestand:Oud foto.jpg", ""),
            "tekst\n<gallery>\nAnder.jpg|y\n</gallery>\n{{X|afbeelding=|b=c}} [[Oud foto.jpg]]"
        );
        assert_eq!(file("é {{ [[ ]] }", "x", ""), "é {{ [[ ]] }");
    }
}
