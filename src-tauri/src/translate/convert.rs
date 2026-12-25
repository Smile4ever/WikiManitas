//! Everything that can be done without translating: links, files, categories, templates and sources.
use super::{
    cites,
    target::{Target, Words},
    LINK, REMARK,
};
use crate::{inline, templates};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};

lazy!(
    SORT,
    &format!(r"(?i)^(?:{})\s*[:：]", crate::customs::SORT_NAMES)
);
lazy!(
    CATEGORY,
    &format!(
        r"(?i)\[\[\s*(?:{})\s*:\s*([^\]|\n]+)(?:\|[^\]\n]*)?\]\][ \t]*\n?",
        crate::customs::CATEGORIES.join("|")
    )
);
lazy!(
    FILES,
    &format!(
        r"(?i)\[\[\s*(?:{})\s*:\s*([^\[\]|\n]+)",
        crate::customs::FILES.join("|")
    )
);
lazy!(
    FILE,
    &format!(
        r"(?i)^\s*(?:{})\s*:\s*(.+)$",
        crate::customs::FILES.join("|")
    )
);

/// Names taken from the source text, to look them up on the other wiki in one go.
#[derive(Default, Debug)]
pub struct Names {
    pub links: BTreeSet<String>,
    pub templates: BTreeSet<String>,
    pub categories: BTreeSet<String>,
    pub files: BTreeSet<String>,
}
fn target_from(s: &str) -> String {
    templates::name_from(s.split('#').next().unwrap_or(""))
}
fn is_interwiki(s: &str) -> bool {
    let s = s.trim();
    s.starts_with(':')
        || s.split_once(':').is_some_and(|(p, _)| {
            (2..=3).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_lowercase())
        })
}
/// Writes the namespaces for files and categories of the source wiki in English, so that the rest knows them.
pub fn english_spaces(t: &str, wiki: &crate::db::WikiChoice) -> String {
    let change = |t: &str, names: &[String], english: &str| {
        let all: Vec<String> = names.iter().map(|x| regex::escape(x)).collect();
        if all.is_empty() {
            return t.to_string();
        }
        let r = regex::Regex::new(&format!(r"(?i)\[\[\s*(?:{})\s*:", all.join("|")));
        r.map_or(t.into(), |r| {
            r.replace_all(t, format!("[[{english}:")).into_owned()
        })
    };
    let t = change(t, &wiki.cat, "Category");
    change(&t, &wiki.file, "File")
}
pub fn names(t: &str) -> Names {
    let mut n = Names::default();
    let plain = REMARK.replace_all(t, "");
    for c in CATEGORY.captures_iter(&plain) {
        n.categories.insert(templates::name_from(&c[1]));
    }
    // Separately, because a caption can contain links itself.
    n.files = FILES
        .captures_iter(&plain)
        .map(|c| templates::name_from(&c[1]))
        .collect();
    for c in LINK.captures_iter(&plain) {
        if !FILE.is_match(&c[1])
            && !is_interwiki(&c[1])
            && !CATEGORY.is_match(&c[0])
            && !c[1].trim().starts_with('#')
        {
            n.links.insert(target_from(&c[1]));
        }
    }
    for s in templates::every(&plain) {
        if !s.name.is_empty()
            && cites::by_name(&s.name).is_none()
            && !s.name.contains([':', '#', '\n', '<'])
        {
            n.templates.insert(s.name);
        }
    }
    n.links.remove("");
    n
}

/// Name on the wiki you write for per source name. What is missing does not exist there.
#[derive(Default, Debug)]
pub struct Map {
    pub links: HashMap<String, String>,
    pub templates: HashMap<String, String>,
    pub categories: HashMap<String, String>,
    /// Files that cannot be used there, such as locally uploaded images.
    pub without: BTreeSet<String>,
}
#[derive(Default, Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Losses {
    pub links: BTreeSet<String>,
    pub templates: BTreeSet<String>,
    pub categories: BTreeSet<String>,
    pub files: BTreeSet<String>,
}

