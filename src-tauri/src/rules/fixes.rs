//! Standard corrections. `FIXES` lists them for the interface, `apply_fix` does the work.
use super::categories::{cat_link, cat_re, file_name};
use super::{
    ADDRESS, BOLD, CODED, COLON, ENTITY, ISBN, MISSPELT, OWN, REF, REFBLOK, REFNAME, TWICE,
};
use crate::{customs, scan, sources, templates, wikidate};
use regex::{Captures, Regex};
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::LazyLock;

pub struct Fix {
    pub id: &'static str,
    pub name: &'static str,
    /// Text for the edit summary.
    pub short: &'static str,
    /// Only changes the wikitext, not what readers see.
    pub cosmetic: bool,
}

pub const FIXES: &[Fix] = &[
    Fix {
        id: "external_link",
        name: "Repair double brackets around external links",
        short: "fixed external links",
        cosmetic: false,
    },
    Fix {
        id: "web_address",
        name: "Repair web addresses such as http//a.org and http://http://a.org",
        short: "repaired web addresses",
        cosmetic: false,
    },
    Fix {
        id: "wiki_address",
        name: "Turn full Wikipedia addresses in the text into ordinary links",
        short: "Wikipedia address to wikilink",
        cosmetic: false,
    },
    Fix {
        id: "isbn",
        name: "Write ISBN so that it becomes a link: ISBN-13: 978… becomes ISBN 978…",
        short: "ISBN format",
        cosmetic: false,
    },
    Fix {
        id: "ref_gap",
        name: "Remove space between punctuation and footnote",
        short: "removed space before footnote",
        cosmetic: false,
    },
    Fix {
        id: "mark_gap",
        name: "Remove a space before a comma, full stop or other punctuation mark",
        short: "whitespace",
        cosmetic: false,
    },
    Fix {
        id: "duplicate_cat",
        name: "Remove duplicate categories",
        short: "removed duplicate category",
        cosmetic: false,
    },
    Fix {
        id: "duplicate_refs",
        name: "Merge identical footnotes",
        short: "merged duplicate references",
        cosmetic: false,
    },
    Fix {
        id: "dates",
        name: "Dates: no zero in front of the day, and the usual capitals in names of months",
        short: "date format",
        cosmetic: false,
    },
    Fix {
        id: "citationdates",
        name: "English dates in citation templates: 3 May 2009 becomes 2009-05-03",
        short: "dates in citations",
        cosmetic: false,
    },
    Fix {
        id: "sorting",
        name: "Replace identical sort keys in all categories with DEFAULTSORT",
        short: "DEFAULTSORT",
        cosmetic: true,
    },
    Fix {
        id: "br",
        name: "Repair faulty line breaks such as </br>",
        short: "fixed line breaks",
        cosmetic: false,
    },
    Fix {
        id: "duplicate_word",
        name: "Remove double words such as 'the the'",
        short: "removed duplicate word",
        cosmetic: false,
    },
    Fix {
        id: "html_marks",
        name: "Bold and italics in wikitext instead of <b> and <i>",
        short: "HTML to wikitext",
        cosmetic: true,
    },
    Fix {
        id: "entities",
        name: "Ordinary characters instead of codes: &eacute; becomes é",
        short: "replaced character codes",
        cosmetic: true,
    },
    Fix {
        id: "link_code",
        name: "Readable links: [[Mercury_(planet)]] becomes [[Mercury (planet)]]",
        short: "readable links",
        cosmetic: true,
    },
    Fix {
        id: "links",
        name: "Simplify links: [[Mercury|Mercury]] becomes [[Mercury]]",
        short: "simplified links",
        cosmetic: true,
    },
    Fix {
        id: "namespace",
        name:
            "Names of namespaces in the language of the wiki, instead of File, Image and Category",
        short: "translated namespaces",
        cosmetic: true,
    },
    Fix {
        id: "headings",
        name: "Even out spaces around headings",
        short: "heading spacing",
        cosmetic: true,
    },
    Fix {
        id: "template_spaces",
        name: "Even out spaces in templates with one parameter per line",
        short: "spaces in templates",
        cosmetic: true,
    },
    Fix {
        id: "syntax",
        name:
            "Repair links and tags: [[Mercury||planet]], [[ Mercury ]], empty links and templates, <strike>",
        short: "repaired wiki syntax",
        cosmetic: false,
    },
    Fix {
        id: "self_links",
        name: "Remove links of a page to itself",
        short: "removed link to itself",
        cosmetic: false,
    },
    Fix {
        id: "bold_title",
        name: "Title in bold in the first sentence",
        short: "title in bold",
        cosmetic: false,
    },
    Fix {
        id: "refs_after",
        name: "Footnotes after the full stop or comma",
        short: "footnotes after punctuation",
        cosmetic: false,
    },
    Fix {
        id: "ref_list",
        name: "Add a list of footnotes if the page has footnotes without one",
        short: "added list of footnotes",
        cosmetic: false,
    },
    Fix {
        id: "citations",
        name: "Citation templates: remove empty double parameters, complete www. addresses",
        short: "repaired citation templates",
        cosmetic: false,
    },
    Fix {
        id: "degrees",
        name: "Degree signs: 20 ºC becomes 20 °C",
        short: "degree signs",
        cosmetic: false,
    },
    Fix {
        id: "bullets",
        name: "External links as a list",
        short: "external links as a list",
        cosmetic: false,
    },
    Fix {
        id: "dashes",
        name: "Periods with a dash: 1990-1995 becomes 1990–1995",
        short: "en dashes",
        cosmetic: false,
    },
    Fix {
        id: "hard_spaces",
        name: "No line break between a number and its unit: 5&nbsp;km",
        short: "non-breaking spaces",
        cosmetic: true,
    },
    Fix {
        id: "english_dates",
        name: "English dates: 3rd of March 2009 becomes 3 March 2009",
        short: "date format",
        cosmetic: false,
    },
    Fix {
        id: "cat_space",
        name: "Tidy categories: spaces, capitals, and sort keys that DEFAULTSORT already gives",
        short: "category layout",
        cosmetic: true,
    },
    Fix {
        id: "order",
        name: "Sort key and categories at the end of the page",
        short: "categories at the end",
        cosmetic: true,
    },
    Fix {
        id: "blanklines",
        name: "Remove superfluous blank lines, double spaces and spaces at the end of a line",
        short: "whitespace",
        cosmetic: true,
    },
];

