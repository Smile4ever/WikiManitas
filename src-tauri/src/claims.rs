//! What an article claims, and with which footnotes: a sentence, and the sources behind it. No network, no AI.
use crate::{customs, links, scan, sources, templates, translate::cites};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::ops::Range;

lazy!(
    REF,
    r#"(?is)<ref\b((?:"[^"]*"|'[^']*'|[^<>"'/]|/[^>])*)/>|<ref\b((?:"[^"]*"|'[^']*'|[^<>"'])*)>(.*?)</ref\s*>"#
);
lazy!(
    NAME,
    r#"(?i)\bname\s*=\s*(?:"([^"]+)"|'([^']+)'|([^\s"'/>]+))"#
);
lazy!(ADDRESS, r#"https?://[^\s|\]\[<>{}"]+"#);
lazy!(COMMENT, r"(?s)<!--.*?-->");
lazy!(TEMPLATE, r"\{\{([^{}|]*)(\|[^{}]*)?\}\}");
lazy!(
    LINK,
    r"\[\[(?:[^\[\]|\n]*\|)?([^\[\]|\n]*)\]\]|\[https?://[^\s\]]+ ?([^\]\n]*)\]"
);
lazy!(TAG, r"<[^<>]*>|'{2,}");
lazy!(CAPTURE, r"/web/\d{4,14}(?:[a-z]{2}_)?/(https?:/.+)$");

/// Templates that only refer to a book elsewhere in the article, in lower case.
const SHORT: [&str; 12] = [
    "sfn",
    "sfnp",
    "sfnm",
    "harv",
    "harvnb",
    "harvtxt",
    "harvp",
    "sfn0",
    "snf",
    "voetnoot",
    "harvsp",
    "ref harvard",
];
/// Templates that repeat footnotes by their name.
const BY_NAME: [&str; 3] = ["r", "refname", "ref name"];
/// Notes to the reader or to other editors: what is in them is no part of the sentence.
const ASIDE: [&str; 9] = [
    "efn",
    "refn",
    "efn-ua",
    "note",
    "notetag",
    "#tag:ref",
    "anchor",
    "anker",
    "citation needed",
];

/// One source in a footnote.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Source {
    /// Empty for a book or another source without an address.
    pub url: String,
    pub archive: String,
    pub isbn: String,
    pub page: String,
    /// The footnote says itself that the address no longer works.
    pub dead: bool,
    /// What a reader sees: the title, or else the text of the footnote.
    pub label: String,
}
/// A sentence with its sources. Positions count in UTF-16, like a text field in the browser.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Claim {
    pub begin: usize,
    pub end: usize,
    /// As a reader sees it, without footnotes.
    pub sentence: String,
    /// The start of the sentence, literally, so that the editor can find it again.
    pub quote: String,
    pub sources: Vec<Source>,
    /// The footnote stands behind a later sentence of the same paragraph, and may be about this one too.
    pub later: bool,
}

/// Names of parameters in Dutch, German and French. `sources::parameter` knows the other languages.
fn parameter(name: &str) -> &str {
    match name {
        "titel" | "titre" => "title",
        "archiefurl" | "archiv-url" | "archive-url" | "archiveurl" | "url archive" => "archive-url",
        "pagina's" | "paginas" | "seiten" | "passage" | "p" | "pp" | "blz" | "page" => "pages",
        "online" | "lire en ligne" | "présentation en ligne" => "url",
        "dodeurl" | "url-status" | "dead-url" | "deadurl" | "offline" | "dode-url" => "status",
        x => sources::parameter(x, false),
    }
}
fn citation(s: &templates::Template, t: &str) -> Source {
    let mut v: HashMap<&str, String> = HashMap::new();
    let names: Vec<String> = s
        .params
        .iter()
        .map(|p| p.name.trim().to_lowercase())
        .collect();
    for (p, name) in s.params.iter().zip(&names) {
        let value = p.after_is.map_or("", |a| t[a..p.end].trim());
        if !value.is_empty() {
            v.entry(parameter(name)).or_insert_with(|| value.into());
        }
    }
    let mut take = |k: &str| v.remove(k).unwrap_or_default();
    let status = take("status").to_lowercase();
    let (doi, title) = (take("doi"), readable(&take("title")));
    let mut url = COMMENT.replace_all(&take("url"), "").trim().to_string();
    if !url.starts_with("http") {
        url = if doi.starts_with("10.") {
            format!("https://doi.org/{doi}")
        } else {
            String::new()
        };
    }
    let whole = readable(&t[s.begin..s.end]);
    Source {
        url,
        archive: Some(take("archive-url"))
            .filter(|a| a.starts_with("http"))
            .unwrap_or_default(),
        isbn: take("isbn")
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect(),
        page: readable(&take("pages")),
        dead: [
            "dead", "yes", "ja", "usurped", "unfit", "1", "sí", "sì", "sim",
        ]
        .contains(&status.as_str()),
        label: if title.is_empty() {
            cut(&whole)
        } else {
            cut(&title)
        },
    }
}
fn cut(s: &str) -> String {
    s.chars().take(200).collect()
}

