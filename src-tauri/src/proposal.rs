//! Builds a footnote and checks a proposed sentence mechanically.
use crate::ai::Verdict;
use chrono::{Datelike, NaiveDate};
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+(?:[.,]\d+)*").unwrap());
static REF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<ref\b[^>]*/>|<ref\b[^>]*>.*?</ref\s*>").unwrap());

fn field(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("{{", "")
        .replace("}}", "")
        .replace('|', "{{!}}")
        .replace('<', "&lt;")
}

pub fn date_nl(d: NaiveDate) -> String {
    let m = [
        "januari",
        "februari",
        "maart",
        "april",
        "mei",
        "juni",
        "juli",
        "augustus",
        "september",
        "oktober",
        "november",
        "december",
    ];
    format!("{} {} {}", d.day(), m[d.month0() as usize], d.year())
}

pub fn footnote(o: &Verdict, today: NaiveDate) -> String {
    let url = o
        .source_url
        .trim()
        .replace('|', "%7C")
        .replace('{', "%7B")
        .replace('}', "%7D")
        .replace('<', "%3C")
        .replace(' ', "%20");
    let title = if o.source_title.trim().is_empty() {
        url.clone()
    } else {
        field(&o.source_title)
    };
    let publisher = if o.source_publisher.trim().is_empty() {
        String::new()
    } else {
        format!(" |uitgever={}", field(&o.source_publisher))
    };
    format!(
        "<ref>{{{{Citeer web |url={url} |titel={title}{publisher} |bezochtdatum={today}}}}}</ref>"
    )
}

/// Warnings for the editor; they do not prevent approval.
pub fn checks(
    old: &str,
    updated: &str,
    quote: &str,
    added: Option<&str>,
    refresh: bool,
) -> Vec<String> {
    let mut w = vec![];
    let refs: Vec<&str> = REF.find_iter(old).map(|m| m.as_str()).collect();
    let same: HashSet<&str> = REF.find_iter(updated).map(|m| m.as_str()).collect();
    if refs
        .iter()
        .any(|r| !same.contains(r) && !updated.contains(r))
    {
        w.push("An existing footnote disappeared or changed.".into());
    } else if refresh && !refs.is_empty() {
        w.push(
            "The old footnote is still there. Check whether it supports the new sentence.".into(),
        );
    }
    let plain = |s: &str| REF.replace_all(s, "").into_owned();
    let (o, n) = (plain(old), plain(updated));
    let known = format!(
        "{o} {quote} {}",
        added.map_or("", |t| t.get(..4).unwrap_or(""))
    );
    let known: HashSet<&str> = NUMBER.find_iter(&known).map(|m| m.as_str()).collect();
    let mut foreign: Vec<&str> = NUMBER
        .find_iter(&n)
        .map(|m| m.as_str())
        .filter(|g| !known.contains(g))
        .collect();
    foreign.dedup();
    if !foreign.is_empty() {
        w.push(format!(
            "Not found in the old sentence or the quote: {}.",
            foreign.join(", ")
        ));
    }
    if n.matches("[[").count() < o.matches("[[").count() {
        w.push("Internal links disappeared.".into());
    }
    for (a, b, name) in [("{{", "}}", "template"), ("[[", "]]", "link")] {
        if updated.matches(a).count() != updated.matches(b).count() {
            w.push(format!("A {name} is not closed properly."));
        }
    }
    // Not <references />.
    static OPEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<ref\b").unwrap());
    if OPEN.find_iter(updated).count() != REF.find_iter(updated).count() {
        w.push("A footnote is not closed properly.".into());
    }
    if n.chars().count() > o.chars().count() * 2 + 40 {
        w.push("The new sentence is much longer than the old one.".into());
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn note_is_safe() {
        let o = Verdict {
            source_url: "https://x.be/a|b".into(),
            source_title: "A | B }} <ref>".into(),
            ..Default::default()
        };
        let n = footnote(&o, NaiveDate::from_ymd_opt(2026, 12, 22).unwrap());
        assert_eq!(n, "<ref>{{Citeer web |url=https://x.be/a%7Cb |titel=A {{!}} B  &lt;ref> |bezochtdatum=2026-12-22}}</ref>");
    }
    #[test]
    fn reports_foreign_number_and_lost_ref() {
        let w = checks(
            "Er zijn momenteel 40 [[winkel]]s.<ref>a</ref>",
            "In 2024 waren er 55 winkels.",
            "had 55 winkels in totaal",
            Some("2008-01-01"),
            true,
        );
        assert!(w.iter().any(|x| x.contains("footnote disappeared")));
        assert!(w.iter().any(|x| x.contains(": 2024.")));
        assert!(w.iter().any(|x| x.contains("nternal links")));
        assert!(checks(
            "Er zijn momenteel 40 winkels.",
            "In 2008 waren er 40 winkels.",
            "",
            Some("2008-01-01"),
            false
        )
        .is_empty());
        let list = "A.<Ref>b</ref>\n<references />";
        assert!(checks(list, list, "", None, false).is_empty());
    }
}
