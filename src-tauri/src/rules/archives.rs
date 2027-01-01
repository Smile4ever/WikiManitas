//! Links to the Wayback Machine that went wrong: an archive in another archive, a space in the address, or no address at all.
use crate::{links, scan, sources, templates};
use regex::{Captures, Regex};
use std::sync::LazyLock;

/// An archived version of an archived version: the day outside, the inner address, and the day of that.
static NESTED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)https?:/{1,2}web\.archive\.org/web/(\d{4,14})(?:[a-z]{2}_)?/(?:https?:/{1,2})?(web\.archive\.org/web/(\d{4,14})(?:[a-z]{2}_)?/[^\s\[\]|<>{}]+)").unwrap()
});
/// [https://web.archive.org/web/2016/ http://example.org text]
static GAP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(https?://web\.archive\.org/web/\d{4,14}(?:[a-z]{2}_)?)/?[ \t\u{a0}]+(https?://[^\s\[\]|<>{}])").unwrap()
});
/// An archived version of nothing. The day is the last one in it.
static BARE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:https?:/{1,2}web\.archive\.org/web/\d{4,14}(?:[a-z]{2}_)?/)*https?:/{1,2}web\.archive\.org/web/(\d{4,14})(?:[a-z]{2}_)?/?$").unwrap()
});

/// Repairs what is certain from the text itself. `host` is the wiki, for the names in its citation templates.
pub fn repair(text: &str, host: &str) -> String {
    let mut t = super::replace(text, &GAP, false, |c| Some(format!("{}/{}", &c[1], &c[2])));
    // The inner one is the version that has the page; the outer one only has a copy of that.
    for _ in 0..5 {
        let next = super::replace(&t, &NESTED, false, |c| Some(format!("https://{}", &c[2])));
        if next == t {
            break;
        }
        t = next;
    }
    complete(&t, host)
}

/// Fills in the address from the same citation template: |url=http://a.org |archive-url=https://web.archive.org/web/2016/
fn complete(text: &str, host: &str) -> String {
    let m = scan::edit_mask(text, false);
    let mut changes = vec![];
    for s in templates::every(text).iter().filter(|s| !m[s.begin]) {
        let name = s.name.replace('_', " ").to_lowercase();
        let mut styles = sources::styles(host).iter();
        let Some(style) = styles.find(|x| x.templates.contains(&name.as_str())) else {
            continue;
        };
        let value = |p: &templates::Param| text[p.after_is.unwrap_or(p.begin)..p.end].trim();
        let url = s
            .params
            .iter()
            .find(|p| sources::fold(&p.name) == style.url);
        let Some(url) = url
            .map(value)
            .filter(|u| u.starts_with("http") && !u.contains(char::is_whitespace))
            .filter(|u| !links::is_archive(u))
        else {
            continue;
        };
        for p in &s.params {
            let key = sources::fold(&p.name);
            let archive = style.archives.contains(&key.as_str())
                || style
                    .spellings
                    .iter()
                    .any(|x| sources::fold(x.archive) == key);
            let (Some(from), Some(c)) = (p.after_is, BARE.captures(value(p))) else {
                continue;
            };
            if archive {
                let at = from + text[from..p.end].find(value(p)).unwrap_or(0);
                let whole = format!("https://web.archive.org/web/{}/{url}", &c[1]);
                changes.push((at..at + value(p).len(), whole));
            }
        }
    }
    let mut out = text.to_string();
    changes.sort_by_key(|x| std::cmp::Reverse(x.0.start));
    for (at, updated) in changes {
        out.replace_range(at, &updated);
    }
    out
}

