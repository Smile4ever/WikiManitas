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

/// Number of a query on Quarry, from its address.
pub fn quarry_nr(s: &str) -> Option<u64> {
    let s = s.trim();
    let r = s.strip_prefix("quarry:").or_else(|| s.split_once("quarry.").and_then(|x| x.1.split_once("/query/")).map(|x| x.1))?;
    r.split(['/', '?', '#']).next()?.trim().parse().ok()
}
const SPACES: [(i64, &str); 16] = [(0, ""), (1, "Overleg"), (2, "Gebruiker"), (3, "Overleg gebruiker"), (4, "Wikipedia"), (5, "Overleg Wikipedia"), (6, "Bestand"), (7, "Overleg bestand"), (8, "MediaWiki"), (10, "Sjabloon"), (11, "Overleg sjabloon"), (12, "Help"), (14, "Categorie"), (100, "Portaal"), (101, "Overleg portaal"), (828, "Module")];
/// These names work on every wiki.
const ENGLISH: [(i64, &str); 16] = [(0, ""), (1, "Talk"), (2, "User"), (3, "User talk"), (4, "Project"), (5, "Project talk"), (6, "File"), (7, "File talk"), (8, "MediaWiki"), (10, "Template"), (11, "Template talk"), (12, "Help"), (14, "Category"), (100, "Portal"), (101, "Portal talk"), (828, "Module")];
/// Titles from a Quarry result. The column page_title or titel is the page, page_namespace the namespace; the other columns become the details.
pub fn quarry(v: &serde_json::Value, english: bool) -> Result<Vec<(String, String)>, String> {
    let headings: Vec<String> = v["headers"].as_array().ok_or("Quarry did not return a table.")?.iter().map(|h| h.as_str().unwrap_or("").to_lowercase()).collect();
    let find = |names: &[&str]| headings.iter().position(|k| names.contains(&k.as_str()));
    let title = find(&["page_title", "titel", "title", "pagina", "page", "artikel"]).ok_or_else(|| format!("This result has no column page_title. The columns are: {}.", headings.join(", ")))?;
    let space = find(&["page_namespace", "naamruimte", "namespace", "ns"]);
    let text = |x: &serde_json::Value| x.as_str().map_or_else(|| if x.is_null() { String::new() } else { x.to_string() }, String::from);
    let mut seen = std::collections::HashSet::new();
    Ok(v["rows"].as_array().into_iter().flatten().filter_map(|r| {
        let t = title_from(&text(&r[title]));
        let ns = space.map_or(0, |i| r[i].as_i64().or_else(|| r[i].as_str()?.parse().ok()).unwrap_or(0));
        let before = if english { &ENGLISH } else { &SPACES }.iter().find(|x| x.0 == ns)?.1;
        let t = if before.is_empty() { t } else { format!("{before}:{t}") };
        let rest: Vec<String> = headings.iter().enumerate().filter(|(i, k)| *i != title && Some(*i) != space && *k != "page_id").map(|(i, k)| (k, text(&r[i]))).filter(|x| !x.1.is_empty()).map(|(k, w)| format!("{k}: {}", w.replace('_', " "))).collect();
        (!t.is_empty() && seen.insert(t.clone())).then(|| (t, rest.join(", ")))
    }).collect())
}

pub fn title_from(s: &str) -> String {
    let s = s.replace('_', " ");
    let s = s.trim().trim_start_matches(':').trim();
    let mut c = s.chars();
    c.next().map_or(String::new(), |e| e.to_uppercase().chain(c).collect())
}

/// Files, categories and signatures are not pages to work on.
fn usable(t: &str) -> bool {
    let space = t.split_once(':').map_or(String::new(), |x| x.0.trim().to_lowercase());
    !t.is_empty() && !["bestand", "file", "afbeelding", "image", "categorie", "category", "gebruiker", "user", "overleg gebruiker", "user talk", "speciaal", "special"].contains(&space.as_str())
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
                None if plain(&k[n..k.len() - n]).to_lowercase() == heading.trim().to_lowercase() => begin = Some((pos + r.len(), n)),
                _ => {}
            }
        }
        pos += r.len();
    }
    begin.map(|(b, _)| b..t.len())
}

fn first_link(t: &str, m: &[bool], r: Range<usize>) -> Option<(String, Range<usize>)> {
    LINK.captures_iter(&t[r.clone()]).find_map(|c| {
        let g = c.get(0).unwrap();
        let title = title_from(&c[1]);
        (!m[r.start + g.start()] && usable(&title)).then(|| (title, r.start + g.start()..r.start + g.end()))
    })
}

fn details(t: &str, r: Range<usize>, link: &Range<usize>, table: bool) -> String {
    let raw = format!("{} {}", &t[r.start..link.start], &t[link.end..r.end]);
    let raw = if table {
        // Cell formatting such as style="..." | is not part of the content.
        raw.lines().flat_map(|l| l.trim_start_matches(['|', '!']).split("||").map(|c| match c.split_once('|') {
            Some((a, b)) if a.contains('=') && !a.contains("[[") => b.to_string(),
            _ => c.to_string(),
        }).collect::<Vec<_>>()).filter(|c| !c.trim().is_empty() && c.trim() != "-").collect::<Vec<_>>().join("; ")
    } else {
        raw.lines().map(|l| l.trim_start_matches(['*', '#', ':', ' '])).collect::<Vec<_>>().join(" ")
    };
    let s = plain(&raw);
    s.trim_matches(|c: char| c.is_whitespace() || ":;,-–—|".contains(c)).chars().take(400).collect()
}