/// "5,000.5|km" as 5.000,5 km in Dutch, and "5|-|10|km" as 5–10 km.
pub(super) fn measure(values: &[&str], to: &Words) -> Option<String> {
    let number = |w: &str| {
        w.replace(',', "").parse::<f64>().ok()?;
        Some(
            w.replace(',', "\u{0}")
                .replace('.', to.decimal)
                .replace('\u{0}', to.thousands),
        )
    };
    let first = number(values.first()?)?;
    let word = match *values.get(1)? {
        "-" | "–" | "to" | "to(-)" | "and(-)" => "–",
        "and" => to.and,
        "or" => to.or,
        "x" | "by" | "×" => " × ",
        unit => return Some(format!("{first} {unit}")),
    };
    Some(format!(
        "{first}{word}{} {}",
        number(values.get(2)?)?,
        values.get(3)?
    ))
}
/// A footnote cannot contain another one: what is inside comes between brackets.
/// `before` is the text in front of it, which can have an open footnote itself.
fn one_footnote(before: &str, text: String) -> String {
    let whole = text.strip_suffix("</ref>").and_then(|x| x.split_once('>'));
    let Some((tag, inside)) = whole.filter(|x| x.0.starts_with("<ref") && !x.0.ends_with('/'))
    else {
        return text;
    };
    lazy!(
        NOTE,
        r"(?is)<ref\b[^<>]*[^/<>]>(.*?)</ref\s*>|<ref>(.*?)</ref\s*>"
    );
    lazy!(USE, r"(?i)<ref\b[^<>]*/>");
    lazy!(TAG, r"(?i)<ref\b[^<>]*>|</ref\s*>");
    let inside = USE.replace_all(inside, "");
    let inside = NOTE.replace_all(&inside, |c: &regex::Captures| {
        format!(" ({})", c.get(1).or(c.get(2)).map_or("", |x| x.as_str()))
    });
    let open = TAG
        .find_iter(before)
        .last()
        .is_some_and(|x| !x.as_str().starts_with("</") && !x.as_str().ends_with("/>"));
    if open {
        inside.into_owned()
    } else {
        format!("{tag}>{inside}</ref>")
    }
}
/// What a conversion needs to know: the names on the other wiki, the language of the source, and the wiki itself.
struct Job<'a> {
    names: &'a Map,
    language: &'a str,
    to: &'a Target,
}
/// The comment for a template that the wiki does not have.
fn absent(name: &str, to: &Target) -> String {
    let name = name.replace("--", "- ");
    if to.dutch {
        format!("<!-- Sjabloon {name} bestaat niet op nlwiki -->")
    } else {
        format!("<!-- Template {name} does not exist on {} -->", to.site())
    }
}
/// The sort key, if it is of any use in the other language.
fn sort_key(name: &str, job: &Job) -> String {
    if !job.to.sorts_like(job.language) {
        return String::new();
    }
    let key = name.split_once([':', '：']).map_or("", |x| x.1).trim();
    format!("{{{{{}:{key}}}}}", job.to.words.sort)
}
/// What is in the Dutch {{Appendix}} besides the list of footnotes and the credit for a translation.
fn appendix(s: &templates::Template, t: &str) -> String {
    let inside = s.params.iter().rfind(|p| p.name == "2");
    let inside = inside.and_then(|p| Some(&t[p.after_is?..p.end]));
    let lines = inside.unwrap_or("").lines().filter(|l| {
        let l = l.to_lowercase();
        let list = l.contains("{{references") || (l.contains("<references") && l.contains("/>"));
        !list && !l.contains("{{bronvermelding anderstalige wikipedia")
    });
    lines.collect::<Vec<_>>().join("\n").trim().into()
}
/// Converts templates, from the outside in. What the wiki does not have becomes a visible comment.
fn convert_templates(t: &str, job: &Job, v: &mut Losses) -> String {
    let words = job.to.words;
    let every = templates::every(t);
    let mut out = t.to_string();
    let mut end = 0;
    let outside: Vec<_> = every
        .into_iter()
        .filter(|s| {
            let b = s.begin >= end;
            if b {
                end = s.end
            }
            b
        })
        .collect();
    for s in outside.into_iter().rev() {
        let unnamed: Vec<&str> = s
            .params
            .iter()
            .filter(|p| p.after_is.is_none())
            .map(|p| t[p.begin..p.end].trim())
            .collect();
        let updated = if let Some(kind) = cites::kind_of(&s, t) {
            cites::quote(&s, t, kind, job.to, job.language)
        } else if s.name.starts_with("formatnum:") {
            t[s.begin..s.end].to_string()
        } else if let Some(text) = inline::shown_for(&s, t, words) {
            // {{!}} and {{=}} stay as they are.
            if text.starts_with("{{") {
                text
            } else {
                one_footnote(&t[..s.begin], convert_templates(&text, job, v))
            }
        } else if SORT.is_match(&s.name) {
            sort_key(&s.name, job)
        } else {
            match (s.name.to_lowercase().as_str(), &unnamed[..]) {
                ("lang" | "langue", [_, text, ..]) => convert_templates(text, job, v),
                ("nowrap" | "nobr" | "small" | "abbr", [text, ..]) => {
                    convert_templates(text, job, v)
                }
                ("convert" | "cvt", [_, _, ..]) if measure(&unnamed, words).is_some() => {
                    measure(&unnamed, words).unwrap_or_default()
                }
                ("appendix", _) if !job.to.dutch => convert_templates(&appendix(&s, t), job, v),
                (list, _)
                    if crate::customs::FOOTNOTE_LIST.contains(&list) && list != "appendix" =>
                {
                    // The footnotes themselves can be in the list.
                    let own = s.params.iter().find_map(|p| {
                        let text = &t[p.after_is.unwrap_or(p.begin)..p.end];
                        text.contains("<ref").then_some(text)
                    });
                    // This template makes its own heading, so the list belongs at the end with a new one.
                    let bare = job.language == "pt" && !job.to.dutch;
                    let empty = if bare { "" } else { words.list };
                    own.map_or(empty.into(), |x| {
                        let inside = convert_templates(x.trim(), job, v);
                        format!("<references>\n{inside}\n</references>")
                    })
                }
                _ => match job.names.templates.get(&s.name) {
                    Some(n) => {
                        let inside = &t[s.name_end..s.end - 2];
                        format!("{{{{{n}{}}}}}", convert_templates(inside, job, v))
                    }
                    None => {
                        if let Some(text) = inline::instead_for(&s, t, words) {
                            let text = convert_templates(&text, job, v);
                            let text = one_footnote(&t[..s.begin], text);
                            out.replace_range(s.begin..s.end, &text);
                            continue;
                        }
                        v.templates.insert(s.name.clone());
                        absent(&s.name, job.to)
                    }
                },
            }
        };
        out.replace_range(s.begin..s.end, &updated);
    }
    out
}

