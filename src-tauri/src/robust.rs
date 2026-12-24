//! Random, broken and very long wikitext through everything that reads or changes it.
use crate::{
    article, assessment, check, cite, disambig, ideas, links, merge, problemlist, rules, scan,
    source, templatehelp, templates, tidy, translate, vandal, wdwrite,
};
use std::time::Instant;

const FIXES: [&str; 32] = [
    "syntax",
    "self_links",
    "bold_title",
    "degrees",
    "hard_spaces",
    "dashes",
    "refs_after",
    "ref_list",
    "bullets",
    "english_dates",
    "citations",
    "order",
    "cat_space",
    "web_address",
    "wiki_address",
    "isbn",
    "html_marks",
    "entities",
    "link_code",
    "external_link",
    "ref_gap",
    "br",
    "links",
    "namespace",
    "template_spaces",
    "headings",
    "blanklines",
    "duplicate_word",
    "duplicate_refs",
    "sorting",
    "dates",
    "citationdates",
];
const PIECES: [&str; 74] = [
    "[[",
    "]]",
    "{{",
    "}}",
    "|",
    "=",
    "\n",
    "\n\n\n",
    "==",
    "== Kop ==",
    "===Kop===",
    "<ref>",
    "</ref>",
    "<ref name=a/>",
    "<ref name=\"a\">b</ref>",
    "<ref group=n>",
    "<!--",
    "-->",
    "[[Bestand:A.jpg|thumb|",
    "[[File:B_c.png]]",
    "[[Categorie:Gent]]",
    "[[categorie: gent|a]]",
    "[[Category:X]]",
    "Gent",
    "[[Gent|gent]]",
    "[[Gent|Gentenaar]]",
    "é",
    "漢",
    "😀",
    "\u{a0}",
    "&nbsp;",
    "\u{200e}",
    "İ",
    " ",
    "  ",
    "de de ",
    "{{Citeer web|titel=",
    "|url=http://a.be/x|datum=3 May 2009",
    "|bezochtdatum=2009-05-03",
    "{{Infobox plaats\n| naam = Gent\n| inwoners = 265.086\n}}",
    "{{DEFAULTSORT:Gent}}",
    "{{Appendix}}",
    "{{references}}",
    "<references />",
    "3 May 2009",
    "May 3, 2009",
    "3 Mei 2009",
    "{|",
    "|}",
    "|-",
    "!",
    "<nowiki>",
    "</nowiki>",
    "<pre>",
    "</pre>",
    "''",
    "'''",
    "'''''",
    "#",
    "*",
    ":",
    ";",
    "http://http://a.org",
    "[http://a.be titel]",
    "[http://a.be|titel]",
    "ISBN 978-90-5179-181-5",
    "ISBN-10: 90-5179-181-3",
    "10-20",
    " 5 °C",
    "<br>",
    "</br>",
    "<b>",
    "</i>",
    "&#8211;",
];

fn everything(t: &str) {
    let m = scan::mask(t);
    assert_eq!(m.len(), t.len());
    scan::find(t, &["nu".into(), "momenteel".into()], 2026);
    scan::edit_mask(t, true);
    scan::skip(t);
    check::check(t);
    links::locate(t);
    links::locate_plain(t);
    links::with_archive(
        t,
        "https://web.archive.org/web/2020/http://a.be",
        "2020-01-01",
    );
    disambig::choices(t, "Gent");
    disambig::plain(t);
    ideas::from_page(t);
    let _ = problemlist::read(t, "Kop");
    problemlist::title_from(t);
    cite::known(t, &["https://a.be".into()]);
    article::checks(t, "Gent");
    article::with_appendix(t, "{{Appendix}}");
    article::add_in(t, "Nieuw");
    let (plain, pieces) = article::to_marker(t);
    article::from_marker(&plain, &pieces, &[]);
    assessment::measure("Gent", t, &["nu".into()], 2026, true);
    source::readable(t);
    source::is_in_page(t, "Gent en meer");
    templates::file(t, "A.jpg", "B.jpg");
    templatehelp::from_code("A", t);
    for i in (0..=t.encode_utf16().count()).step_by(7) {
        templatehelp::spot(t, i);
    }
    vandal::subjects(t);
    vandal::core(t, "Gent");
    wdwrite::sources(t);
    wdwrite::date(t);
    translate::foreign_numbers(t, "1");
    rules::summary::notes_by_hand(t, "Gent");
    for a in [
        "param_set",
        "param_remove",
        "param_rename",
        "remove",
        "rename",
        "add",
    ] {
        let a = templates::Action {
            template: "Citeer web".into(),
            action: a.into(),
            param: "titel".into(),
            value: "x".into(),
        };
        templates::apply(t, &a);
    }
    tidy::human_key(t);
}

struct Random(u64);
impl Random {
    fn below(&mut self, m: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % m as u64) as usize
    }
    fn text(&mut self, most: usize) -> String {
        (0..self.below(most))
            .map(|_| PIECES[self.below(PIECES.len())])
            .collect()
    }
}

