//! What "Wikify" would work on, found without AI: names of months with a capital on the Dutch Wikipedia, HTML and Markdown
//! instead of wiki markup, and an article with hardly any links. Nothing here changes a page by itself.
use crate::{assessment::Point, checklist::Checklist, scan, state::AppState, templates, Res};
use serde_json::{json, Value};
use std::ops::Range;
use tauri::State;

/// The kind of these points.
pub const KIND: &str = "wikify";

/// Months in running text and tables that need no capital: "24 Februari 2014", and "in Februari 2014" behind a word in
/// lower case. Elsewhere the capital can be right, such as at the beginning of a sentence.
/// Gives the whole date and the place of the month.
fn in_text(t: &str) -> Vec<(Range<usize>, Range<usize>)> {
    lazy!(
        MONTH,
        r"\b(?:[12]?\d|3[01]|\p{Ll}+,?) (Januari|Februari|Maart|April|Mei|Juni|Juli|Augustus|September|Oktober|November|December) \d{4}\b"
    );
    lazy!(TABLE, r"(?m)^[ \t:]*(?:\{\||\|\}(?:[^}]|$))");
    // The mask leaves tables alone, so it gets a text of the same length without their marks.
    let open = TABLE.replace_all(t, |c: &regex::Captures| c[0].replace(['{', '|', '}'], " "));
    let m = scan::edit_mask(&open, true);
    MONTH
        .captures_iter(t)
        .map(|c| (c.get(0).unwrap().range(), c.get(1).unwrap().range()))
        .filter(|(date, _)| !m[date.start])
        .collect()
}
/// The same for a parameter of a template that is a date, such as in an infobox. Not in titles, names and quotes.
fn in_templates(t: &str) -> Vec<(Range<usize>, Range<usize>)> {
    lazy!(
        DATE,
        r"^\s*((?:[12]?\d|3[01]) (Januari|Februari|Maart|April|Mei|Juni|Juli|Augustus|September|Oktober|November|December) \d{4})\s*(?:$|[<({,])"
    );
    const LITERAL: [&str; 9] = [
        "tit", "cita", "quot", "naam", "name", "werk", "work", "tekst", "text",
    ];
    let code = scan::edit_mask(t, false);
    let mut out = vec![];
    for p in templates::every(t).iter().flat_map(|s| &s.params) {
        let Some(from) = p.after_is.filter(|a| !code[*a - 1]) else {
            continue;
        };
        // "Opname" is a recording, not a name.
        let name = p.name.to_lowercase().replace("opname", "");
        if LITERAL.iter().any(|x| name.contains(x)) {
            continue;
        }
        if let Some(c) = DATE.captures(&t[from..p.end]) {
            let place = |n: usize| {
                let g = c.get(n).unwrap();
                from + g.start()..from + g.end()
            };
            out.push((place(1), place(2)));
        }
    }
    out
}
fn lower(t: &str, places: &[(Range<usize>, Range<usize>)]) -> String {
    let (mut out, mut from) = (String::with_capacity(t.len()), 0);
    for (_, month) in places {
        out.push_str(&t[from..month.start]);
        out.push_str(&t[month.clone()].to_lowercase());
        from = month.end;
    }
    out + &t[from..]
}
/// For the ordinary corrections, which leave templates alone.
pub fn small_months(t: &str) -> String {
    lower(t, &in_text(t))
}
/// Every month to write in lower case, in the order of the text.
fn months(t: &str) -> Vec<(Range<usize>, Range<usize>)> {
    let mut v = in_text(t);
    v.extend(in_templates(t));
    v.sort_by_key(|x| x.0.start);
    v.dedup();
    v
}

/// HTML and Markdown for which the wiki has its own markup. A line with # or * is left out: that is also a list on a wiki.
fn foreign(t: &str) -> Vec<Range<usize>> {
    lazy!(
        FOREIGN,
        r"(?i)<(?:b|strong|i|em|h[2-6])>[^<>\n]+</(?:b|strong|i|em|h[2-6])>|<a\s[^<>]*>[^<>\n]+</a>|\*\*[^\s*][^*\n]*\*\*|\[[^\[\]\n]+\]\(https?://[^\s()]+\)"
    );
    let m = scan::mask(t);
    FOREIGN
        .find_iter(t)
        // "** a **" at the start of a line is a list within a list.
        .filter(|g| {
            let line = t[..g.start()].rfind('\n').map_or(0, |i| i + 1);
            !m[g.start()] && !(g.as_str().starts_with("**") && t[line..g.start()].trim().is_empty())
        })
        .map(|g| g.range())
        .collect()
}

