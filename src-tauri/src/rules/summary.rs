//! The edit summary, and warnings about a result.
use super::{at, phrases::translate, Task, Title};

pub fn short(s: &str, max: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > max {
        format!("{}…", s.chars().take(max - 1).collect::<String>())
    } else {
        s
    }
}

/// Short description for the summary, for example "definitif → definitief".
pub(super) fn describe(old: &str, updated: &str) -> String {
    let short = |s: &str| short(s, 40);
    match (short(old), short(updated)) {
        (o, n) if n.is_empty() && !o.is_empty() => format!("'{o}' removed"),
        (o, n) if o.is_empty() && !n.is_empty() => format!("'{n}' added"),
        (o, n) if o == n => "whitespace".into(),
        (o, n) => format!("{o} → {n}"),
    }
}

pub(super) const ONE_FOOTNOTE_LESS: &str = "A footnote has disappeared.";

pub(super) const FOOTNOTES_LESS: &str = " footnotes have disappeared.";

pub(super) fn footnotes(t: &str) -> usize {
    t.matches("<ref").count() - t.matches("<references").count()
}

/// The same for text you edited yourself: whoever removes a footnote knows that. What the app or the AI removed is reported with their proposal.
pub fn notes_by_hand(old: &str, updated: &str) -> Vec<String> {
    notes(old, updated)
        .into_iter()
        .filter(|n| n != ONE_FOOTNOTE_LESS && !n.ends_with(FOOTNOTES_LESS))
        .collect()
}

/// Problems an edit can cause; only what is new compared with the old text.
pub fn notes(old: &str, updated: &str) -> Vec<String> {
    let mut v = vec![];
    for (a, b, name) in [
        ("{{", "}}", "templates"),
        ("[[", "]]", "links"),
        ("{|", "|}", "tables"),
    ] {
        // "|}}" closes a template with an empty parameter, and "{{|" opens one: those are no tables.
        let count = |t: &str, x: &str, not: &str| {
            (t.matches(x).count()
                - if name == "tables" {
                    t.matches(not).count()
                } else {
                    0
                }) as i64
        };
        let askew = |t: &str| count(t, a, "{{|") - count(t, b, "|}}");
        if askew(updated) != askew(old) && askew(updated) != 0 {
            v.push(format!(
                "Opening and closing brackets of {name} are no longer balanced."
            ));
        }
    }
    match footnotes(old).saturating_sub(footnotes(updated)) {
        0 => {}
        1 => v.push(ONE_FOOTNOTE_LESS.into()),
        n => v.push(format!("{n}{FOOTNOTES_LESS}")),
    }
    if updated.len() * 10 < old.len() * 8 {
        v.push("The page becomes more than 20% shorter.".into());
    }
    if updated.trim().is_empty() {
        v.push("The page would become empty.".into());
    }
    v
}

/// Ends the summary of an edit with text of the AI. The hashtag is the same on every wiki, so that such edits can be found.
pub const AI_TAG: &str = "#AI";
pub fn with_ai(s: &str) -> String {
    let s = s.trim();
    if s.split_whitespace().any(|w| w == AI_TAG) {
        return s.into();
    }
    let s: String = s.chars().take(480 - AI_TAG.len() - 1).collect();
    format!("{} {AI_TAG}", s.trim_end()).trim().into()
}

/// Names the app at the end of a summary, so that others can see what an edit was made with. None if it has to stay as it is:
/// the app is in it already, or there is no room and the wiki would cut it off.
pub fn with_app(s: &str) -> Option<String> {
    let s = s.trim();
    if s.contains("WikiManitas") {
        return None;
    }
    let named = if s.is_empty() {
        "via WikiManitas".to_string()
    } else {
        format!("{s} via WikiManitas")
    };
    (named.chars().count() <= 500).then_some(named)
}

/// The summary of a task on a page. `language` is that of the wiki: the app's own descriptions follow it.
pub fn summary(t: &Task, title: &str, actions: &[String], language: &str) -> String {
    at(&t.host);
    let list = actions
        .iter()
        .map(|a| translate(a, language))
        .collect::<Vec<_>>()
        .join("; ");
    let base = if t.summary.trim().is_empty() {
        "%%actions%%".to_string()
    } else {
        Title(title).fill(&t.summary)
    };
    let s = base.replace("%%actions%%", &list);
    s.trim().chars().take(480).collect()
}
