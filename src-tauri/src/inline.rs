//! Small templates inside sentences of the English, German and French Wikipedia, such as {{date|18|9|2002}} and {{s-|XIX}}.
//! A translation needs what they show; leaving them out would drop dates and numbers from the text.
use crate::{templates::Template, translate::target::Words};

const FRENCH_MONTHS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];
const LANGUAGES: &[&str] = &[
    "en", "fr", "de", "es", "it", "ja", "ru", "pt", "ar", "zh", "pl", "nl", "sv", "la", "el", "he",
    "ca", "ko",
];

struct Values<'a> {
    nameless: Vec<&'a str>,
    named: Vec<(String, &'a str)>,
}
impl<'a> Values<'a> {
    fn new(s: &Template, t: &'a str) -> Self {
        let (mut nameless, mut named) = (vec![], vec![]);
        for p in &s.params {
            match p.after_is {
                None => nameless.push(t[p.begin..p.end].trim()),
                Some(b) => named.push((p.name.to_lowercase(), t[b..p.end].trim())),
            }
        }
        Self { nameless, named }
    }
    fn named(&self, names: &[&str]) -> Option<&'a str> {
        names.iter().find_map(|n| {
            let found = self.named.iter().find(|x| x.0 == *n && !x.1.is_empty());
            found.map(|x| x.1)
        })
    }
    /// The parameter with this number, counted from 1, also if it is written as "1=".
    fn nr(&self, n: usize) -> Option<&'a str> {
        let nameless = self.nameless.get(n - 1).copied();
        nameless
            .filter(|x| !x.is_empty())
            .or_else(|| self.named(&[n.to_string().as_str()]))
    }
}

/// {{date|18|9|2002|au cinéma}}, {{date|janvier 1950}} and {{date|31/03/2025}}.
fn date(v: &Values) -> Option<String> {
    let mut out: Vec<&str> = vec![];
    for (i, x) in v.nameless.iter().take(3).enumerate() {
        let number = x.parse::<usize>().ok();
        let word = match number {
            Some(n @ 1..=12) if i == 1 && !out.is_empty() => FRENCH_MONTHS[n - 1],
            Some(_) => x,
            None if x.is_empty() => continue,
            None if i == 0 || *x == "1er" => x,
            None if FRENCH_MONTHS.contains(&x.to_lowercase().as_str()) => x,
            None => break,
        };
        out.push(word);
    }
    (!out.is_empty()).then(|| out.join(" "))
}
/// {{s-|XIX|e}} and {{s2-|XVI|e|XVII|e}}: centuries in French.
fn century(name: &str, v: &Values) -> Option<String> {
    let all: Vec<String> = v
        .nameless
        .iter()
        .filter(|x| !x.is_empty() && x.chars().all(|c| "IVXLC".contains(c)))
        .map(|x| format!("{x}{}", if *x == "I" { "er" } else { "e" }))
        .collect();
    let word = if name.contains("mini") {
        ""
    } else if all.len() > 1 {
        " siècles"
    } else {
        " siècle"
    };
    let before = if name.starts_with('-') {
        " av. J.-C."
    } else {
        ""
    };
    (!all.is_empty()).then(|| format!("{}{word}{before}", all.join(" et ")))
}
/// {{unité|646.38|mètres}}, with the decimal sign of the other language.
fn unit(v: &Values, to: &Words) -> Option<String> {
    let n = v.nr(1)?.replace('.', to.decimal);
    let power = match v.nr(3) {
        Some("2") => "²",
        Some("3") => "³",
        _ => "",
    };
    Some(match v.nr(2) {
        Some(u) => format!("{n} {u}{power}"),
        None => n,
    })
}

/// {{#tag:ref|text|name=x|group=y}} and {{refn|text}}.
fn footnote(v: &Values) -> Option<String> {
    let mut tag = String::from("<ref");
    for (n, w) in ["name", "group"]
        .iter()
        .filter_map(|n| Some((n, v.named(&[n])?)))
    {
        tag += &format!(" {n}=\"{}\"", w.trim_matches('"'));
    }
    Some(format!("{tag}>{}</ref>", v.nr(1)?))
}

