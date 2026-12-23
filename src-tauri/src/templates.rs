//! Reads and changes templates and files without letting regular expressions guess at brackets.
use crate::scan;
use serde::{Deserialize, Serialize};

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
    pub template: String,
    /// rename, remove, param_rename, param_set, param_fill or param_remove
    pub action: String,
    pub param: String,
    pub value: String,
}

pub fn name_from(s: &str) -> String {
    let s = s.replace('_', " ");
    let s = s.trim();
    let low = s.to_lowercase();
    let s = ["sjabloon:", "template:"].iter().find(|p| low.starts_with(**p)).map_or(s, |p| s[p.len()..].trim());
    let mut c = s.chars();
    c.next().map_or(String::new(), |e| e.to_uppercase().chain(c).collect())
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
                out.push(parse(t, s, i + 2));
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    out.sort_by_key(|s: &Template| s.begin);
    out
}

fn parse(t: &str, begin: usize, end: usize) -> Template {
    let b = t.as_bytes();
    let (mut deep, mut i, slot) = (0i32, begin + 2, end - 2);
    let mut dashes = vec![];
    while i < slot {
        match (b[i], b.get(i + 1)) {
            (b'{', Some(b'{')) | (b'[', Some(b'[')) => { deep += 1; i += 2 }
            (b'}', Some(b'}')) | (b']', Some(b']')) => { deep -= 1; i += 2 }
            (b'|', _) => { if deep <= 0 { dashes.push(i) } i += 1 }
            _ => i += 1,
        }
    }
    let name_end = dashes.first().copied().unwrap_or(slot);
    let mut nr = 0;
    let params = dashes.iter().enumerate().map(|(k, s)| {
        let (p, e) = (s + 1, dashes.get(k + 1).copied().unwrap_or(slot));
        let is = t[p..e].find('=').filter(|x| !t[p..p + x].contains(['{', '[', '<']));
        let name = is.map_or_else(|| { nr += 1; nr.to_string() }, |x| t[p..p + x].trim().to_string());
        Param { begin: p, end: e, name, after_is: is.map(|x| p + x + 1) }
    }).collect();
    Template { begin, end, name_end, name: name_from(&t[begin + 2..name_end]), params }
}

/// Writes `name = value` in templates with one parameter per line, and `name =` without a value.
/// Around named parameters, MediaWiki ignores spaces. = signs that are lined up with spaces stay lined up.
pub fn even_spaces(t: &str) -> String {
    let m = scan::edit_mask(t, false);
    let blank = |s: &str| s.len() - s.trim_start_matches([' ', '\t']).len();
    let mut edits: Vec<(usize, usize, &str)> = vec![];
    for s in every(t) {
        // In {{#if:}} an = is ordinary text, and {{{name|}}} is not a template.
        if s.name.contains(['#', ':', '{']) || t[..s.begin].ends_with('{') {
            continue;
        }
        // Per parameter: the spaces after the |, before the = and after it, as places in the text.
        let (mut rows, mut others) = (vec![], vec![]);
        for p in &s.params {
            let Some(v) = p.after_is else { continue };
            let line = t[..p.begin - 1].rfind('\n').map_or(0, |x| x + 1);
            let name = &t[p.begin..v - 1];
            if m[p.begin - 1] || name.trim().is_empty() || name.contains('\n') {
                continue;
            }
            let raw = &t[v..p.end];
            let gap = blank(raw);
            let text = !raw[gap..].is_empty() && !raw[gap..].starts_with(['\n', '\r']);
            // Spaces at the end of the line, but not those inside a comment.
            let tail = raw.trim_end().len();
            if text && !m[p.end] && raw[tail..].contains('\n') {
                edits.push((v + tail, v + tail + blank(&raw[tail..]), ""));
            } else if !text && raw.contains('\n') {
                edits.push((v, v + gap, ""));
            }
            let row = (p.begin, p.begin + blank(name), p.begin + name.trim_end_matches([' ', '\t']).len(), v, (text && gap < raw.len()).then_some(v + gap), t[line..v].chars().count());
            // Not at the start of a line: only the = counts.
            if line > s.begin && t[line..p.begin - 1].trim().is_empty() { rows.push(row) } else { others.push(row) }
        }
        let same = |f: &dyn Fn(&(usize, usize, usize, usize, Option<usize>, usize)) -> Option<String>| rows.iter().filter_map(f).collect::<std::collections::BTreeSet<_>>().len() < 2;
        let lead = same(&|r| Some(t[r.0..r.1].into()));
        let before = same(&|r| Some(t[r.2..r.3 - 1].into()));
        let lined_up = !before && rows.iter().all(|r| r.2 < r.3 - 1) && same(&|r| Some(r.5.to_string()));
        if rows.is_empty() {
            continue;
        }
        for (k, r) in rows.iter().chain(&others).enumerate() {
            if !lead && k < rows.len() {
                edits.push((r.0, r.1, " "));
            }
            if !lined_up || k >= rows.len() {
                edits.push((r.2, r.3 - 1, " "));
            }
            if let Some(e) = r.4 {
                edits.push((r.3, e, " "));
            }
        }
    }
    edits.sort();
    let mut out = t.to_string();
    for (b, e, w) in edits.into_iter().rev() {
        out.replace_range(b..e, w);
    }
    out
}

