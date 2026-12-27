//! More of the general fixes that AutoWikiBrowser has. Each does one thing, is off by default, and leaves code, comments and nowiki alone.
use crate::{rules::fixes::first_upper, scan, templates};
use regex::{Captures, Regex};
use std::collections::HashSet;
use std::sync::LazyLock;

/// Replaces what `f` changes, outside what the mask protects. With `strict` also not in templates, footnotes, link targets and quotes.
fn change(
    t: &str,
    re: &Regex,
    strict: bool,
    f: impl Fn(&Captures, &str, &str) -> Option<String>,
) -> String {
    lazy!(
        CODE,
        r"(?is)<code\b[^<>]*>.*?</code\s*>|<tt\b[^<>]*>.*?</tt\s*>|<kbd\b[^<>]*>.*?</kbd\s*>|<samp\b[^<>]*>.*?</samp\s*>"
    );
    if !re.is_match(t) {
        return t.into();
    }
    let mut m = scan::edit_mask(t, strict);
    for x in CODE.find_iter(t) {
        m[x.range()].fill(true);
    }
    re.replace_all(t, |c: &Captures| {
        let g = c.get(0).unwrap();
        if m[g.range()].iter().any(|x| *x) {
            return g.as_str().to_string();
        }
        f(c, &t[..g.start()], &t[g.end()..]).unwrap_or_else(|| g.as_str().to_string())
    })
    .into_owned()
}
fn letter_at_end(s: &str) -> bool {
    s.chars().next_back().is_some_and(|c| c.is_alphanumeric())
}
fn letter_at_start(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_alphanumeric())
}
fn same_title(a: &str, b: &str) -> bool {
    first_upper(a) == first_upper(b)
}
fn in_heading(before: &str) -> bool {
    before
        .rsplit('\n')
        .next()
        .is_some_and(|l| l.starts_with('='))
}

/// [[a||b]], [[ a ]], [[]], {{}}, empty <sub></sub> and <strike>.
pub fn syntax(t: &str) -> String {
    lazy!(DOUBLE, r"\[\[([^\[\]|\n]+)\|{2,}([^\[\]|\n]+)\]\]");
    lazy!(EMPTY, r"\[\[[ \t]*\]\]|\{\{[ \t]*\}\}");
    lazy!(
        LOOSE,
        r"\[\[([ \t]*)([^\[\]|\n]*?)([ \t]*)(\|[^\[\]\n]*?)?\]\]"
    );
    lazy!(
        NOTHING,
        r"(?i)<(gallery|center|blockquote|sub|sup|small)\b[^<>/]*>(\s*)</(gallery|center|blockquote|sub|sup|small)\s*>"
    );
    lazy!(STRIKE, r"(?is)<strike\b([^<>]*)>(.*?)</strike\s*>");
    let t = change(t, &EMPTY, false, |_, _, _| Some(String::new()));
    let t = change(&t, &DOUBLE, false, |c, _, _| {
        Some(format!("[[{}|{}]]", &c[1], &c[2]))
    });
    let t = change(&t, &NOTHING, false, |c, before, after| {
        c[1].eq_ignore_ascii_case(&c[3]).then(|| {
            // An empty superscript with a space in it can be all that keeps two words apart.
            let apart = !c[2].is_empty()
                && ["sub", "sup", "small"].contains(&c[1].to_lowercase().as_str())
                && letter_at_end(before)
                && letter_at_start(after);
            if apart {
                " ".into()
            } else {
                String::new()
            }
        })
    });
    let t = change(&t, &STRIKE, false, |c, _, _| {
        (!c[2].to_lowercase().contains("<strike") && !c[1].ends_with('/'))
            .then(|| format!("<s{}>{}</s>", &c[1], &c[2]))
    });
    change(&t, &LOOSE, false, |c, before, after| {
        let label = c.get(4).map_or("", |m| m.as_str());
        if c[2].is_empty() || (c[1].is_empty() && c[3].is_empty()) {
            return None;
        }
        // The space moves outside the link if two words would otherwise run together.
        let text = before
            .rsplit('\n')
            .next()
            .is_some_and(|l| l.contains(|x: char| x.is_alphanumeric()));
        let front = if !c[1].is_empty()
            && (letter_at_end(before)
                || (text
                    && before.ends_with(['.', ',', ';', ':', '!', '?', ')', ']', '}', '–', '—'])))
        {
            " "
        } else {
            ""
        };
        let back = if label.is_empty()
            && !c[3].is_empty()
            && (letter_at_start(after) || after.starts_with(['(', '[', '“', '„', '–', '—']))
        {
            " "
        } else {
            ""
        };
        Some(format!("{front}[[{}{label}]]{back}", &c[2]))
    })
}

/// A link of a page to itself shows as bold text; ordinary text is what was meant.
pub fn self_links(t: &str, title: &str) -> String {
    lazy!(LINK, r"\[\[([^\[\]|#\n]+)(?:\|([^\[\]|\n]+))?\]\]");
    if title.trim().is_empty() || scan::is_redirect(t) {
        return t.into();
    }
    change(t, &LINK, false, |c, _, _| {
        same_title(&c[1], title).then(|| c.get(2).map_or(c[1].trim(), |m| m.as_str()).to_string())
    })
}

/// "Boom (plant)" is called "Boom" in the text.
pub fn plain_name(title: &str) -> &str {
    title
        .rsplit_once(" (")
        .filter(|x| x.1.ends_with(')'))
        .map_or(title, |x| x.0)
        .trim()
}