pub fn read(t: &str, heading: &str) -> Result<Vec<Point>, String> {
    let range = if heading.trim().is_empty() { 0..t.len() } else { below_heading(t, heading).ok_or_else(|| format!("The heading '{}' is not on this page.", heading.trim()))? };
    let m = scan::mask_before_editing(t, false);
    let mut out: Vec<Point> = vec![];
    let mut pos = range.start;
    let mut table = 0usize;
    // Start of the current table row, after the line with |-
    let mut row: Option<usize> = None;
    let mut depth = 0usize;
    let mut add = |spot: Range<usize>, in_table: bool| -> bool {
        // Struck through means it is already handled.
        let begin = t[spot.clone()].trim_start_matches(['*', '#', ':', ' ', '|', '\n', '-']);
        if ["<s>", "<del>", "<strike>"].iter().any(|s| begin.starts_with(s)) {
            return false;
        }
        let Some((title, link)) = first_link(t, &m, spot.clone()) else { return false };
        out.push(Point { problem: details(t, spot.clone(), &link, in_table), title, spot, in_table });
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
            if k.starts_with("|}") { table -= 1 } else { row = Some(a) }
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
    out.retain(|p| seen.insert(p.title.clone()) );
    if out.is_empty() {
        return Err("No list found. The app reads lines with * or # and table rows that contain a link.".into());
    }
    Ok(out)
}

/// Removes handled points or strikes them through. Returns the text, the count and the number of skipped table rows.
pub fn finish(t: &str, heading: &str, ready: &dyn Fn(&str) -> bool, strike: bool) -> Result<(String, usize, usize), String> {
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
            out.replace_range(p.spot.clone(), &format!("{}<s>{}</s>{}", &plain[..heading], &plain[heading..], &r[plain.len()..]));
        }
        n += 1;
    }
    Ok((out, n, over))
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: &str = "Inleiding met [[Link]].\n== Bronnen ==\n* [[gent]]: bron ''ontbreekt'' ([[Gebruiker:X|X]])\n** al sinds 2009\n* <s>[[Brugge]]</s>\n* [[Gebruiker:X]] meldt [[:Categorie:Y]] en [[Aalst#Kop|de stad]] is fout\n* zonder link\n=== Diep ===\n# [[Leuven]]\n== Tabel ==\n{| class=\"wikitable\"\n! Pagina !! Probleem\n|-\n| [[Mechelen]] || style=\"x\" | dode link\n|-\n| 2\n| [[Hasselt]]\n| verouderd\n|}\n* [[gent]] dubbel\n<!-- * [[Nee]] -->";
    fn short(k: &str) -> Vec<String> {
        read(T, k).unwrap().iter().map(|p| format!("{}={}", p.title, p.problem)).collect()
    }
    #[test]
    fn reads_quarry() {
        assert_eq!(quarry_nr("https://quarry.wmcloud.org/query/1234?x"), Some(1234));
        assert_eq!((quarry_nr("quarry:7"), quarry_nr("Wikipedia:Quarry"), quarry_nr("https://quarry.wmcloud.org/")), (Some(7), None, None));
        let v = serde_json::json!({"headers": ["page_namespace", "page_title", "aantal", "wat", "page_id"], "rows": [[0, "rode_tram", 3, null, 9], [14, "Trams", 1, "leeg_x", 8], [0, "Rode tram", 3, null, 9], [999, "Y", 1, null, 1]]});
        assert_eq!(quarry(&v, false).unwrap(), [("Rode tram".to_string(), "aantal: 3".to_string()), ("Categorie:Trams".into(), "aantal: 1, wat: leeg x".into())]);
        assert!(quarry(&serde_json::json!({"headers": ["a"], "rows": []}), false).is_err());
    }
    #[test]
    fn reads_lists_and_tables() {
        assert_eq!(short(""), ["Gent=bron ontbreekt (X) al sinds 2009", "Aalst=Gebruiker:X meldt :Categorie:Y en is fout", "Leuven=", "Mechelen=dode link", "Hasselt=2; verouderd"]);
        assert_eq!(short("bronnen").len(), 3);
        assert_eq!(short("Diep"), ["Leuven="]);
        assert!(read(T, "Weg").is_err() && read("tekst [[A]]", "").is_err());
    }
    #[test]
    fn works_off() {
        let ready = |t: &str| ["Gent", "Leuven", "Mechelen"].contains(&t);
        let (u, n, _) = finish(T, "", &ready, false).unwrap();
        assert_eq!(n, 3);
        assert!(!u.contains("sinds 2009") && !u.contains("Leuven") && !u.contains("Mechelen") && u.contains("|-\n| 2\n| [[Hasselt]]\n| verouderd\n|}"));
        let (u, n, over) = finish(T, "", &ready, true).unwrap();
        assert_eq!((n, over), (1, 2));
        assert!(u.contains("# <s>[[Leuven]]</s>\n"));
    }
}