pub fn with_name(t: &str, name: &str) -> Vec<Template> {
    let n = name_from(name);
    every(t).into_iter().filter(|s| s.name == n).collect()
}

/// New value that keeps the whitespace around it.
fn value(raw: &str, w: &str) -> String {
    let heading = if raw.starts_with(' ') { " " } else { "" };
    let plain = raw.trim_end();
    let tail = if plain.is_empty() { raw.find('\n').map_or("", |i| &raw[i..]) } else { &raw[plain.len()..] };
    format!("{heading}{w}{tail}")
}

pub fn apply(t: &str, a: &Action) -> String {
    let mut out = t.to_string();
    let n = with_name(t, &a.template).len();
    if a.template.trim().is_empty() {
        return out;
    }
    for k in (0..n).rev() {
        // Parse again, because earlier steps shifted the positions.
        let Some(s) = with_name(&out, &a.template).into_iter().nth(k) else { continue };
        let p = s.params.iter().find(|p| p.name == a.param.trim());
        let w = a.value.trim();
        match a.action.as_str() {
            "rename" if !w.is_empty() => {
                let raw = &out[s.begin + 2..s.name_end];
                let updated = format!("{w}{}", &raw[raw.trim_end().len()..]);
                out.replace_range(s.begin + 2..s.name_end, &updated);
            }
            "remove" => {
                let only = (s.begin == 0 || out[..s.begin].ends_with('\n')) && out[s.end..].starts_with('\n');
                out.replace_range(s.begin..s.end + only as usize, "");
            }
            "param_rename" if !w.is_empty() => {
                // If the new name already exists, renaming would hide data.
                if let (Some(p), false) = (p.filter(|p| p.after_is.is_some()), s.params.iter().any(|p| p.name == w)) {
                    let raw = &out[p.begin..p.after_is.unwrap() - 1];
                    let heading = raw.len() - raw.trim_start().len();
                    let (b, e) = (p.begin + heading, p.begin + raw.trim_end().len());
                    out.replace_range(b..e, w);
                }
            }
            "param_dropped" => {
                if let Some(p) = p {
                    // With the last parameter, the line break before }} stays.
                    let last = p.end == s.end - 2;
                    let raw = &out[p.begin..p.end];
                    let tail = if last && raw.ends_with('\n') && !out[..p.begin - 1].ends_with('\n') { "\n" } else { "" };
                    let r = p.begin - 1..p.end;
                    out.replace_range(r, tail);
                }
            }
            "param_set" | "param_fill" if !a.param.trim().is_empty() => match p {
                Some(p) => {
                    let b = p.after_is.unwrap_or(p.begin);
                    let raw = out[b..p.end].to_string();
                    if a.action == "param_set" || raw.trim().is_empty() {
                        out.replace_range(b..p.end, &value(&raw, w));
                    }
                }
                None => {
                    let slot = s.end - 2;
                    let more = out[s.begin..slot].contains('\n');
                    let inside = out[s.begin..slot].trim_end().len() + s.begin;
                    let updated = if more { format!("\n| {} = {w}\n", a.param.trim()) } else { format!(" |{}={w}", a.param.trim()) };
                    out.replace_range(inside..slot, &updated);
                }
            },
            _ => {}
        }
    }
    out
}