/// A footnote with a name can be written in an infobox that the translation leaves out. The first use then gets its text.
fn restore_notes(source: &str, t: String, mut convert: impl FnMut(&str) -> String) -> String {
    lazy!(
        NOTE,
        r#"(?is)<ref\s+name\s*=\s*(?:"([^"<>]+)"|([^\s"/<>]+))\s*(?:/>|>(.*?)</ref\s*>)"#
    );
    let name = |c: &regex::Captures| {
        let n = c.get(1).or(c.get(2)).map_or("", |x| x.as_str());
        n.trim().to_string()
    };
    let written = |t: &str| -> HashMap<String, String> {
        NOTE.captures_iter(t)
            .filter_map(|c| Some((name(&c), c.get(3)?.as_str().trim().to_string())))
            .filter(|x| !x.1.is_empty())
            .collect()
    };
    let (all, mut here) = (written(source), written(&t));
    NOTE.replace_all(&t, |c: &regex::Captures| {
        let n = name(c);
        match all.get(&n) {
            Some(text) if !here.contains_key(&n) => {
                here.insert(n.clone(), String::new());
                format!("<ref name=\"{n}\">{}</ref>", convert(text))
            }
            _ => c[0].to_string(),
        }
    })
    .into_owned()
}
/// Everything that can be done without translating: links, files, categories, templates and sources.
pub fn convert(t: &str, k: &Map, language: &str, to: &Target) -> (String, Vec<String>, Losses) {
    let job = Job {
        names: k,
        language,
        to,
    };
    let mut v = Losses::default();
    let t = REMARK.replace_all(t, "");
    let mut cats = vec![];
    for c in CATEGORY.captures_iter(&t) {
        let n = templates::name_from(&c[1]);
        match k.categories.get(&n) {
            Some(x) if !cats.contains(x) => cats.push(x.clone()),
            Some(_) => {}
            None => {
                v.categories.insert(n);
            }
        }
    }
    let t = CATEGORY.replace_all(&t, "");
    let source = t;
    let t = convert_templates(&source, &job, &mut v);
    let t = restore_notes(&source, t, |x| {
        convert_templates(x, &job, &mut Losses::default())
    });
    // Links in a file caption first; then the file itself is still one whole.
    let mut out = String::new();
    let mut previous = 0;
    for c in LINK.captures_iter(&t) {
        let g = c.get(0).unwrap();
        if FILE.is_match(&c[1]) || is_interwiki(&c[1]) || c[1].trim().starts_with('#') {
            continue;
        }
        let label = c
            .get(2)
            .map(|x| &x.as_str()[1..])
            .filter(|x| !x.trim().is_empty())
            .unwrap_or(c[1].trim());
        let updated = match k.links.get(&target_from(&c[1])) {
            Some(n) if n == label => format!("[[{n}]]"),
            Some(n) => format!("[[{n}|{label}]]"),
            None => {
                v.links.insert(target_from(&c[1]));
                label.to_string()
            }
        };
        out += &t[previous..g.start()];
        out += &updated;
        previous = g.end();
    }
    out += &t[previous..];
    (galleries(&convert_files(&out, k, to, &mut v), to), cats, v)
}