/// The sources in the text of one footnote.
pub fn sources_in(note: &str) -> Vec<Source> {
    let all = templates::every(note);
    let mut out: Vec<Source> = vec![];
    let mut taken: Vec<Range<usize>> = vec![];
    for s in &all {
        if taken.iter().any(|r| r.contains(&s.begin)) {
            continue;
        }
        if cites::kind_of(s, note).is_some() || sources::is_citation("", &s.name) {
            out.push(citation(s, note));
            taken.push(s.begin..s.end);
        }
    }
    // An archived copy that stands behind the source belongs to it.
    let free = ADDRESS
        .find_iter(note)
        .filter(|m| !taken.iter().any(|r| r.contains(&m.start())));
    let mut plain = vec![];
    for m in free {
        let url = m.as_str().trim_end_matches(['.', ',', ';', ')']);
        if !links::is_archive(url) {
            plain.push(url.to_string());
            continue;
        }
        match out.last_mut() {
            Some(s) if s.archive.is_empty() => s.archive = url.into(),
            Some(_) => {}
            None => {
                let was = CAPTURE
                    .captures(url)
                    .map_or(url, |c| c.get(1).unwrap().as_str());
                out.push(Source {
                    url: was.into(),
                    archive: url.into(),
                    dead: true,
                    label: cut(&readable(note)),
                    ..Default::default()
                });
            }
        }
    }
    if taken.is_empty() {
        let label = cut(&readable(note));
        for url in plain {
            // The template for an archived copy often repeats the address.
            if out.iter().any(|s| s.url == url) {
                continue;
            }
            match out.last_mut() {
                Some(s) if s.url == s.archive => s.url = url,
                _ => out.push(Source {
                    url,
                    label: label.clone(),
                    ..Default::default()
                }),
            }
        }
        // A copy named before the page itself is the copy of that page.
        if out.len() == 2
            && out[0].dead
            && out[1].archive.is_empty()
            && out[0].url.ends_with(&out[1].url)
        {
            out.pop();
        }
        if out.is_empty() && !label.is_empty() {
            out.push(Source {
                label,
                ..Default::default()
            });
        }
    }
    out
}

