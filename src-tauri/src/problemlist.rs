//! Reads a wiki page with work to do: for each list line or table row the first link, and the rest as details.
use crate::disambig::{plain, LINK};
use crate::scan;
use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub title: String,
    pub problem: String,
    /// The complete line or table row, with its line break.
    pub spot: Range<usize>,
    pub in_table: bool,
}

const SPACES: [(i64, &str); 16] = [
    (0, ""),
    (1, "Overleg"),
    (2, "Gebruiker"),
    (3, "Overleg gebruiker"),
    (4, "Wikipedia"),
    (5, "Overleg Wikipedia"),
    (6, "Bestand"),
    (7, "Overleg bestand"),
    (8, "MediaWiki"),
    (10, "Sjabloon"),
    (11, "Overleg sjabloon"),
    (12, "Help"),
    (14, "Categorie"),
    (100, "Portaal"),
    (101, "Overleg portaal"),
    (828, "Module"),
];
/// These names work on every wiki.
const ENGLISH: [(i64, &str); 16] = [
    (0, ""),
    (1, "Talk"),
    (2, "User"),
    (3, "User talk"),
    (4, "Project"),
    (5, "Project talk"),
    (6, "File"),
    (7, "File talk"),
    (8, "MediaWiki"),
    (10, "Template"),
    (11, "Template talk"),
    (12, "Help"),
    (14, "Category"),
    (100, "Portal"),
    (101, "Portal talk"),
    (828, "Module"),
];
/// Full title from a bare title and the number of its namespace. `None`: an unknown namespace.
pub fn in_namespace(t: &str, ns: i64, english: bool) -> Option<String> {
    let before = if english { &ENGLISH } else { &SPACES }
        .iter()
        .find(|x| x.0 == ns)?
        .1;
    Some(if before.is_empty() {
        t.to_string()
    } else {
        format!("{before}:{t}")
    })
}

/// Is this the name of a namespace, in Dutch or English? In lower case.
pub fn is_namespace(name: &str) -> bool {
    SPACES
        .iter()
        .chain(&ENGLISH)
        .any(|x| !x.1.is_empty() && x.1.to_lowercase() == name)
}

pub fn title_from(s: &str) -> String {
    let s = s.replace('_', " ");
    let s = s.trim().trim_start_matches(':').trim();
    let mut c = s.chars();
    c.next()
        .map_or(String::new(), |e| e.to_uppercase().chain(c).collect())
}

/// The same for a page of the wiki `host`. In a Wiktionary, "gent" and "Gent" are two different pages.
pub fn title_on(host: &str, s: &str) -> String {
    if host.ends_with("wiktionary.org") {
        let s = s.replace('_', " ");
        return s.trim().trim_start_matches(':').trim().into();
    }
    title_from(s)
}

/// Files, categories and signatures are not pages to work on.
fn usable(t: &str) -> bool {
    let space = t
        .split_once(':')
        .map_or(String::new(), |x| x.0.trim().to_lowercase());
    !t.is_empty()
        && ![
            "bestand",
            "file",
            "afbeelding",
            "image",
            "categorie",
            "category",
            "gebruiker",
            "user",
            "overleg gebruiker",
            "user talk",
            "gebruikster",
            "overleg gebruikster",
            "speciaal",
            "special",
        ]
        .contains(&space.as_str())
}

/// The part under a heading, up to the next heading of the same or a higher level.
fn below_heading(t: &str, heading: &str) -> Option<Range<usize>> {
    let (mut pos, mut begin) = (0, None);
    for r in t.split_inclusive('\n') {
        let k = r.trim_end();
        let n = k.bytes().take_while(|b| *b == b'=').count();
        if n >= 1 && k.len() > 2 * n && k.ends_with(&"=".repeat(n)) {
            match begin {
                Some((b, m)) if n <= m => return Some(b..pos),
                None if plain(&k[n..k.len() - n]).to_lowercase()
                    == heading.trim().to_lowercase() =>
                {
                    begin = Some((pos + r.len(), n))
                }
                _ => {}
            }
        }
        pos += r.len();
    }
    begin.map(|(b, _)| b..t.len())
}

