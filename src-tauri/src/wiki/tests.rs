use super::*;
use serde_json::json;
#[test]
fn a_password_does_not_follow_a_redirect() {
    let k = |a: &str, b: &str| kin(&url::Url::parse(a).unwrap(), &url::Url::parse(b).unwrap());
    assert!(
        k("https://wiki.example/w/api.php", "https://wiki.example/x")
            && k(
                "https://be-x-old.wikipedia.org/a",
                "https://be-tarask.wikipedia.org/a"
            )
    );
    assert!(
        !k("https://nl.wikipedia.org/a", "https://evil.example/a")
            && !k("https://nl.wikipedia.org/a", "http://nl.wikipedia.org/a")
            && !k(
                "https://nl.wikipedia.org/a",
                "https://nl.wikipedia.org:8443/a"
            )
    );
}
#[test]
fn categories_below_the_page() {
    let page = json!({"text": "<div lang=\"nl\">t</div>", "categorieshtml": "<div id=\"catlinks\"></div>"});
    assert_eq!(
        with_categories(&page).unwrap(),
        "<div lang=\"nl\">t</div><div id=\"catlinks\"></div>"
    );
    assert_eq!(with_categories(&json!({"text": "t"})).unwrap(), "t");
    assert!(with_categories(&json!({"error": {}})).is_none());
}
#[test]
fn layout_of_the_wiki() {
    let a = style_address(
        "https://ar.wikipedia.org/w/api.php",
        "<div class=\"x\" lang=\"ar\" dir=\"rtl\">t</div>",
        &json!(["ext.cite.styles", "a b&c"]),
    )
    .unwrap();
    assert_eq!(a, "https://ar.wikipedia.org/w/load.php?lang=ar&modules=skins.vector.styles.legacy%7Csite.styles%7Cext.cite.styles&only=styles&skin=vector");
    assert!(style_address("https://x.org/other", "", &json!(null)).is_none());
    assert_eq!(
        full_addresses("a{b:url(/w/i.svg)}c{d:url(\"//u.org/i\")}</style>", &a),
        "a{b:url(https://ar.wikipedia.org/w/i.svg)}c{d:url(\"https://u.org/i\")}<\\/style>"
    );
}