lazy!(
    EXT,
    r"\[\[\s*(https?://[^\s\[\]|]+)(?:[\s|]+([^\[\]]*))?\]\]"
);

lazy!(REFSP, r"([.,;:!?])[ \t]+(<ref[\s>])");

lazy!(BR, r"(?i)</br\s*/?>|<br\s*\\>|<br\.>|<\s+br\s*/?>");

lazy!(PIPE, r"\[\[([^\[\]|#:\n]+)\|([^\[\]|\n]+)\]\]");

lazy!(NS, r"(?i)\[\[\s*(file|image|afbeelding|category)\s*:\s*");

lazy!(
    HEADING,
    r"(?m)^(={2,6})[ \t]*([^=\n](?:[^\n]*?[^=\n])?)[ \t]*(={2,6})[ \t]*$"
);

lazy!(END, r"(?m)[ \t]+$");

lazy!(WHITE, r"\n{4,}");

// Deliberately a short list: words such as 'dat dat' and 'die die' can be right.
/// Only words that are never right twice in a row: "omdat het het grootste is" and "komt voor voor 1900" are fine.
/// The first may not be the end of a longer word ("[[dorp]]en en"), the second not the start of one ("de de-escalatie").
static DUPLICATE: LazyLock<HashMap<&str, fancy_regex::Regex>> = LazyLock::new(|| {
    ["nl", "en", "fr", "es", "it", "pt", "pl", "sv", "ru", "id"]
        .into_iter()
        .map(|l| {
            let words = customs::doubles(l).join("|");
            let pattern = format!(r"(?<![\w\]}}>'’/-])({words})[ \t]+\1(?![\w'’/-])");
            (l, fancy_regex::Regex::new(&pattern).unwrap())
        })
        .collect()
});

