//! Random, broken and very long wikitext through everything that reads or changes it.
use crate::{
    article, assessment, check, cite, disambig, ideas, links, merge, problemlist, rules, scan,
    source, templatehelp, templates, tidy, translate, vandal, wdwrite,
};
use std::time::Instant;

const FIXES: [&str; 34] = [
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
    "archive_links",
    "wiki_address",
    "isbn",
    "html_marks",
    "entities",
    "link_code",
    "external_link",
    "ref_gap",
    "mark_gap",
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
const PIECES: [&str; 77] = [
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
    "{{Cita web|url=http://a.es|título=T}}",
    "{{Enlace roto|1=",
    "{{Webarchive|url=x}}",
];

fn everything(t: &str) {
    let m = scan::mask(t);
    assert_eq!(m.len(), t.len());
    scan::find(t, &crate::signals::Local::dutch(&["nu", "momenteel"]), 2026);
    for language in ["en", "de", "ja", "ar"] {
        scan::find(t, &crate::signals::Local::of("x", language, &["nu"]), 2026);
    }
    scan::edit_mask(t, true);
    scan::skip(t);
    check::check(t);
    for host in ["", "es.wikipedia.org", "xx.wikipedia.org"] {
        links::locate(t, host);
        links::locate_plain(t, host);
        links::with_archive(
            t,
            "https://web.archive.org/web/2020/http://a.be",
            crate::days::of(2020, 1, 1).unwrap(),
            &crate::sources::styles(host)[0],
            (t, host, "3 May 2009"),
        );
    }
    disambig::choices(t, "Gent");
    disambig::plain(t);
    ideas::from_page(t);
    let _ = problemlist::read(t, "Kop");
    problemlist::title_from(t);
    cite::known(t, &["https://a.be".into()]);
    article::checks(t, "Gent");
    article::with_appendix(t, "{{Appendix}}");
    article::add_in(t, "Nieuw");
    article::footnotes(t, "", &[]);
    assessment::measure(
        "Gent",
        t,
        &crate::signals::Local::dutch(&["nu"]),
        2026,
        &assessment::Known::default(),
    );
    source::readable(t);
    crate::copied::find(t, &[t.into()], "");
    source::is_in_page(t, "Gent en meer");
    templates::file(t, "A.jpg", "B.jpg");
    templatehelp::from_code("A", t);
    crate::templatepage::always_true(t);
    crate::check::check_template(t);
    for i in (0..=t.encode_utf16().count()).step_by(7) {
        templatehelp::spot(t, i);
    }
    vandal::subjects(t);
    vandal::core(t, "Gent");
    wdwrite::sources(t);
    wdwrite::date(t);
    translate::foreign_numbers(t, "1");
    rules::summary::notes_by_hand(t, "Gent");
    rules::unlink::unlink(t, &["a.org".into(), "example.org".into()]);
    for a in [
        "param_set",
        "param_dropped",
        "param_fill",
        "subst",
        "param_rename",
        "remove",
        "rename",
    ] {
        let a = templates::Action {
            template: "Citeer web".into(),
            action: a.into(),
            param: "titel".into(),
            value: "x".into(),
        };
        templates::apply(t, &a);
        templates::add(t, &a, true);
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
        scan::find(t, &crate::signals::Local::dutch(&["nu"]), 2026),
        check::check(t),
        links::locate(t, ""),
        links::locate(t, "es.wikipedia.org"),
        links::locate_plain(t, "es.wikipedia.org"),
        disambig::choices(t, "Gent"),
        ideas::from_page(t),
        problemlist::read(t, "Kop"),
        article::checks(t, "Gent"),
        article::with_appendix(t, "x"),
        article::footnotes(t, t, &[]),
        assessment::measure(
            "Gent",
            t,
            &crate::signals::Local::dutch(&["nu"]),
            2026,
            &assessment::Known::default()
        ),
        source::readable(t),
        templates::every(t),
        templates::file(t, "A.jpg", "B.jpg"),
        rules::unlink::unlink(t, &["a.org".into()]),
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

/// The names of categories and files on a wiki, as the app gets them from the wiki itself. None for the Dutch one.
fn spaces(host: &str) -> Option<rules::Spaces> {
    let (cat, file) = match host.get(..2)? {
        "nl" => return None,
        "de" => ("Kategorie", "Datei"),
        "fr" => ("Catégorie", "Fichier"),
        "es" => ("Categoría", "Archivo"),
        "it" => ("Categoria", "File"),
        "pt" => ("Categoria", "Ficheiro"),
        "pl" => ("Kategoria", "Plik"),
        "sv" => ("Kategori", "Fil"),
        "ru" => ("Категория", "Файл"),
        "zh" => ("Category", "File"),
        "ar" => ("تصنيف", "ملف"),
        "id" => ("Kategori", "Berkas"),
        _ => ("Category", "File"),
    };
    let all = |own: &str, others: &[&str]| -> Vec<String> {
        [own].iter().chain(others).map(|x| x.to_string()).collect()
    };
    Some(rules::Spaces::new(
        &all(cat, &crate::customs::CATEGORIES),
        &all(file, &crate::customs::FILES),
    ))
}

/// What the checks and corrections do with real articles, to read through. `CORPUS` is a JSON file with `[title, text]`:
/// `CORPUS=nl.json cargo test --lib corpus -- --ignored --nocapture`
#[test]
#[ignore = "needs a file with articles"]
fn corpus() {
    let file = std::env::var("CORPUS").expect("CORPUS");
    let all: Vec<(String, String)> = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    let short = |s: &str| s.replace('\n', "⏎").chars().take(160).collect::<String>();
    // WIKI=de or fr: the names and habits of that Wikipedia.
    let host = std::env::var("WIKI").map_or(String::new(), |w| format!("{w}.wikipedia.org"));
    let names = spaces(&host);
    let _names = rules::Temporary::set(names.as_ref(), &host);
    let fits = |id: &str| crate::customs::suits(id, &host);
    for (title, t) in &all {
        let units: Vec<u16> = t.encode_utf16().collect();
        let seen = check::check(t);
        for h in &seen.hints {
            println!("HINT\t{}\t{title}", h.text);
        }
        for e in seen.errors {
            let (from, to) = (
                e.at.saturating_sub(30),
                (e.at + e.long + 60).min(units.len()),
            );
            let around = String::from_utf16_lossy(&units[from..to]);
            println!("CHECK\t{}\t{title}\t{}", e.text, short(&around));
        }
        for id in FIXES.iter().filter(|x| fits(x)) {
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

/// Which templates a translation would lose in the middle of a sentence. The same `CORPUS` and `WIKI` as above.
#[test]
#[ignore = "needs a file with articles"]
fn corpus_translated() {
    lazy!(
        LOST,
        r"[^\n]{0,30}<!-- Sjabloon (.*?) bestaat niet[^\n]{0,30}"
    );
    lazy!(
        NESTED,
        r"(?is)<ref\b[^<>/]*>(?:[^<]|<[^/r]|<r[^e]|</[^r])*<ref\b[^<>]*>"
    );
    let file = std::env::var("CORPUS").expect("CORPUS");
    let language = std::env::var("WIKI").unwrap_or("en".into());
    let all: Vec<(String, String)> = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    for (title, t) in &all {
        let new = crate::translate::convert(t, &Default::default(), &language).0;
        for c in LOST
            .captures_iter(&new)
            .filter(|c| !c[0].starts_with("<!--"))
        {
            println!("LOST\t{}\t{title}\t{}", &c[1], &c[0]);
        }
        for g in NESTED.find_iter(&new).filter(|_| !NESTED.is_match(t)) {
            println!("NESTED\t{title}\t{}", g.as_str().replace('\n', "⏎"));
        }
        for e in check::check(&new).errors {
            if !check::check(t).errors.iter().any(|x| x.text == e.text) {
                println!("NEW\t{}\t{title}", e.text);
            }
        }
    }
}

/// What has to hold for every real article. The same `CORPUS` as above; prints where it does not.
#[test]
#[ignore = "needs a file with articles"]
fn corpus_holds() {
    let file = std::env::var("CORPUS").expect("CORPUS");
    let all: Vec<(String, String)> = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    let mut bad = 0;
    let mut wrong = |what: &str, title: &str, a: &str, b: &str| {
        bad += 1;
        let same = a.chars().zip(b.chars()).take_while(|(p, q)| p == q).count();
        let cut = |s: &str| -> String {
            let s: String = s.chars().skip(same.saturating_sub(50)).take(150).collect();
            s.replace('\n', "⏎")
        };
        println!("{what}\t{title}\n  -{}\n  +{}", cut(a), cut(b));
    };
    // Without WIKI every correction as on the Dutch Wikipedia, whatever the language of the articles.
    let host = std::env::var("WIKI").map_or(String::new(), |w| format!("{w}.wikipedia.org"));
    let _names = rules::Temporary::set(spaces(&host).as_ref(), &host);
    let fits: Vec<&str> = FIXES
        .into_iter()
        .filter(|f| crate::customs::suits(f, &host))
        .collect();
    let task = rules::Task {
        fixes: fits.iter().map(|x| x.to_string()).collect(),
        spaces: spaces(&host),
        host: host.clone(),
        ..Default::default()
    };
    for (title, t) in &all {
        // The first step of the task takes the names away when it is done.
        let _names = rules::Temporary::set(spaces(&host).as_ref(), &host);
        for f in fits.iter().copied() {
            let one = rules::fixes::apply_fix(f, t, title);
            let two = rules::fixes::apply_fix(f, &one, title);
            if one != two {
                wrong(&format!("TWICE {f}"), title, &one, &two);
            }
        }
        // All corrections together must be done after one time too.
        let one = rules::apply(&task, title, t, &[]).text;
        let two = rules::apply(&task, title, &one, &[]).text;
        if one != two {
            wrong("TWICE all", title, &one, &two);
        }
        let (back, _) = article::footnotes(t, t, &[]);
        if back != *t {
            wrong("FOOTNOTES", title, t, &back);
        }
        one_field(t, title, &mut wrong);
        let (mine, theirs) = (format!("Boven.\n{t}"), format!("{t}\nOnder."));
        let both = format!("Boven.\n{t}\nOnder.");
        if merge::merge(t, &mine, &theirs).as_deref() != Some(&both) {
            wrong("MERGE", title, &both, "");
        }
    }
    println!("{bad} in {} articles", all.len());
}
/// Changing one field of a template leaves the others and the rest of the page alone.
fn one_field(t: &str, title: &str, wrong: &mut dyn FnMut(&str, &str, &str, &str)) {
    let fields = |t: &str| -> Vec<(String, String)> {
        let s = templates::every(t).into_iter().next();
        s.map_or(vec![], |s| {
            let value = |p: &templates::Param| t[p.after_is.unwrap_or(p.begin)..p.end].trim();
            let all = s.params.iter().map(|p| (p.name.clone(), value(p).into()));
            all.collect()
        })
    };
    for s in templates::every(t).into_iter().take(60) {
        let old = &t[s.begin..s.end];
        let mut was = fields(old);
        // Of a field that is there twice, the last one counts.
        let mut seen = std::collections::HashSet::new();
        let all = was.len();
        was.reverse();
        was.retain(|x| seen.insert(x.0.clone()));
        was.reverse();
        if templatehelp::build(old, &s.name, &was, false) != old {
            wrong("SAME", title, old, "");
        }
        for (n, (name, _)) in was.iter().enumerate().take(12) {
            if was.len() < all {
                continue;
            }
            let new = templatehelp::build(old, &s.name, &[(name.clone(), "Q".into())], false);
            let mut want = was.clone();
            want[n].1 = "Q".into();
            if fields(&new) != want {
                wrong(&format!("FIELD {name}"), title, old, &new);
            }
        }
    }
}
