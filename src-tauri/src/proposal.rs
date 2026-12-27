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

/// The citation template for a web page, and its parameters for address, title, publisher and date of visit.
/// All of these templates take a date such as 2026-12-22.
fn template(host: &str) -> Option<[&'static str; 5]> {
    if let Some(h) = crate::habits::of(host) {
        return h.web();
    }
    if !host.ends_with(".wikipedia.org") && host.ends_with(".org") {
        return None;
    }
    Some(match crate::customs::language(host) {
        "de" => ["Internetquelle", "url", "titel", "hrsg", "abruf"],
        "fr" => ["Lien web", "url", "titre", "éditeur", "consulté le"],
        "es" => ["Cita web", "url", "título", "editorial", "fechaacceso"],
        "it" => ["Cita web", "url", "titolo", "editore", "accesso"],
        "pt" => ["Citar web", "url", "titulo", "publicado", "acessodata"],
        "pl" => ["Cytuj", "url", "tytuł", "opublikowany", "data dostępu"],
        "sv" => ["Webbref", "url", "titel", "utgivare", "hämtdatum"],
        "ar" => ["استشهاد ويب", "مسار", "عنوان", "ناشر", "تاريخ الوصول"],
        "en" | "ru" | "ja" | "zh" | "id" => {
            ["Cite web", "url", "title", "publisher", "access-date"]
        }
        "nl" => ["Citeer web", "url", "titel", "uitgever", "bezochtdatum"],
        // A test server.
        _ if !host.ends_with(".org") => ["Citeer web", "url", "titel", "uitgever", "bezochtdatum"],
        _ => return None,
    })
}

/// The parameter for the language of the source in the template above, if the app knows it.
fn language_name(host: &str) -> Option<&'static str> {
    if crate::habits::of(host).is_some() {
        return None;
    }
    Some(match crate::customs::language(host) {
        "nl" => "taal",
        "de" => "sprache",
        "fr" => "langue",
        "es" => "idioma",
        "it" => "lingua",
        "pt" => "língua",
        "pl" => "język",
        "sv" => "språk",
        "ar" => "لغة",
        "en" | "ru" | "ja" | "zh" | "id" => "language",
        _ => return None,
    })
}

/// A footnote for the source of a proposal, as the wiki on this server writes it. `language` is that of the source.
pub fn footnote(o: &Verdict, today: NaiveDate, host: &str, language: &str) -> String {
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
    let publisher = field(&o.source_publisher);
    let Some([name, a, t, p, date]) = template(host) else {
        // A wiki whose templates the app does not know.
        let title = title.replace('[', "&#91;").replace(']', "&#93;");
        let url = url.replace('[', "%5B").replace(']', "%5D");
        let publisher = if publisher.is_empty() {
            publisher
        } else {
            format!(", {publisher}")
        };
        return format!("<ref>[{url} {title}]{publisher}</ref>");
    };
    // Not every template has a parameter for the publisher.
    let publisher = if publisher.is_empty() || p.is_empty() {
        String::new()
    } else {
        format!(" |{p}={publisher}")
    };
    // The language of the wiki itself says nothing.
    let language = language_name(host)
        .filter(|_| !language.is_empty() && language != crate::customs::language(host))
        .map_or(String::new(), |p| format!(" |{p}={language}"));
    format!(
        "<ref>{{{{{name} |{a}={url} |{t}={title}{publisher} |{date}={today}{language}}}}}</ref>"
    )
}

/// A footnote that was only an address, which is now in a footnote with more details.
fn worked_out(note: &str, now: &HashSet<&str>) -> bool {
    static ADDRESS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^<ref\b[^>]*>\s*\[?\s*(https?://[^\s\[\]<>{}|]+)\s*\]?\s*</ref\s*>$")
            .unwrap()
    });
    ADDRESS.captures(note).is_some_and(|c| {
        now.iter().any(|n| {
            n.split_once(&c[1])
                .is_some_and(|(_, rest)| rest.starts_with([' ', '|', '}', ']', '<', '\n']))
        })
    })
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
        .any(|r| !same.contains(r) && !updated.contains(r) && !worked_out(r, &same))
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
        // An edit can start in the middle of a link: only what it changes itself counts.
        let open = |s: &str| s.matches(a).count() as i64 - s.matches(b).count() as i64;
        if open(updated) != open(old) {
            w.push(format!("A {name} is not closed properly."));
        }
    }
    // Not <references />.
    static OPEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<ref\b").unwrap());
    let open = |s: &str| OPEN.find_iter(s).count() - REF.find_iter(s).count();
    if open(updated) != open(old) {
        w.push("A footnote is not closed properly.".into());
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
        let day = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
        let n = footnote(&o, day, "nl.wikipedia.org", "nl");
        assert_eq!(n, footnote(&o, day, "127.0.0.1", ""));
        let spanish = footnote(&o, day, "nl.wikipedia.org", "es");
        assert!(spanish.ends_with(" |bezochtdatum=2026-12-22 |taal=es}}</ref>"));
        assert_eq!(n, "<ref>{{Citeer web |url=https://x.be/a%7Cb |titel=A {{!}} B  &lt;ref> |bezochtdatum=2026-12-22}}</ref>");
    }
    #[test]
    fn note_in_the_template_of_the_wiki() {
        let o = Verdict {
            source_url: "https://x.be/a".into(),
            source_title: "A [b]".into(),
            source_publisher: "C".into(),
            ..Default::default()
        };
        let day = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
        for (host, expected) in [
            ("de.wikipedia.org", "<ref>{{Internetquelle |url=https://x.be/a |titel=A [b] |hrsg=C |abruf=2026-12-22}}</ref>"),
            ("simple.wikipedia.org", "<ref>{{Cite web |url=https://x.be/a |title=A [b] |publisher=C |access-date=2026-12-22}}</ref>"),
            ("ar.wikipedia.org", "<ref>{{استشهاد ويب |مسار=https://x.be/a |عنوان=A [b] |ناشر=C |تاريخ الوصول=2026-12-22}}</ref>"),
            ("fi.wikipedia.org", "<ref>[https://x.be/a A &#91;b&#93;], C</ref>"),
            ("nl.wiktionary.org", "<ref>[https://x.be/a A &#91;b&#93;], C</ref>"),
        ] {
            assert_eq!(footnote(&o, day, host, ""), expected);
        }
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
        let half = "dienst]] onder de genie.";
        let sourced = "dienst]] onder de genie.<ref>{{a}}</ref>";
        assert!(checks(half, sourced, "", None, false).is_empty());
        for bad in [
            "[[dienst]] onder de genie.",
            "dienst]] onder {{de genie.",
            "dienst]] onder de genie.<ref>",
        ] {
            assert_eq!(checks(half, bad, "", None, false).len(), 1, "{bad}");
        }
        let bare = "A.<ref>https://a.be/x</ref>";
        let more = "A.<ref name=\"a\">{{Citeer web |url=https://a.be/x |titel=T}}</ref>";
        assert!(checks(bare, more, "", None, false).is_empty());
        let other = more.replace("/x", "/xy");
        assert_eq!(checks(bare, &other, "", None, false).len(), 1);
        let list = "A.<Ref>b</ref>\n<references />";
        assert!(checks(list, list, "", None, false).is_empty());
    }
}