/// The Dutch Wikipedia writes {{Appendix}} with a capital.
fn appendix_capital(t: &str) -> String {
    lazy!(SMALL, r"\{\{(\s*)appendix(\s*[|}])");
    if language() != "nl" || !super::host().is_empty() && !super::host().contains("wikipedia") {
        return t.into();
    }
    replace(t, &SMALL, false, |c| {
        Some(format!("{{{{{}Appendix{}", &c[1], &c[2]))
    })
}

/// Months without a capital, as the Dutch Wikipedia writes them: "24 Februari 2014", and "in Februari 2014" behind a word
/// in lower case. Elsewhere the capital can be right, such as at the beginning of a sentence. Also in tables.
fn small_months(t: &str) -> String {
    lazy!(
        MONTH,
        r"(\b(?:[12]?\d|3[01]|\p{Ll}+,?) )(Januari|Februari|Maart|April|Mei|Juni|Juli|Augustus|September|Oktober|November|December)( \d{4}\b)"
    );
    lazy!(TABLE, r"(?m)^[ \t:]*(?:\{\||\|\}(?:[^}]|$))");
    // The mask leaves tables alone, so it gets a text of the same length without their marks.
    let open = TABLE.replace_all(t, |c: &Captures| c[0].replace(['{', '|', '}'], " "));
    let m = scan::edit_mask(&open, true);
    MONTH
        .replace_all(t, |c: &Captures| {
            if m[c.get(0).unwrap().start()] {
                c[0].to_string()
            } else {
                format!("{}{}{}", &c[1], c[2].to_lowercase(), &c[3])
            }
        })
        .into_owned()
}
/// The language of the wiki this thread works for.
fn language() -> String {
    customs::language(&super::host()).into()
}

pub(super) fn replace(
    t: &str,
    re: &Regex,
    strict: bool,
    f: impl Fn(&Captures) -> Option<String>,
) -> String {
    let m = scan::edit_mask(t, strict);
    re.replace_all(t, |c: &Captures| {
        let g = c.get(0).unwrap();
        if m[g.start()] {
            g.as_str().to_string()
        } else {
            f(c).unwrap_or_else(|| g.as_str().to_string())
        }
    })
    .into_owned()
}

pub fn first_upper(s: &str) -> String {
    let s = s.replace('_', " ");
    let s = s.trim();
    let mut c = s.chars();
    c.next()
        .map_or(String::new(), |e| e.to_uppercase().chain(c).collect())
}

pub(super) fn simplify_link(c: &Captures) -> Option<String> {
    let (target, label) = (c[1].trim(), &c[2]);
    if first_upper(target) == first_upper(label) && label.trim() == label {
        return Some(format!("[[{label}]]"));
    }
    // The wiki glues certain letters after ]] to the link; which ones depends on the language.
    let n = target.chars().count();
    let (heading, tail): (String, String) = (
        label.chars().take(n).collect(),
        label.chars().skip(n).collect(),
    );
    let host = super::host();
    let trail = !tail.is_empty() && tail.chars().all(|x| customs::in_trail(&host, x));
    (trail && first_upper(target) == first_upper(&heading)).then(|| format!("[[{heading}]]{tail}"))
}

/// "Caf%C3%A9_X" as people write it; None if it is no valid text or cannot be the target of a link.
pub(super) fn readable(s: &str) -> Option<String> {
    let (b, mut out, mut i) = (s.as_bytes(), vec![], 0);
    while i < b.len() {
        match (
            b[i],
            s.get(i + 1..i + 3)
                .and_then(|h| u8::from_str_radix(h, 16).ok()),
        ) {
            (b'%', Some(n)) => {
                out.push(n);
                i += 3;
            }
            (c, _) => {
                out.push(if c == b'_' { b' ' } else { c });
                i += 1;
            }
        }
    }
    let out = String::from_utf8(out).ok()?;
    (!out.trim().is_empty() && !out.contains(|c: char| "[]{}|<>".contains(c) || c.is_control()))
        .then(|| out.split_whitespace().collect::<Vec<_>>().join(" "))
}

