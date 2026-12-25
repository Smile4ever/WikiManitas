//! Takes away the links to a site, with the footnotes and list lines that are only about that link. For spam.
use crate::{scan, templates};
use std::collections::HashSet;
use std::ops::Range;

/// A site as somebody types or pastes it: "example.org", "https://www.example.org/shop/" or "*.example.org".
pub(super) fn site(s: &str) -> Option<String> {
    let s = s.trim().trim_start_matches(['*', '#', '.', ' ']);
    let s = s.split_once("//").map_or(s, |x| x.1);
    let s = s.trim_end_matches(['/', '*']);
    let (host, path) = s.split_once('/').map_or((s, ""), |x| (x.0, x.1));
    let host = host.to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    // A bare word such as "org" would take away nearly everything.
    let fine = host.contains('.')
        && host.split('.').all(|p| !p.is_empty())
        && !host.contains(|c: char| c.is_whitespace() || "[]{}<>|\"".contains(c));
    fine.then(|| {
        if path.is_empty() {
            host.to_string()
        } else {
            format!("{host}/{path}")
        }
    })
}

/// Which of the sites this address leads to, also through an archive that has the address in its own.
fn leads_to(url: &str, sites: &[String]) -> Option<usize> {
    url.match_indices("//").find_map(|(i, _)| {
        let rest = &url[i + 2..];
        let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let host = rest[..end].rsplit('@').next().unwrap_or("");
        let host = host.split(':').next().unwrap_or("").to_lowercase();
        sites.iter().position(|s| {
            let (h, p) = s.split_once('/').map_or((s.as_str(), ""), |x| (x.0, x.1));
            let same = host == h || host.strip_suffix(h).is_some_and(|x| x.ends_with('.'));
            let path = rest[end..].trim_start_matches('/');
            same && (p.is_empty()
                || path
                    .strip_prefix(p)
                    .is_some_and(|x| x.is_empty() || x.starts_with(['/', '?', '#'])))
        })
    })
}