/// The layout words of a file link in the language of the source, in English: those work everywhere.
/// `s` is everything from the first | up to and including the closing brackets.
fn options(s: &str, to: &Target) -> String {
    lazy!(LINE, r"^\s*([^=\[\]{}|]+?)\s*(?:=\s*([^\[\]{}|]*?)\s*)?$");
    let Some(inside) = s.strip_suffix("]]") else {
        return s.into();
    };
    let english = |part: &str| -> Option<String> {
        let c = LINE.captures(part)?;
        let word = match (&c[1], c.get(2).is_some()) {
            ("mini", false) if !to.dutch => "thumb",
            (
                "miniatuur" | "duimnagel" | "miniatur" | "vignette" | "miniatura"
                | "miniaturadeimagen" | "miniaturadaimagem" | "min" | "mały" | "miniatyr" | "мини"
                | "jmpl" | "サムネイル" | "تصغير" | "缩略图" | "縮圖",
                false,
            ) => "thumb",
            (
                "rechts" | "droite" | "derecha" | "dcha" | "destra" | "direita" | "prawo" | "höger"
                | "справа" | "ka" | "kanan" | "右" | "يمين",
                false,
            ) => "right",
            (
                "links" | "gauche" | "izquierda" | "izq" | "sinistra" | "esquerda" | "lewo"
                | "vänster" | "слева" | "ki" | "kiri" | "左" | "يسار",
                false,
            ) => "left",
            (
                "gecentreerd" | "zentriert" | "centré" | "centrado" | "centro" | "centruj"
                | "centrerad" | "центр" | "pus" | "مركز",
                false,
            ) => "center",
            ("geen" | "ohne" | "néant" | "ninguna" | "nessuno" | "nenhum", false) => "none",
            (
                "omkaderd" | "gerahmt" | "encadré" | "cadre" | "enmarcado" | "enmarcada"
                | "riquadrato",
                false,
            ) => "frame",
            (
                "kaderloos" | "rahmenlos" | "sans_cadre" | "non_encadré" | "sin_enmarcar"
                | "senza_cornice",
                false,
            ) => "frameless",
            ("rand" | "bordure" | "borde" | "bordo" | "borda", false) => "border",
            ("rechtop" | "hochkant" | "redresse" | "verticale", _) => "upright",
            ("alternativtext" | "alternative", true) => "alt",
            ("verwijzing" | "koppeling" | "verweis" | "lien" | "enlace" | "وصلة", true) => {
                "link"
            }
            (word, _) if local(word, to.words.code) != word => word,
            _ => return None,
        };
        let word = local(word, to.words.code);
        Some(
            c.get(2)
                .map_or(word.into(), |v| format!("{word}={}", v.as_str())),
        )
    };
    let new: Vec<String> = inside
        .split('|')
        .map(|p| english(p).unwrap_or_else(|| p.to_string()))
        .collect();
    new.join("|") + "]]"
}
/// German articles use the German words, French ones the French. On the other wikis the English ones are common.
fn local<'a>(word: &'a str, code: &str) -> &'a str {
    match (code, word) {
        ("de", "thumb") => "mini",
        ("de", "right") => "rechts",
        ("de", "left") => "links",
        ("de", "center") => "zentriert",
        ("de", "none") => "ohne",
        ("de", "frame") => "gerahmt",
        ("de", "frameless") => "rahmenlos",
        ("de", "upright") => "hochkant",
        ("fr", "thumb") => "vignette",
        ("fr", "right") => "droite",
        ("fr", "left") => "gauche",
        ("fr", "center") => "centré",
        ("fr", "none") => "néant",
        ("fr", "frameless") => "sans_cadre",
        ("fr", "upright") => "redresse",
        _ => word,
    }
}
/// Files in a gallery have the name of the namespace in front too, or nothing.
fn galleries(t: &str, to: &Target) -> String {
    lazy!(GALLERY, r"(?is)<gallery\b[^>]*>.*?</gallery\s*>");
    lazy!(
        LINE,
        &format!(
            r"(?im)^([ \t]*)(?:{})[ \t]*:[ \t]*",
            crate::customs::FILES.join("|")
        )
    );
    GALLERY
        .replace_all(t, |c: &regex::Captures| {
            LINE.replace_all(&c[0], format!("${{1}}{}:", to.words.file))
                .into_owned()
        })
        .into_owned()
}
/// File links can have links in their caption, so count the brackets.
fn convert_files(t: &str, k: &Map, to: &Target, v: &mut Losses) -> String {
    let (mut out, mut i) = (String::new(), 0);
    while let Some(p) = t[i..].find("[[").map(|x| x + i) {
        out += &t[i..p];
        let rest = &t[p + 2..];
        let heading = rest.split(['|', ']']).next().unwrap_or("");
        let Some(b) = FILE.captures(heading) else {
            out += "[[";
            i = p + 2;
            continue;
        };
        let (by, mut deep, mut j) = (t.as_bytes(), 0, p);
        while j + 1 < by.len() {
            match &by[j..j + 2] {
                b"[[" => {
                    deep += 1;
                    j += 2
                }
                b"]]" => {
                    deep -= 1;
                    j += 2;
                    if deep == 0 {
                        break;
                    }
                }
                _ => j += 1,
            }
        }
        if deep != 0 {
            out += "[[";
            i = p + 2;
            continue;
        }
        let name = templates::name_from(&b[1]);
        if k.without.contains(&name) {
            v.files.insert(name);
            i = j;
            if out.is_empty() || out.ends_with('\n') {
                while t[i..].starts_with('\n') {
                    i += 1
                }
            }
        } else {
            // A caption can contain a small image itself.
            let rest = convert_files(&options(&t[p + 2 + heading.len()..j], to), k, to, v);
            out += &format!("[[{}:{name}{rest}", to.words.file);
            i = j;
        }
    }
    out + &t[i..]
}