/// What the user has to look at. `before` is the text that was repaired, `after` what came of it.
pub fn notes(before: &str, after: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let m = scan::edit_mask(before, false);
    let day = |c: &Captures, n: usize| c[n].chars().take(8).collect::<String>();
    for c in NESTED.captures_iter(before) {
        if !m[c.get(0).unwrap().start()] && day(&c, 1) != day(&c, 3) {
            out.push(format!("The archived version is of another day than the link said. Check the archive date: https://{}", &c[2]));
        }
    }
    let m = scan::edit_mask(after, false);
    for at in links::archive_links(after) {
        if !m[at.start] && BARE.is_match(&after[at.clone()]) {
            out.push(format!(
                "This archive link does not say which page it is about: {}",
                &after[at]
            ));
        }
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|x| seen.insert(x.clone()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const W: &str = "https://web.archive.org/web";
    const NL: &str = "nl.wikipedia.org";

    #[test]
    fn an_archive_in_an_archive() {
        for (a, b) in [
            (format!("[{W}/20230104235503/{W}/20230104235503/https://a.org/x y]"), format!("[{W}/20230104235503/https://a.org/x y]")),
            // The page itself was archived on the inner day.
            (format!("|archiefurl={W}/20200318093156/http://web.archive.org/web/20160303180839/http://a.org/x#k}}}}"), format!("|archiefurl={W}/20160303180839/http://a.org/x#k}}}}")),
            (format!("{W}/2012/{W}/2011/{W}/2010/http://a.org"), format!("{W}/2010/http://a.org")),
            (format!("{W}/2012/web.archive.org/web/2010/a.org"), format!("{W}/2010/a.org")),
            (format!("[{W}/2012/ {W}/2010/http://a.org b]"), format!("[{W}/2010/http://a.org b]")),
        ] {
            assert_eq!(repair(&a, NL), b);
        }
        let other = format!("{W}/20200318/{W}/20160303/http://a.org/x");
        assert_eq!(notes(&other, &repair(&other, NL)), [format!("The archived version is of another day than the link said. Check the archive date: {W}/20160303/http://a.org/x")]);
        let same = format!("{W}/20200318101010/{W}/20200318101011/http://a.org/x");
        assert!(notes(&same, &repair(&same, NL)).is_empty());
    }
    #[test]
    fn a_space_in_the_address() {
        for (a, b) in [
            (
                format!("[{W}/20160305011753/ http://a.org/b Site]"),
                format!("[{W}/20160305011753/http://a.org/b Site]"),
            ),
            (
                format!("{W}/20230421184956/ https://a.org/x."),
                format!("{W}/20230421184956/https://a.org/x."),
            ),
        ] {
            assert_eq!(repair(&a, NL), b);
            assert!(notes(&a, &b).is_empty());
        }
    }
    #[test]
    fn without_an_address() {
        let cite = |archive: &str| {
            format!("<ref>{{{{Citeer web |url=http://a.org/b |titel=T |archiefurl={archive} |archiefdatum=2021-08-06}}}}</ref>")
        };
        for bare in [
            format!("{W}/20210806063320/"),
            format!("{W}/20210806063320"),
            format!("{W}/2022/{W}/20210806063320/"),
        ] {
            assert_eq!(
                repair(&cite(&bare), NL),
                cite(&format!("{W}/20210806063320/http://a.org/b"))
            );
        }
        // Nothing says what these were about.
        for t in [
            format!("* [{W}/20130731064904/{W}/20121202090212/ Volkstelling]"),
            format!("{{{{Citeer web|url={W}/20140816163131|titel=T|dodeurl=ja|archiefurl=}}}}"),
            format!("{{{{Infobox x|url=http://a.org|archiefurl={W}/2014/}}}}"),
        ] {
            let after = repair(&t, NL);
            assert_eq!(after, t);
            let n = notes(&t, &after);
            assert!(
                n.len() == 1 && n[0].starts_with("This archive link does not say"),
                "{n:?}"
            );
        }
    }
    #[test]
    fn leaves_good_links_alone() {
        for t in [
            format!("[{W}/2016/http://a.org/b Site] [{W}/2016*/http://a.org x] {W}/2016/http://a.org/?u=http://b.org"),
            format!("<nowiki>{W}/2016/ http://a.org</nowiki> <!-- {W}/2016/{W}/2015/http://a.org -->"),
            format!("{W}/20200121033813/http://web.archive.org/screenshot/http://a.org"),
        ] {
            let after = repair(&t, NL);
            assert_eq!(after, t);
            assert!(notes(&t, &after).is_empty());
        }
    }
}