/// The first mention of the title in the introduction in bold, if nothing there is bold yet.
pub fn bold_title(t: &str, title: &str) -> String {
    let name = plain_name(title);
    if name.chars().count() < 2
        || title.contains(':')
        || scan::is_redirect(t)
        || templates::is_disambiguation(t)
        || name.starts_with("Lijst van ")
        || ["List of ", "Liste ", "Lista "]
            .iter()
            .any(|x| name.starts_with(x))
        || name.chars().all(|c| c.is_ascii_digit())
    {
        return t.into();
    }
    let lead = &t[..t.find("\n=").unwrap_or(t.len())];
    let m = scan::edit_mask(t, true);
    let shown = |i: usize| !m[i];
    if lead.match_indices("'''").any(|(i, _)| shown(i)) {
        return t.into();
    }
    let places = lead.match_indices(name).map(|x| x.0).chain(
        name.chars()
            .next()
            .filter(|c| c.is_uppercase())
            .and_then(|c| {
                // The title of a common noun starts with a capital that the text does not have.
                let low = c.to_lowercase().collect::<String>() + &name[c.len_utf8()..];
                lead.find(&low)
            }),
    );
    let len = name.len();
    let Some(i) = places.filter(|i| lead.is_char_boundary(i + len) && (*i..i + len).all(shown) && !letter_at_end(&lead[..*i]) && !letter_at_start(&lead[i + len..])
        // Not in a list, an indented line for another page, a table or a heading, and not a part of a longer name.
        && !lead[..*i].rsplit('\n').next().is_some_and(|l| l.trim_start().starts_with([':', ';', '*', '#', '=', '|', '!', '{']))
        && !lead[..*i].ends_with(['-', '–']) && !lead[i + len..].starts_with(['-', '–'])
        && !lead[..*i].ends_with(['[', '|', '\'']) && !lead[i + len..].starts_with([']', '|', '\''])).min() else { return t.into() };
    // Further on in the introduction it is no definition any more.
    let first = lead[..i]
        .char_indices()
        .filter(|(k, c)| shown(*k) && !c.is_whitespace())
        .count();
    if first > 60 {
        return t.into();
    }
    format!("{}'''{}'''{}", &t[..i], &t[i..i + len], &t[i + len..])
}

/// 20 ºC, 20 ˚C and 20 degrees written with a letter o in superscript.
pub fn degrees(t: &str) -> String {
    lazy!(
        WRONG,
        r"(\d)([ \u{a0}]|&nbsp;)?(?:[º˚]|<sup>[oO0]</sup>)[ ]?([CF])\b"
    );
    change(t, &WRONG, true, |c, _, _| {
        Some(format!(
            "{}{}°{}",
            &c[1],
            c.get(2).map_or(" ", |m| m.as_str()),
            &c[3]
        ))
    })
}
pub fn hard_spaces(t: &str) -> String {
    lazy!(
        UNIT,
        r"(\d) (km/h|km²|kWh|MWh|cm|mm|km|kg|mg|µg|ml|dB|Hz|kHz|MHz|GHz|kW|MW|GW|°C|°F|m²|m³|pk|hp)"
    );
    change(t, &UNIT, true, |c, before, after| {
        (!in_heading(before) && !letter_at_start(after) && !after.starts_with(['/', '²', '³']))
            .then(|| format!("{}&nbsp;{}", &c[1], &c[2]))
    })
}
/// 1990-1995 with an en dash. Only whole years, so that numbers and dates are left alone.
pub fn dashes(t: &str) -> String {
    lazy!(YEARS, r"\b(1\d{3}|20\d{2})-(1\d{3}|20\d{2})\b");
    change(t, &YEARS, true, |c, before, after| {
        let part =
            |x: Option<char>| x.is_some_and(|x| x.is_alphanumeric() || "-–/.:_=".contains(x));
        // A full stop after it can be the end of the sentence.
        let joined = part(before.chars().next_back())
            || (part(after.chars().next())
                && !after.starts_with(". ")
                && !after.starts_with(".\n")
                && after != ".");
        (!joined && !in_heading(before) && c[1] < c[2]).then(|| format!("{}–{}", &c[1], &c[2]))
    })
}
/// Footnotes behind the full stop or comma. Not if there is punctuation in front of the footnote already.
pub fn refs_after(t: &str) -> String {
    lazy!(
        BEFORE,
        r"(?is)((?:<ref\b[^<>]*/>|<ref\b(?:[^<>/]|/[^>])*>(?:[^<]|</?[^/r]|</?r[^e])*?</ref\s*>)+)[ \t]*([.,;:])"
    );
    change(t, &BEFORE, false, |c, before, after| {
        // Otherwise it is "...", 1.000 or a name such as .NET.
        let end =
            after.is_empty() || after.starts_with('<') || after.starts_with(char::is_whitespace);
        (end && before
            .chars()
            .next_back()
            .is_some_and(|x| x.is_alphanumeric() || "]})'\"”’%".contains(x)))
        .then(|| format!("{}{}", &c[2], &c[1]))
    })
}
/// Links under "External links" as a list.
pub fn bullets(t: &str) -> String {
    lazy!(
        EXTERNAL,
        r"(?i)^={2,3}\s*(?:externe links?|externe koppelingen?|external links?|weblinks?|liens? externes?|enlaces? externos?|ligaç(?:ão|ões) externas?|collegament[io] estern[io]|link(?:i)? zewnętrzn[ey]|extern(?:a länkar| länk)|ссылки|外部リンク|外部[链連鏈][接結结]|وصلات خارجية|pranala luar)\s*={2,3}\s*$"
    );
    let m = scan::edit_mask(t, false);
    let blocks = templates::every(t);
    let (mut out, mut inside, mut pos, mut table) = (String::new(), false, 0, 0usize);
    for line in t.split_inclusive('\n') {
        if line.starts_with('=') {
            inside = EXTERNAL.is_match(line.trim_end());
        }
        let low = line.trim_start().to_ascii_lowercase();
        if low.starts_with("{|") {
            table += 1;
        } else if low.starts_with("|}") && !low.starts_with("|}}") {
            table = table.saturating_sub(1);
        }
        let part = table > 0 || blocks.iter().any(|s| s.begin < pos && pos < s.end);
        if inside && !part && !m[pos] && (low.starts_with("[http") || low.starts_with("http")) {
            out.push_str("* ");
            out.push_str(line.trim_start());
        } else {
            out.push_str(line);
        }
        pos += line.len();
    }
    out
}
/// English dates: "3rd of March 2009" becomes "3 March 2009".
pub fn english_dates(t: &str) -> String {
    const MONTH: &str =
        "(January|February|March|April|May|June|July|August|September|October|November|December)";
    static DAY: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"\b0?(\d{{1,2}})(st|nd|rd|th)?( of)? {MONTH},? (\d{{4}})\b"
        ))
        .unwrap()
    });
    static AMERICAN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"\b{MONTH} 0?(\d{{1,2}})(?:st|nd|rd|th)?,? (\d{{4}})\b"
        ))
        .unwrap()
    });
    static OF: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!(r"\b{MONTH} of (\d{{4}})\b")).unwrap());
    let day = |d: &str| d.parse::<u32>().is_ok_and(|n| (1..=31).contains(&n));
    // "on the 3rd of March 2009" would become bad English.
    let t = change(t, &DAY, true, |c, before, _| {
        (day(&c[1])
            && !before
                .as_bytes()
                .last_chunk()
                .is_some_and(|b: &[u8; 4]| b.eq_ignore_ascii_case(b"the ")))
        .then(|| format!("{} {} {}", &c[1], &c[4], &c[5]))
    });
    let t = change(&t, &AMERICAN, true, |c, _, _| {
        day(&c[2]).then(|| format!("{} {}, {}", &c[1], &c[2], &c[3]))
    });
    // "The Women's March of 2017" is no month.
    let month = |before: &str| {
        let word = before
            .trim_end()
            .rsplit(|x: char| !x.is_alphanumeric() && x != '\'' && x != '’')
            .next()
            .unwrap_or("")
            .to_lowercase();
        word.is_empty()
            || [
                "in", "since", "until", "till", "from", "by", "of", "late", "early", "mid",
                "during", "and", "to", "between", "through", "before", "after", "around", "for",
            ]
            .contains(&word.as_str())
    };
    change(&t, &OF, true, |c, before, _| {
        month(before).then(|| format!("{} {}", &c[1], &c[2]))
    })
}
/// In citation templates: empty parameters that are given twice or have no name, and an address without http.
/// `language` is that of the wiki.
pub fn citations(t: &str, language: &str) -> String {
    const URLS: [&str; 13] = [
        "url",
        "archiefurl",
        "archive-url",
        "archiveurl",
        "archiv-url",
        "urlarchivo",
        "urlarchivio",
        "arquivourl",
        "archiwum",
        "arkivurl",
        "ссылка",
        "مسار",
        "مسار أرشيف",
    ];
    let mut spots: Vec<(std::ops::Range<usize>, String)> = vec![];
    for s in templates::every(t)
        .iter()
        .filter(|s| s.name.starts_with("Citeer") || crate::sources::is_citation(language, &s.name))
    {
        let filled: HashSet<&str> = s
            .params
            .iter()
            .filter(|p| p.after_is.is_some_and(|b| !t[b..p.end].trim().is_empty()))
            .map(|p| p.name.as_str())
            .collect();
        let mut earlier = HashSet::new();
        for p in &s.params {
            let raw = &t[p.after_is.unwrap_or(p.begin)..p.end];
            let empty = raw.trim().is_empty();
            let twice = p.after_is.is_some()
                && (!earlier.insert(p.name.as_str()) || filled.contains(p.name.as_str()));
            if empty && (p.after_is.is_none() || twice) {
                // A line break before }} or the next parameter stays.
                let tail = if raw.ends_with('\n') { "\n" } else { "" };
                let from = t[..p.begin - 1]
                    .trim_end_matches(if tail.is_empty() { '\0' } else { '\n' })
                    .len();
                spots.push((from..p.end, tail.into()));
            } else if URLS.contains(&p.name.as_str())
                && raw.trim().to_lowercase().starts_with("www.")
            {
                let at = p.end - raw.trim_start().len();
                spots.push((at..at, "http://".into()));
            }
        }
    }
    spots.sort_by_key(|s| std::cmp::Reverse(s.0.start));
    let (mut out, mut last) = (t.to_string(), usize::MAX);
    for (r, n) in spots {
        if r.end <= last {
            last = r.start;
            out.replace_range(r, &n);
        }
    }
    out
}

