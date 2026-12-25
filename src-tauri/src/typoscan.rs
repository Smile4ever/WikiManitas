//! Pages that probably have a spelling mistake: searches the wiki for wrong words from a spelling list.
//! TypoScan, a plug-in of AutoWikiBrowser, got such a list from a server that no longer works.
use crate::rules::{self, Rule};
use crate::wiki::Wiki;
use crate::Res;
use regex_syntax::hir::{Class, Hir, HirKind};
use std::collections::BTreeSet;

/// Searches per time. Every time other words are taken, so doing it again gives other pages.
const SEARCHES: usize = 12;
/// The wiki refuses a search that is longer than 300 characters.
const LENGTH: usize = 280;
const MANY: usize = 24;

/// All texts that a simple pattern finds; None if there are too many to say.
fn texts(h: &Hir) -> Option<Vec<String>> {
    let v = match h.kind() {
        HirKind::Empty | HirKind::Look(_) => vec![String::new()],
        HirKind::Literal(l) => vec![String::from_utf8(l.0.to_vec()).ok()?],
        HirKind::Class(Class::Unicode(c)) => {
            let n: usize = c.iter().map(|r| r.len()).sum();
            if n > 6 {
                return None;
            }
            c.iter()
                .flat_map(|r| r.start()..=r.end())
                .map(String::from)
                .collect()
        }
        HirKind::Class(_) => return None,
        HirKind::Capture(c) => texts(&c.sub)?,
        HirKind::Alternation(a) => {
            let mut v = vec![];
            for x in a {
                v.extend(texts(x)?);
            }
            v
        }
        HirKind::Repetition(r) => {
            let most = r.max.filter(|m| *m <= 3)?;
            let one = texts(&r.sub)?;
            let (mut v, mut now) = (vec![], vec![String::new()]);
            for n in 0..=most {
                if n >= r.min {
                    v.extend(now.clone());
                }
                now = joined(&now, &one)?;
            }
            v
        }
        HirKind::Concat(c) => {
            let mut v = vec![String::new()];
            for x in c {
                v = joined(&v, &texts(x)?)?;
            }
            v
        }
    };
    (v.len() <= MANY).then_some(v)
}
fn joined(a: &[String], b: &[String]) -> Option<Vec<String>> {
    (a.len() * b.len() <= MANY).then(|| {
        a.iter()
            .flat_map(|x| b.iter().map(move |y| format!("{x}{y}")))
            .collect()
    })
}

/// Wrong words that a rule repairs, in lower case.
fn wrong(r: &Rule) -> BTreeSet<String> {
    // Without a word boundary the pattern is a piece of a word, and the wiki searches whole ones.
    let whole = r.find.starts_with(r"\b") && r.find.ends_with(r"\b");
    let Some(all) = (whole && r.on)
        .then_some(&r.find)
        .and_then(|f| regex_syntax::parse(f).ok())
        .and_then(|h| texts(&h))
    else {
        return Default::default();
    };
    all.into_iter()
        .filter(|w| {
            w.chars().count() >= 4
                && w.chars().all(|c| c.is_alphabetic() || c == ' ' || c == '-')
                && !w.starts_with([' ', '-'])
                // A pattern can also hold the right word, or another way to write it.
                && rules::replace::repairs(r, w)
        })
        .map(|w| w.to_lowercase())
        .collect()
}

/// Divides the words over searches: "teh word" OR "recieve".
fn searches(words: &[String]) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for w in words {
        let w = format!("\"{w}\"");
        match v.last_mut() {
            Some(l) if l.chars().count() + w.chars().count() + 4 <= LENGTH => {
                l.push_str(" OR ");
                l.push_str(&w)
            }
            _ => v.push(w),
        }
    }
    v
}

pub async fn find(
    wiki: &Wiki,
    typos: &[Rule],
    spaces: &str,
    most: usize,
    stop: impl Fn() -> bool,
) -> Res<Vec<String>> {
    // Another order each time.
    let mut seed = [0u8; 8];
    getrandom::fill(&mut seed).map_err(|e| e.to_string())?;
    let mut order: Vec<(u64, &Rule)> = typos
        .iter()
        .enumerate()
        .map(|(i, r)| {
            use std::hash::{Hash, Hasher};
            let mut h = std::hash::DefaultHasher::new();
            (seed, i).hash(&mut h);
            (h.finish(), r)
        })
        .collect();
    order.sort_by_key(|x| x.0);
    let (mut words, mut long) = (vec![], 0);
    for (_, r) in order {
        for w in wrong(r) {
            long += w.chars().count() + 6;
            words.push(w);
        }
        if long > SEARCHES * LENGTH {
            break;
        }
    }
    if words.is_empty() {
        return Err("This spelling list has no words that the wiki can search for.".into());
    }
    let (mut out, mut seen) = (vec![], std::collections::HashSet::new());
    for s in searches(&words).iter().take(SEARCHES) {
        if stop() || out.len() >= most {
            break;
        }
        let r = wiki
            .list("search", s, spaces, most - out.len(), 0, &stop)
            .await?;
        out.extend(r.into_iter().filter(|t| seen.insert(t.clone())));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn w(find: &str, door: &str) -> Vec<String> {
        wrong(&Rule {
            find: find.into(),
            door: door.into(),
            regex: true,
            casesensitive: true,
            on: true,
            ..Default::default()
        })
        .into_iter()
        .collect()
    }
    #[test]
    fn words_from_patterns() {
        assert_eq!(
            w(r"\b([Rr])ecieve(d|s)?\b", "$1eceive$2"),
            ["recieve", "recieved", "recieves"]
        );
        // The right word is in the pattern too.
        assert_eq!(
            w(r"\b(A|a)c(c|)omm?odate\b", "${1}ccommodate"),
            ["accomodate", "acommodate", "acomodate"]
        );
        assert!(w(r"\bjanuary\b", "January").is_empty());
        for p in [
            r"\b\w+ich\b",
            r"recieve",
            r"\b(?<!x)teht\b",
            r"\bteh\b",
            r"\b[a-z]eceive\b",
            "(",
        ] {
            assert!(w(p, "x").is_empty(), "{p}");
        }
    }
    #[test]
    fn short_searches() {
        let words: Vec<String> = (0..100).map(|i| format!("woord{i}")).collect();
        let s = searches(&words);
        assert!(s.iter().all(|x| x.chars().count() <= LENGTH) && s.len() > 3);
        assert_eq!(
            s.iter().map(|x| x.split(" OR ").count()).sum::<usize>(),
            100
        );
        assert_eq!(searches(&["a b".into(), "c".into()]), ["\"a b\" OR \"c\""]);
    }
    /// A real spelling list: TYPOS=file cargo test -- --ignored words_real --nocapture
    #[test]
    #[ignore]
    fn words_real() {
        let text = std::fs::read_to_string(std::env::var("TYPOS").unwrap()).unwrap();
        let rules = rules::importing::importfile(&text);
        let words: Vec<Vec<String>> = rules
            .iter()
            .map(|r| wrong(r).into_iter().collect())
            .collect();
        let some = words.iter().filter(|w| !w.is_empty()).count();
        println!(
            "{} rules, {some} with words, {} words",
            rules.len(),
            words.concat().len()
        );
        println!(
            "{:?}",
            words.concat().iter().step_by(97).collect::<Vec<_>>()
        );
        assert!(some > 100);
    }
}
