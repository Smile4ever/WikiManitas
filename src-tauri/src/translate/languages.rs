//! Small articles from and into several languages.
use super::*;

fn map(links: &[(&str, &str)], templates: &[(&str, &str)], categories: &[(&str, &str)]) -> Map {
    let m = |v: &[(&str, &str)]| {
        v.iter()
            .map(|x| (x.0.to_string(), x.1.to_string()))
            .collect()
    };
    Map {
        links: m(links),
        templates: m(templates),
        categories: m(categories),
        ..Map::default()
    }
}
/// The whole route without a translator.
fn article(text: &str, k: &Map, from: &str, to: &str) -> String {
    let to = Target::named(to);
    let (t, cats, _) = convert_to(text, k, from, &to);
    let parts: Vec<String> = split(&t)
        .into_iter()
        .filter(|(h, d)| !omit(h, d))
        .map(|x| x.1)
        .collect();
    let credit = to.credit(from, "Tram", 5, "20261225");
    put_all_together(&parts, &cats, &credit, &to, false)
}

const ENGLISH: &str = "'''Tram''' in [[Ghent|the city]] and [[Nowhere]], {{convert|5,000.5|km|mi}}.<ref>{{cite web |title=T |url=http://a.be |date=May 2009 |access-date=3 May 2010}}</ref>\n[[File:A.jpg|thumb|left|upright=1.2|A tram]]\n\n== History ==\nX {{Weird}}\n\n== References ==\n{{Reflist|30em}}\n\n== External links ==\n* x\n\n{{DEFAULTSORT:Tram, X}}\n[[Category:Trams]]";

#[test]
fn english_into_german() {
    let k = map(&[("Ghent", "Gent")], &[], &[("Trams", "Straßenbahn")]);
    assert_eq!(
        article(ENGLISH, &k, "en", "de"),
        "'''Tram''' in [[Gent|the city]] and Nowhere, 5.000,5 km.<ref>{{Internetquelle |titel=T |url=http://a.be |datum=Mai 2009 |abruf=2010-05-03 |sprache=en}}</ref>\n[[Datei:A.jpg|mini|links|hochkant=1.2|A tram]]\n\n== History ==\nX <!-- Template Weird does not exist on dewiki -->\n\n== External links ==\n* x\n\n== Einzelnachweise ==\n<references />\n\n{{SORTIERUNG:Tram, X}}\n\n[[Kategorie:Straßenbahn]]\n"
    );
}

#[test]
fn english_into_japanese() {
    let k = map(&[("Ghent", "ヘント")], &[], &[("Trams", "路面電車")]);
    // A sort key with Latin letters is of no use there.
    assert_eq!(
        article(ENGLISH, &k, "en", "ja"),
        "'''Tram''' in [[ヘント|the city]] and Nowhere, 5,000.5 km.<ref>{{cite web |title=T |url=http://a.be |date=2009年5月 |access-date=2010-05-03 |language=en}}</ref>\n[[ファイル:A.jpg|thumb|left|upright=1.2|A tram]]\n\n== History ==\nX <!-- Template Weird does not exist on jawiki -->\n\n== External links ==\n* x\n\n== 脚注 ==\n{{Reflist}}\n\n[[Category:路面電車]]\n"
    );
}

#[test]
fn dutch_into_english() {
    let k = map(&[("Gent", "Ghent")], &[], &[("Tram", "Trams")]);
    let t = "'''Tram''' in [[Gent]].<ref>{{Citeer web|url=http://a.be|titel=T|datum=maart 2009|bezochtdatum=2010-05-03}}</ref>\n[[Bestand:A.jpg|miniatuur|rechts|Een tram]]\n\n== Geschiedenis ==\nX\n\n{{Appendix|2=\n{{References}}\n* Boek\n}}\n\n[[Categorie:Tram]]";
    assert_eq!(
        article(t, &k, "nl", "en"),
        "'''Tram''' in [[Ghent|Gent]].<ref>{{cite web |url=http://a.be |title=T |date=March 2009 |access-date=2010-05-03 |language=nl}}</ref>\n[[File:A.jpg|thumb|right|Een tram]]\n\n== Geschiedenis ==\nX\n\n* Boek\n\n== References ==\n{{Reflist}}\n\n[[Category:Trams]]\n"
    );
}

#[test]
fn german_into_french() {
    let k = map(&[("Gent", "Gand")], &[], &[("Bahn", "Tramway")]);
    let t = "'''Bahn''' in [[Gent]].<ref>{{Literatur |Autor=A |Titel=T |Verlag=V |Datum=2009-05-03}}</ref>\n[[Datei:A.jpg|mini|links|Bahn]]\n\n== Weblinks ==\n* x\n\n== Einzelnachweise ==\n<references />\n\n{{SORTIERUNG:Bahn}}\n[[Kategorie:Bahn]]";
    assert_eq!(
        article(t, &k, "de", "fr"),
        "'''Bahn''' in [[Gand|Gent]].<ref>{{Ouvrage |auteur1=A |titre=T |éditeur=V |date=2009-05-03 |langue=de}}</ref>\n[[Fichier:A.jpg|vignette|gauche|Bahn]]\n\n== Weblinks ==\n* x\n\n== Notes et références ==\n{{Traduction/Référence|de|Tram|5}}\n{{Références}}\n\n{{DEFAULTSORT:Bahn}}\n\n[[Catégorie:Tramway]]\n"
    );
}

#[test]
fn namespaces_of_a_small_wiki() {
    let wiki = crate::db::WikiChoice {
        cat: vec!["분류".into(), "Category".into()],
        file: vec!["파일".into()],
        ..Default::default()
    };
    assert_eq!(
        english_spaces("[[파일:A.jpg|섬네일]] [[ 분류 :X]] [[분류하다]]", &wiki),
        "[[File:A.jpg|섬네일]] [[Category:X]] [[분류하다]]"
    );
}

#[test]
fn the_source_is_in_another_language() {
    assert!(source_for("https://de.wikipedia.org/wiki/X", "en", "de").is_err());
    assert!(source_for("X", "simple", "en").is_err());
    assert_eq!(source_for("X", "nl", "de"), Ok(("nl".into(), "X".into())));
}

#[test]
fn the_ai_writes_in_the_language_of_the_wiki() {
    assert_eq!(system(&Target::dutch()), SYSTEM);
    let t = system(&Target::named("de"));
    assert!(t.contains("into German") && t.contains("1.234,5") && !t.contains("Dutch"));
}