pub(super) fn cat_space(t: &str) -> String {
    lazy!(
        KEY,
        &format!(
            r"(?i)\{{\{{\s*(?:{})\s*[:：]\s*([^{{}}\n]*?)\s*\}}\}}",
            customs::SORT_NAMES
        )
    );
    let given = KEY.captures(t).map(|c| c[1].to_string());
    replace(t, &cat_re(), false, |c| {
        let raw = c.get(0).unwrap().as_str();
        let space = raw[2..].split(':').next().unwrap_or("").trim();
        let key = c
            .get(2)
            .map(|k| k.as_str()[1..].to_string())
            .filter(|k| given.as_deref() != Some(k.trim_end()));
        // A space in front puts the page at the front of the list.
        let key = key.map(|k| {
            if k.trim().is_empty() {
                k
            } else {
                k.trim_end().to_string()
            }
        });
        Some(format!(
            "[[{space}:{}{}]]",
            first_upper(&c[1]),
            key.map_or(String::new(), |k| format!("|{k}"))
        ))
    })
}

pub fn apply_fix(id: &str, t: &str, title: &str) -> String {
    let mut t = one_fix(id, t, title);
    // "de de de" and [[[a]]] take more than one time.
    if matches!(id, "duplicate_word" | "external_link") {
        for _ in 0..8 {
            let next = one_fix(id, &t, title);
            if next == t {
                break;
            }
            t = next;
        }
    }
    t
}
fn one_fix(id: &str, t: &str, title: &str) -> String {
    use crate::tidy;
    match id {
        "syntax" => tidy::syntax(t),
        "self_links" => tidy::self_links(t, title),
        "bold_title" => tidy::bold_title(t, title),
        "degrees" => tidy::degrees(t),
        "hard_spaces" => tidy::hard_spaces(t),
        "dashes" => tidy::dashes(t),
        "refs_after" => tidy::refs_after(t),
        "ref_list" => tidy::reference_list(t, &cat_re(), &super::host()),
        "bullets" => tidy::bullets(t),
        "english_dates" => tidy::english_dates(t),
        "citations" => tidy::citations(t, &language()),
        "order" => tidy::order(t, &cat_re()),
        "cat_space" => cat_space(t),
        "web_address" => web_address(t),
        "wiki_address" => wiki_address(t),
        "isbn" => replace(t, &ISBN, false, |c| {
            Some(format!("{}ISBN {}", &c[1], &c[2]))
        }),
        "html_marks" => html_marks(t),
        "entities" => entities(t),
        // Without a label the target is on the page as well, and a name such as mod_python is meant that way.
        "link_code" => replace(t, &CODED, false, |c| {
            if &c[2] != "]]" || c[1].contains("_(") || c[1].contains('%') {
                Some(format!("[[{}{}", readable(&c[1])?, &c[2]))
            } else {
                None
            }
        }),
        "external_link" => replace(t, &EXT, false, |c| {
            Some(
                match c
                    .get(2)
                    .map(|m| m.as_str().trim())
                    .filter(|s| !s.is_empty())
                {
                    Some(l) => format!("[{} {l}]", &c[1]),
                    None => format!("[{}]", &c[1]),
                },
            )
        }),
        "ref_gap" => {
            // The mask hides footnotes themselves; not the punctuation before them.
            replace(t, &REFSP, false, |c| Some(format!("{}{}", &c[1], &c[2])))
        }
        "br" => replace(t, &BR, false, |_| Some("<br />".into())),
        "mark_gap" => mark_gap(t),
        "links" => {
            let t = replace(t, &PIPE, false, simplify_link);
            even_links(&t)
        }
        "namespace" => replace(t, &NS, false, |c| {
            Some(if c[1].eq_ignore_ascii_case("category") {
                cat_link("").trim_end_matches(']').into()
            } else {
                format!("[[{}:", file_name())
            })
        }),
        "template_spaces" => appendix_capital(&crate::templates::even_spaces(t)),
        "headings" => replace(t, &HEADING, false, |c| {
            (c[1] == c[3]).then(|| format!("{} {} {}", &c[1], c[2].trim(), &c[1]))
        }),
        "blanklines" => {
            let t = line_ends(t);
            let t = double_spaces(&t);
            let t = replace(&t, &WHITE, false, |_| Some("\n\n".into()));
            let t = tidy::intro_line(&t);
            tidy::end_gap(&t, &cat_re())
        }
        "duplicate_word" => duplicate_word(t),
        "duplicate_refs" => duplicate_refs(t),
        "sorting" => sorting(t),
        "dates" => {
            let l = language();
            let t = wikidate::written(&l).map_or(t.into(), |re| {
                replace(t, re, true, |c| wikidate::tidied(&l, c))
            });
            if ["", crate::db::DUTCH].contains(&super::host().as_str()) {
                small_months(&t)
            } else {
                t
            }
        }
        "citationdates" => citationdates(t, &language()),
        "duplicate_cat" => duplicate_cat(t),
        _ => t.into(),
    }
}