/// A piece of wikitext as a reader sees it. The values in a template stay, because `{{convert|5|km}}` is part of the sentence.
pub fn readable(t: &str) -> String {
    let t = COMMENT.replace_all(t, "");
    let mut t = REF.replace_all(&t, "").into_owned();
    for _ in 0..6 {
        let next = TEMPLATE.replace_all(&t, |c: &regex::Captures| {
            let name = c[1].trim().to_lowercase().replace('_', " ");
            if ASIDE.contains(&name.as_str())
                || SHORT.contains(&name.as_str())
                || BY_NAME.contains(&name.as_str())
            {
                return String::new();
            }
            let values = c
                .get(2)
                .map_or("", |x| &x.as_str()[1..])
                .split('|')
                .filter(|p| !p.contains('='));
            // The first value is the language: {{lang|fr|Bonjour}}.
            values
                .skip(usize::from(name == "lang"))
                .map(str::trim)
                .collect::<Vec<_>>()
                .join(" ")
        });
        if next == t {
            break;
        }
        t = next.into_owned();
    }
    let t = LINK.replace_all(&t, |c: &regex::Captures| {
        c.get(1)
            .or(c.get(2))
            .map_or(String::new(), |x| x.as_str().into())
    });
    let t = TAG.replace_all(&t, "");
    let t = html_escape::decode_html_entities(&t).replace('\u{a0}', " ");
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A footnote in the text: where it stands, and what is in it.
struct Note {
    at: usize,
    sources: Vec<Source>,
}
fn notes(t: &str) -> Vec<Note> {
    let code = scan::edit_mask(t, false);
    let name = |tag: &str| {
        NAME.captures(tag).and_then(|n| {
            n.iter()
                .skip(1)
                .flatten()
                .next()
                .map(|m| m.as_str().trim().to_string())
        })
    };
    let mut named: HashMap<String, Vec<Source>> = HashMap::new();
    let mut open: Vec<(usize, String)> = vec![];
    let mut out = vec![];
    for c in REF.captures_iter(t) {
        let at = c.get(0).unwrap().start();
        if code[at] {
            continue;
        }
        let tag = c.get(1).or(c.get(2)).map_or("", |x| x.as_str());
        let inside = c.get(3).map_or("", |x| x.as_str());
        if inside.trim().is_empty() {
            open.extend(name(tag).map(|n| (at, n)));
            continue;
        }
        let found = sources_in(inside);
        if let Some(n) = name(tag) {
            named.entry(n).or_insert_with(|| found.clone());
        }
        out.push(Note { at, sources: found });
    }
    for s in templates::every(t) {
        let kind = s.name.to_lowercase();
        let values = || {
            let unnamed = s.params.iter().filter(|p| p.after_is.is_none());
            unnamed
                .map(|p| t[p.begin..p.end].trim().to_string())
                .filter(|v| !v.is_empty())
        };
        if BY_NAME.contains(&kind.as_str()) {
            open.extend(values().map(|n| (s.begin, n)));
        } else if SHORT.contains(&kind.as_str()) {
            let label = values().collect::<Vec<_>>().join(" ");
            let page = s
                .params
                .iter()
                .find(|p| ["p", "pp", "loc", "pg"].contains(&p.name.as_str()));
            let page = page
                .and_then(|p| Some(t[p.after_is?..p.end].trim().to_string()))
                .unwrap_or_default();
            out.push(Note {
                at: s.begin,
                sources: vec![Source {
                    label,
                    page,
                    ..Default::default()
                }],
            });
        }
    }
    out.extend(open.into_iter().map(|(at, n)| Note {
        at,
        sources: named.get(&n).cloned().unwrap_or_default(),
    }));
    out.sort_by_key(|n| n.at);
    out
}

/// A sentence in bytes, and in which paragraph it stands.
struct Piece {
    range: Range<usize>,
    paragraph: usize,
}
fn pieces(t: &str, language: &str) -> Vec<Piece> {
    // The names on the largest wikis; the footnotes and files of any other wiki are recognised by the mask itself.
    let names: Vec<String> = customs::FILES
        .iter()
        .chain(&customs::CATEGORIES)
        .map(|n| format!("{}:", n.to_lowercase()))
        .collect();
    let _names = scan::Media::set(&names);
    let m = scan::mask(t);
    let (mut out, mut from, mut nr) = (vec![], 0, 0);
    let ends = t
        .match_indices('\n')
        .map(|x| x.0)
        .filter(|i| !m[*i])
        .chain([t.len()]);
    for until in ends {
        let line = from..until;
        from = until + 1;
        nr += 1;
        if line.start >= line.end
            || (t[line.clone()].starts_with(['=', '|', '!']) && !m[line.start])
        {
            continue;
        }
        for (a, b) in scan::sentences(t, &m, line.start, line.end, language) {
            // A template or file in front of the sentence is no part of it, and neither is the sign of a list.
            let a = t[a..b]
                .char_indices()
                .map(|(i, c)| (a + i, c))
                .find(|(i, c)| {
                    !m[*i]
                        && !c.is_whitespace()
                        && !(*c == '*' || *c == '#' || *c == ':' || *c == ';')
                })
                .map_or(b, |x| x.0);
            if t[a..b].chars().filter(|c| c.is_alphanumeric()).count() > 3 {
                out.push(Piece {
                    range: a..b,
                    paragraph: nr,
                });
            }
        }
    }
    out
}

/// The start of a sentence up to its first footnote, short enough to look at.
fn quote(raw: &str) -> String {
    let end = raw.find("<ref").unwrap_or(raw.len());
    raw[..end]
        .lines()
        .next()
        .unwrap_or("")
        .trim_end()
        .chars()
        .take(300)
        .collect()
}
struct Reader<'a> {
    t: &'a str,
    pieces: Vec<Piece>,
    notes: Vec<Note>,
}
impl<'a> Reader<'a> {
    fn new(t: &'a str, language: &str) -> Self {
        Self {
            t,
            pieces: pieces(t, language),
            notes: notes(t),
        }
    }
    fn sources(&self, r: &Range<usize>) -> Vec<Source> {
        let mut out: Vec<Source> = vec![];
        for s in self
            .notes
            .iter()
            .filter(|n| r.contains(&n.at))
            .flat_map(|n| &n.sources)
        {
            if !out.contains(s) {
                out.push(s.clone());
            }
        }
        out
    }
    fn noted(&self, r: &Range<usize>) -> bool {
        self.notes.iter().any(|n| r.contains(&n.at))
    }
    fn claim(&self, r: &Range<usize>) -> Claim {
        let raw = &self.t[r.clone()];
        let begin = self.t[..r.start].encode_utf16().count();
        Claim {
            begin,
            end: begin + raw.trim_end().encode_utf16().count(),
            sentence: readable(raw),
            quote: quote(raw),
            sources: self.sources(r),
            later: false,
        }
    }
}

