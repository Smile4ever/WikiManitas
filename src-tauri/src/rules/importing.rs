//! Reading rules from an AutoWikiBrowser settings file or spelling list.
use super::Rule;

/// Reads find-and-replace rules from an AWB settings file or a list of <Typo> rules.
pub fn importfile(text: &str) -> Vec<Rule> {
    lazy!(REPL, r"(?s)<Replacement>(.*?)</Replacement>");
    lazy!(TYPO, r#"<Typo\s+((?:[^>"]|"[^"\n]*")*?)/?>"#);
    lazy!(ATTR, r#"(\w+)\s*=\s*"([^"]*)""#);
    let un = |s: &str| html_escape::decode_html_entities(s).into_owned();
    let mut v = vec![];
    for r in REPL.captures_iter(text) {
        let field = |n: &str| {
            let b = &r[1];
            let (a, z) = (format!("<{n}>"), format!("</{n}>"));
            b.find(&a)
                .and_then(|i| {
                    b[i + a.len()..]
                        .find(&z)
                        .map(|j| un(&b[i + a.len()..i + a.len() + j]))
                })
                .unwrap_or_default()
        };
        let options = field("RegularExpressionOptions");
        let mut find = field("Find");
        let regex = field("IsRegex") == "true";
        // .NET options become inline flags.
        let flag: String = [("Singleline", 's'), ("Multiline", 'm')]
            .iter()
            .filter(|(n, _)| options.contains(n))
            .map(|x| x.1)
            .collect();
        if regex && !flag.is_empty() {
            find = format!("(?{flag}){find}");
        }
        if !find.is_empty() {
            v.push(Rule {
                find,
                door: field("Replace"),
                regex,
                casesensitive: !options.contains("IgnoreCase"),
                on: field("Enabled") != "false",
                minor: field("Minor") == "true",
                problem_note: field("Comment"),
                after: field("BeforeOrAfter") == "true",
                ..Default::default()
            });
        }
    }
    // Fronds, a plug-in of AutoWikiBrowser: find, replace, whether case matters, and a title.
    if text.contains("<frond>") {
        lazy!(ITEM, r"(?s)<item>(.*?)</item>");
        lazy!(PART, r"(?s)<(\w+)>(.*?)</(\w+)>|<\w+\s*/>");
        for i in ITEM.captures_iter(text) {
            let part: Vec<String> = PART
                .captures_iter(&i[1])
                .map(|c| un(c.get(2).map_or("", |m| m.as_str())))
                .collect();
            if let [find, door, exact, title] = part.as_slice() {
                if !find.is_empty() {
                    v.push(Rule {
                        find: find.clone(),
                        door: door.clone(),
                        regex: true,
                        casesensitive: exact.trim().eq_ignore_ascii_case("yes"),
                        on: true,
                        problem_note: title.trim().into(),
                        ..Default::default()
                    });
                }
            }
        }
    }
    for c in TYPO.captures_iter(text) {
        let a: std::collections::HashMap<String, String> = ATTR
            .captures_iter(&c[1])
            .map(|x| (x[1].to_lowercase(), un(&x[2])))
            .collect();
        if let (Some(z), Some(d)) = (a.get("find"), a.get("replace")) {
            v.push(Rule {
                find: z.clone(),
                door: d.clone(),
                regex: true,
                casesensitive: true,
                on: true,
                minor: false,
                ..Default::default()
            });
        }
    }
    v
}
