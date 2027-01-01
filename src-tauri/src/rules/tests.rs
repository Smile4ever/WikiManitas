use super::categories::*;
use super::fixes::*;
use super::importing::*;
use super::pattern::*;
use super::skip::*;
use super::summary::*;
use crate::templates;

use super::*;
/// Without the wider pattern this takes minutes. Rules on a big page are the slowest part of a task.
/// Everything the app itself writes in a summary is English, and has a Dutch text for the Dutch Wikipedia.
/// Descriptions of an older version were Dutch, and still work.
#[test]
fn summaries_in_english_and_dutch() {
    for f in FIXES {
        assert!(
            phrases::translate(f.short, "en") == f.short
                && (phrases::translate(f.short, "nl") != f.short || f.short == "DEFAULTSORT"),
            "{}",
            f.short
        );
    }
    for (a, b) in [
        ("'x: y' verwijderd (2×)", "'x: y' removed (2×)"),
        ("'x' toegevoegd", "'x' added"),
        ("Jan verwijderd", "Jan verwijderd"),
        ("witruimte aangepast", "whitespace"),
        (
            "archieflinks voor 3 dode links",
            "archive links for 3 dead links",
        ),
    ] {
        assert_eq!(phrases::translate(a, "en"), b);
        assert_eq!(phrases::translate(b, "nl"), a);
    }
    // A list of footnotes is no footnote, and an empty parameter no table.
    assert!(summary::notes("a <references />", "a {{References}} {{x|}}").is_empty());
}
#[test]
fn many_rules_stay_fast() {
    let r = |i: usize| Rule {
        find: format!(r"\b([Ww]oord{i})en(?!s)\b"),
        door: "$1".into(),
        regex: true,
        casesensitive: true,
        on: true,
        ..Default::default()
    };
    let text =
        "Een café in de [[stad]] met woord7en, woord8ens en {{sjabloon|a=b}}.\n".repeat(4000);
    let since = std::time::Instant::now();
    let u = apply(
        &Task::default(),
        "T",
        &text,
        &(0..500).map(r).collect::<Vec<_>>(),
    );
    assert!(u
        .text
        .starts_with("Een café in de [[stad]] met woord7, woord8ens en"));
    assert!(since.elapsed().as_secs() < 30, "{:?}", since.elapsed());
}
#[test]
fn the_wider_pattern_misses_nothing() {
    for (p, text) in [
        (r"(?<!x)a\b", "xa a"),
        (r"(?i)\bk(?=s)", "KS"),
        (r"(\w)\1", "abb"),
        (r"(?>a+)b", "aab"),
        (r"(?m)^\bb$", "a\nb"),
        (r"a\Kb", "ab"),
        (r"\b(?:|c)\b", "c"),
        (r"a\Z", "a"),
    ] {
        let p = Pattern::new(p, 1000).unwrap();
        assert!(
            p.wider.is_some() && p.is_match(text).unwrap(),
            "{:?}",
            p.wider
        );
    }
    assert!(!Pattern::new(r"\ba\b", 1000)
        .unwrap()
        .is_match("ab")
        .unwrap());
    // Nothing to leave out, or something that cannot be made wider.
    assert!(["abc", r"(a)?(?(1)b|c)"]
        .iter()
        .all(|p| Pattern::new(p, 1000).unwrap().wider.is_none()));
}
#[test]
fn keywords_and_order() {
    let t = Task {
        host: "nl.wikipedia.org".into(),
        append_in_text: true,
        append: "{{Bron}}".into(),
        category_added: vec!["Schrijver|%%key%%".into()],
        rules: vec![Rule {
            find: "{{Bron}}".into(),
            door: "%%server%% %%servername%% %%subpagename%%".into(),
            on: true,
            casesensitive: true,
            after: true,
            ..Default::default()
        }],
        templates: vec![templates::Action {
            action: "subst".into(),
            template: "welkom".into(),
            ..Default::default()
        }],
        protecting: false,
        ..Default::default()
    };
    let u = apply(
        &t,
        "Jan Jansen",
        "Tekst {{Welkom|x}}\n\n[[Categorie:Man]]",
        &[],
    );
    assert_eq!(u.text, "Tekst {{subst:Welkom|x}}\n\nhttps://nl.wikipedia.org nl.wikipedia.org Jan Jansen\n\n[[Categorie:Man]]\n[[Categorie:Schrijver|Jansen, Jan]]");
    assert_eq!(
        apply(&t, "Jan Jansen", &u.text, &[])
            .text
            .matches("subst:")
            .count(),
        1
    );
}
#[test]
fn skips_by_result() {
    let r = |a: &str, b: &str| Rule {
        find: a.into(),
        door: b.into(),
        on: true,
        casesensitive: true,
        ..Default::default()
    };
    let why = |t: &Task, old: &str| {
        let u = apply(t, "T", old, &[]);
        skip_result(t, "T", old, &u).unwrap()
    };
    assert_eq!(
        why(
            &Task {
                skip_case: true,
                rules: vec![r("a", "A")],
                ..Default::default()
            },
            "a"
        )
        .as_deref(),
        Some("Only capitals would change")
    );
    assert_eq!(
        why(
            &Task {
                skip_space: true,
                rules: vec![r("a", "a ")],
                ..Default::default()
            },
            "ab"
        )
        .as_deref(),
        Some("Only spaces and line breaks would change")
    );
    assert_eq!(
        why(
            &Task {
                need_rule: true,
                append: "x".into(),
                rules: vec![r("q", "p")],
                ..Default::default()
            },
            "a"
        )
        .as_deref(),
        Some("Find and replace changed nothing")
    );
    assert_eq!(
        why(
            &Task {
                skip_fixes: true,
                fixes: vec!["syntax".into()],
                ..Default::default()
            },
            "[[]]a"
        )
        .as_deref(),
        Some("Only standard corrections")
    );
    let after = Task {
        condition_after: true,
        condition_case: true,
        mag_not_containing: "B".into(),
        rules: vec![r("a", "B")],
        ..Default::default()
    };
    assert_eq!(
        (
            skip(&after, "T", "a").unwrap(),
            why(&after, "a").as_deref(),
            why(&after, "b")
        ),
        (None, Some("Contains excluded text"), None)
    );
    assert!(skip(
        &Task {
            ignore_nobots: true,
            ..Default::default()
        },
        "T",
        "{{nobots}}"
    )
    .unwrap()
    .is_none());
    assert!(skip(
        &Task {
            ignore_nobots: true,
            ..Default::default()
        },
        "T",
        "{{meebezig}}"
    )
    .unwrap()
    .is_some());
    assert!(skip(
        &Task {
            skip_no_links: true,
            ..Default::default()
        },
        "T",
        "x"
    )
    .unwrap()
    .is_some());
}
#[test]
fn categories_and_files_aside() {
    assert_eq!(apply_fix("cat_space", "{{DEFAULTSORT:Jansen}}\n[[ categorie : man |Jansen]] [[Categorie:X| ]] [[Categorie:Y|z]]", "T"), "{{DEFAULTSORT:Jansen}}\n[[categorie:Man]] [[Categorie:X| ]] [[Categorie:Y|z]]");
    assert_eq!(
        templates::file("a [[Bestand:X.jpg|thumb|b]] c", "X.jpg", "<!--"),
        "a <!-- [[Bestand:X.jpg|thumb|b]] --> c"
    );
}
/// What is right on one wiki can be wrong on another.
#[test]
fn german_and_french() {
    let on = |host: &str, cat: &str, file: &str, fix: &str, t: &str| {
        let task = Task {
            spaces: Some(Spaces::new(&[cat.into()], &[file.into()])),
            fixes: vec![fix.into()],
            host: host.into(),
            ..Default::default()
        };
        apply(&task, "T", t, &[]).text
    };
    let de = |fix, t| on("de.wikipedia.org", "Kategorie", "Datei", fix, t);
    let fr = |fix, t| on("fr.wikipedia.org", "Catégorie", "Fichier", fix, t);
    let person =
        "Text.\n\n{{SORTIERUNG:Bach}}\n[[Kategorie:Mann]]\n\n{{Personendaten\n|NAME=Bach\n}}";
    assert_eq!(de("order", person), person);
    assert_eq!(
        de(
            "order",
            "Text.\n\n[[Kategorie:Mann]]\n{{SORTIERUNG:Bach}}\n\n{{Personendaten\n|NAME=Bach\n}}\n"
        ),
        format!("{person}\n")
    );
    let twice = "{{CLEFDETRI:Hugo}}\n[[Catégorie:A|Hugo]]\n[[Catégorie:B|Hugo]]";
    assert_eq!(fr("sorting", twice), twice);
    assert_eq!(
        fr("cat_space", twice),
        "{{CLEFDETRI:Hugo}}\n[[Catégorie:A]]\n[[Catégorie:B]]"
    );
    assert_eq!(de("links", "[[Fuß|Fußß]]"), "[[Fuß]]ß");
    // A space before ; : ? and ! is right in French.
    assert_eq!(fr("mark_gap", "Oui , non ? Si !"), "Oui, non ? Si !");
    assert_eq!(fr("links", "[[Fuß|Fußß]]"), "[[Fuß|Fußß]]");
    let new = Task {
        spaces: Some(Spaces::new(&["Kategorie".into()], &[])),
        category_added: vec!["Neu".into()],
        ..Default::default()
    };
    assert_eq!(
        apply(&new, "T", "Text.\n\n{{Personendaten|NAME=X}}\n", &[]).text,
        "Text.\n\n[[Kategorie:Neu]]\n\n{{Personendaten|NAME=X}}\n"
    );
    assert_eq!(
        apply(&new, "T", "[[Kategorie:A]] <!-- a -->\n", &[]).text,
        "[[Kategorie:A]] <!-- a -->\n[[Kategorie:Neu]]\n"
    );
}
#[test]
fn other_wiki() {
    let r = Some(Spaces::new(
        &["Catégorie".into(), "Category".into()],
        &["Fichier".into()],
    ));
    let task = Task {
        spaces: r,
        category_added: vec!["Catégorie:Nouveau".into()],
        category_removed: vec!["Vieux".into()],
        cat_replace: vec!["a > b".into()],
        fixes: vec!["duplicate_cat".into()],
        rules: vec![Rule {
            find: "chat".into(),
            door: "chien".into(),
            on: true,
            casesensitive: true,
            ..Default::default()
        }],
        ..Default::default()
    };
    let u = apply(&task, "T", "Un chat. [[Fichier:chat.jpg|vignette|x]]\n\n[[Catégorie:A|tri]]\n[[catégorie:Vieux]]\n[[Category:A]]", &[]);
    assert_eq!(
        u.text,
        "Un chien. [[Fichier:chat.jpg|vignette|x]]\n\n[[Catégorie:B|tri]]\n[[Catégorie:Nouveau]]\n"
    );
    assert_eq!(summary(&task, "T", &u.actions, "de"), "chat → chien; doppelte Kategorie entfernt; Kategorie A → B; Kategorie Vieux entfernt; Kategorie Nouveau hinzugefügt");
    assert_eq!(summary(&task, "T", &u.actions, "en"), u.actions.join("; "));
    assert_eq!(summary(&task, "T", &u.actions, "nl"), "chat → chien; dubbele categorie weg; categorie A → B; categorie Vieux verwijderd; categorie Nouveau toegevoegd");
    assert_eq!(summary(&task, "T", &u.actions, "en"), "chat → chien; removed duplicate category; category A → B; category Vieux removed; category Nouveau added");
    // After that, the home wiki applies again.
    assert_eq!(category_added("x", "Y"), "x\n\n[[Categorie:Y]]");
}
fn r(find: &str, door: &str, regex: bool) -> Rule {
    Rule {
        find: find.into(),
        door: door.into(),
        regex,
        casesensitive: true,
        on: true,
        ..Default::default()
    }
}
fn t(rules: Vec<Rule>) -> Task {
    Task {
        rules,
        ..Default::default()
    }
}