lazy!(
    INTERWIKI,
    r"^\[\[(?:[a-z]{2,3}(?:-[a-z-]+)?|simple):[^\[\]|\n]+\]\]$"
);
/// Where the block with navigation templates, sort key, categories and links to other languages at the end begins.
fn footer(t: &str, cat: &Regex) -> usize {
    let mut end = t.trim_end().len();
    let all = templates::every(t);
    loop {
        let body = &t[..end];
        let line = body.rfind('\n').map_or(0, |i| i + 1);
        let template = all
            .iter()
            .find(|s| s.end == end && (s.begin == 0 || t[..s.begin].ends_with('\n')));
        let one = body[line..].trim();
        // A template with footnotes in it is content, and the list has to come after it.
        if template.is_some_and(|s| t[s.begin..s.end].to_lowercase().contains("<ref")) {
            return end;
        }
        if let Some(s) = template {
            end = t[..s.begin].trim_end().len();
        } else if line > 0 && (INTERWIKI.is_match(one) || only_categories(one, cat)) {
            end = t[..line].trim_end().len();
        } else {
            return end;
        }
        if end == 0 {
            return 0;
        }
    }
}
/// A line with only the sort key.
static SORT: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i)^\{{\{{\s*(?:{})\s*[:：][^{{}}\n]*\}}\}}$",
        crate::customs::SORT_NAMES
    ))
    .unwrap()
});
/// Where {{Personendaten}} at the end begins: the German Wikipedia wants it below the categories.
pub fn personal_data(t: &str) -> usize {
    let end = t.trim_end().len();
    templates::every(t)
        .iter()
        .find(|s| s.end == end && s.name.eq_ignore_ascii_case("personendaten"))
        .map_or(t.len(), |s| s.begin)
}
/// Where the sort key and the categories at the end begin.
pub fn before_categories(t: &str, cat: &Regex) -> usize {
    let mut end = t[..personal_data(t)].trim_end().len();
    loop {
        let line = t[..end].rfind('\n').map_or(0, |i| i + 1);
        let one = t[line..end].trim();
        if one.is_empty()
            || !(INTERWIKI.is_match(one) || SORT.is_match(one) || only_categories(one, cat))
        {
            return end;
        }
        end = t[..line].trim_end().len();
    }
}
/// A blank line above the sort key and the categories. Templates at the end stand right below each other.
pub fn end_gap(t: &str, cat: &Regex) -> String {
    let low = t.to_lowercase();
    // There a line more can show up on every page that uses the template.
    let shared = ["<noinclude", "<includeonly", "<onlyinclude"];
    let at = before_categories(t, cat);
    if at == 0
        || at >= t[..personal_data(t)].trim_end().len()
        || shared.iter().any(|x| low.contains(x))
        || scan::is_redirect(t)
        || t[at..].trim_start_matches([' ', '\r', '\n']).len() + 1 != t[at..].len()
    {
        return t.into();
    }
    format!("{}\n{}", &t[..at], &t[at..])
}
/// The introduction on a line of its own, when it stands right behind the closing braces of an infobox.
pub fn intro_line(t: &str) -> String {
    let low = t.to_lowercase();
    // On a template page the line break would show up where the template is used.
    let shared = ["<noinclude", "<includeonly", "<onlyinclude"];
    if scan::is_redirect(t) || shared.iter().any(|x| low.contains(x)) {
        return t.into();
    }
    let m = scan::edit_mask(t, false);
    let mut pos = 0;
    for s in templates::every(t) {
        if s.begin < pos {
            continue;
        }
        // Only templates above the introduction: further on, one can be a part of a sentence.
        let above = t[pos..s.begin]
            .char_indices()
            .all(|(i, c)| c.is_whitespace() || m[pos + i]);
        if !above {
            break;
        }
        pos = s.end;
        let own_lines = t[s.begin..s.end]
            .rsplit_once('\n')
            .is_some_and(|x| x.1.trim() == "}}");
        let rest = t[s.end..].trim_start_matches([' ', '\t']);
        if own_lines && (letter_at_start(rest) || rest.starts_with("''") || rest.starts_with("[["))
        {
            return format!("{}\n{rest}", &t[..s.end]);
        }
    }
    t.into()
}
/// {{Appendix}} with a text of its own shows only that text. Without a list in it, the footnotes end up below the box.
/// Puts the list first. A box called "Bron" then becomes one with "Referenties", and what was in it keeps its name.
pub fn list_in_appendix(t: &str) -> Option<String> {
    lazy!(NOTE, r"(?i)<ref(?:[\s>][^<>]*|)>");
    let m = scan::edit_mask(t, false);
    let plain = |g: &regex::Match| !m[g.start()] && !g.as_str().to_lowercase().contains("group");
    if t.to_lowercase().contains("<references") || !NOTE.find_iter(t).any(|g| plain(&g)) {
        return None;
    }
    let every = templates::every(t);
    let is_appendix = |s: &templates::Template| s.name.eq_ignore_ascii_case("appendix");
    if every.iter().any(|s| !is_appendix(s) && has_list(&s.name)) {
        return None;
    }
    let mut boxes = every.iter().filter(|s| is_appendix(s));
    let (Some(s), None) = (boxes.next(), boxes.next()) else {
        return None;
    };
    let value = |name: &str| {
        let p = s.params.iter().rfind(|p| p.name == name)?;
        Some((p.after_is.unwrap_or(p.begin), p.end))
    };
    let (begin, end) = value("2")?;
    let own = t[begin..end].trim();
    let title = value("1").map(|(b, e)| (b, e, t[b..e].trim()));
    // With an empty name the text has headings of its own, and it is not clear under which one the list belongs.
    if !own.is_empty() && title.is_some_and(|x| x.2.is_empty()) {
        return None;
    }
    let mut head = t[s.begin..begin].to_string();
    let mut label = "";
    if let Some((b, e, name)) = title {
        let sources = ["bron", "bronnen"].contains(&name.to_lowercase().as_str());
        if sources && e <= begin && !own.is_empty() && !own.contains("'''") && !own.contains("==") {
            head = format!("{}{}", &t[s.begin..b], t[b..begin].replacen(name, "ref", 1));
            let one = own.lines().filter(|l| !l.trim().is_empty()).count() == 1;
            label = if one {
                "'''Bron'''\n"
            } else {
                "'''Bronnen'''\n"
            };
        }
    }
    let gap = if own.is_empty() { "" } else { "\n\n" };
    let gap = if label.is_empty() && !own.is_empty() {
        "\n"
    } else {
        gap
    };
    Some(format!(
        "{}{head}\n{{{{References}}}}{gap}{label}{own}\n{}",
        &t[..s.begin],
        &t[end..]
    ))
}
/// The list of footnotes where the wiki has it, if the page has footnotes and no list.
pub fn reference_list(t: &str, cat: &Regex, host: &str) -> String {
    lazy!(NOTE, r"(?i)<ref(?:[\s>][^<>]*|)>");
    let Some(custom) = crate::customs::footnotes(host) else {
        return t.into();
    };
    let dutch = crate::customs::language(host) == "nl";
    let m = scan::edit_mask(t, false);
    let low = t.to_lowercase();
    if dutch && !low.contains("<noinclude") && !low.contains("<includeonly") {
        if let Some(u) = list_in_appendix(t) {
            return u;
        }
    }
    // Footnotes in a group have a list of their own.
    let notes: Vec<usize> = NOTE
        .find_iter(t)
        .filter(|g| !m[g.start()] && (dutch || !g.as_str().to_lowercase().contains("group")))
        .map(|g| g.start())
        .collect();
    if notes.is_empty()
        || low.contains("<references")
        || low.contains("<noinclude")
        || low.contains("<includeonly")
        || templates::every(t).iter().any(|s| {
            [
                "references",
                "reflist",
                "appendix",
                "referenties",
                "bron",
                "bronnen",
                "refs",
                "voetnoten",
            ]
            .contains(&s.name.to_lowercase().as_str())
                || (!dutch && has_list(&s.name))
        })
    {
        return t.into();
    }
    if !dutch {
        return list_under_heading(t, cat, &custom, notes[notes.len() - 1]);
    }
    let at = footer(t, cat);
    // Under a heading of its own the list would seem to belong to that.
    if at == 0 || in_heading(&t[..at]) {
        return t.into();
    }
    let below = t[at..].trim_start();
    // Right above another template, but apart from the sort key and the categories.
    let first = below.lines().next().unwrap_or("").trim();
    let gap = if below.starts_with("{{") && !SORT.is_match(first) {
        "\n"
    } else {
        "\n\n"
    };
    format!("{}\n\n{{{{Appendix}}}}{gap}{below}", &t[..at])
        .trim_end()
        .to_string()
        + if t.ends_with('\n') { "\n" } else { "" }
}
/// Adds the list of footnotes to the text in the editor, if it needs one. Not on a talk page.
#[tauri::command]
pub fn reference_list_for(
    state: tauri::State<crate::state::AppState>,
    wiki: String,
    title: String,
    text: String,
) -> crate::Res<String> {
    if crate::customs::is_talk(&title) {
        return Ok(text);
    }
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let spaces = settings
        .other
        .as_ref()
        .map(|a| crate::rules::Spaces::new(&a.cat, &a.file));
    Ok(list_on(
        &text,
        &title,
        spaces.as_ref(),
        &settings.real_host(),
    ))
}
/// The same fix as in a task, with what categories are called on this wiki.
fn list_on(text: &str, title: &str, spaces: Option<&crate::rules::Spaces>, host: &str) -> String {
    let _names = crate::rules::Temporary::set(spaces, host);
    crate::rules::fixes::apply_fix("ref_list", text, title)
}
/// Other templates that show footnotes. Rather one too many than a second list on the page.
fn has_list(name: &str) -> bool {
    let n = name.to_lowercase();
    crate::customs::FOOTNOTE_LIST.contains(&n.as_str())
        || crate::habits::is_list(&n)
        || [
            "reflist",
            "notelist",
            "refbox",
            "refs",
            "réf",
            "refer",
            "nota",
            "note",
            "källor",
            "noter",
            "fontes",
            "przypis",
            "примеч",
            "مراجع",
            "المراجع",
            "脚注",
            "注釈",
            "出典",
            "注释",
            "注釋",
            "参考",
            "參考",
            "catatan",
        ]
        .iter()
        .any(|x| n.contains(x))
}
/// Whether a Chinese text is in traditional characters: counted in pairs of very common ones.
fn traditional(t: &str) -> bool {
    let count = |set: &str| t.chars().filter(|c| set.contains(*c)).count();
    count("國學會為與對這個後時") > count("国学会为与对这个后时")
}
/// The list with its heading, in front of the chapters that come after it. `last` is where the last footnote is:
/// a list above that gives an error.
fn list_under_heading(
    t: &str,
    cat: &Regex,
    custom: &crate::customs::Footnotes,
    last: usize,
) -> String {
    let (mut pos, mut place) = (0, None);
    for line in t.split_inclusive('\n') {
        let one = line.trim();
        if one.len() > 2 && one.starts_with('=') && one.ends_with('=') {
            let name = one.trim_matches('=').trim().to_lowercase();
            // The place for the list is there; why it is empty is not certain.
            if !custom.heading.is_empty() && name == custom.heading.to_lowercase() {
                return t.into();
            }
            let chapter = one.starts_with("==") && !one.starts_with("===");
            if place.is_none() && pos > last && chapter && custom.before.contains(&name.as_str()) {
                place = Some(pos);
            }
        }
        pos += line.len();
    }
    let at = place.unwrap_or_else(|| footer(t, cat));
    // Under a heading of its own the list would seem to belong to that.
    if at <= last || in_heading(t[..at].trim_end()) {
        return t.into();
    }
    let heading = match custom.heading {
        "" => String::new(),
        // Chinese articles are in one of two scripts.
        "参考资料" if traditional(t) => "== 參考資料 ==\n".into(),
        h => format!("== {h} ==\n"),
    };
    let (above, below) = (t[..at].trim_end(), t[at..].trim_start());
    let gap = if below.is_empty() { "" } else { "\n\n" };
    let new = format!("{above}\n\n{heading}{}{gap}{below}", custom.list);
    new.trim_end().to_string() + if t.ends_with('\n') { "\n" } else { "" }
}
/// Sort key, categories and links to other languages at the end of the page, in that order.
pub fn order(t: &str, cat: &Regex) -> String {
    let at = personal_data(t);
    let head = t[..at].trim_end();
    if at == t.len() || head.is_empty() {
        return in_order(t, cat);
    }
    format!("{}{}", in_order(head, cat), &t[head.len()..])
}
fn in_order(t: &str, cat: &Regex) -> String {
    lazy!(COMMENT, r"<!--[^\n]*?-->");
    // Some Wikipedias want these under the categories. Elsewhere they stay on the side where they are.
    lazy!(STUB, r"^\{\{[^{}|]*\b[Ss]tub\}\}$");
    let low = t.to_lowercase();
    if ["<noinclude", "<includeonly", "<onlyinclude"]
        .iter()
        .any(|x| low.contains(x))
        || scan::is_redirect(t)
    {
        return t.into();
    }
    let m = scan::edit_mask(t, false);
    let inside: Vec<_> = templates::every(t)
        .into_iter()
        .map(|s| s.begin..s.end)
        .collect();
    let (mut body, mut sort, mut cats, mut wikis, mut pos) =
        (String::new(), vec![], vec![], vec![], 0);
    let (mut kinds, mut moved, mut stubs) = (vec![], false, vec![]);
    let stubs_below = crate::customs::stubs_below(&crate::rules::host());
    for line in t.split_inclusive('\n') {
        let (from, one) = (pos, line.trim());
        pos += line.len();
        let without = COMMENT.replace_all(one, "");
        let bare = without.trim();
        let kind = if one.is_empty() {
            9
        } else if m[from] {
            // Which category a comment between them belongs to is not certain.
            if one.starts_with("<!--") && kinds.iter().any(|k| *k > 0) {
                return t.into();
            }
            0
        } else if SORT.is_match(bare) {
            sort.push(one);
            1
        } else if inside.iter().any(|r| r.start < from && r.end > from) {
            0
        } else if only_categories(bare, cat) {
            cats.push(one);
            2
        } else if INTERWIKI.is_match(bare) {
            wikis.push(one);
            4
        } else if STUB.is_match(bare) && (stubs_below || kinds.contains(&2)) {
            stubs.push(one);
            3
        } else {
            0
        };
        if kind != 9 {
            kinds.push(kind);
        }
        // What stood around a line that moves leaves one blank line.
        if kind == 9 && moved && (body.is_empty() || body.ends_with("\n\n")) {
            continue;
        }
        if kind != 9 {
            moved = kind != 0;
        }
        if kind == 0 || kind == 9 {
            body.push_str(line);
        }
    }
    if kinds.windows(2).all(|w| w[0] <= w[1]) || sort.len() > 1 {
        return t.into();
    }
    let mut out = body.trim_end().to_string();
    let gap = |out: &str| if out.is_empty() { "" } else { "\n\n" };
    let end: Vec<&str> = sort.into_iter().chain(cats).collect();
    if !end.is_empty() {
        out = format!("{out}{}{}", gap(&out), end.join("\n"));
    }
    if !stubs.is_empty() {
        out = format!("{out}\n\n\n{}", stubs.join("\n"));
    }
    if !wikis.is_empty() {
        out = format!("{out}{}{}", gap(&out), wikis.join("\n"));
    }
    if t.ends_with('\n') {
        out.push('\n');
    }
    out
}
fn only_categories(line: &str, cat: &Regex) -> bool {
    let mut at = 0;
    for g in cat.find_iter(line) {
        if !line[at..g.start()].trim().is_empty() {
            return false;
        }
        at = g.end();
    }
    at > 0 && line[at..].trim().is_empty()
}

