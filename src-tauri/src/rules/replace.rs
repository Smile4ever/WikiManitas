//! Find and replace: one rule on one text, with its conditions and subrules.
use super::pattern::{compile, escape, extend, pattern};
use super::summary::{describe, short};
use super::{Outcome, Rule, Task, Title};
use crate::{links, scan, templates};

/// What rules leave alone, besides code and comments.
#[derive(Clone, Copy)]
pub(super) struct Guard {
    /// Templates, footnotes, link targets, files, quotes and URLs.
    pub strict: bool,
    /// Links to a web archive.
    pub archives: bool,
}
impl Guard {
    /// Inside a template or a text that was found, only links to an archive stay protected.
    fn inside(self) -> Self {
        Self {
            strict: false,
            ..self
        }
    }
    fn mask(self, text: &str) -> Vec<bool> {
        let mut m = scan::edit_mask(text, self.strict);
        if self.archives {
            for x in links::archive_links(text) {
                m[x].fill(true);
            }
        }
        m
    }
}

pub(super) fn apply_rule(
    text: &str,
    r: &Rule,
    t: &Title,
    guard: Guard,
) -> Result<(String, usize, String), String> {
    if r.in_template.trim().is_empty() {
        return op_range(text, r, t, guard);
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
        let (updated, k, e) = op_range(&text[b.clone()], r, t, guard.inside())?;
        if k > 0 {
            out.replace_range(b, &updated);
            n += k;
            first = e;
        }
    }
    Ok((out, n, first))
}

/// Whether this rule changes this word on its own, and not only its capitals: a search finds both.
pub fn repairs(r: &Rule, word: &str) -> bool {
    let guard = Guard {
        strict: false,
        archives: false,
    };
    apply_rule(word, r, &Title(""), guard).is_ok_and(|x| x.0.to_lowercase() != word.to_lowercase())
}

pub(super) fn conditions(text: &str, r: &Rule, t: &Title) -> Result<bool, String> {
    let contains = |p: &str| -> Result<bool, String> {
        pattern(p, r.regex, r.casesensitive, t)?
            .is_match(text)
            .map_err(|_| format!("Rule '{}' is too heavy for this page", r.find))
    };
    Ok((r.asif_contains.is_empty() || contains(&r.asif_contains)?)
        && (r.asif_not_contains.is_empty() || !contains(&r.asif_not_contains)?))
}

pub(super) fn op_range(
    text: &str,
    r: &Rule,
    t: &Title,
    guard: Guard,
) -> Result<(String, usize, String), String> {
    if !conditions(text, r, t)? {
        return Ok((text.into(), 0, String::new()));
    }
    let (mut out, mut n, mut first) = (text.to_string(), 0, String::new());
    for _ in 0..if r.once { 1 } else { r.repeat.clamp(1, 50) } {
        let (updated, k, e) = een_times(&out, r, t, guard)?;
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
pub(super) fn subrules(piece: String, r: &Rule, t: &Title, guard: Guard) -> Result<String, String> {
    let mut s = piece;
    for sub in r
        .sub
        .iter()
        .filter(|x| x.on && (!x.find.is_empty() || !x.sub.is_empty()))
    {
        s = apply_rule(&s, sub, t, guard)?.0;
    }
    Ok(s)
}

pub(super) fn een_times(
    text: &str,
    r: &Rule,
    t: &Title,
    guard: Guard,
) -> Result<(String, usize, String), String> {
    if r.find.is_empty() {
        // A group of rules without a text to find: what is protected stays protected.
        let updated = subrules(text.into(), r, t, guard)?;
        let n = (updated != text) as usize;
        return Ok((
            updated,
            n,
            if n > 0 {
                "changed text".into()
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
        let m = m.get_or_insert_with(|| guard.mask(text));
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
        let updated = subrules(updated, r, t, guard.inside())?;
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

pub(super) fn replacing(t: &Task, title: &Title, after: bool, u: &mut Outcome) {
    let guard = Guard {
        strict: t.protecting,
        archives: t.archives,
    };
    for r in t
        .rules
        .iter()
        .filter(|r| r.on && r.after == after && (!r.find.is_empty() || !r.sub.is_empty()))
    {
        match apply_rule(&u.text, r, title, guard) {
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