#[test]
fn protects_and_replaces() {
    let text = "Een pagina's {{x|fout}} en fout.<ref>fout</ref> [[fout|tekst]] https://a.be/fout <nowiki>fout</nowiki> „fout” [[a|fout]]";
    let u = apply(&t(vec![r("fout", "goed", false)]), "A", text, &[]);
    assert_eq!(u.text, "Een pagina's {{x|fout}} en goed.<ref>fout</ref> [[fout|tekst]] https://a.be/fout <nowiki>fout</nowiki> „fout” [[a|goed]]");
    assert_eq!(u.actions, ["fout → goed (2×)"]);
    let u = apply(
        &Task {
            protecting: false,
            ..t(vec![r("fout", "goed", false)])
        },
        "A",
        "{{x|fout}} <nowiki>fout</nowiki>",
        &[],
    );
    assert_eq!(u.text, "{{x|goed}} <nowiki>fout</nowiki>");
}
/// "Replace everywhere" begins with a rule without a replacement, which is off: it removes nothing.
#[test]
fn a_rule_that_is_off_does_nothing() {
    let off = Rule {
        on: false,
        ..r("cofee", "", false)
    };
    let u = apply(&t(vec![off]), "A", "A cup of cofee.", &[]);
    assert_eq!((u.text.as_str(), u.actions.len()), ("A cup of cofee.", 0));
}
#[test]
fn protection_per_rule() {
    let own = |protect: &str, r: Rule| Rule {
        protect: protect.into(),
        ..r
    };
    let go = |protecting: bool, rule: Rule, text: &str| {
        let t = Task {
            protecting,
            ..t(vec![rule])
        };
        apply(&t, "A", text, &[]).text
    };
    let rule = || r("bad", "good", false);
    let text = "bad {{x|bad}} <!-- bad --> https://web.archive.org/web/1/http://a.be/bad";
    let safe = "good {{x|bad}} <!-- bad --> https://web.archive.org/web/1/http://a.be/bad";
    let open = safe.replace("x|bad", "x|good");
    // "" and anything unknown go by the task; archive links always do.
    for (task, protect, out) in [
        (true, "", safe),
        (true, "?", safe),
        (true, "no", &open),
        (false, "", &open),
        (false, "yes", safe),
    ] {
        assert_eq!(
            go(task, own(protect, rule()), text),
            out,
            "{task} {protect}"
        );
        // A group gives it to its subrules.
        let group = Rule {
            sub: vec![rule()],
            ..own(protect, r("", "", false))
        };
        assert_eq!(go(task, group, text), out, "group: {task} {protect}");
        // A subrule goes before its group.
        let group = Rule {
            sub: vec![own("yes", rule())],
            ..own(protect, r("", "", false))
        };
        assert_eq!(go(task, group, text), safe);
    }
    // In a template the text itself is free, also for a group. With "yes" that goes for what is in it.
    let page = "bad {{x|bad|y={{z|bad}}<ref>bad</ref>}}";
    let all = "bad {{x|good|y={{z|good}}<ref>good</ref>}}";
    let some = "bad {{x|good|y={{z|bad}}<ref>bad</ref>}}";
    for (protect, out) in [("", all), ("no", all), ("yes", some)] {
        let inside = |r: Rule| Rule {
            in_template: "x".into(),
            ..own(protect, r)
        };
        assert_eq!(go(true, inside(rule()), page), out, "{protect}");
        let group = inside(Rule {
            sub: vec![rule()],
            ..r("", "", false)
        });
        assert_eq!(go(true, group, page), out, "group: {protect}");
    }
    let group = Rule {
        in_template: "x".into(),
        sub: vec![own("yes", rule())],
        ..r("", "", false)
    };
    assert_eq!(go(true, group, page), some);
    // In a text that was found, subrules are free unless they say otherwise.
    for (protect, out) in [("", "a good {{x|good}}"), ("yes", "a good {{x|bad}}")] {
        let found = Rule {
            sub: vec![own(protect, rule())],
            ..own("no", r("a .*", "", true))
        };
        assert_eq!(go(true, found, "a bad {{x|bad}}"), out);
    }
    // Rules from before this option.
    let earlier: Rule = serde_json::from_str(r#"{"find":"a"}"#).unwrap();
    assert_eq!(earlier.protect, "");
}
#[test]
fn says_which_hits_were_skipped() {
    let run = |t: &Task, text: &str| {
        let u = apply(t, "A", text, &[]);
        (super::replace::why(t, "A", text, &u), u)
    };
    let one = |rule: Rule, text: &str| run(&t(vec![rule]), text).0;
    let bad = || r("bad", "good", false);
    let (says, u) = run(&t(vec![bad()]), "{{x|bad}} <ref>bad</ref> <!-- bad -->");
    assert_eq!(says, "Skipped 2 hits in protected text.");
    // It is no change and no warning.
    assert!(u.actions.is_empty() && u.notes.is_empty() && u.causes.is_empty() && !u.substantive);
    // Code, comments and hits that would stay the same do not count.
    assert_eq!(one(bad(), "<!-- bad --> <nowiki>bad</nowiki>"), "");
    assert_eq!(one(r("[Gg]ood", "good", true), "{{x|good}}"), "");
    // Repeating does not count the same hits again, and what is left at the end counts.
    let again = Rule {
        repeat: 9,
        ..r("aa", "a", false)
    };
    let (says, u) = run(&t(vec![again]), "aaaa {{x|aa}}");
    assert_eq!(
        (says.as_str(), u.text.as_str()),
        ("Skipped 1 hits in protected text.", "a {{x|aa}}")
    );
    // Rules together, and subrules of a hit that was skipped.
    let group = Rule {
        sub: vec![bad(), r("worse", "better", false)],
        ..r("", "", false)
    };
    assert_eq!(
        one(group, "{{x|bad worse}}"),
        "Skipped 2 hits in protected text."
    );
    let found = |s: &str| Rule {
        sub: vec![r(s, "x", false)],
        ..r("a.*", "", true)
    };
    assert_eq!(
        one(found("b"), "a {{b}}"),
        "Skipped 1 hits in protected text."
    );
    assert_eq!(one(found("c"), "a {{b}}"), "");
    // Archive links.
    let text = "{{x|http://a.be}} https://web.archive.org/web/1/http://a.be";
    let link = || r("http://a.be", "http://b.be", false);
    assert_eq!(
        one(link(), text),
        "Skipped 1 hits in protected text. Left 1 hits in archive links alone."
    );
    let free = Task {
        protecting: false,
        ..t(vec![link()])
    };
    assert_eq!(run(&free, text).0, "Left 1 hits in archive links alone.");
    // Other capitals: only if there is nothing else to say, and only where the rule may work.
    let other = "Found 1 hits with other upper or lower case.";
    assert_eq!(one(bad(), "Bad {{x|Bad}}"), other);
    assert_eq!(one(bad(), "bad Bad"), "");
    assert_eq!(one(r("wiki", "Wiki", false), "A Wiki"), "");
    assert_eq!(one(r("bad", "good", true), "Bad"), "");
}
#[test]
fn leaves_archive_links_alone() {
    let old = "http://www.a.be/x.html";
    let text = "A<ref>[http://www.a.be/x.html B]. [https://web.archive.org/web/2009/http://www.a.be/x.html Gearchiveerd].</ref> {{Citeer web|url=http://www.a.be/x.html|archiefurl=//archive.ph/2012/http://www.a.be/x.html}} http://arquivo.pt/wayback/1/http://www.a.be/x.html";
    let go = |archives: bool, rule: Rule| {
        let t = Task {
            protecting: false,
            archives,
            ..t(vec![rule])
        };
        apply(&t, "A", text, &[]).text
    };
    let updated = go(true, r(old, "https://b.be/nl", false));
    assert_eq!(updated, "A<ref>[https://b.be/nl B]. [https://web.archive.org/web/2009/http://www.a.be/x.html Gearchiveerd].</ref> {{Citeer web|url=https://b.be/nl|archiefurl=//archive.ph/2012/http://www.a.be/x.html}} http://arquivo.pt/wayback/1/http://www.a.be/x.html");
    // Switched off, everything changes.
    assert!(!go(false, r(old, "https://b.be/nl", false)).contains(old));
    // Within a template, and in a subrule.
    let inside = Rule {
        in_template: "Citeer web".into(),
        ..r(old, "https://b.be/nl", false)
    };
    let group = Rule {
        sub: vec![r(old, "https://b.be/nl", false)],
        ..r("", "", false)
    };
    assert_eq!(go(true, inside).matches(old).count(), 4);
    assert_eq!(go(true, group), updated);
    // A task from before this option has it on.
    let earlier: Task = serde_json::from_str(r#"{"protecting":false}"#).unwrap();
    assert!(earlier.archives && !earlier.protecting);
}
#[test]
fn dotnet_groups_and_lookbehind() {
    assert_eq!(
        apply(
            &t(vec![r(r"(\w+)-(\w+)", "$2s ${1} $$ $&", true)]),
            "A",
            "aa-bb",
            &[]
        )
        .text,
        "bbs aa $ aa-bb"
    );
    assert_eq!(
        apply(
            &t(vec![r(r"(?<=nr )\d+", "%%title%%\\n", true)]),
            "Gent",
            "nr 12.",
            &[]
        )
        .text,
        "nr Gent\n."
    );
    let u = apply(&t(vec![r("(", "", true)]), "A", "x", &[]);
    assert!(u.notes[0].contains("not a valid"));
    assert_eq!(u.text, "x");
    assert_eq!(
        apply(&t(vec![r("(", "[", false)]), "A", "é(", &[]).text,
        "é["
    );
    assert_eq!(
        apply(&t(vec![r("$", "kost $5", false)]), "A", "a $", &[]).text,
        "a kost $5"
    );
}
#[test]
fn links_the_ai_writes() {
    let new = "de [[Geometry shader|''geometry shader'']] en [[Auto|auto]]";
    assert_eq!(
        plain_links("", new, "", ""),
        "de ''[[geometry shader]]'' en [[auto]]"
    );
    // What was there stays, and so does a link between marks that are outside the edit.
    assert_eq!(plain_links(new, new, "", ""), new);
    let link = "[[Auto|''auto'']]";
    assert_eq!(plain_links("", link, "x ''", "'' y"), link);
    assert_eq!(plain_links("", link, "x ", " y"), "''[[auto]]''");
}
#[test]
fn safe_corrections() {
    for (id, a, b) in [
            ("external_link", "[[http://a.be tekst]] [[http://a.be]]", "[http://a.be tekst] [http://a.be]"),
            ("web_address", "[http//a.org x] |url=http:/a.org/b http://https://b.org htp://c.org https://web.archive.org/web/2009/http:/d.org", "[http://a.org x] |url=http://a.org/b https://b.org http://c.org https://web.archive.org/web/2009/http:/d.org"),
            ("web_address", "https://web.archive.org/web/2009/http://a.org/ en http//www", "https://web.archive.org/web/2009/http://a.org/ en http//www"),
            ("wiki_address", "[https://nl.wikipedia.org/wiki/Gent Gent] [http://nl.m.wikipedia.org/wiki/Gent_(stad)#Kop de stad] [https://en.wikipedia.org/wiki/Caf%C3%A9 het café]", "[[Gent]] [[Gent (stad)#Kop|de stad]] [[:en:Café|het café]]"),
            ("wiki_address", "[https://nl.wikipedia.org/wiki/Categorie:Gent cat] <ref>[https://nl.wikipedia.org/wiki/Gent Gent]</ref> [https://nl.wikipedia.org/wiki/Gent?x=1 y]", "[[:Categorie:Gent|cat]] <ref>[https://nl.wikipedia.org/wiki/Gent Gent]</ref> [https://nl.wikipedia.org/wiki/Gent?x=1 y]"),
            ("isbn", "ISBN: 90-284-2697-8, ISBN-13: 978 90 284 2697 8 en ISBN 9028426978 |isbn=90-284-2697-8 http://a.org/ISBN:9028426978", "ISBN 90-284-2697-8, ISBN 978 90 284 2697 8 en ISBN 9028426978 |isbn=90-284-2697-8 http://a.org/ISBN:9028426978"),
            ("html_marks", "<b>vet</b> en <I>schuin</I>, '<b>x</b>' <b>a</i> <nowiki><b>y</b></nowiki>", "'''vet''' en ''schuin'', '<b>x</b>' <b>a</i> <nowiki><b>y</b></nowiki>"),
            ("template_spaces", "{{appendix}}\n{{ appendix |2=x}}\n{{appendixbox}} <nowiki>{{appendix}}</nowiki> [[appendix]]", "{{Appendix}}\n{{ Appendix |2=x}}\n{{appendixbox}} <nowiki>{{appendix}}</nowiki> [[appendix]]"),
            ("entities", "Caf&eacute; 1940&ndash;1945 &nbsp;&lt;b&gt; &amp; http://a.org/?a&copy;b &onzin;", "Café 1940–1945 &nbsp;&lt;b&gt; &amp; http://a.org/?a&copy;b &onzin;"),
            ("link_code", "[[Gent_(stad)]] [[Caf%C3%A9|x]] [[A_b#c_d]] [[Bestand:a_b.jpg]] [[100%]] [[a%5Bb]] [[mod_python]]", "[[Gent (stad)]] [[Café|x]] [[A b#c_d]] [[Bestand:a_b.jpg]] [[100%]] [[a%5Bb]] [[mod_python]]"),
            ("ref_gap", "Zin. <ref>a</ref> En <ref>b</ref>", "Zin.<ref>a</ref> En <ref>b</ref>"),
            ("mark_gap", "Zin , met [[link]] . En nu ? Ja !\nEinde .<ref>a , b</ref>", "Zin, met [[link]]. En nu? Ja!\nEinde.<ref>a , b</ref>"),
            ("mark_gap", "Schaal 1 : 100, .NET, wat ... en \"zo , zo\"\n; term : uitleg\n| a , b", "Schaal 1 : 100, .NET, wat ... en \"zo , zo\"\n; term : uitleg\n| a , b"),
            ("links", "In [[Reiziger in muziek | Reiziger in Muziek]] en zie[[A| b]].", "In [[Reiziger in muziek|Reiziger in Muziek]] en zie[[A| b]]."),
            ("br", "a</br>b<br\\>c<br>d", "a<br />b<br />c<br>d"),
            ("links", "[[Gent|Gent]] [[Gent|gent]] [[Auto|auto's]] [[Boom|bomen]] [[Fiets|fietsen]] [[A|B]] <nowiki>[[A|A]]</nowiki>", "[[Gent]] [[gent]] [[Auto|auto's]] [[Boom|bomen]] [[fiets]]en [[A|B]] <nowiki>[[A|A]]</nowiki>"),
            ("links", "de [[Geometry shader|''geometry shader'']], [[Fiets|'''fietsen''']] [[A|''b'']] [[A|''a'''s]] ''[[A|''a'']]'' [[A|''a'']]tje", "de ''[[geometry shader]]'', '''[[fiets]]en''' [[A|''b'']] [[A|''a'''s]] ''[[A|''a'']]'' [[A|''a'']]tje"),
            ("namespace", "[[File:a.jpg]] [[category: B]] [[Image:c.png]]", "[[Bestand:a.jpg]] [[Categorie:B]] [[Bestand:c.png]]"),
            ("headings", "==Kop==\n===  Sub ===\n== a = b ==\n==x===", "== Kop ==\n=== Sub ===\n== a = b ==\n==x==="),
            ("blanklines", "a  \n\n\n\n\nb", "a\n\nb"),
            ("blanklines", "{{Zijbalk}}\n{{Infobox X\n| naam = \n}}'''Brussel''' is een stad.", "{{Zijbalk}}\n{{Infobox X\n| naam = \n}}\n'''Brussel''' is een stad."),
            ("blanklines", "{{Infobox X\n| a = {{Y\n| b = 1\n}} km\n}} De stad", "{{Infobox X\n| a = {{Y\n| b = 1\n}} km\n}}\nDe stad"),
            // In a sentence, behind a template on one line, and on a template page it stays.
            ("blanklines", "Het is {{X\n| a = 1\n}}km ver.", "Het is {{X\n| a = 1\n}}km ver."),
            ("blanklines", "{{Taal|en}}tekst", "{{Taal|en}}tekst"),
            ("blanklines", "{{X\n| a = 1\n}}tekst<noinclude>b</noinclude>", "{{X\n| a = 1\n}}tekst<noinclude>b</noinclude>"),
            ("blanklines", "Zin.\n\n{{Appendix}}\n{{Navigatie A}}\n[[Categorie:A]]\n[[Categorie:B]]", "Zin.\n\n{{Appendix}}\n{{Navigatie A}}\n\n[[Categorie:A]]\n[[Categorie:B]]"),
            ("blanklines", "{{Infobox X \n| naam = Jan\n| officiële uitslag = \n| land = \n}}\nZin. \nNog een.", "{{Infobox X\n| naam = Jan\n| officiële uitslag = \n| land = \n}}\nZin.\nNog een."),
            ("template_spaces", "{{Infobox X\n| naam=Jan\n| officiële uitslag = \n| land = \n}}", "{{Infobox X\n| naam = Jan\n| officiële uitslag = \n| land = \n}}"),
            ("blanklines", "Zin.\n{{Appendix|2=\nx\n}}\n{{DEFAULTSORT:X}}\n[[Categorie:A]]\n", "Zin.\n{{Appendix|2=\nx\n}}\n\n{{DEFAULTSORT:X}}\n[[Categorie:A]]\n"),
            ("blanklines", "Zin.\n\n{{Appendix}}\n\n[[Categorie:A]]\n", "Zin.\n\n{{Appendix}}\n\n[[Categorie:A]]\n"),
            ("blanklines", "{{Tabel}}<noinclude>\n[[Categorie:A]]</noinclude>", "{{Tabel}}<noinclude>\n[[Categorie:A]]</noinclude>"),
            ("blanklines", "Een  zin met   gaten. \nEn \"een  citaat\".\n*  punt", "Een zin met gaten.\nEn \"een citaat\".\n* punt"),
            ("blanklines", "{{X\n| a    = 1\n| bcd  = 2\n}}\n  zo  laten\n<pre>a  b</pre>", "{{X\n| a    = 1\n| bcd  = 2\n}}\n  zo  laten\n<pre>a  b</pre>"),
            ("duplicate_word", "in de de stad, de van der Berg, dat dat", "in de stad, de van der Berg, dat dat"),
            ("duplicate_word", "[[dorp]]en en [[boerderij]]en, ''dorp''en en, en en ook een een huis", "[[dorp]]en en [[boerderij]]en, ''dorp''en en, en ook een huis"),
            ("duplicate_word", "de de-escalatie, en en/of, omdat het het grootste is, komt voor voor 1900", "de de-escalatie, en en/of, omdat het het grootste is, komt voor voor 1900"),
            ("duplicate_cat", "x\n[[Categorie:A]]\n[[Categorie:C]]\n[[categorie:a|z]]\n[[Categorie:B]]\n[[Categorie:C|c]]\n[[Categorie:A]]", "x\n[[Categorie:A|z]]\n[[Categorie:C|c]]\n[[Categorie:B]]\n"),
        ] {
            assert_eq!(apply_fix(id, a, "T"), b, "{id}");
            assert_eq!(apply_fix(id, b, "T"), b, "{id} is stabiel");
        }
}
#[test]
fn categories_editing() {
    let task = Task {
        category_added: vec!["Nieuw".into(), "B".into()],
        category_removed: vec!["Categorie:Weg".into()],
        cat_replace: vec!["a > Categorie:c".into()],
        ..Default::default()
    };
    let u = apply(
        &task,
        "T",
        "tekst\n\n[[Categorie:A|sort]]\n[[Categorie:Weg]]\n[[Categorie:B]]",
        &[],
    );
    assert_eq!(
        u.text,
        "tekst\n\n[[Categorie:C|sort]]\n[[Categorie:B]]\n[[Categorie:Nieuw]]"
    );
    assert_eq!(apply(&task, "T", &u.text, &[]).actions.len(), 0);
    assert_eq!(
        apply(
            &Task {
                category_added: vec!["X".into()],
                ..Default::default()
            },
            "T",
            "a",
            &[]
        )
        .text,
        "a\n\n[[Categorie:X]]"
    );
}
#[test]
fn conditions_and_cosmetic() {
    let task = Task {
        must_containing: "Infobox".into(),
        ..Default::default()
    };
    assert!(skip(&task, "T", "niets").unwrap().is_some());
    assert!(skip(&task, "T", "{{infobox}}").unwrap().is_none());
    assert_eq!(
        skip(&Task::default(), "T", "#DOORVERWIJZING [[A]]")
            .unwrap()
            .unwrap(),
        "Redirect"
    );
    assert!(
        !apply(
            &Task {
                fixes: vec!["headings".into()],
                ..Default::default()
            },
            "A",
            "==K==",
            &[]
        )
        .substantive
    );
    assert!(!notes("{{a}}", "{{a}").is_empty());
    assert!(notes("{{a", "{{a b").is_empty());
}
#[test]
fn imports_awb() {
    let v = importfile(
        r#"<Replacement><Find>a&lt;b</Find> <Replace>c</Replace><Comment /><IsRegex>true</IsRegex><Enabled>true</Enabled><Minor>true</Minor><RegularExpressionOptions>IgnoreCase Singleline</RegularExpressionOptions></Replacement>
            <Typo word="Definitief" find="\b([Dd])efinitif\b" replace="$1efinitief" />"#,
    );
    assert_eq!(
        (v[0].find.as_str(), v[0].casesensitive, v[0].minor),
        ("(?s)a<b", false, true)
    );
    assert_eq!(
        apply(&t(v), "A", "Het is definitif.", &[]).text,
        "Het is definitief."
    );
}
#[test]
fn advanced_rules() {
    let base = |z: &str, d: &str| Rule {
        find: z.into(),
        door: d.into(),
        casesensitive: true,
        on: true,
        ..Default::default()
    };
    let mut x = base("a", "b");
    x.in_template = "infobox".into();
    assert_eq!(
        apply(
            &t(vec![x.clone()]),
            "T",
            "a {{Infobox|k=a {{infobox|a}}}} {{x|a}}",
            &[]
        )
        .text,
        "a {{Infobox|k=b {{infobox|b}}}} {{x|a}}"
    );
    x.asif_contains = "k=".into();
    assert_eq!(
        apply(&t(vec![x]), "T", "{{infobox|k=a}} {{infobox|a}}", &[]).text,
        "{{infobox|k=b}} {{infobox|a}}"
    );
    let outside = Rule {
        regex: true,
        sub: vec![base("x", "y")],
        ..base(r"\([^)]*\)", "")
    };
    assert_eq!(
        apply(&t(vec![outside]), "T", "x (x en x) x", &[]).text,
        "x (y en y) x"
    );
    assert_eq!(
        apply(
            &t(vec![Rule {
                repeat: 10,
                ..base("aa", "a")
            }]),
            "T",
            "aaaaa",
            &[]
        )
        .text,
        "a"
    );
    assert_eq!(
        apply(
            &t(vec![Rule {
                asif_not_contains: "stop".into(),
                ..base("a", "b")
            }]),
            "T",
            "a stop",
            &[]
        )
        .text,
        "a stop"
    );
    assert_eq!(
        errors(
            &Rule {
                sub: vec![Rule {
                    regex: true,
                    ..base("(", "")
                }],
                ..base("a", "")
            },
            0
        )
        .len(),
        1
    );
}
#[test]
fn links_the_first_mention() {
    // As newtask.js writes it.
    let link = Rule {
        once: true,
        asif_not_contains: r"\[\[\s*[Gg]ent \(stad\)\s*[|\]#]|'''[Gg]ent'''".into(),
        ..r(
            r"(?m)(?<![\p{L}\p{N}-])[Gg]ent(?![\p{L}\p{N}-])(?![^\[\]\n]*\])(?!.*==\s*$)",
            "[[Gent (stad)|$&]]",
            true,
        )
    };
    let go = |text: &str| apply(&t(vec![link.clone()]), "T", text, &[]).text;
    assert_eq!(go("== Gent ==\n{{x|Gent}} [[A|in Gent]] Gentse en Oud-Gent. In Gent, ja Gent."), "== Gent ==\n{{x|Gent}} [[A|in Gent]] Gentse en Oud-Gent. In [[Gent (stad)|Gent]], ja Gent.");
    for same in [
        "Gent en [[Gent (stad)|G]]",
        "'''Gent''' is een stad. Gent",
        "[http://a.be Uit Gent]",
    ] {
        assert_eq!(go(same), same);
    }
}
#[test]
fn new_corrections() {
    for (id, a, b) in [
            ("duplicate_refs", "a<ref>Een lange bron, blz. 3</ref> b<ref name=x>Een lange bron, blz. 3</ref> c<ref>Een lange bron, blz. 3</ref> d<ref>Idem, blz. 3 van dat</ref><ref>Idem, blz. 3 van dat</ref>",
             "a<ref name=\"x\">Een lange bron, blz. 3</ref> b<ref name=\"x\" /> c<ref name=\"x\" /> d<ref>Idem, blz. 3 van dat</ref><ref>Idem, blz. 3 van dat</ref>"),
            ("duplicate_refs", "a<ref name=\"Bron1\">iets anders dat lang is</ref><ref>Een lange bron, blz. 3</ref><ref>Een lange bron, blz. 3</ref>",
             "a<ref name=\"Bron1\">iets anders dat lang is</ref><ref name=\"Bron2\">Een lange bron, blz. 3</ref><ref name=\"Bron2\" />"),
            ("dates", "Op 03 Mei 2009 en 1 Mei, „3 Mei 2009”.", "Op 3 mei 2009 en 1 Mei, „3 Mei 2009”."),
            ("dates", "{|\n| style=text-align:right| 24 Februari 2014<ref>[http://a.be 9 April 2014]</ref>\n|}", "{|\n| style=text-align:right| 24 februari 2014<ref>[http://a.be 9 April 2014]</ref>\n|}"),
            ("dates", "{{X|datum=\n{|\n| 9 April 2014\n|}}}\n{{Y|z=9 April 2014\n|}}", "{{X|datum=\n{|\n| 9 April 2014\n|}}}\n{{Y|z=9 April 2014\n|}}"),
            ("dates", "Dat was in Maart 2014. Mei 2015 was warm, zegt de Mars April 2016.", "Dat was in maart 2014. Mei 2015 was warm, zegt de Mars April 2016."),
            ("citationdates", "{{Citeer web|url=u|datum=2009-05-03|bezochtdatum = May 4, 2010 |archiefdatum=2009-13-01}} {{X|datum=2009-05-03}}", "{{Citeer web|url=u|datum=2009-05-03|bezochtdatum = 2010-05-04 |archiefdatum=2009-13-01}} {{X|datum=2009-05-03}}"),
            ("sorting", "x\n[[Categorie:A|Jansen, Jan]]\n[[Categorie:B|Jansen, Jan]]", "x\n{{DEFAULTSORT:Jansen, Jan}}\n[[Categorie:A]]\n[[Categorie:B]]"),
            ("sorting", "[[Categorie:A| Lijst]]\n[[Categorie:B| Lijst]]", "[[Categorie:A| Lijst]]\n[[Categorie:B| Lijst]]"),
            ("cat_space", "[[Categorie:A| 01 ]]\n{{DEFAULTSORT:Kerk}}\n[[Categorie:B| Kerk]]", "[[Categorie:A| 01]]\n{{DEFAULTSORT:Kerk}}\n[[Categorie:B| Kerk]]"),
            ("sorting", "[[Categorie:A|Jansen]]\n[[Categorie:B]]", "[[Categorie:A|Jansen]]\n[[Categorie:B]]"),
        ] {
            assert_eq!(apply_fix(id, a, "T"), b, "{id}");
            assert_eq!(apply_fix(id, b, "T"), b, "{id} is stabiel");
        }
}
#[test]
fn spelling_and_skipping() {
    let v = importfile(
        r#"<Typo word="x" find="\bdefinitif\b" replace="definitief" /><Typo word="y" find="\bgent\b" replace="Gent" /><Typo word="z" find="(?<a>x)yz" replace="${a}" />"#,
    );
    assert_eq!((v.len(), v[2].find.as_str()), (3, "(?<a>x)yz"));
    let u = apply(&Task::default(), "gent", "gent is definitif", &v);
    assert_eq!(
        (u.text.as_str(), u.actions[0].as_str()),
        ("gent is definitief", "spelling: definitif → definitief")
    );
    assert_eq!(
        skip(&Task::default(), "T", "{{under construction|x}} a")
            .unwrap()
            .unwrap(),
        "Contains the template Under construction"
    );
    let t: Task = serde_json::from_str(
        r#"{"min_chars":null,"max_chars":2.6,"recent_hours":-1,"rules":[{"repeat":null}]}"#,
    )
    .unwrap();
    assert_eq!(
        (t.min_chars, t.max_chars, t.recent_hours, t.rules[0].repeat),
        (0, 3, 0, 0)
    );
    // The title is text in a pattern, also with signs that mean something there.
    let r = Rule {
        find: r"%%title%%(\d)".into(),
        door: "%%title%%-$1".into(),
        regex: true,
        on: true,
        ..Default::default()
    };
    assert_eq!(
        apply(
            &Task {
                rules: vec![r],
                ..Default::default()
            },
            "C++ ($1)",
            "x C++ ($1)5 x",
            &[]
        )
        .text,
        "x C++ ($1)-5 x"
    );
    assert!(skip(
        &Task {
            must_containing: "%%title%%".into(),
            ..Default::default()
        },
        "Gent",
        "Gent"
    )
    .unwrap()
    .is_none());
    assert!(skip(
        &Task {
            min_chars: 5,
            ..Default::default()
        },
        "T",
        "abc"
    )
    .unwrap()
    .is_some());
}
#[test]
fn skips_disambiguation_pages() {
    // Tasks from before this option skip them too.
    let t: Task = serde_json::from_str("{}").unwrap();
    for x in [
        "X kan zijn:\n* [[A]]\n{{dp}}",
        "{{Dp|naam}}",
        "{{Sjabloon:dp}}",
        "{{disambig}}",
        "{{DP}}",
    ] {
        assert_eq!(
            skip(&t, "T", x).unwrap().as_deref(),
            Some("Disambiguation page"),
            "{x}"
        );
    }
    for x in [
        "{{Zie dp}} tekst",
        "<nowiki>{{dp}}</nowiki>",
        "[[X (doorverwijspagina)]]",
    ] {
        assert_eq!(skip(&t, "T", x).unwrap(), None, "{x}");
    }
    assert_eq!(
        skip(
            &Task {
                dp_skip: false,
                ..t
            },
            "T",
            "{{dp}}"
        )
        .unwrap(),
        None
    );
}
#[test]
fn a_footnote_you_remove_yourself_is_no_problem() {
    let old = "a<ref>x</ref> b<ref>y</ref> c";
    assert_eq!(
        notes(old, "a<ref>x</ref> b, and more c"),
        ["A footnote has disappeared."]
    );
    assert_eq!(
        notes(old, "a, b and c, a bit longer now"),
        ["2 footnotes have disappeared."]
    );
    assert!(notes_by_hand(old, "a<ref>x</ref> b, and more c").is_empty());
    assert!(notes_by_hand(old, "a, b and c, a bit longer now").is_empty());
    assert_eq!(
        notes_by_hand(old, "a [[b and c, a bit longer now"),
        ["Opening and closing brackets of links are no longer balanced."]
    );
}

#[test]
fn links_to_a_site_and_a_template_that_is_missing() {
    let t = Task {
        unlink: vec!["spam.example".into(), "other.example".into()],
        templates: vec![templates::Action {
            action: "add".into(),
            template: "WikiProject Food".into(),
            value: "class=stub".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let u = apply(
        &t,
        "Talk:Coffee",
        "{{Talk header}}\n* http://spam.example\nx",
        &[],
    );
    assert_eq!(
        u.text,
        "{{Talk header}}\n{{WikiProject Food|class=stub}}\n\nx"
    );
    let english = |x: &str| summary::summary(&t, "Talk:Coffee", &[x.to_string()], "en");
    assert!(
        english(&u.actions[0]).contains("removed links to spam.example"),
        "{:?}",
        u.actions
    );
    assert!(
        !english(&u.actions[1]).contains("sjabloon"),
        "{:?}",
        u.actions
    );
    let again = apply(&t, "Talk:Coffee", "{{WikiProject Food}}", &[]);
    assert!(
        !english(&again.actions[0]).contains("aangevuld"),
        "{}",
        english(&again.actions[0])
    );
}
#[test]
fn categories_from_a_discussion() {
    let go = |lines: &[&str], text: &str| {
        let t = Task {
            cat_replace: lines.iter().map(|x| x.to_string()).collect(),
            ..Default::default()
        };
        apply(&t, "X", text, &[]).text
    };
    assert_eq!(
        go(
            &[
                "* [[:Category:Old one]] to [[:Category:New]] per nom",
                "* [[:Categorie:Weg]]"
            ],
            "a\n[[Category:Old one|k]]\n[[Categorie:Weg]]"
        )
        .trim(),
        "a\n[[Categorie:New|k]]"
    );
    assert_eq!(
        go(
            &["* [[:Category:Old]]"],
            "a<includeonly>[[Category:Old]]</includeonly>"
        ),
        "a"
    );
    assert_eq!(go(&["Old > New"], "[[Category:Old]]"), "[[Categorie:New]]");
    for line in [
        "[[:Category:Old]] > New",
        "[[Category:Old]] > [[Category:New]]",
        "Category:Old > New",
    ] {
        assert_eq!(
            go(&[line], "[[Category:Old]]"),
            "[[Categorie:New]]",
            "{line}"
        );
    }
}
#[test]
fn reads_the_rules_of_fronds() {
    let r = importing::importfile("<?xml version=\"1.0\"?><frond><item><find>\\bteh\\b</find><replace>the</replace><case>yes</case><title>The</title></item><item><find>a&amp;b</find><replace /><case>no</case><title>x</title></item></frond>");
    let v: Vec<_> = r
        .iter()
        .map(|r| {
            (
                r.find.as_str(),
                r.door.as_str(),
                r.casesensitive,
                r.problem_note.as_str(),
            )
        })
        .collect();
    assert_eq!(
        v,
        [(r"\bteh\b", "the", true, "The"), ("a&b", "", false, "x")]
    );
}
/// The corrections for the language of the wiki, each on its own.
#[test]
fn corrections_in_the_language_of_the_wiki() {
    let spaces = Spaces::new(&["Kategorie".into()], &["Datei".into()]);
    for (w, id, old, new) in [
        ("de", "dates", "Am 03. mai 2009.", "Am 3. Mai 2009."),
        ("en", "dates", "On 03 may 2009, in May.", "On 3 May 2009, in May."),
        ("en", "dates", "It opened in April 2014.", "It opened in April 2014."),
        ("fr", "dates", "Le 05 Août 2009.", "Le 5 août 2009."),
        ("es", "dates", "El 03 de Mayo de 2009.", "El 3 de mayo de 2009."),
        ("it", "dates", "Il 3 Maggio 2009.", "Il 3 maggio 2009."),
        ("pt", "dates", "Em 03 de Maio de 2009.", "Em 3 de Maio de 2009."),
        ("pl", "dates", "3 Maja 2009.", "3 maja 2009."),
        ("sv", "dates", "Den 3 Maj 2009.", "Den 3 maj 2009."),
        ("ru", "dates", "Была 03 Мая 2009 года.", "Была 3 мая 2009 года."),
        ("id", "dates", "Pada 03 mei 2009.", "Pada 3 Mei 2009."),
        ("ja", "dates", "2009年05月03日", "2009年05月03日"),
        ("es", "citationdates", "{{Cita web|url=u|fecha=3 May 2009|título=May 3, 2009}}", "{{Cita web|url=u|fecha=2009-05-03|título=May 3, 2009}}"),
        ("sv", "citationdates", "{{webbref|hämtdatum=24 september 2012|datum=26 May 2014}}", "{{webbref|hämtdatum=24 september 2012|datum=2014-05-26}}"),
        ("zh", "ref_list", "中國<ref>b</ref>\n\n==外部連結==\n* x\n", "中國<ref>b</ref>\n\n== 參考資料 ==\n{{Reflist}}\n\n==外部連結==\n* x\n"),
        ("de", "citationdates", "{{Literatur |Titel=T |Datum=May 3, 2009}}", "{{Literatur |Titel=T |Datum=2009-05-03}}"),
        ("en", "duplicate_word", "In the the house an an had had.", "In the house an had had."),
        ("fr", "duplicate_word", "Dans les les rues, nous nous levons.", "Dans les rues, nous nous levons."),
        ("de", "duplicate_word", "In dem dem Haus.", "In dem dem Haus."),
        ("de", "namespace", "[[File:A.jpg|thumb]] [[Category:B]]", "[[Datei:A.jpg|thumb]] [[Kategorie:B]]"),
        ("de", "sorting", "x\n[[Kategorie:A|Gent]]\n[[Kategorie:B|Gent]]", "x\n{{SORTIERUNG:Gent}}\n[[Kategorie:A]]\n[[Kategorie:B]]"),
        ("de", "wiki_address", "[https://de.wikipedia.org/wiki/Gent Gent] [https://nl.wikipedia.org/wiki/Gent Gent]", "[[Gent]] [[:nl:Gent|Gent]]"),
        ("de", "citations", "{{Internetquelle |url=www.a.de |titel=T |titel=}}", "{{Internetquelle |url=http://www.a.de |titel=T }}"),
        ("ru", "bullets", "== Ссылки ==\n[http://a.ru А]", "== Ссылки ==\n* [http://a.ru А]"),
        ("en", "ref_list", "A<ref>b</ref>.\n\n== External links ==\n* x\n", "A<ref>b</ref>.\n\n== References ==\n{{Reflist}}\n\n== External links ==\n* x\n"),
        ("de", "ref_list", "A<ref>b</ref>.\n\n== Weblinks ==\n* x\n\n[[Kategorie:A]]", "A<ref>b</ref>.\n\n== Weblinks ==\n* x\n\n== Einzelnachweise ==\n<references />\n\n[[Kategorie:A]]"),
        // A footnote below the list would give an error, and here is a list already.
        ("en", "ref_list", "A\n\n== External links ==\n* x<ref>b</ref>\n", "A\n\n== External links ==\n* x<ref>b</ref>\n\n== References ==\n{{Reflist}}\n"),
        ("en", "ref_list", "A<ref>b</ref>\n\n== References ==\n", "A<ref>b</ref>\n\n== References ==\n"),
        ("ja", "ref_list", "A<ref>b</ref>\n\n{{脚注ヘルプ}}", "A<ref>b</ref>\n\n{{脚注ヘルプ}}"),
        ("en", "ref_list", "A<ref group=\"n\">b</ref>\n", "A<ref group=\"n\">b</ref>\n"),
        ("fi", "ref_list", "A<ref>b</ref>\n", "A<ref>b</ref>\n"),
    ] {
        let _names = Temporary::set(Some(&spaces), &format!("{w}.wikipedia.org"));
        assert_eq!(apply_fix(id, old, "T"), new, "{w} {id}");
        assert_eq!(apply_fix(id, new, "T"), new, "{w} {id} twice");
    }
}
#[test]
fn the_date_is_in_the_language_of_the_wiki() {
    at("ja.wikipedia.org");
    assert!(Title("T").fill("%%datum%%").contains('年'));
    at("");
}
/// Every recipe in the manual gives the result printed below it.
#[test]
fn recipes_in_the_manual() {
    let page = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../docs/manual/find-and-replace.md"
    ))
    .unwrap()
    .replace("\r\n", "\n");
    let mut n = 0;
    for r in page.split("\n### ").filter(|r| r.contains("\nFind:")) {
        let line = |k: &str| {
            let x = r.lines().find_map(|l| l.strip_prefix(k)).unwrap().trim();
            match x {
                "(empty)" => "",
                "(one space)" => " ",
                x => x,
            }
        };
        let block = |k: &str| {
            let x = &r[r.find(k).unwrap()..];
            let x = &x[x.find("```wikitext\n").unwrap() + 12..];
            &x[..x.find("\n```").unwrap()]
        };
        let settings = line("Settings:");
        let t = Task {
            rules: vec![Rule {
                find: line("Find:").into(),
                door: line("Replace with:").into(),
                regex: settings.contains("Regex on"),
                once: settings.contains("first hit"),
                on: true,
                casesensitive: true,
                ..Default::default()
            }],
            protecting: !settings.contains("protection off"),
            ..Default::default()
        };
        let u = apply(&t, "Example", block("Before:"), &[]);
        assert_eq!(u.text, block("After:"), "{}", r.lines().next().unwrap());
        n += 1;
    }
    assert_eq!(n, 22);
}
/// The ready-made tasks of src/recipes.js: what the screen sends is a task, and it does what it says.
#[test]
fn ready_made_tasks() {
    let all: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../../../test/recipes.json")).unwrap();
    for x in all {
        let mut t: Task = serde_json::from_value(x["config"].clone()).unwrap();
        t.spaces = Some(Spaces::new(&["Category".into()], &["File".into()]));
        for r in &mut t.rules {
            // As `rule` in src/newtask.js fills in the rest.
            (r.on, r.casesensitive, r.repeat) = (true, true, 1);
            assert!(errors(r, 0).is_empty(), "{x}");
        }
        // Nothing in an example that the core does not know.
        let known = serde_json::to_value(Task::default()).unwrap();
        for name in x["config"].as_object().unwrap().keys() {
            assert!(known.get(name).is_some(), "{name}");
        }
        let u = apply(&t, "Example", x["before"].as_str().unwrap(), &[]);
        assert_eq!(u.text, x["after"].as_str().unwrap(), "{}", x["id"]);
    }
}