/// "word ," becomes "word,". French and its neighbours do put a space before ; : ? and !, and in "1 : 100" it is meant.
fn mark_gap(t: &str) -> String {
    lazy!(
        MARK,
        r"(?m)([\p{L}\p{N}\])}'’%°])[ \t]+([.,;:?!])([ \t]+[^ \t\n]?|<ref|$)"
    );
    let wide = [
        "nl", "en", "simple", "de", "es", "it", "pt", "pl", "sv", "ru", "uk", "id", "vi", "tr",
        "cs", "da", "no", "fi", "ca", "ro", "hu",
    ]
    .contains(&language().as_str());
    let m = scan::edit_mask(t, true);
    MARK.replace_all(t, |c: &Captures| {
        let whole = c.get(0).unwrap();
        let mark = c.get(2).unwrap();
        let line = t[..whole.start()].rfind('\n').map_or(0, |i| i + 1);
        let digit = |s: &str| s.chars().last().is_some_and(|c| c.is_ascii_digit());
        // In "; term : meaning" the colon is markup, and a line with a space or a table is laid out on purpose.
        let layout = t[line..].starts_with([';', ' ', '|', '!', '{']);
        let sum = &c[2] == ":" && digit(&c[1]) && digit(&c[3]);
        if m[mark.start()] || layout || sum || !wide && !matches!(&c[2], "." | ",") {
            whole.as_str().to_string()
        } else {
            format!("{}{}{}", &c[1], &c[2], &c[3])
        }
    })
    .into_owned()
}
/// "[[A | B]]" becomes "[[A|B]]", unless a space there is the only one between two words.
fn even_links(t: &str) -> String {
    let m = scan::edit_mask(t, false);
    PIPE.replace_all(t, |c: &Captures| {
        let g = c.get(0).unwrap();
        let (target, label) = (c[1].trim(), &c[2]);
        if m[g.start()] || target.is_empty() || label.trim().is_empty() {
            return g.as_str().to_string();
        }
        let apart =
            |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && c != ']' && c != '[');
        let mut label = label;
        if apart(t[..g.start()].chars().next_back()) {
            label = label.trim_start();
        }
        if apart(t[g.end()..].chars().next()) {
            label = label.trim_end();
        }
        format!("[[{target}|{label}]]")
    })
    .into_owned()
}

/// Without spaces at the end of a line. A parameter such as "| name = " may keep them: that is where the value goes.
pub(crate) fn line_ends(t: &str) -> String {
    let m = scan::edit_mask(t, false);
    END.replace_all(t, |c: &Captures| {
        let g = c.get(0).unwrap();
        let line = t[..g.start()].rfind('\n').map_or(0, |i| i + 1);
        if m[g.start()] || t[line..].trim_start().starts_with('|') {
            g.as_str().to_string()
        } else {
            String::new()
        }
    })
    .into_owned()
}

