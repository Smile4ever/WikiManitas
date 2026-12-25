//! The edit summary, and warnings about a result.
use super::{at, Task, Title};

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
        (o, n) if n.is_empty() && !o.is_empty() => format!("'{o}' verwijderd"),
        (o, n) if o.is_empty() && !n.is_empty() => format!("'{n}' toegevoegd"),
        (o, n) if o == n => "witruimte aangepast".into(),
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

/// What the app itself puts in a summary, in English for other wikis. Your own descriptions stay as they are.
pub(super) fn english(a: &str) -> String {
    // "… (3×)"
    if let Some((what, times)) = a.rsplit_once(" (").filter(|x| {
        x.1.strip_suffix("×)")
            .is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
    }) {
        return format!("{} ({times}", english(what));
    }
    for (nl, en) in [
        ("externe links hersteld", "fixed external links"),
        ("spatie voor voetnoot weg", "removed space before footnote"),
        ("dubbele categorie weg", "removed duplicate category"),
        (
            "dubbele voetnoten samengevoegd",
            "merged duplicate references",
        ),
        ("webadressen hersteld", "repaired web addresses"),
        ("HTML-opmaak als wikitekst", "HTML to wikitext"),
        ("tekencodes vervangen", "replaced character codes"),
        ("links leesbaar gemaakt", "readable links"),
        ("regeleinden hersteld", "fixed line breaks"),
        ("links vereenvoudigd", "simplified links"),
        ("opmaak kopjes", "heading spacing"),
        ("whitespace", "whitespace"),
        ("witruimte aangepast", "whitespace"),
        ("tekst aangepast", "changed text"),
        ("spaties in sjablonen", "spaces in templates"),
        (
            "archieflink voor 1 dode link",
            "archive link for 1 dead link",
        ),
        ("bewerkt met een script", "edited with a script"),
        ("voetnotenlijst toegevoegd", "added list of footnotes"),
        ("wikisyntaxis hersteld", "repaired wiki syntax"),
        ("link naar zichzelf weg", "removed link to itself"),
        ("titel vet", "title in bold"),
        ("voetnoten na leesteken", "footnotes after punctuation"),
        ("bronsjablonen hersteld", "repaired citation templates"),
        ("gradentekens", "degree signs"),
        ("externe links als lijst", "external links as a list"),
        ("liggende streepjes", "en dashes"),
        ("harde spaties", "non-breaking spaces"),
        ("Engelse datums", "date format"),
        (
            "Wikipedia-adres als gewone link",
            "Wikipedia address to link",
        ),
        ("ISBN-notatie", "ISBN format"),
        ("datumnotatie", "date format"),
        ("datums in bronvermelding", "dates in citations"),
        ("dubbel woord weg", "removed double word"),
        ("naamruimten vertaald", "local namespace names"),
        ("opmaak categorieën", "category layout"),
        ("categorieën onderaan", "categories at the end"),
        ("tekst vooraan toegevoegd", "added text at the top"),
        ("tekst achteraan toegevoegd", "added text at the end"),
        ("tekst aangepast", "text changed"),
    ] {
        if a == nl {
            return en.into();
        }
    }
    let heading = a.split(' ').next().unwrap_or(a);
    let rest = |r: &str| {
        [
            (" verwijderd", " removed"),
            (" gesubstitueerd", " substituted"),
            (" in commentaar gezet", " commented out"),
            (" toegevoegd", " added"),
        ]
        .iter()
        .find_map(|(n, e)| r.strip_suffix(n).map(|x| format!("{x}{e}")))
        .unwrap_or_else(|| r.into())
    };
    let r = a.strip_prefix(heading).unwrap_or("").trim_start();
    match heading {
        "sjabloon" => format!("template {}", rest(r)),
        "categorie" => format!("category {}", rest(r)),
        "bestand" => format!("file {}", rest(r)),
        "spelling:" => a.into(),
        "archieflinks" => a
            .replacen("archieflinks voor", "archive links for", 1)
            .replacen("dode links", "dead links", 1),
        // What a rule took away or added: 'x' verwijderd
        _ if a.starts_with('\'')
            && (a.ends_with("' verwijderd") || a.ends_with("' toegevoegd")) =>
        {
            rest(a)
        }
        _ => a
            .strip_suffix(" ingevuld")
            .filter(|x| x.contains(": "))
            .map(|x| format!("{x} filled in"))
            .unwrap_or_else(|| if a.contains(": ") { rest(a) } else { a.into() }),
    }
}

pub fn summary(t: &Task, title: &str, actions: &[String], other: bool) -> String {
    at(&t.host);
    let list = if other {
        actions
            .iter()
            .map(|a| english(a))
            .collect::<Vec<_>>()
            .join("; ")
    } else {
        actions.join("; ")
    };
    let base = if t.summary.trim().is_empty() {
        "%%actions%%".to_string()
    } else {
        Title(title).fill(&t.summary)
    };
    let s = base.replace("%%actions%%", &list);
    s.trim().chars().take(480).collect()
}