fn equal_file(a: &str, b: &str) -> bool {
    let n = |s: &str| {
        let l = s.trim().to_lowercase();
        let s = ["bestand:", "file:", "afbeelding:", "image:"].iter().find(|p| l.starts_with(**p)).map_or(s.trim(), |p| s.trim()[p.len()..].trim());
        name_from(&s.split_whitespace().collect::<Vec<_>>().join(" "))
    };
    n(a) == n(b)
}
fn plain_name(s: &str) -> String {
    let s = s.trim();
    let l = s.to_lowercase();
    ["bestand:", "file:", "afbeelding:", "image:"].iter().find(|p| l.starts_with(**p)).map_or(s, |p| s[p.len()..].trim()).to_string()
}

/// Replaces a file in images, galleries and template parameters; an empty `updated` removes it.
pub fn file(t: &str, old: &str, updated: &str) -> String {
    let (old, updated) = (plain_name(old), plain_name(updated));
    if old.is_empty() {
        return t.into();
    }
    let mut out = t.to_string();
    // 1. [[Bestand:...]]
    let mut from = out.len();
    while let Some(s) = out[..from].rfind("[[") {
        from = s;
        if scan::edit_mask(&out, false)[s] {
            continue;
        }
        let rest = &out[s + 2..];
        let Some(n) = rest.find(['|', ']', '\n']) else { continue };
        let heading = &rest[..n];
        if !heading.contains(':') || plain_name(heading) == heading.trim() || !equal_file(heading, &old) {
            continue;
        }
        if !updated.is_empty() {
            let r = heading.split_once(':').unwrap().0.to_string();
            out.replace_range(s + 2..s + 2 + n, &format!("{r}:{updated}"));
            continue;
        }
        let (b, mut deep, mut i) = (out.as_bytes(), 0, s);
        let end = loop {
            if i + 1 >= b.len() { break None }
            match &b[i..i + 2] {
                b"[[" => { deep += 1; i += 2 }
                b"]]" => { deep -= 1; i += 2; if deep == 0 { break Some(i) } }
                _ => i += 1,
            }
        };
        if let Some(e) = end {
            let only = (s == 0 || out[..s].ends_with('\n')) && out[e..].starts_with('\n');
            out.replace_range(s..e + only as usize, "");
        }
    }
    // 2. Lines in <gallery>
    let low = out.to_ascii_lowercase();
    if low.contains("<gallery") {
        let (mut r, mut in_g) = (String::new(), false);
        for rule in out.split_inclusive('\n') {
            let l = rule.to_ascii_lowercase();
            if in_g && !l.contains("</gallery") {
                let name = rule.trim_end_matches('\n').split('|').next().unwrap_or("");
                if equal_file(name, &old) {
                    if !updated.is_empty() {
                        let space = name.split_once(':').map_or(String::new(), |x| format!("{}:", x.0));
                        r.push_str(&format!("{space}{updated}{}", &rule[name.len()..]));
                    }
                    continue;
                }
            }
            if l.contains("<gallery") { in_g = true }
            if l.contains("</gallery") { in_g = false }
            r.push_str(rule);
        }
        out = r;
    }
    // 3. Parameters that consist of only the file name
    let mut spots: Vec<(usize, usize)> = every(&out).iter().flat_map(|s| s.params.iter()).map(|p| (p.after_is.unwrap_or(p.begin), p.end))
        .filter(|(b, e)| equal_file(&out[*b..*e], &old)).collect();
    spots.sort();
    for (b, e) in spots.into_iter().rev() {
        let raw = out[b..e].to_string();
        let space = raw.trim().split_once(':').filter(|_| plain_name(&raw) != raw.trim()).map_or(String::new(), |x| format!("{}:", x.0));
        out.replace_range(b..e, &value(&raw, &if updated.is_empty() { String::new() } else { format!("{space}{updated}") }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn a(action: &str, param: &str, value: &str) -> Action {
        Action { template: "sjabloon:infobox_X".into(), action: action.into(), param: param.into(), value: value.into() }
    }
    const T: &str = "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| oud = 1\n}}\ntekst {{infobox X|1}} <nowiki>{{Infobox X}}</nowiki>";

    #[test]
    fn spaces() {
        let e = |a: &str, b: &str| { assert_eq!(even_spaces(a), b); assert_eq!(even_spaces(b), b, "twice"); };
        e("{{Infobox plaats in Nederland\n| locatie=\n| soort = Buurtschap\n| naam= Vriezelaar\n| provincie = {{NL-vlag|Gelderland}}\n| dichtheid= \n|web=x  \n}}",
          "{{Infobox plaats in Nederland\n| locatie =\n| soort = Buurtschap\n| naam = Vriezelaar\n| provincie = {{NL-vlag|Gelderland}}\n| dichtheid =\n| web = x\n}}");
        // Nested, a list as value, Windows line ends, and no space before the end.
        e("{{A\n|a=1\n| b = {{B\n|c=2\n| d=é}}\n| lijst=\n* x\n* y\n}}", "{{A\n| a = 1\n| b = {{B\n| c = 2\n| d = é}}\n| lijst =\n* x\n* y\n}}");
        e("{{A\r\n|a=1 \r\n| b = 2\r\n}}", "{{A\r\n| a = 1\r\n| b = 2\r\n}}");
        // The same everywhere, but without spaces around the =; also several on one line.
        e("{{A\n|a=1\n|b= \n|c=3\n}}", "{{A\n|a = 1\n|b =\n|c = 3\n}}");
        e("{{A|x=1\n| a=1 |b= |c=3\n| d=\n}}", "{{A|x = 1\n| a = 1 |b = |c = 3\n| d =\n}}");
        // Good already, lined up, on one line, unnamed, or not a template: nothing changes.
        for x in ["{{A\n| a = 1\n| b =\n}}", "{{A\n| a    = 1\n| lang = 2\n| b    =\n}}", "{{Citeer web|url=x| titel = y}}", "{{A\n|een\n| twee \n}}", "{{#if:x\n|a=1\n| b = 2\n}}", "{{{a\n|b=1\n| c = 2}}}",
            "<nowiki>{{A\n|a=1\n| b = 2\n}}</nowiki>", "{{A\n| a = 1 <!-- \n|b=2  \n-->\n| c = 3\n}}", "{{A\n|a=1\n| b = 2"] {
            assert_eq!(even_spaces(x), x);
        }
    }
    #[test]
    fn parameters() {
        let s = &with_name(T, "infobox X");
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].params.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["naam", "leeg", "oud"]);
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
    fn files() {
        let t = "[[Bestand:oud_foto.jpg|mini|Een [[link]].]]\ntekst\n<gallery>\nBestand:Oud foto.jpg|x\nAnder.jpg|y\n</gallery>\n{{X|afbeelding=Oud foto.jpg|b=c}} [[Oud foto.jpg]]";
        assert_eq!(file(t, "Oud foto.jpg", "File:N.png"), "[[Bestand:N.png|mini|Een [[link]].]]\ntekst\n<gallery>\nBestand:N.png|x\nAnder.jpg|y\n</gallery>\n{{X|afbeelding=N.png|b=c}} [[Oud foto.jpg]]");
        assert_eq!(file(t, "Bestand:Oud foto.jpg", ""), "tekst\n<gallery>\nAnder.jpg|y\n</gallery>\n{{X|afbeelding=|b=c}} [[Oud foto.jpg]]");
        assert_eq!(file("é {{ [[ ]] }", "x", ""), "é {{ [[ ]] }");
    }
}