/// Does this link lead to another wiki, such as `:en:Ghent`, `zh-yue:X` or `commons:X`?
pub fn elsewhere(link: &str) -> bool {
    let Some((before, _)) = link.trim().trim_start_matches(':').split_once(':') else {
        return false;
    };
    let before = before.trim();
    let first = before.split('-').next().unwrap_or("");
    let code = ((1..=3).contains(&first.len()) || first == "simple")
        && before.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
    code || [
        "wikt",
        "wiktionary",
        "commons",
        "meta",
        "species",
        "wikispecies",
        "wikidata",
        "wikibooks",
        "wikinews",
        "wikiquote",
        "wikisource",
        "wikiversity",
        "wikivoyage",
        "phab",
    ]
    .contains(&before.to_lowercase().as_str())
}

fn first_link(t: &str, m: &[bool], r: Range<usize>) -> Option<(String, Range<usize>)> {
    LINK.captures_iter(&t[r.clone()]).find_map(|c| {
        let g = c.get(0).unwrap();
        // [[:en:Ghent]] is on another wiki.
        let title = title_from(&c[1]);
        (!m[r.start + g.start()] && !elsewhere(&c[1]) && usable(&title))
            .then(|| (title, r.start + g.start()..r.start + g.end()))
    })
}

fn details(t: &str, r: Range<usize>, link: &Range<usize>, table: bool) -> String {
    let raw = format!("{} {}", &t[r.start..link.start], &t[link.end..r.end]);
    let raw = if table {
        // Cell formatting such as style="..." | is not part of the content.
        raw.lines()
            .flat_map(|l| {
                l.trim_start_matches(['|', '!'])
                    .split("||")
                    .map(|c| match c.split_once('|') {
                        Some((a, b)) if a.contains('=') && !a.contains("[[") => b.to_string(),
                        _ => c.to_string(),
                    })
                    .collect::<Vec<_>>()
            })
            .filter(|c| !c.trim().is_empty() && c.trim() != "-")
            .collect::<Vec<_>>()
            .join("; ")
    } else {
        raw.lines()
            .map(|l| l.trim_start_matches(['*', '#', ':', ' ']))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let s = plain(&raw);
    s.trim_matches(|c: char| c.is_whitespace() || ":;,-–—|".contains(c))
        .chars()
        .take(400)
        .collect()
}

pub fn read(t: &str, heading: &str) -> Result<Vec<Point>, String> {
    let range = if heading.trim().is_empty() {
        0..t.len()
    } else {
        below_heading(t, heading)
            .ok_or_else(|| format!("The heading '{}' is not on this page.", heading.trim()))?
    };
    let m = scan::edit_mask(t, false);
    let mut out: Vec<Point> = vec![];
    let mut pos = range.start;
    let mut table = 0usize;
    // Start of the current table row, after the line with |-
    let mut row: Option<usize> = None;
    let mut depth = 0usize;
    let mut add = |spot: Range<usize>, in_table: bool| -> bool {
        // Struck through means it is already handled.
        let begin = t[spot.clone()].trim_start_matches(['*', '#', ':', ' ', '|', '\n', '-']);
        if ["<s>", "<del>", "<strike>"]
            .iter()
            .any(|s| begin.starts_with(s))
        {
            return false;
        }
        let Some((title, link)) = first_link(t, &m, spot.clone()) else {
            return false;
        };
        out.push(Point {
            problem: details(t, spot.clone(), &link, in_table),
            title,
            spot,
            in_table,
        });
        true
    };
    let mut running: Option<(Range<usize>, usize)> = None;
    for r in t[range.clone()].split_inclusive('\n') {
        let (a, b) = (pos, pos + r.len());
        pos = b;
        let k = r.trim_start();
        if k.starts_with("{|") {
            table += 1;
            row = None;
        } else if table > 0 && (k.starts_with("|-") || k.starts_with("|}")) {
            if let Some(s) = row.take() {
                add(s..a, true);
            }
            if k.starts_with("|}") {
                table -= 1
            } else {
                row = Some(a)
            }
        } else if table == 0 {
            let n = k.bytes().take_while(|x| b"*#:".contains(x)).count();
            let is_point = n > 0 && !k.starts_with(':');
            // A deeper line without a link of its own belongs to the line above it.
            if let Some((l, d)) = &mut running {
                if n > *d && first_link(t, &m, a..b).is_none() {
                    l.end = b;
                    continue;
                }
            }
            if let Some((l, _)) = running.take() {
                add(l, false);
            }
            if is_point {
                depth = n;
                running = Some((a..b, depth));
            }
        }
    }
    let _ = depth;
    if let Some((l, _)) = running {
        add(l, false);
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|p| seen.insert(p.title.clone()));
    if out.is_empty() {
        return Err(
            "No list found. The app reads lines with * or # and table rows that contain a link."
                .into(),
        );
    }
    Ok(out)
}

/// Removes handled points or strikes them through. Returns the text, the count and the number of skipped table rows.
pub fn finish(
    t: &str,
    heading: &str,
    ready: &dyn Fn(&str) -> bool,
    strike: bool,
) -> Result<(String, usize, usize), String> {
    let points = read(t, heading)?;
    let (mut out, mut n, mut over) = (t.to_string(), 0, 0);
    for p in points.iter().rev().filter(|p| ready(&p.title)) {
        if !strike {
            out.replace_range(p.spot.clone(), "");
        } else if p.in_table || t[p.spot.clone()].trim_end().contains('\n') {
            over += 1;
            continue;
        } else {
            let r = &t[p.spot.clone()];
            let plain = r.trim_end();
            let heading = plain.len() - plain.trim_start_matches(['*', '#', ':', ' ']).len();
            out.replace_range(
                p.spot.clone(),
                &format!(
                    "{}<s>{}</s>{}",
                    &plain[..heading],
                    &plain[heading..],
                    &r[plain.len()..]
                ),
            );
        }
        n += 1;
    }
    Ok((out, n, over))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn links_to_other_wikis() {
        for l in [":en:Ghent", "zh-yue:X", "Commons:X", "c:X", "wikt:x"] {
            assert!(elsewhere(l), "{l}");
        }
        for l in [
            "Gent",
            "Alien: Covenant",
            "ISO: 9",
            "Overleg:Gent",
            "Re:Zero",
        ] {
            assert!(!elsewhere(l), "{l}");
        }
    }
    const T: &str = "Inleiding met [[Link]].\n== Bronnen ==\n* [[gent]]: bron ''ontbreekt'' ([[Gebruiker:X|X]])\n** al sinds 2009\n* <s>[[Brugge]]</s>\n* [[Gebruiker:X]] meldt [[:Categorie:Y]] en [[Aalst#Kop|de stad]] is fout\n* zonder link\n=== Diep ===\n# [[Leuven]]\n== Tabel ==\n{| class=\"wikitable\"\n! Pagina !! Probleem\n|-\n| [[Mechelen]] || style=\"x\" | dode link\n|-\n| 2\n| [[Hasselt]]\n| verouderd\n|}\n* [[gent]] dubbel\n<!-- * [[Nee]] -->";
    fn short(k: &str) -> Vec<String> {
        read(T, k)
            .unwrap()
            .iter()
            .map(|p| format!("{}={}", p.title, p.problem))
            .collect()
    }
    #[test]
    fn reads_lists_and_tables() {
        assert_eq!(
            short(""),
            [
                "Gent=bron ontbreekt (X) al sinds 2009",
                "Aalst=Gebruiker:X meldt :Categorie:Y en is fout",
                "Leuven=",
                "Mechelen=dode link",
                "Hasselt=2; verouderd"
            ]
        );
        assert_eq!(short("bronnen").len(), 3);
        assert_eq!(short("Diep"), ["Leuven="]);
        assert!(read(T, "Weg").is_err() && read("tekst [[A]]", "").is_err());
    }
    #[test]
    fn ticks_off() {
        let ready = |t: &str| ["Gent", "Leuven", "Mechelen"].contains(&t);
        let (u, n, _) = finish(T, "", &ready, false).unwrap();
        assert_eq!(n, 3);
        assert!(
            !u.contains("sinds 2009")
                && !u.contains("Leuven")
                && !u.contains("Mechelen")
                && u.contains("|-\n| 2\n| [[Hasselt]]\n| verouderd\n|}")
        );
        let (u, n, over) = finish(T, "", &ready, true).unwrap();
        assert_eq!((n, over), (1, 2));
        assert!(u.contains("# <s>[[Leuven]]</s>\n"));
    }
}