/// One space instead of several in the middle of a line. Templates and tables are often lined up with spaces, and a
/// line that begins with a space is shown as it is.
pub(crate) fn double_spaces(t: &str) -> String {
    lazy!(SEVERAL, r"[^\s] {2,}[^\s]");
    if !SEVERAL.is_match(t) {
        return t.into();
    }
    let (m, code) = (scan::mask(t), scan::edit_mask(t, false));
    let (mut out, mut pos) = (String::with_capacity(t.len()), 0);
    for line in t.split_inclusive('\n') {
        let whole = line.starts_with([' ', '|', '!', '{']);
        let text = line.trim_end();
        let mut before = ' ';
        for (i, c) in line.char_indices() {
            let extra = c == ' ' && before == ' ' && i > 0 && i < text.len();
            if whole || !extra || m[pos + i] || code[pos + i] {
                out.push(c);
            }
            before = c;
        }
        pos += line.len();
    }
    out
}

/// Repairs addresses such as `http//a.org` and `http://http://a.org`.
fn web_address(t: &str) -> String {
    let t = replace(t, &TWICE, false, |c| Some(c[1].to_string()));
    let t = replace(&t, &COLON, false, |c| {
        Some(format!("{}{}://{}", &c[1], &c[2], &c[3]))
    });
    replace(&t, &MISSPELT, false, |c| {
        Some(format!("{}http{}://", &c[1], c[2].to_lowercase()))
    })
}

/// Turns full addresses of Wikipedia into links. Not in templates and footnotes: there an address can be a source.
fn wiki_address(t: &str) -> String {
    let m = scan::mask(t);
    let host = super::host();
    let own = match host.split('.').next() {
        None | Some("") => "nl",
        Some(x) => x,
    };
    OWN.replace_all(t, |c: &Captures| {
        let as_it_was = || c[0].to_string();
        if m[c.get(0).unwrap().start()] {
            return as_it_was();
        }
        let (language, Some(target), label) = (c[1].to_lowercase(), readable(&c[2]), c[3].trim())
        else {
            return as_it_was();
        };
        let prefix = if language == own {
            if target.contains(':') {
                ":".to_string()
            } else {
                String::new()
            }
        } else {
            format!(":{language}:")
        };
        if language == "www" {
            as_it_was()
        } else if prefix.is_empty() && target == label {
            format!("[[{label}]]")
        } else {
            format!("[[{prefix}{target}|{label}]]")
        }
    })
    .into_owned()
}

/// `<b>` and `<i>` become quotes.
fn html_marks(t: &str) -> String {
    let quote = |i: usize| t.as_bytes().get(i) == Some(&b'\'');
    let m = scan::edit_mask(t, false);
    BOLD.replace_all(t, |c: &Captures| {
        let g = c.get(0).unwrap();
        // Next to other quotes the marks would run together.
        if m[g.start()]
            || !c[1].eq_ignore_ascii_case(&c[3])
            || c[2].trim().is_empty()
            || (g.start() > 0 && quote(g.start() - 1))
            || quote(g.end())
        {
            return g.as_str().to_string();
        }
        let q = if c[1].eq_ignore_ascii_case("b") {
            "'''"
        } else {
            "''"
        };
        format!("{q}{}{q}", &c[2])
    })
    .into_owned()
}

/// `&eacute;` becomes é, where that cannot change the meaning.
fn entities(t: &str) -> String {
    let addresses: Vec<_> = ADDRESS.find_iter(t).map(|x| x.range()).collect();
    let m = scan::edit_mask(t, false);
    ENTITY.replace_all(t, |c: &Captures| {
                let g = c.get(0).unwrap();
                let plain = html_escape::decode_html_entities(g.as_str());
                let mut l = plain.chars();
                // Spaces and characters with a meaning in wikitext stay as they are.
                let ok = matches!((l.next(), l.next()), (Some(x), None) if x.is_alphabetic() || "–—…“”‘’„«»€£°×½¼¾²³·•§†".contains(x));
                if ok && !m[g.start()] && !addresses.get(addresses.partition_point(|a| a.end <= g.start())).is_some_and(|a| a.contains(&g.start())) { plain.into_owned() } else { g.as_str().to_string() }
            }).into_owned()
}

