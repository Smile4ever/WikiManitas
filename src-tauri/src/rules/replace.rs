//! Find and replace: one rule on one text, with its conditions and subrules.
use super::pattern::{compile, escape, extend, pattern};
use super::summary::{describe, short};
use super::{Outcome, Rule, Task, Temporary, Title};
use crate::{links, scan, templates};
use std::cell::Cell;

/// Hits that a rule would have changed, but that touch something it leaves alone. Code and comments do not count.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Skipped {
    pub protected: usize,
    pub archives: usize,
}

/// What rules leave alone, besides code and comments.
#[derive(Clone, Copy)]
pub(super) struct Guard<'a> {
    /// Templates, footnotes, link targets, files, quotes and URLs.
    pub strict: bool,
    /// Links to a web archive.
    pub archives: bool,
    /// The text is one template, which is not protected itself: only what is in it can be.
    within: bool,
    /// Where skipped hits are counted, if somebody wants to know.
    seen: Option<&'a Cell<Skipped>>,
}
impl Guard<'_> {
    pub fn new(strict: bool, archives: bool) -> Self {
        Self {
            strict,
            archives,
            within: false,
            seen: None,
        }
    }
    /// Inside a text that was found, only links to an archive stay protected, unless a subrule says otherwise.
    fn inside(self) -> Self {
        Self {
            strict: false,
            within: false,
            ..self
        }
    }
    /// What this rule says itself goes before what it gets from the task or the rule above it.
    fn of(self, r: &Rule) -> Self {
        let own = match r.protect.as_str() {
            "yes" => Some(true),
            "no" => Some(false),
            _ => None,
        };
        // A rule for a template is about that template, so there the protection of the task is off.
        let within = !r.in_template.trim().is_empty();
        Self {
            strict: own.unwrap_or(self.strict && !within),
            within: self.within || within,
            ..self
        }
    }
    fn mask(self, text: &str) -> Vec<bool> {
        let content = text
            .strip_prefix("{{")
            .and_then(|x| x.strip_suffix("}}"))
            .filter(|_| self.strict && self.within);
        let mut m = match content {
            Some(x) => [vec![false; 2], scan::edit_mask(x, true), vec![false; 2]].concat(),
            None => scan::edit_mask(text, self.strict),
        };
        if self.archives {
            for x in links::archive_links(text) {
                m[x].fill(true);
            }
        }
        m
    }
    /// Counts a hit that was skipped, if it is not in code or a comment.
    fn count(self, text: &str, hit: std::ops::Range<usize>, known: &mut Option<Known>) {
        let Some(seen) = self.seen else { return };
        let (code, archives) = known.get_or_insert_with(|| {
            let v = if self.archives {
                links::archive_links(text)
            } else {
                vec![]
            };
            (scan::edit_mask(text, false), v)
        });
        // A hit without length is about the place where it stands.
        let hit = hit.start..hit.end.max(hit.start + 1).min(text.len());
        if code[hit.clone()].iter().any(|x| *x) {
            return;
        }
        let mut n = seen.get();
        // With both kinds of protection it is only about the archive if the rest of the hit is free.
        if archives.iter().any(|x| {
            if self.strict {
                x.start <= hit.start && hit.end <= x.end
            } else {
                x.start < hit.end && hit.start < x.end
            }
        }) {
            n.archives += 1;
        } else {
            n.protected += 1;
        }
        seen.set(n);
    }
}
/// Code and comments in a text, and its links to an archive.
type Known = (Vec<bool>, Vec<std::ops::Range<usize>>);

pub(super) fn apply_rule(
    text: &str,
    r: &Rule,
    t: &Title,
    guard: Guard,
) -> Result<(String, usize, String), String> {
    let guard = guard.of(r);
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
        let (updated, k, e) = op_range(&text[b.clone()], r, t, guard)?;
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
    let guard = Guard::new(false, false);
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
    let before = guard.seen.map(Cell::get);
    for _ in 0..if r.once { 1 } else { r.repeat.clamp(1, 50) } {
        // Every round meets the same protected hits again.
        if let (Some(seen), Some(n)) = (guard.seen, before) {
            seen.set(n);
        }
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
    let (mut m, mut known): (Option<Vec<bool>>, Option<Known>) = (None, None);
    let result = |c: &fancy_regex::Captures<str>, guard: Guard| {
        let updated = if preserve {
            c.get(0).map_or("", |g| g.as_str()).to_string()
        } else if r.regex {
            extend(&door, c)
        } else {
            door.clone()
        };
        subrules(updated, r, t, guard.inside())
    };
    let (mut out, mut last, mut n, mut first) = (String::new(), 0, 0, String::new());
    for c in re.re.captures_iter(text) {
        let c = c.map_err(|_| format!("Rule '{}' is too heavy for this page", r.find))?;
        let g = c.get(0).unwrap();
        // The mask is expensive and usually there is no hit.
        let m = m.get_or_insert_with(|| guard.mask(text));
        if m[g.start()..g.end()].iter().any(|x| *x)
            || (g.start() == g.end() && g.start() < m.len() && m[g.start()])
        {
            // Only a hit that would have changed is worth mentioning.
            if guard.seen.is_some()
                && result(
                    &c,
                    Guard {
                        seen: None,
                        ..guard
                    },
                )
                .is_ok_and(|x| x != g.as_str())
            {
                guard.count(text, g.range(), &mut known);
            }
            continue;
        }
        let updated = result(&c, guard)?;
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
    let seen = Cell::new(u.skipped);
    let guard = Guard {
        seen: Some(&seen),
        ..Guard::new(t.protecting, t.archives)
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
    u.skipped = seen.get();
}

/// How many hits plain rules would have if capitals did not matter. Only for a few simple rules, so that it costs next to nothing.
fn other_case(t: &Task, title: &str, text: &str) -> usize {
    const MOST: usize = 50;
    let _spaces = Temporary::set(t.spaces.as_ref(), &t.host);
    t.rules
        .iter()
        .filter(|r| {
            r.on && r.casesensitive
                && !r.regex
                && !r.find.is_empty()
                && r.asif_contains.is_empty()
                && r.asif_not_contains.is_empty()
                && !r.sub.iter().any(|s| s.on)
        })
        .take(MOST)
        .filter_map(|r| {
            let r = Rule {
                casesensitive: false,
                repeat: 1,
                ..r.clone()
            };
            let guard = Guard::new(t.protecting, t.archives);
            Some(apply_rule(text, &r, &Title(title), guard).ok()?.1)
        })
        .sum()
}

/// Why rules left hits on this page alone, or nothing if there is nothing to say. `text` is the page before the rules.
/// Every sentence begins and ends differently, so that the screen can translate them one by one.
pub fn why(t: &Task, title: &str, text: &str, u: &Outcome) -> String {
    let mut v = vec![];
    if u.skipped.protected > 0 {
        v.push(format!(
            "Skipped {} hits in protected text.",
            u.skipped.protected
        ));
    }
    if u.skipped.archives > 0 {
        v.push(format!(
            "Left {} hits in archive links alone.",
            u.skipped.archives
        ));
    }
    if v.is_empty() && !u.causes.iter().any(|c| c.starts_with("Rule:")) {
        let n = other_case(t, title, text);
        if n > 0 {
            v.push(format!("Found {n} hits with other upper or lower case."));
        }
    }
    v.join(" ")
}
