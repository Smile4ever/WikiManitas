//! Search patterns: compiling them, and applying the replacement text with the rules of .NET.
use super::{Rule, Title};
use regex::Regex;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

/// Replacement text with the $ rules of .NET: "$1s" is group 1 followed by an s.
pub(super) fn extend(door: &str, c: &fancy_regex::Captures<str>) -> String {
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

pub(super) fn escape(s: &str) -> String {
    s.replace("\\n", "\n").replace("\\t", "\t")
}

/// A pattern, with a wider one that is hundreds of times faster: where that finds nothing, the pattern itself finds nothing either.
pub struct Pattern {
    pub(super) re: fancy_regex::Regex,
    pub(super) wider: Option<Regex>,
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
    pub(super) fn possible(&self, text: &str) -> bool {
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
pub(super) fn wider(p: &str) -> Option<Regex> {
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

pub(super) static CACHE: LazyLock<Mutex<HashMap<String, Arc<Pattern>>>> =
    LazyLock::new(Default::default);

pub(super) fn regex_for(p: String) -> Result<Arc<Pattern>, String> {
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

pub(super) fn pattern(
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