#[test]
fn random_text() {
    let n = std::env::var("ROBUST")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(500);
    let mut r = Random(0x9E37_79B9_7F4A_7C15);
    let mut bad = std::collections::BTreeMap::<&str, (usize, String)>::new();
    for _ in 0..n {
        let t = r.text(22);
        if let Err(e) = std::panic::catch_unwind(|| everything(&t)) {
            panic!("{t:?}: {:?}", e.downcast_ref::<String>());
        }
        assert!(merge::merge(&t, &t, "a").as_deref() == Some("a"), "{t:?}");
        for f in FIXES {
            let one = rules::fixes::apply_fix(f, &t, "Gent");
            let two = rules::fixes::apply_fix(f, &one, "Gent");
            // A fix that is not done after one time gives a new edit each time.
            if one != two {
                let b = bad.entry(f).or_insert((0, String::new()));
                b.0 += 1;
                let say = format!("{t:?}\n     1 {one:?}\n     2 {two:?}");
                if b.1.is_empty() || say.len() < b.1.len() {
                    b.1 = say;
                }
            }
        }
    }
    for (f, (n, e)) in &bad {
        println!("NOT DONE {f} {n}\n   {e}");
    }
    assert!(bad.is_empty());
}

/// Set ROBUST for the thorough version, which takes a few minutes; it prints what is slow.
fn long() -> usize {
    if std::env::var_os("ROBUST").is_some() {
        50_000
    } else {
        6_000
    }
}
#[test]
fn long_text() {
    for p in PIECES.iter().copied().chain([
        "a [[b|c]] d. ",
        "{{a|b={{c|",
        "* [[x]]\n",
        "<ref>a</ref> ",
        "| a = b\n",
        "Een zin in 2025. ",
        "[http://a.be ",
    ]) {
        let t = p.repeat(long() / p.len());
        everything_long(&t);
        for f in FIXES {
            let since = Instant::now();
            rules::fixes::apply_fix(f, &t, "Gent");
            if since.elapsed().as_millis() > 1500 {
                println!("SLOW {f} {p:?} {:?}", since.elapsed());
            }
        }
    }
}
macro_rules! timed { ($p:expr, $($x:expr),+ $(,)?) => { $( let s = Instant::now(); let _ = $x; if s.elapsed().as_millis() > 1500 { println!("SLOW {} {:?} {:?}", stringify!($x), &$p[..$p.char_indices().nth(12).map_or($p.len(), |c| c.0)], s.elapsed()); } )+ } }
fn everything_long(t: &str) {
    timed!(
        t,
        scan::mask(t),
        scan::find(t, &["nu".into()], 2026),
        check::check(t),
        links::locate(t),
        links::locate_plain(t),
        disambig::choices(t, "Gent"),
        ideas::from_page(t),
        problemlist::read(t, "Kop"),
        article::checks(t, "Gent"),
        article::with_appendix(t, "x"),
        article::to_marker(t),
        assessment::measure("Gent", t, &["nu".into()], 2026, true),
        source::readable(t),
        templates::every(t),
        templates::file(t, "A.jpg", "B.jpg"),
        templatehelp::from_code("A", t),
        templatehelp::spot(t, t.len() / 2),
        vandal::subjects(t),
        vandal::core(t, "Gent"),
        wdwrite::sources(t),
        rules::summary::notes_by_hand(t, "Gent"),
        merge::merge(t, &format!("a{t}"), &format!("{t}b")),
        cite::known(t, &["https://a.be".into()])
    );
}

/// What the checks and corrections do with real articles, to read through. `CORPUS` is a JSON file with `[title, text]`:
/// `CORPUS=nl.json cargo test --lib corpus -- --ignored --nocapture`
#[test]
#[ignore = "needs a file with articles"]
fn corpus() {
    let file = std::env::var("CORPUS").expect("CORPUS");
    let all: Vec<(String, String)> = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    let short = |s: &str| s.replace('\n', "⏎").chars().take(160).collect::<String>();
    for (title, t) in &all {
        let units: Vec<u16> = t.encode_utf16().collect();
        for e in check::check(t).errors {
            let (from, to) = (
                e.at.saturating_sub(30),
                (e.at + e.long + 60).min(units.len()),
            );
            let around = String::from_utf16_lossy(&units[from..to]);
            println!("CHECK\t{}\t{title}\t{}", e.text, short(&around));
        }
        for id in FIXES {
            let new = rules::fixes::apply_fix(id, t, title);
            if new == *t {
                continue;
            }
            let (a, b): (Vec<_>, Vec<_>) = (t.lines().collect(), new.lines().collect());
            let first = a.iter().zip(&b).position(|(x, y)| x != y);
            let n = first.unwrap_or(a.len().min(b.len()));
            let line = |l: &[&str]| l.get(n).copied().unwrap_or("(none)").to_string();
            let (x, y) = (line(&a), line(&b));
            let same = x.chars().zip(y.chars()).take_while(|(p, q)| p == q).count();
            let cut = |s: &str| {
                let s: String = s.chars().skip(same.saturating_sub(40)).collect();
                short(&s)
            };
            println!("FIX\t{id}\t{title}\n  -{}\n  +{}", cut(&x), cut(&y));
        }
    }
}
