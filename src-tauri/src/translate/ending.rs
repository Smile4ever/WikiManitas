//! The end of an article: the list of footnotes, the credit for a translation and the categories.
//! The Dutch Wikipedia has {{Appendix}} for this and is dealt with separately.
use super::{target::Target, EMPTY_LIST, FULL_LIST};
use crate::{customs, templates};

lazy!(
    SORT,
    &format!(r"(?i)\{{\{{\s*(?:{})\s*[:：]", customs::SORT_NAMES)
);

/// Begin and end of the list of footnotes: a template or the tag itself.
pub fn list_at(t: &str) -> Option<(usize, usize)> {
    let template = templates::every(t).into_iter().find(|s| {
        let name = s.name.to_lowercase();
        name != "appendix"
            && (customs::FOOTNOTE_LIST.contains(&name.as_str()) || crate::habits::is_list(&name))
    });
    let tag = |m: regex::Match| (m.start(), m.end());
    [
        template.map(|s| (s.begin, s.end)),
        EMPTY_LIST.find(t).map(tag),
        FULL_LIST.find(t).map(tag),
    ]
    .into_iter()
    .flatten()
    .min()
}
/// Where the first of these sections begins.
fn section(t: &str, names: &[&str]) -> Option<usize> {
    let mut at = 0;
    for line in t.split_inclusive('\n') {
        let l = line.trim();
        let name = l.strip_prefix("==").and_then(|x| x.strip_suffix("=="));
        if name.is_some_and(|n| !n.starts_with('=') && names.contains(&n.trim())) {
            return Some(at);
        }
        at += line.len();
    }
    None
}
/// Where the categories or the sort key begin.
fn categories_at(t: &str, to: &Target) -> usize {
    let first = [
        to.category_link().find(t).map(|m| m.start()),
        SORT.find(t).map(|m| m.start()),
    ];
    first.into_iter().flatten().min().unwrap_or(t.len())
}
fn insert(t: &str, at: usize, what: &str) -> String {
    let (a, b) = (t[..at].trim_end(), t[at..].trim());
    [a, what.trim(), b]
        .iter()
        .filter(|x| !x.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("\n\n")
        + "\n"
}

/// Gives the list of footnotes of the source the heading that is usual here. A list with nothing in it
/// goes, so that it comes back in its own place.
pub fn own_heading(t: &str, to: &Target) -> String {
    let Some((begin, end)) = list_at(t).filter(|_| !to.words.notes.is_empty()) else {
        return t.into();
    };
    let before = t[..begin].trim_end();
    let line = before.rfind('\n').map_or(0, |x| x + 1);
    if !(before[line..].starts_with("==") && before.ends_with("==")) {
        return t.into();
    }
    if FULL_LIST.is_match(&t[begin..end]) {
        return format!("{}== {} ==\n{}", &t[..line], to.words.notes, &t[begin..]);
    }
    [t[..line].trim_end(), t[end..].trim_start()]
        .iter()
        .filter(|x| !x.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Puts a section in front of the footnotes and what comes after them.
pub fn add_section(t: &str, updated: &str, to: &Target) -> String {
    let words = to.words;
    let at = [
        section(t, &[words.notes]).filter(|_| !words.notes.is_empty()),
        section(t, words.after),
        list_at(t).map(|x| x.0),
        Some(categories_at(t, to)),
    ];
    let at = at.into_iter().flatten().min().unwrap_or(t.len());
    insert(t, at, updated)
}

/// Makes sure that there is a list of footnotes, and that the line that credits the source is with it.
pub fn with_list(t: &str, credit: &str, to: &Target) -> String {
    let words = to.words;
    // The French template belongs above the list, the others below it.
    let above = words.code == "fr";
    if let Some((begin, end)) = list_at(t) {
        if credit.is_empty() || t.contains(credit) {
            return t.into();
        }
        let mut u = t.to_string();
        if above {
            u.insert_str(begin, &format!("{credit}\n"));
        } else {
            u.insert_str(end, &format!("\n{credit}"));
        }
        return u;
    }
    let heading = if words.notes.is_empty() {
        String::new()
    } else {
        format!("== {} ==", words.notes)
    };
    let mut lines = vec![heading.as_str(), words.list, credit];
    if above {
        lines.swap(1, 2);
    }
    lines.retain(|x| !x.is_empty());
    let block = lines.join("\n");
    // The heading can be there already, with nothing below it.
    if let Some(at) = section(t, &[words.notes]).filter(|_| !words.notes.is_empty()) {
        let end = t[at..].find('\n').map_or(t.len(), |x| at + x);
        return format!("{}{block}{}", &t[..at], &t[end..]);
    }
    let at = section(t, words.after).unwrap_or(usize::MAX);
    insert(t, at.min(categories_at(t, to)), &block)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_in_the_right_place() {
        for (to, from, credit, want) in [
            (
                "en",
                "A\n\n== External links ==\n* x\n\n[[Category:X]]",
                "",
                "A\n\n== References ==\n{{Reflist}}\n\n== External links ==\n* x\n\n[[Category:X]]\n",
            ),
            (
                "de",
                "A\n\n== Weblinks ==\n* x\n\n{{SORTIERUNG:X}}\n[[Kategorie:X]]",
                "",
                "A\n\n== Weblinks ==\n* x\n\n== Einzelnachweise ==\n<references />\n\n{{SORTIERUNG:X}}\n[[Kategorie:X]]\n",
            ),
            (
                "fr",
                "A",
                "{{T}}",
                "A\n\n== Notes et références ==\n{{T}}\n{{Références}}\n",
            ),
            ("fr", "A\n{{Références}}", "{{T}}", "A\n{{T}}\n{{Références}}"),
            ("pt", "A", "{{T}}", "A\n\n{{Referências}}\n{{T}}\n"),
            (
                "pl",
                "A\n\n== Przypisy ==\n\n[[Kategoria:X]]",
                "",
                "A\n\n== Przypisy ==\n{{Przypisy}}\n\n[[Kategoria:X]]",
            ),
            ("fi", "A", "", "A\n\n<references />\n"),
        ] {
            let t = with_list(from, credit, &Target::named(to));
            assert_eq!(t, want, "{to}");
            assert_eq!(with_list(&t, credit, &Target::named(to)), t, "{to}");
        }
    }

    #[test]
    fn the_heading_of_the_source() {
        let on = |t: &str, to: &str| own_heading(t, &Target::named(to));
        assert_eq!(
            on("A\n\n== N ==\n<references />\n\n{{X}}", "fr"),
            "A\n\n{{X}}"
        );
        assert_eq!(
            on(
                "A\n\n=== N ===\n<references>\n<ref name=a>b</ref>\n</references>",
                "de"
            ),
            "A\n\n== Einzelnachweise ==\n<references>\n<ref name=a>b</ref>\n</references>"
        );
        for t in ["A\n\n== N ==\nText\n<references />", "A", "<references />"] {
            assert_eq!(on(t, "fr"), t);
        }
        // An unknown language keeps what it had.
        let t = "A\n\n== N ==\n<references />";
        assert_eq!(on(t, "fi"), t);
    }

    #[test]
    fn a_section_before_the_footnotes() {
        let t = "A\n\n== References ==\n{{Reflist}}\n\n[[Category:X]]\n";
        assert_eq!(
            add_section(t, "== B ==\nb", &Target::named("en")),
            "A\n\n== B ==\nb\n\n== References ==\n{{Reflist}}\n\n[[Category:X]]\n"
        );
        assert_eq!(add_section("", "b", &Target::named("ja")), "b\n");
    }
}