/// Removes the second of two equal words.
fn duplicate_word(t: &str) -> String {
    let Some(double) = DUPLICATE.get(language().as_str()) else {
        return t.into();
    };
    let m = scan::edit_mask(t, true);
    double
        .replace_all(t, |c: &fancy_regex::Captures<str>| {
            let g = c.get(0).unwrap();
            if m[g.start()] {
                g.as_str().to_string()
            } else {
                c[1].to_string()
            }
        })
        .into_owned()
}

/// Removes a category that is there already, with its line. A sort key that only the second one has stays.
fn duplicate_cat(t: &str) -> String {
    let m = scan::edit_mask(t, false);
    // Per category where in `out` a sort key can still be added.
    let mut seen: HashMap<String, Option<usize>> = HashMap::new();
    let mut out = String::new();
    let mut l = 0;
    for c in cat_re().captures_iter(t) {
        let g = c.get(0).unwrap();
        if m[g.start()] {
            continue;
        }
        out.push_str(&t[l..g.start()]);
        l = g.start();
        let name = first_upper(&c[1]);
        let Some(room) = seen.get_mut(&name) else {
            let room = c.get(2).is_none().then(|| out.len() + g.len() - 2);
            seen.insert(name, room);
            continue;
        };
        if let (Some(at), Some(key)) = (*room, c.get(2)) {
            *room = None;
            out.insert_str(at, key.as_str());
            for later in seen.values_mut().flatten().filter(|x| **x > at) {
                *later += key.len();
            }
        }
        l = g.end();
        if out.ends_with('\n') && t[l..].starts_with('\n') {
            l += 1;
        }
    }
    out.push_str(&t[l..]);
    out
}

/// Merges footnotes with exactly the same content. Footnotes with a group are left alone.
pub(super) fn duplicate_refs(t: &str) -> String {
    let m = scan::edit_mask(t, false);
    let blocks: Vec<_> = REFBLOK.find_iter(t).map(|x| x.range()).collect();
    let plain = |s: &str| s.trim_matches(['"', '\'']).to_string();
    let names: HashSet<String> = REFNAME.captures_iter(t).map(|c| plain(&c[1])).collect();
    // Other wikis than the Dutch one get an English word.
    let word = if super::HERE.with(|h| h.borrow().is_some()) {
        "source"
    } else {
        "Bron"
    };
    let mut fresh = (1..)
        .map(|i| format!("{word}{i}"))
        .filter(|n| !names.contains(n));
    let mut groups: Vec<(String, Vec<(std::ops::Range<usize>, Option<String>)>)> = vec![];
    let mut known: HashMap<String, usize> = HashMap::new();
    for c in REF.captures_iter(t) {
        let g = c.get(0).unwrap();
        let content = c[2].trim().to_string();
        let low = content.to_lowercase();
        if m[g.start()]
            || blocks.iter().any(|b| b.contains(&g.start()))
            || content.chars().count() < 15
            || low.starts_with("idem")
            || low.starts_with("ibid")
        {
            continue;
        }
        let e = (g.range(), c.get(1).map(|n| plain(n.as_str())));
        match known.get(&content) {
            Some(n) => groups[*n].1.push(e),
            None => {
                known.insert(content.clone(), groups.len());
                groups.push((content, vec![e]));
            }
        }
    }
    let mut modify = vec![];
    for (content, spots) in groups.into_iter().filter(|g| g.1.len() > 1) {
        let name = spots[0]
            .1
            .clone()
            .or_else(|| spots.iter().find_map(|p| p.1.clone()))
            .unwrap_or_else(|| fresh.next().unwrap());
        if name.contains('"') {
            continue;
        }
        modify.push((
            spots[0].0.clone(),
            format!("<ref name=\"{name}\">{content}</ref>"),
        ));
        for (r, n) in &spots[1..] {
            // Another name may be in use elsewhere.
            if n.as_ref().is_none_or(|n| *n == name) {
                modify.push((r.clone(), format!("<ref name=\"{name}\" />")));
            }
        }
    }
    if modify.len() < 2 {
        return t.into();
    }
    modify.sort_by_key(|w| std::cmp::Reverse(w.0.start));
    let mut out = t.to_string();
    for (r, n) in modify {
        out.replace_range(r, &n);
    }
    out
}