/// `total` is the length of the running text in characters.
pub fn points(t: &str, total: usize, list: &Checklist) -> Vec<Point> {
    lazy!(LINK, r"\[\[[^\[\]|:\n]+(?:\|[^\[\]\n]*)?\]\]");
    let point = |weight, help: &str, text: String, quote: &str| Point {
        kind: KIND.into(),
        text,
        quote: quote.into(),
        help: help.into(),
        weight,
        ..Default::default()
    };
    let mut v = vec![];
    if scan::is_redirect(t) || !list.encyclopedia() {
        return v;
    }
    let found = foreign(t);
    if let Some(first) = found.first() {
        v.push(point(
            2,
            "wikify",
            format!("HTML or Markdown instead of wiki markup: {}.", found.len()),
            &t[first.clone()],
        ));
    }
    let m = scan::mask(t);
    let links = LINK.find_iter(t).filter(|g| !m[g.start()]).count();
    let enough = list.length(1500);
    if total > enough && links * enough < total {
        v.push(point(
            2,
            "wikify",
            "This article has hardly any links to other pages.".into(),
            "",
        ));
    }
    if list.is_dutch() {
        let found = months(t);
        if let Some((first, _)) = found.first() {
            v.push(point(
                1,
                "months",
                format!("Names of months with a capital letter: {}.", found.len()),
                &t[first.clone()],
            ));
        }
    }
    v
}

/// The points for a page that you open in the editor. It costs nothing, so it does not wait for a question.
#[tauri::command]
pub fn wikify_points(state: State<AppState>, wiki: String, text: String) -> Res<Vec<Point>> {
    let local = state.db().settings()?.for_wiki(&wiki)?.local();
    Ok(crate::assessment::wikify(&text, &local))
}
/// The text with every month in lower case, and the dates that this is about.
#[tauri::command]
pub fn wikify_months(text: String) -> Value {
    let found = months(&text);
    let dates: Vec<&str> = found.iter().map(|x| &text[x.0.clone()]).collect();
    json!({"text": lower(&text, &found), "dates": dates, "summary": "maandnamen zonder hoofdletter", "substantive": false})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signals::Local;

    fn on(t: &str) -> Vec<(String, String)> {
        crate::assessment::wikify(t, &Local::dutch(&[]))
            .into_iter()
            .map(|p| (p.text, p.quote))
            .collect()
    }
    #[test]
    fn months_become_a_point() {
        let t = "{{Infobox album\n| naam = 17 April 2010\n| datum = 17 April 2010\n| opname = 3 Mei 2009<br>Gent\n}}\nHet kwam uit op 17 April 2010. Mei 2015 was warm.<ref>{{Citeer web|titel=1 Juni 2010|datum=2 Juni 2010}}</ref> <!-- {{a|b=1 Mei 2010}} -->";
        assert_eq!(
            on(t),
            [(
                "Names of months with a capital letter: 4.".into(),
                "17 April 2010".into()
            )]
        );
        let r = wikify_months(t.into());
        assert_eq!(
            r["dates"],
            json!([
                "17 April 2010",
                "3 Mei 2009",
                "17 April 2010",
                "2 Juni 2010"
            ])
        );
        let fixed = r["text"].as_str().unwrap();
        assert!(fixed.contains("| naam = 17 April 2010\n| datum = 17 april 2010"));
        assert!(fixed.contains("op 17 april 2010. Mei 2015") && fixed.contains("titel=1 Juni"));
        assert_eq!(on(fixed), []);
        // English and German have the capital.
        let english = Local::of("en.wikipedia.org", "en", &[]);
        assert!(crate::assessment::wikify("On 17 April 2010.", &english).is_empty());
    }
    #[test]
    fn markup_from_elsewhere() {
        let t = "* a\n** b ** c\n** d\nDit is **vet** en <b>dik</b>, zie [hier](https://a.be/b).<nowiki><b>x</b></nowiki> {{a|<b>c</b>}} x<sup>2</sup>";
        assert_eq!(
            on(t),
            [(
                "HTML or Markdown instead of wiki markup: 3.".into(),
                "**vet**".into()
            )]
        );
    }
    #[test]
    fn hardly_any_links() {
        let long = "Dit is een gewone zin over de tram. ".repeat(60);
        assert_eq!(on(&long).len(), 1);
        assert_eq!(on(&format!("[[Gent]] [[tram|trams]] {long}")), []);
        // Files and categories are no links to other pages.
        assert_eq!(on(&format!("[[Categorie:A]] {long}")).len(), 1);
        assert_eq!(on("Kort."), []);
    }
}