lazy!(ADDRESS, r#"(?i)(?:https?:|\[)//[^\s\[\]|<>{}"]+"#);
lazy!(
    REF,
    r"(?is)<ref(\s[^<>]*?[^/<>]|)\s*>((?:[^<]|<[^/]|</[^r]|</r[^e])*?)</ref\s*>"
);
lazy!(REUSE, r"(?i)<ref(\s[^<>]*?)/\s*>");
lazy!(
    ATTRIBUTE,
    r#"(?i)\b(name|group)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'/>]+))"#
);
lazy!(
    LABELLED,
    r#"(?i)\[((?:https?:)?//[^\s\[\]|<>{}"]+)[ \t]*((?:\[\[[^\[\]\n]*\]\]|[^\[\]\n])*)\]"#
);
lazy!(HEADING, r"(?m)^(={2,6})[^=\n].*?(={2,6})[ \t]*$");
lazy!(
    BELOW,
    r"(?i)<!--(?s:.*?)-->|\[\[[^\[\]|:\n]+:[^\[\]\n]*\]\]|\{\{\s*(?:defaultsort|standaardsortering|sortierung|clé de tri|ordenar)\s*:[^{}]*\}\}"
);
/// These say nothing about where a link leads.
const ARCHIVES: &[&str] = &[
    "archive.org",
    "archive.is",
    "archive.today",
    "archive.ph",
    "archive.li",
    "archive.fo",
    "archive.md",
    "archive.vn",
    "webcitation.org",
    "ghostarchive.org",
];

/// Whether there is a link to the sites in this text, and no link to anything else.
fn only(t: &str, sites: &[String]) -> bool {
    let archives: Vec<String> = ARCHIVES.iter().map(|x| x.to_string()).collect();
    let mut hit = false;
    for u in ADDRESS.find_iter(t) {
        if leads_to(u.as_str(), sites).is_some() {
            hit = true;
        } else if leads_to(u.as_str(), &archives).is_none() {
            return false;
        }
    }
    hit
}

/// Name and group of a footnote.
fn named(attributes: &str) -> Option<(String, String)> {
    let get = |k: &str| {
        ATTRIBUTE
            .captures_iter(attributes)
            .find(|c| c[1].eq_ignore_ascii_case(k))
            .and_then(|c| c.get(2).or(c.get(3)).or(c.get(4)))
            .map(|m| m.as_str().trim().to_string())
            .filter(|x| !x.is_empty())
    };
    Some((get("name")?, get("group").unwrap_or_default()))
}

/// Takes these pieces out. A space that would stay behind twice, or before a full stop, goes along.
fn cut(t: &str, mut pieces: Vec<(Range<usize>, String)>) -> String {
    pieces.sort_by_key(|p| (p.0.start, std::cmp::Reverse(p.0.end)));
    let (mut out, mut at) = (String::with_capacity(t.len()), 0);
    for (r, new) in pieces {
        if r.start < at {
            continue;
        }
        out.push_str(&t[at..r.start]);
        at = r.end;
        if new.is_empty() && out.ends_with(' ') && !out.ends_with("\n ") {
            let rest = &t[at..];
            if rest.is_empty() || rest.starts_with([' ', '\n', '.', ',', ';', ')']) {
                out.pop();
            }
        }
        out.push_str(&new);
    }
    out.push_str(&t[at..]);
    out
}

fn footnotes(t: &str, sites: &[String]) -> String {
    let m = scan::edit_mask(t, false);
    let (mut gone, mut kept, mut pieces) = (HashSet::new(), HashSet::new(), vec![]);
    let mut empty = vec![];
    for c in REF.captures_iter(t) {
        let all = c.get(0).unwrap();
        if m[all.start()] {
            continue;
        }
        let name = named(&c[1]);
        if only(&c[2], sites) {
            gone.extend(name);
            pieces.push((all.range(), String::new()));
        } else if c[2].trim().is_empty() {
            empty.extend(name.map(|n| (n, all.range())));
        } else {
            kept.extend(name);
        }
    }
    let again = REUSE
        .captures_iter(t)
        .filter(|c| !m[c.get(0).unwrap().start()])
        .filter_map(|c| Some((named(&c[1])?, c.get(0).unwrap().range())));
    for (n, r) in again.chain(empty) {
        if gone.contains(&n) && !kept.contains(&n) {
            pieces.push((r, String::new()));
        }
    }
    cut(t, pieces)
}

/// Whole lines of a list, and templates with a source, that are only about the link.
fn lines_and_sources(t: &str, sites: &[String]) -> String {
    let m = scan::edit_mask(t, false);
    let mut pieces = vec![];
    let mut at = 0;
    for l in t.split_inclusive('\n') {
        let text = l.trim_start_matches(['*', '#', ':', ';', ' ']);
        let opens = text.trim_start_matches(['"', '\'', '“', '„', '«', ' ']);
        let link = opens.starts_with('[') && !opens.starts_with("[[")
            || opens.to_lowercase().starts_with("http")
            || opens.starts_with("{{");
        // A template that goes on below this line is dealt with as a whole, further on.
        let whole = l.matches("{{").count() == l.matches("}}").count();
        if l.starts_with(['*', '#']) && link && whole && !m[at] && only(l, sites) {
            pieces.push((at..at + l.len(), String::new()));
        }
        at += l.len();
    }
    for s in templates::every(t) {
        let source = s.params.iter().any(|p| {
            p.after_is.is_some()
                && ["url", "adres", "chapter-url", "contribution-url", "link"]
                    .contains(&p.name.to_lowercase().as_str())
        }) || (["Url", "URL"].contains(&s.name.as_str()));
        let direct = s.params.iter().any(|p| {
            t[p.after_is.unwrap_or(p.begin)..p.end]
                .trim_start()
                .to_lowercase()
                .starts_with("http")
                && only(&t[p.begin..p.end], sites)
        });
        if !source || !direct || !only(&t[s.begin..s.end], sites) {
            continue;
        }
        let begin = t[..s.begin].rfind('\n').map_or(0, |i| i + 1);
        let end = t[s.end..].find('\n').map_or(t.len(), |i| s.end + i + 1);
        let before = &t[begin..s.begin];
        let line = before.starts_with(['*', '#'])
            && before.trim_matches(['*', '#', ':', ' ']).is_empty()
            && !ADDRESS.is_match(&t[s.end..end]);
        pieces.push((
            if line { begin..end } else { s.begin..s.end },
            String::new(),
        ));
    }
    // A line at the very end takes the line break before it along.
    let out = cut(t, pieces);
    if t.ends_with('\n') || !out.ends_with('\n') {
        out
    } else {
        out.trim_end_matches('\n').into()
    }
}

/// Links in running text: what was shown as text stays.
fn loose(t: &str, sites: &[String]) -> String {
    let m = scan::edit_mask(t, false);
    let mut pieces = vec![];
    for c in LABELLED.captures_iter(t) {
        let all = c.get(0).unwrap();
        // [[//a]] is a page of the wiki itself.
        if !m[all.start()] && !t[..all.start()].ends_with('[') && leads_to(&c[1], sites).is_some() {
            pieces.push((all.range(), c[2].trim().to_string()));
        }
    }
    let t = cut(t, pieces);
    let m = scan::edit_mask(&t, false);
    let mut pieces = vec![];
    for u in ADDRESS.find_iter(&t) {
        if m[u.start()] || u.as_str().starts_with('[') || leads_to(u.as_str(), sites).is_none() {
            continue;
        }
        // Punctuation behind an address belongs to the sentence.
        let plain = u.as_str().trim_end_matches(['.', ',', ';', ':', '!', '\'']);
        let plain = if plain.contains('(') {
            plain
        } else {
            plain.trim_end_matches(')')
        };
        pieces.push((u.start()..u.start() + plain.len(), String::new()));
    }
    cut(&t, pieces)
}

/// The sections of a text: where the heading begins, where the text below it begins and ends, and its level.
fn sections(t: &str) -> Vec<(usize, usize, usize, usize)> {
    let m = scan::edit_mask(t, false);
    let h: Vec<_> = HEADING
        .captures_iter(t)
        .filter(|c| !m[c.get(0).unwrap().start()])
        .map(|c| (c.get(0).unwrap().range(), c[1].len()))
        .collect();
    h.iter()
        .enumerate()
        .map(|(i, (r, level))| {
            let end = h.get(i + 1).map_or(t.len(), |x| x.0.start);
            (r.start, r.end, end, *level)
        })
        .collect()
}
/// Removes headings below which nothing is left, if there was something before.
fn empty_sections(old: &str, t: &str) -> String {
    let blank = |t: &str, s: &(usize, usize, usize, usize)| {
        BELOW.replace_all(&t[s.1..s.2], "").trim().is_empty()
    };
    let (before, now) = (sections(old), sections(t));
    if before.len() != now.len() {
        return t.into();
    }
    let mut out = t.to_string();
    for i in (0..now.len()).rev() {
        let deeper = now.get(i + 1).is_some_and(|x| x.3 > now[i].3);
        if !deeper && blank(t, &now[i]) && !blank(old, &before[i]) {
            // What stays, such as categories, keeps one blank line above it.
            let rest = out[now[i].1..].trim_start_matches(['\n', '\r', ' ']).len();
            let from = out.len() - rest;
            out.replace_range(now[i].0..from, "");
        }
    }
    if out.len() == t.len() {
        out
    } else {
        let end = out.trim_end().len();
        let line = if t.ends_with('\n') { "\n" } else { "" };
        format!("{}{line}", &out[..end])
    }
}

/// The text without links to these sites, and the sites that were found.
pub fn unlink(t: &str, wanted: &[String]) -> (String, Vec<String>) {
    let sites: Vec<String> = wanted.iter().filter_map(|s| site(s)).collect();
    let m = scan::edit_mask(t, false);
    let mut found: Vec<String> = vec![];
    for u in ADDRESS.find_iter(t).filter(|u| !m[u.start()]) {
        if let Some(i) = leads_to(u.as_str(), &sites) {
            if !found.contains(&sites[i]) {
                found.push(sites[i].clone());
            }
        }
    }
    if found.is_empty() {
        return (t.into(), found);
    }
    let out = footnotes(t, &sites);
    let out = lines_and_sources(&out, &sites);
    let out = loose(&out, &sites);
    (empty_sections(t, &out), found)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn go(t: &str) -> String {
        unlink(t, &["https://www.spam.example/".into()]).0
    }
    #[test]
    fn names_of_sites() {
        for (s, expected) in [
            ("spam.example", Some("spam.example")),
            ("https://www.Spam.example/", Some("spam.example")),
            ("* *.spam.example", Some("spam.example")),
            ("http://spam.example/Shop/", Some("spam.example/Shop")),
            ("org", None),
            ("", None),
            ("a b.c", None),
            (".com", None),
        ] {
            assert_eq!(site(s).as_deref(), expected, "{s}");
        }
    }
    #[test]
    fn footnotes_and_their_repetitions() {
        assert_eq!(
            go("A.<ref name=\"shop\">[http://www.spam.example/a Buy]</ref> B.<ref>{{cite web|url=https://good.example|title=x}}</ref> C.<ref name=shop /> D.<ref name=\"shop\"></ref>"),
            "A. B.<ref>{{cite web|url=https://good.example|title=x}}</ref> C. D."
        );
        // The archived copy of the same page goes along; a second source stays.
        assert_eq!(
            go("A.<ref>{{cite web|url=http://spam.example/a|archive-url=https://web.archive.org/web/2020/http://spam.example/a}}</ref>"),
            "A."
        );
        assert_eq!(
            go("A.<ref>[http://spam.example Spam], [http://good.example Good]</ref>"),
            "A.<ref>Spam, [http://good.example Good]</ref>"
        );
        // The same name in another group is another footnote.
        assert_eq!(
            go("A<ref name=a>http://spam.example</ref><ref name=a group=n>x</ref><ref name=a group=n/>"),
            "A<ref name=a group=n>x</ref><ref name=a group=n/>"
        );
    }
    #[test]
    fn lists_and_running_text() {
        assert_eq!(
            go("Text.\n\n== External links ==\n* [http://spam.example/shop Beans]\n* {{Cite web\n| url = http://spam.example\n| title = x\n}}\n\n[[Category:Coffee]]\n"),
            "Text.\n\n[[Category:Coffee]]\n"
        );
        assert_eq!(
            go("== Links ==\n* [http://spam.example A]\n* [http://good.example B]\n"),
            "== Links ==\n* [http://good.example B]\n"
        );
        assert_eq!(
            go("See [http://spam.example the ''shop''], or http://sub.spam.example/x. End [http://spam.example]."),
            "See the ''shop'', or. End."
        );
        assert_eq!(
            go("{{Infobox\n| name = A\n| website = {{URL|http://spam.example}}\n| x = 1\n}}"),
            "{{Infobox\n| name = A\n| website =\n| x = 1\n}}"
        );
        // Somebody wrote a line about it: the line stays.
        assert_eq!(
            go("* Jan Jansen wrote [http://spam.example a book]\n"),
            "* Jan Jansen wrote a book\n"
        );
    }
    #[test]
    fn leaves_the_rest_alone() {
        for t in [
            "http://notspam.example http://spam.example.org http://good.example/?u=spam.example",
            "<nowiki>http://spam.example</nowiki> <!-- http://spam.example -->",
            "== Empty ==\n\n== Links ==\nx",
        ] {
            assert_eq!(go(t), t);
        }
        // A heading that was empty before, or that has others below it, stays.
        assert_eq!(
            go("== Empty ==\n== A ==\n* http://spam.example\n=== B ===\nx"),
            "== Empty ==\n== A ==\n=== B ===\nx"
        );
        let only = |t: &str| unlink(t, &["spam.example/shop".into()]).0;
        assert_eq!(
            only("http://spam.example/shop?a=1 http://spam.example/shopping b"),
            " http://spam.example/shopping b"
        );
        assert_eq!(unlink("http://a.b", &["x".into()]).1.len(), 0);
    }
    /// Real articles from a folder: ARTICLES=folder cargo test -- --ignored unlink_real --nocapture
    #[test]
    #[ignore]
    fn unlink_real() {
        for f in std::fs::read_dir(std::env::var("ARTICLES").unwrap()).unwrap() {
            let t = std::fs::read_to_string(f.unwrap().path()).unwrap();
            let mut hosts: Vec<String> = ADDRESS
                .find_iter(&t)
                .filter_map(|u| site(u.as_str()))
                .map(|s| s.split('/').next().unwrap().to_string())
                .collect();
            hosts.sort();
            hosts.dedup();
            // A part of them, or it takes minutes.
            for h in hosts.into_iter().step_by(4) {
                let start = std::time::Instant::now();
                let (new, _) = unlink(&t, std::slice::from_ref(&h));
                assert!(start.elapsed().as_millis() < 3000, "{h}: slow");
                let n = |x: &str, y: &str| x.matches(y).count() as i64;
                let gap = |x: &str| {
                    let l = x.to_lowercase();
                    (
                        n(x, "{{") - n(x, "}}"),
                        n(x, "[[") - n(x, "]]"),
                        n(&l, "<ref") - n(&l, "</ref") - REUSE.find_iter(x).count() as i64,
                    )
                };
                assert_eq!(gap(&t), gap(&new), "{h}");
                let (again, left) = unlink(&new, std::slice::from_ref(&h));
                assert!(again == new && left.is_empty(), "{h}: {left:?}");
                // Every named footnote that is used again still has its text.
                let names = |x: &str| {
                    let full: HashSet<_> = REF
                        .captures_iter(x)
                        .filter(|c| !c[2].trim().is_empty())
                        .filter_map(|c| named(&c[1]))
                        .collect();
                    REUSE
                        .captures_iter(x)
                        .filter_map(|c| named(&c[1]))
                        .filter(|k| !full.contains(k))
                        .count()
                };
                assert!(names(&new) <= names(&t), "{h}: orphan");
            }
        }
    }
}