pub(super) fn sorting(t: &str) -> String {
    lazy!(
        GIVEN,
        &format!(r"(?i)\{{\{{\s*(?:{})\s*[:：]", customs::SORT_NAMES)
    );
    let own = crate::habits::of(&super::host());
    if GIVEN.is_match(t) || own.is_some_and(|h| h.has_sort(t)) {
        return t.into();
    }
    let m = scan::edit_mask(t, false);
    let re = cat_re();
    let cats: Vec<_> = re
        .captures_iter(t)
        .filter(|c| !m[c.get(0).unwrap().start()])
        .collect();
    let key = |c: &Captures| {
        c.get(2)
            .map(|x| x.as_str()[1..].trim_end().to_string())
            .unwrap_or_default()
    };
    let Some(s) = cats.first().map(key) else {
        return t.into();
    };
    if cats.len() < 2
        || s.chars().filter(|c| c.is_alphabetic()).count() < 2
        // DEFAULTSORT would lose the space that puts the page at the front.
        || s.starts_with(' ')
        || cats.iter().any(|c| key(c) != s)
    {
        return t.into();
    }
    let out = replace(t, &re, false, |c| Some(cat_link(&c[1])));
    let b = cats[0].get(0).unwrap().start();
    let name = customs::sort_name(&super::host());
    format!("{}{{{{{name}:{s}}}}}\n{}", &out[..b], &out[b..])
}

/// `language` is that of the wiki.
pub(super) fn citationdates(t: &str, language: &str) -> String {
    lazy!(
        AND1,
        r"(?i)^(\d{1,2}) (january|february|march|april|may|june|july|august|september|october|november|december),? (\d{4})$"
    );
    lazy!(
        AND2,
        r"(?i)^(january|february|march|april|may|june|july|august|september|october|november|december) (\d{1,2}),? (\d{4})$"
    );
    const MONTHS: [&str; 12] = [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ];
    let month = |s: &str| {
        MONTHS
            .iter()
            .position(|m| *m == s.to_lowercase())
            .map(|i| i as u32 + 1)
    };
    let mut spots = vec![];
    for s in templates::every(t)
        .iter()
        .filter(|s| sources::is_citation(language, &s.name))
    {
        for p in s.params.iter().filter(|p| {
            // The templates know the English names as well. The German {{Literatur}} has capitals.
            let name = if language == "nl" {
                p.name.clone()
            } else {
                p.name.to_lowercase()
            };
            [
                "date",
                "accessdate",
                "access-date",
                "archivedate",
                "archive-date",
            ]
            .contains(&name.as_str())
                || sources::date_parameters(language).contains(&name.as_str())
        }) {
            let Some(b) = p.after_is else { continue };
            let raw = &t[b..p.end];
            let w = raw.trim();
            let d = AND1
                .captures(w)
                .and_then(|c| Some((c[3].parse().ok()?, month(&c[2])?, c[1].parse().ok()?)))
                .or_else(|| {
                    AND2.captures(w)
                        .and_then(|c| Some((c[3].parse().ok()?, month(&c[1])?, c[2].parse().ok()?)))
                });
            // Where the month has the same name, the date is right as it is.
            let d = d.filter(|x| language == "nl" || !wikidate::same_as_english(language, x.1));
            if let Some(d) = d.and_then(|(j, m, d)| chrono::NaiveDate::from_ymd_opt(j, m, d)) {
                let v = b + raw.len() - raw.trim_start().len();
                spots.push((v..v + w.len(), d.to_string()));
            }
        }
    }
    let mut out = t.to_string();
    spots.sort_by_key(|p| std::cmp::Reverse(p.0.start));
    for (r, n) in spots {
        out.replace_range(r, &n);
    }
    out
}