/// The page as it stands in a list of people: "Vincent van Gogh (schilder)" becomes "Gogh, Vincent van".
pub fn human_key(title: &str) -> String {
    let name = title
        .rsplit_once(':')
        .filter(|x| !x.1.starts_with(' '))
        .map_or(title, |x| x.1);
    let name = name.split(" (").next().unwrap_or(name).trim();
    if name.contains(',') {
        return name.into();
    }
    let mut words: Vec<&str> = name.split_whitespace().collect();
    // "Karel V" and "Lodewijk XIV" have no surname. "Malcolm X" does.
    let number = |w: &str| w != "X" && w.chars().all(|c| "IVXL".contains(c));
    if words.len() == 2 && number(words[1]) {
        return name.into();
    }
    let tail = words
        .last()
        .filter(|w| {
            words.len() > 2
                && ["Jr.", "Jr", "Sr.", "Sr", "II", "III", "IV", "jr.", "sr."].contains(w)
        })
        .copied();
    if tail.is_some() {
        words.pop();
    }
    let Some(last) = words.pop().filter(|_| !words.is_empty()) else {
        return name.into();
    };
    format!(
        "{last}, {}{}",
        words.join(" "),
        tail.map_or(String::new(), |x| format!(", {x}"))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    /// What the editor does at the first footnote: the list never comes below the categories.
    #[test]
    fn a_list_from_the_editor_stays_above_the_categories() {
        let nl = |t: &str| list_on(t, "Coffee", None, "nl.wikipedia.org");
        for (old, new) in [
            (
                "A<ref>b</ref>\n\n[[Categorie:X]]\n[[Categorie:Y]]\n",
                "A<ref>b</ref>\n\n{{Appendix}}\n\n[[Categorie:X]]\n[[Categorie:Y]]\n",
            ),
            (
                "A<ref>b</ref>\n\n{{Navigatie X}}\n\n{{DEFAULTSORT:X}}\n[[Category:X|a]]\n",
                "A<ref>b</ref>\n\n{{Appendix}}\n{{Navigatie X}}\n\n{{DEFAULTSORT:X}}\n[[Category:X|a]]\n",
            ),
            (
                "A<ref>b</ref>\n\n[[Categorie:X]] [[Categorie:Y]]\n",
                "A<ref>b</ref>\n\n{{Appendix}}\n\n[[Categorie:X]] [[Categorie:Y]]\n",
            ),
        ] {
            assert_eq!(nl(old), new);
        }
        let names = crate::rules::Spaces::new(&["Kategorie".into()], &["Datei".into()]);
        let de = list_on(
            "A<ref>b</ref>.\n\n[[Kategorie:X]]\n",
            "Coffee",
            Some(&names),
            "de.wikipedia.org",
        );
        assert!(de.contains("<references") && de.find("<references") < de.find("[[Kategorie"));
    }
    #[test]
    fn kings_have_no_surname() {
        for (name, key) in [
            ("Lodewijk XIV", "Lodewijk XIV"),
            ("Karel V (keizer)", "Karel V"),
            ("Malcolm X", "X, Malcolm"),
        ] {
            assert_eq!(human_key(name), key);
        }
    }
    fn cat() -> Regex {
        Regex::new(r"(?i)\[\[\s*(?:categorie|category)\s*:\s*([^\]|\n]+?)\s*(\|[^\]\n]*)?\]\]")
            .unwrap()
    }
    /// Each case once more: a second run changes nothing.
    fn all(f: impl Fn(&str) -> String, cases: &[(&str, &str)]) {
        for (a, b) in cases {
            assert_eq!(f(a), *b);
            assert_eq!(f(b), *b, "stable");
        }
    }
    #[test]
    fn repairs_links_and_tags() {
        all(
            syntax,
            &[
                (
                    "[[Gent||stad]] [[]]x{{ }} <sub></sub> <STRIKE>a</strike>",
                    "[[Gent|stad]] x  <s>a</s>",
                ),
                (
                    "in[[ Gent ]]ligt en [[ Gent |de stad]], [[Gent| x]]",
                    "in [[Gent]] ligt en [[Gent|de stad]], [[Gent| x]]",
                ),
                (
                    "<nowiki>[[ a ]]</nowiki> <sub>x</sub> <sub></sup>",
                    "<nowiki>[[ a ]]</nowiki> <sub>x</sub> <sub></sup>",
                ),
            ],
        );
    }
    #[test]
    fn title_and_links_to_itself() {
        all(
            |t| self_links(t, "Gent"),
            &[(
                "[[gent]] en [[Gent|de stad]], [[Gent#Kop|x]] [[Gent (B)]]",
                "gent en de stad, [[Gent#Kop|x]] [[Gent (B)]]",
            )],
        );
        assert_eq!(
            self_links("#REDIRECT [[Gent]]", "Gent"),
            "#REDIRECT [[Gent]]"
        );
        all(
            |t| bold_title(t, "Gent (stad)"),
            &[
                (
                    "{{Infobox|naam=Gent}}\nGent is een stad.\n\n== Gent ==",
                    "{{Infobox|naam=Gent}}\n'''Gent''' is een stad.\n\n== Gent ==",
                ),
                ("Het '''oude''' Gent.", "Het '''oude''' Gent."),
                ("Gentenaar uit [[Gent]].", "Gentenaar uit [[Gent]]."),
            ],
        );
        assert_eq!(
            bold_title("Een boom is een plant.", "Boom"),
            "Een '''boom''' is een plant."
        );
        assert_eq!(bold_title("É Café é.", "Café"), "É '''Café''' é.");
    }
    #[test]
    fn signs_and_spaces() {
        all(
            degrees,
            &[(
                "20 ºC, 20˚ F en 5&nbsp;<sup>o</sup>C, nº C",
                "20 °C, 20 °F en 5&nbsp;°C, nº C",
            )],
        );
        all(
            hard_spaces,
            &[(
                "5 km, 5 km/h, 5 km², 5 kmx en {{x|5 km}}",
                "5&nbsp;km, 5&nbsp;km/h, 5&nbsp;km², 5 kmx en {{x|5 km}}",
            )],
        );
        all(dashes, &[("(1990-1995) van 1990-1995. 1990-12 ISBN 1990-1995-2 1995-1990 http://a.be/1990-1995 [[1990-1995]]", "(1990–1995) van 1990–1995. 1990-12 ISBN 1990-1995-2 1995-1990 http://a.be/1990-1995 [[1990-1995]]")]);
    }
    #[test]
    fn footnotes_behind_punctuation() {
        all(
            refs_after,
            &[
                (
                    "Zin<ref>a <b>x</b></ref><ref name=\"b\" />. Meer<ref name=c>d</ref>, nog",
                    "Zin.<ref>a <b>x</b></ref><ref name=\"b\" /> Meer,<ref name=c>d</ref> nog",
                ),
                (
                    "Zin.<ref>a</ref>. Zin<ref>a</ref>... <ref>a</ref>.",
                    "Zin.<ref>a</ref>. Zin<ref>a</ref>... <ref>a</ref>.",
                ),
            ],
        );
    }
    #[test]
    fn lists_dates_and_citations() {
        all(bullets, &[("== Externe links ==\n[http://a.be A]\n* [http://b.be B]\n\n== X ==\n[http://c.be C]", "== Externe links ==\n* [http://a.be A]\n* [http://b.be B]\n\n== X ==\n[http://c.be C]")]);
        all(english_dates, &[("3rd of March 2009, on the 3rd March 2009, March 3rd 2009, March of 2009, 45th March 2009", "3 March 2009, on the 3rd March 2009, March 3, 2009, March 2009, 45th March 2009")]);
        all(
            |t| citations(t, "nl"),
            &[
                (
                    "{{Citeer web |url=www.a.be |titel=T |titel= || datum=}}",
                    "{{Citeer web |url=http://www.a.be |titel=T | datum=}}",
                ),
                (
                    "{{Citeer web\n| url = http://a.be\n| titel =\n| titel = T\n}} {{x||a=|a=1}}",
                    "{{Citeer web\n| url = http://a.be\n| titel = T\n}} {{x||a=|a=1}}",
                ),
            ],
        );
    }
    #[test]
    fn the_end_of_the_page() {
        all(|t| order(t, &cat()), &[
            ("Tekst.\n\n[[Categorie:A]]\n{{DEFAULTSORT:X}}\n\n{{Navigatie}}\n[[en:X]]\n[[Categorie:B]]\n", "Tekst.\n\n{{Navigatie}}\n\n{{DEFAULTSORT:X}}\n[[Categorie:A]]\n[[Categorie:B]]\n\n[[en:X]]\n"),
            ("T\n[[Categorie:A]]\n{{Nav}}\n[[Categorie:B]]<!-- b -->", "T\n{{Nav}}\n\n[[Categorie:A]]\n[[Categorie:B]]<!-- b -->"),
            ("T\n[[Category:A]]\n\n\n{{Gard-geo-stub}}", "T\n[[Category:A]]\n\n\n{{Gard-geo-stub}}"),
            ("T\n[[Category:A]]\n{{x-stub}}\n{{Nav}}", "T\n{{Nav}}\n\n[[Category:A]]\n\n\n{{x-stub}}"),
            ("T\n[[Categorie:B]]<!-- b -->\n[[Categorie:A]]", "T\n[[Categorie:B]]<!-- b -->\n[[Categorie:A]]"),
            ("T\n[[Categorie:B]]\n<!-- on purpose -->\n[[Categorie:A]]\n{{Nav}}", "T\n[[Categorie:B]]\n<!-- on purpose -->\n[[Categorie:A]]\n{{Nav}}"),
            ("Tekst.\n[[Categorie:A]] [[Categorie:B]]", "Tekst.\n[[Categorie:A]] [[Categorie:B]]"),
            ("[[:Categorie:A]]\n{{x|\n[[Categorie:A]]\n}}\nTekst", "[[:Categorie:A]]\n{{x|\n[[Categorie:A]]\n}}\nTekst"),
        ]);
        all(|t| reference_list(t, &cat(), ""), &[
            ("Zin.<ref>a</ref>\n\n{{Navigatie\n|x}}\n{{DEFAULTSORT:X}}\n[[Categorie:A]]", "Zin.<ref>a</ref>\n\n{{Appendix}}\n{{Navigatie\n|x}}\n{{DEFAULTSORT:X}}\n[[Categorie:A]]"),
            ("Zin.<ref>a</ref>", "Zin.<ref>a</ref>\n\n{{Appendix}}"), ("Zin.<ref>a</ref>\n<references />", "Zin.<ref>a</ref>\n<references />"), ("Zin.", "Zin."),
        ]);
    }
    /// Series 40 on the Dutch Wikipedia: the box had only the credit for the translation, and the new footnotes came below it.
    #[test]
    fn footnotes_go_into_an_appendix_with_its_own_text() {
        let credit = "* {{Bronvermelding anderstalige Wikipedia|taal=en|titel=Series 40}}";
        let on = |t: &str| reference_list(t, &cat(), "");
        let page = |b: &str| format!("Zin.<ref>a</ref>\n\n{b}\n\n[[Categorie:A]]");
        for (old, new) in [
            (
                format!("{{{{Appendix|1=bron|2=\n{credit}\n}}}}"),
                format!("{{{{Appendix|1=ref|2=\n{{{{References}}}}\n\n'''Bron'''\n{credit}\n}}}}"),
            ),
            (
                format!("{{{{Appendix|bronnen|\n{credit}\n* Boek\n}}}}"),
                format!("{{{{Appendix|ref|\n{{{{References}}}}\n\n'''Bronnen'''\n{credit}\n* Boek\n}}}}"),
            ),
            (
                format!("{{{{appendix|2={credit}}}}}"),
                format!("{{{{appendix|2=\n{{{{References}}}}\n{credit}\n}}}}"),
            ),
            ("{{Appendix|2=}}".into(), "{{Appendix|2=\n{{References}}\n}}".into()),
        ] {
            assert_eq!(on(&page(&old)), page(&new));
            assert_eq!(on(&page(&new)), page(&new));
        }
        for right in [
            "{{Appendix}}",
            "{{Appendix|1=ref}}",
            "{{Appendix|2=\n{{References}}\n* x\n}}",
            "{{Appendix|2=<references />}}",
            "{{Appendix|1=|2=\n== Bronnen ==\n* x\n}}",
        ] {
            assert_eq!(on(&page(right)), page(right));
        }
        let without = "Zin.\n\n{{Appendix|1=bron|2=\n* x\n}}";
        assert_eq!(on(without), without);
    }
    /// Found when the code was reviewed: here something went wrong.
    #[test]
    fn leaves_alone_what_is_right() {
        let same = |f: &dyn Fn(&str) -> String, v: &[&str]| {
            for x in v {
                assert_eq!(f(x), *x);
            }
        };
        same(
            &syntax,
            &["<code>[[]] {{}}</code> <strike>a", "<score>{{ }}</score>"],
        );
        all(
            syntax,
            &[
                (
                    "a<sup> </sup>b <strike class=\"x\">c</strike>",
                    "a b <s class=\"x\">c</s>",
                ),
                (
                    "Jan,[[ Gent]] [[Gent ]](stad)\n*[[ Gent]]",
                    "Jan, [[Gent]] [[Gent]] (stad)\n*[[Gent]]",
                ),
            ],
        );
        same(&|t| self_links(t, "Sjabloon:Gent"), &["[[Gent]]"]);
        same(
            &|t| bold_title(t, "Gent"),
            &[":''Zie Gent (stad)''\n* Gent", "Oost-Gent en Gent-West"],
        );
        same(&dashes, &["== 1990-1995 ==", "<code>1990-1995</code>"]);
        same(&hard_spaces, &["== 5 km =="]);
        same(&refs_after, &["Zin<ref>a</ref>.NET en x<ref>a</ref>,5"]);
        same(
            &bullets,
            &["== Externe links ==\n{|\n|\nhttp://a.be\n|}\n{{x|\nhttp://a.be\n}}"],
        );
        same(
            &english_dates,
            &["The Women's March of 2017 and the March of 1965"],
        );
        all(
            |t| reference_list(t, &cat(), ""),
            &[
                (
                    "A<ref>a</ref>\n{{Tabel|<ref>b</ref>}}\n[[Categorie:A]]",
                    "A<ref>a</ref>\n{{Tabel|<ref>b</ref>}}\n\n{{Appendix}}\n\n[[Categorie:A]]",
                ),
                (
                    "A<ref>a</ref>\n\n== Zie ook ==\n{{Nav}}",
                    "A<ref>a</ref>\n\n== Zie ook ==\n{{Nav}}",
                ),
            ],
        );
        all(
            |t| order(t, &cat()),
            &[
                (
                    "<pre>a\n\n\nb</pre>\n[[Categorie:A]]\nTekst",
                    "<pre>a\n\n\nb</pre>\nTekst\n\n[[Categorie:A]]",
                ),
                (
                    "[[Categorie:A]]\n{{DEFAULTSORT:X}}",
                    "{{DEFAULTSORT:X}}\n[[Categorie:A]]",
                ),
            ],
        );
    }
    #[test]
    fn names_of_people() {
        assert_eq!(
            [
                "Albert Einstein",
                "Vincent van Gogh (schilder)",
                "Plato",
                "Martin Luther King Jr.",
                "Overleg:Jan Jansen"
            ]
            .map(human_key),
            [
                "Einstein, Albert",
                "Gogh, Vincent van",
                "Plato",
                "King, Martin Luther, Jr.",
                "Jansen, Jan"
            ]
        );
    }
}