/// What the template shows. `None`: no template of this kind.
pub fn shown_for(s: &Template, t: &str, to: &Words) -> Option<String> {
    let v = Values::new(s, t);
    let name = s.name.to_lowercase();
    let one = || v.nr(1).map(String::from);
    let quoted = |x: String| format!("\"{x}\"");
    match name.as_str() {
        "!" | "=" => Some(format!("{{{{{name}}}}}")),
        "," | "0" | "cbignore" => Some(String::new()),
        "nbsp" => Some("&nbsp;".into()),
        "'" => Some("'".into()),
        "ndash" => Some("–".into()),
        "snd" | "spaced ndash" => Some(" – ".into()),
        "date" | "date-" | "date+" | "date de naissance" | "date de décès"
        | "date de naissance-" | "date de décès-" => date(&v),
        "s" | "s-" | "s2" | "s2-" | "s mini" | "s mini-" | "-s" | "-s-" | "-s2" | "-s2-" => {
            century(&name, &v)
        }
        "unité" | "unité/2" | "unidad" => unit(&v, to),
        "langx" => v.nr(2).map(String::from),
        "abréviation" | "abréviation discrète" | "refnec" => one(),
        "esd" => Some(one().unwrap_or("&nbsp;".into())),
        "nts" | "formatnum" => one(),
        "n/a" => Some(one().unwrap_or(to.none.into())),
        "increase" => Some("▲".into()),
        "decrease" => Some("▼".into()),
        "nwrap" => Some(
            v.nameless
                .iter()
                .filter(|x| !x.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join("–"),
        ),
        "#tag:ref" => footnote(&v),
        "circa" | "c." | "ca." => {
            Some(one().map_or(to.circa.into(), |x| format!("{} {x}", to.circa)))
        }
        "as of" => one().map(|x| format!("as of {x}")),
        "numéro" | "n°" | "n°-" => {
            Some(one().map_or(to.number.into(), |x| format!("{} {x}", to.number)))
        }
        "p." | "p.-" => one().map(|x| format!("p. {x}")),
        "e" | "er" => Some("e".into()),
        "isbn" | "issn" => one().map(|x| format!("{} {x}", name.to_uppercase())),
        "sortname" => Some(format!("{} {}", v.nr(1)?, v.nr(2)?)),
        "dts" => {
            let parts: Vec<&str> = v.nameless.iter().take(3).copied().collect();
            Some(parts.join("-")).filter(|x| !x.is_empty())
        }
        "yes2" | "no2" | "écrit" => one(),
        "..." => Some("[...]".into()),
        // {{r|a|b}} uses the footnotes a and b.
        "r" if !v.nameless.is_empty() => {
            let use_of = |n: &&str| format!("<ref name=\"{n}\" />");
            let all: Vec<String> = v
                .nameless
                .iter()
                .filter(|n| !n.is_empty())
                .map(use_of)
                .collect();
            Some(all.concat())
        }
        "siglo" => one().map(|x| format!("siglo {x}")),
        // Birth and death at the start of an article: {{bd|1950年|5月3日|2000年|1月2日}}.
        "bd" => {
            let part = |n: usize| v.nr(n).unwrap_or("");
            Some(format!("({}{}–{}{})", part(1), part(2), part(3), part(4)))
        }
        "生年月日と年齢" => Some(format!("{}年{}月{}日", v.nr(1)?, v.nr(2)?, v.nr(3)?)),
        "hnlms" => one().map(|x| {
            let before = if to.code == "nl" { "Zr.Ms." } else { "HNLMS" };
            format!("{before} ''{x}''")
        }),
        "ship" => Some(format!("{} ''{}''", v.nr(1)?, v.nr(2)?)),
        // {{18e|siècle}}
        x if x
            .strip_suffix('e')
            .is_some_and(|n| n.parse::<u32>().is_ok()) =>
        {
            Some(one().map_or(x.into(), |y| format!("{x} {y}")))
        }
        "höhe" => one().map(|x| format!("{x} m")),
        "\"" => one().map(quoted),
        // In English this is a source, in French a quotation.
        "citation" if v.named(&["title", "titre"]).is_none() => one().map(quoted),
        "mul" | "in lang" | "w języku" if !v.nameless.is_empty() => {
            Some(format!("({})", v.nameless.join(", ")))
        }
        "hms" | "uss" => one().map(|x| format!("{} ''{x}''", name.to_uppercase())),
        x if LANGUAGES.contains(&x) && v.nameless.is_empty() => Some(format!("({x})")),
        x if x.starts_with("lang-") => one(),
        _ => None,
    }
}

/// The same for templates that could also exist on the other wiki: only for those that do not.
pub fn instead_for(s: &Template, t: &str, to: &Words) -> Option<String> {
    let v = Values::new(s, t);
    let page = v.named(&["p", "pp", "page", "pages", "s"]);
    match s.name.to_lowercase().as_str() {
        "lien" => v
            .named(&["texte", "fr", "trad"])
            .or_else(|| v.nr(1))
            .map(String::from),
        "нп3" | "нп5" | "iw" | "не переведено" | "не переведено 3" | "не переведено 5" => {
            v.nr(2).or_else(|| v.nr(1)).map(String::from)
        }
        "flag" | "flagcountry" | "仮リンク" | "link-interwiki" | "le" => {
            v.named(&["tekst"]).or_else(|| v.nr(1)).map(String::from)
        }
        // {{link-ja|title here|title there|text}}
        x if x.starts_with("link-") => v.nr(3).or_else(|| v.nr(1)).map(String::from),
        "tsl" | "link" => v.nr(3).or_else(|| v.nr(2)).map(String::from),
        "ill" | "interlanguage link" => v.named(&["lt"]).or_else(|| v.nr(1)).map(String::from),
        "efn" | "note" | "refn" | "refnest" | "anmärkning" | "uwaga" => footnote(&v),
        x @ ("sfn" | "sfnp" | "harvsp" | "harvnb" | "harv" | "odn") => {
            let who = v.nameless.join(" ");
            let text = page.map_or(who.clone(), |p| format!("{who}, p. {p}"));
            (!who.is_empty()).then(|| {
                if x.starts_with("sfn") {
                    format!("<ref>{text}</ref>")
                } else {
                    text
                }
            })
        }
        x @ ("webarchive" | "webarchiv" | "wayback") => {
            let url = v.named(&["url"])?;
            let url = match v.named(&["wayback", if x == "wayback" { "date" } else { "" }]) {
                Some(day) => format!("https://web.archive.org/web/{day}/{url}"),
                None => url.into(),
            };
            let text = v
                .named(&["title", "text", "título", "título"])
                .unwrap_or(to.archive);
            Some(format!("[{url} {text}]"))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translate::target::Target;

    fn shown(s: &Template, t: &str) -> Option<String> {
        shown_for(s, t, Target::dutch().words)
    }
    fn instead(s: &Template, t: &str) -> Option<String> {
        instead_for(s, t, Target::dutch().words)
    }

    #[test]
    fn small_templates_in_another_language() {
        for (from, to, want) in [
            ("{{unité|646.38|mètres}}", "en", "646.38 mètres"),
            ("{{circa|1350}}", "fr", "vers 1350"),
            ("{{n°|6}}", "de", "Nr. 6"),
            ("{{hnlms|X}}", "en", "HNLMS ''X''"),
        ] {
            let s = &crate::templates::every(from)[0];
            let got = shown_for(s, from, Target::named(to).words);
            assert_eq!(got.as_deref(), Some(want), "{from}");
        }
    }

    #[test]
    fn small_templates_become_text() {
        for (from, to) in [
            ("{{date|18|9|2002|au cinéma}}", "18 septembre 2002"),
            ("{{Date|3|mars|2009}}", "3 mars 2009"),
            ("{{date-|janvier 1950}}", "janvier 1950"),
            ("{{date|31/03/2025}}", "31/03/2025"),
            ("{{date||mars|2009}}", "mars 2009"),
            ("{{s-|XIX}}", "XIXe siècle"),
            ("{{-s-|I|er}}", "Ier siècle av. J.-C."),
            ("{{s2-|XVI|e|XVII|e}}", "XVIe et XVIIe siècles"),
            ("{{unité|646.38|mètres}}", "646,38 mètres"),
            ("{{unité|5|km|2}}", "5 km²"),
            ("{{n°|06}}", "nr. 06"),
            ("{{r|a|b}}", "<ref name=\"a\" /><ref name=\"b\" />"),
            ("{{citation|Heureux}}", "\"Heureux\""),
            ("{{mul|fr|en}}", "(fr, en)"),
            ("{{en}}", "(en)"),
            ("{{18e}}", "18e"),
            ("{{sortname|Jan|Jansen}}", "Jan Jansen"),
            ("{{!}}", "{{!}}"),
            ("{{lang-de|Haus}}", "Haus"),
            ("{{circa|1350 BC}}", "ca. 1350 BC"),
        ] {
            let s = &crate::templates::every(from)[0];
            assert_eq!(shown(s, from).as_deref(), Some(to), "{from}");
        }
        for (from, to) in [
            ("{{Lien|langue=ca|trad=Agència|fr=Agence}}", "Agence"),
            ("{{efn|1=See [[X]]}}", "<ref>See [[X]]</ref>"),
            (
                "{{refn|group=n|name=a|T}}",
                "<ref name=\"a\" group=\"n\">T</ref>",
            ),
            ("{{link-ja|但馬御火浦|但馬}}", "但馬御火浦"),
            (
                "{{sfn|Laforet|2014|p=235}}",
                "<ref>Laforet 2014, p. 235</ref>",
            ),
            (
                "{{Webarchiv|url=http://a.be|wayback=2012|text=T}}",
                "[https://web.archive.org/web/2012/http://a.be T]",
            ),
        ] {
            let s = &crate::templates::every(from)[0];
            assert_eq!(instead(s, from).as_deref(), Some(to), "{from}");
        }
        let s = &crate::templates::every("{{Citation|title=X}}")[0];
        assert_eq!(shown(s, "{{Citation|title=X}}"), None);
    }
}