/// Every sentence of the running text, also those without a footnote.
pub fn sentences(t: &str, language: &str) -> Vec<Claim> {
    let r = Reader::new(t, language);
    r.pieces
        .iter()
        .map(|p| r.claim(&p.range))
        .filter(|c| !c.sentence.is_empty())
        .collect()
}
/// Every sentence with a source.
pub fn every(t: &str, language: &str) -> Vec<Claim> {
    let mut v = sentences(t, language);
    v.retain(|c| !c.sources.is_empty());
    v
}
/// The sentence at a place in the text. Without a footnote of its own it gets those of the next sentence in the paragraph that has one.
pub fn at(t: &str, cursor: usize, language: &str) -> Option<Claim> {
    let mut n = 0;
    let at = t.char_indices().find(|(_, c)| {
        n += c.len_utf16();
        n > cursor
    });
    let at = at.map_or(t.len(), |x| x.0);
    let r = Reader::new(t, language);
    // Behind the last full stop, or in the footnote behind it, still counts as that sentence.
    let i = r.pieces.iter().rposition(|p| p.range.start <= at)?;
    if t[r.pieces[i].range.end..at.max(r.pieces[i].range.end)].contains('\n') {
        return None;
    }
    let mut c = r.claim(&r.pieces[i].range);
    if !r.noted(&r.pieces[i].range) {
        let rest = r.pieces[i + 1..]
            .iter()
            .take_while(|p| p.paragraph == r.pieces[i].paragraph);
        if let Some(p) = rest.into_iter().find(|p| r.noted(&p.range)) {
            c.sources = r.sources(&p.range);
            c.later = true;
        }
    }
    Some(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: &str = "{{Infobox river|length=5<ref>http://box.example/a</ref>}}\n'''Leie''' is a [[river|stream]] of {{convert|202|km}}.<ref name=\"a\">{{Cite web |url=https://a.example/leie |title=The [[Leie]] |archive-url=https://web.archive.org/web/2020/https://a.example/leie |url-status=dead |page=12}}</ref> It flows through Ghent. In 1999 it was cleaned.<ref name=a /><ref>Jansen, ''Rivers'', p. 3.</ref>\n\n== More ==\n* Boats sail here daily.<ref>[https://b.example/x Boats] {{Webarchive|url=https://web.archive.org/web/2021/https://b.example/x}}</ref>\nNothing here at all.";
    #[test]
    fn sentences_with_their_sources() {
        let v = every(T, "en");
        assert_eq!(v.len(), 3, "{v:#?}");
        assert_eq!(v[0].sentence, "Leie is a stream of 202 km.");
        assert!(T.contains(&v[0].quote) && v[0].quote.ends_with("km}}."));
        let s = &v[0].sources[0];
        assert_eq!(
            (s.url.as_str(), s.label.as_str(), s.page.as_str()),
            ("https://a.example/leie", "The Leie", "12")
        );
        assert!(s.dead && s.archive.starts_with("https://web.archive.org/"));
        // The same footnote again by its name, and a book without an address.
        assert_eq!(v[1].sentence, "In 1999 it was cleaned.");
        assert_eq!(v[1].sources.len(), 2);
        assert_eq!(v[1].sources[0], v[0].sources[0]);
        assert_eq!(
            (v[1].sources[1].url.as_str(), v[1].sources[1].label.as_str()),
            ("", "Jansen, Rivers, p. 3.")
        );
        assert_eq!(v[2].sentence, "Boats sail here daily.");
        assert_eq!(v[2].sources.len(), 1);
        assert_eq!(v[2].sources[0].url, "https://b.example/x");
        assert!(v[2].sources[0].archive.contains("/web/2021/"));
    }
    #[test]
    fn the_sentence_at_the_cursor() {
        let place = |s: &str| T[..T.find(s).unwrap()].encode_utf16().count();
        let c = at(T, place("flows"), "en").unwrap();
        // Its footnote stands behind the next sentence.
        assert_eq!(
            (c.sentence.as_str(), c.later, c.sources.len()),
            ("It flows through Ghent.", true, 2)
        );
        let c = at(T, place("|title"), "en").unwrap();
        assert_eq!(
            (c.sentence.as_str(), c.later),
            ("Leie is a stream of 202 km.", false)
        );
        assert!(at(T, place("Nothing"), "en").unwrap().sources.is_empty());
        assert_eq!(
            at(T, T.encode_utf16().count(), "en").unwrap().sentence,
            "Nothing here at all."
        );
        assert!(at("", 0, "en").is_none());
        let t = "Één 😀 zin hier.<ref>http://x.example</ref> Nog een zin.";
        let c = at(t, 5, "nl").unwrap();
        assert_eq!(c.begin, 0);
        let u: Vec<u16> = t.encode_utf16().collect();
        assert!(String::from_utf16(&u[c.begin..c.end])
            .unwrap()
            .ends_with("</ref>"));
    }
    #[test]
    fn sources_of_every_kind() {
        let one = |t: &str| sources_in(t).into_iter().next().unwrap_or_default();
        assert_eq!(one("{{Citeer web|titel=Tram|url=http://t.example|archiefurl=http://web.archive.org/web/1/http://t.example|dodeurl=ja}}").label, "Tram");
        assert!(one("{{Citeer web|titel=Tram|url=http://t.example|archiefurl=http://web.archive.org/web/1/http://t.example|dodeurl=ja}}").dead);
        assert_eq!(
            one("{{Literatur|Titel=Fluss|Online=https://f.example/1|ISBN=978-3}}").url,
            "https://f.example/1"
        );
        assert_eq!(
            one("{{Cite journal|title=X|doi=10.1000/182}}").url,
            "https://doi.org/10.1000/182"
        );
        assert_eq!(one("{{Cite book|title=X|isbn=978-0-14}}").isbn, "978014");
        assert_eq!(
            one("https://web.archive.org/web/20200101000000/http://g.example/a").url,
            "http://g.example/a"
        );
        assert_eq!(sources_in("{{cite web|url=http://a.example|title=A}} and {{cite web|url=http://b.example|title=B}}").len(), 2);
        assert!(sources_in("").is_empty());
        let v = every("Built in 1900.{{sfn|Smith|2001|p=4}} Closed later.{{r|x}}<ref name=\"x\">http://x.example</ref>", "en");
        assert_eq!(
            (
                v[0].sources[0].label.as_str(),
                v[0].sources[0].page.as_str()
            ),
            ("Smith 2001", "4")
        );
        assert_eq!(v[1].sources.len(), 1);
    }
    #[test]
    fn readable_text() {
        assert_eq!(readable("'''A''' &amp; {{lang|fr|b}} {{citation needed|date=May}}[https://x.example c]<br />d"), "A & b cd");
    }
}
