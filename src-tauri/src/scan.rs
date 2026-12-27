//! Finds possibly outdated sentences in wikitext. No network, no AI.
use crate::signals::{self, Local};
use regex::Regex;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq)]
pub struct Find {
    /// Exact wikitext of the sentence, including the footnotes that directly follow it.
    pub sentence: String,
    pub paragraph: String,
    pub signal: String,
    /// Words around the signal, to find the sentence in old revisions.
    pub anchor: String,
    pub score: i64,
}

pub const FALLBACK_WORDS: &[&str] = &[
    "momenteel",
    "op dit moment",
    "op dit ogenblik",
    "onlangs",
    "recentelijk",
    "tegenwoordig",
    "binnenkort",
    "in de nabije toekomst",
    "vooralsnog",
    "tot op heden",
    "sinds kort",
];

fn re(s: &str) -> Regex {
    Regex::new(s).expect("valid regex")
}

static BLOCKS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    let mut v = vec![re(r"(?s)<!--.*?-->"), re(r"(?i)<ref\b[^>]*/>")];
    for t in [
        "nowiki",
        "ref",
        "gallery",
        "math",
        "blockquote",
        "syntaxhighlight",
        "source",
        "timeline",
        "pre",
        "poem",
    ] {
        v.push(re(&format!(
            r"(?is)<{t}\b[^>]*[^/>]>.*?</{t}\s*>|<{t}>.*?</{t}\s*>"
        )));
    }
    v
});
static QUOTES: LazyLock<Regex> =
    LazyLock::new(|| re(r#""[^"\n]{1,400}"|“[^”\n]{1,400}”|„[^”“\n]{1,400}[”“]|«[^»\n]{1,400}»"#));
static FUTURE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\b(?:zal|zullen|gaat|gaan|moet|moeten|verwacht|gepland|voorzien)\b[^.\n]{0,90}?\b((?:19|20)\d\d)\b",
    )
});
static SHARED: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)\b(?:anno|stand van|stand per|situatie in|cijfers van)\s+(?:\w+\s+)?((?:19|20)\d\d)\b")
});
static YEAR: LazyLock<Regex> = LazyLock::new(|| re(r"\b(?:19|20)\d\d\b"));
/// Chinese and Japanese have no spaces around a year.
static YEAR_WIDE: LazyLock<Regex> = LazyLock::new(|| re(r"(?:19|20)\d\d年"));
static QUOTES_WIDE: LazyLock<Regex> =
    LazyLock::new(|| re(r"「[^」\n]{1,400}」|『[^』\n]{1,400}』"));

static CODE: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    let mut v = vec![re(r"(?s)<!--.*?-->")];
    for t in [
        "nowiki",
        "math",
        "syntaxhighlight",
        "source",
        "timeline",
        "pre",
        "templatedata",
        "score",
        "chem",
        "ce",
        "hiero",
        "imagemap",
        "inputbox",
        "maplink",
        "mapframe",
        "graph",
    ] {
        v.push(re(&format!(r"(?is)<{t}(?:\s[^>]*[^/>])?>.*?</{t}\s*>")));
    }
    v
});
static URLS: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bhttps?://[^\s\]|<>}]+"));
static TARGET: LazyLock<Regex> = LazyLock::new(|| re(r"\[\[[^\[\]|\n]*(?:\||\]\])"));

/// What edit rules must not touch. Code and comments always; `strict` also templates, footnotes,
/// link targets, files, quotes and URLs. Headings and running text stay editable.
pub fn edit_mask(t: &str, strict: bool) -> Vec<bool> {
    if strict {
        let mut m = mask(t);
        for r in [&*URLS, &*TARGET, &*QUOTES] {
            for x in r.find_iter(t) {
                m[x.range()].fill(true);
            }
        }
        return m;
    }
    let mut m = vec![false; t.len()];
    for x in CODE.iter().flat_map(|r| r.find_iter(t)) {
        m[x.range()].fill(true);
    }
    m
}

thread_local! { static MEDIA: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) }; }
/// Puts the names that were set back at the end, also if something goes wrong along the way.
pub struct Media(Vec<String>);
impl Media {
    /// Until this is dropped, `mask` leaves links alone that begin with these names.
    pub fn set(names: &[String]) -> Self {
        Self(MEDIA.with(|m| std::mem::replace(&mut *m.borrow_mut(), names.to_vec())))
    }
}
impl Drop for Media {
    fn drop(&mut self) {
        extra_media(std::mem::take(&mut self.0));
    }
}
/// Names of namespaces on another wiki whose links are left alone.
pub fn extra_media(names: Vec<String>) {
    MEDIA.with(|m| *m.borrow_mut() = names);
}

/// The word for a redirect in the languages with the most articles; every wiki also knows the English one.
pub fn is_redirect(t: &str) -> bool {
    static REDIRECT: LazyLock<Regex> = LazyLock::new(|| {
        re(
            r"(?i)^\s*#\s*(?:redirect|doorverwijzing|weiterleitung|redirection|redirecci[oó]n|rinvia|rinvio|rimando|redirecionamento|patrz|przekieruj|tam|перенаправление|перенаправлення|omdirigering|omdiriger|viderestilling|ohjaus|uudelleenohjaus|přesměruj|átirányítás|yönlendirme|alih|đổi|ανακατευθυνση|пренасочване|转址|重定向|転送|リダイレクト|넘겨주기|تحويل|تغییر_?مسیر|הפניה)\s*:?\s*\[\[",
        )
    });
    // The Dutch and English word also count without a proper link behind it.
    let l: String = t
        .trim_start()
        .chars()
        .take(15)
        .flat_map(char::to_lowercase)
        .collect();
    l.starts_with("#doorverwijzing") || l.starts_with("#redirect") || REDIRECT.is_match(t)
}
pub fn blocked(t: &str) -> bool {
    no_bots(t) || in_use(t).is_some()
}
fn no_bots(t: &str) -> bool {
    // {{bots}} may also name who is allowed; only "allow=all" and "deny=none" keep nobody out.
    static BOTS: LazyLock<Regex> = LazyLock::new(|| {
        re(r"(?i)\{\{\s*(?:nobots|bots\s*\|\s*(?:deny|allow|optout)\s*=\s*([^{}|]*))")
    });
    BOTS.captures_iter(t).any(|c| {
        let who = c.get(1).map_or("", |m| m.as_str()).trim().to_lowercase();
        let allows = c[0].to_lowercase().contains("allow");
        !(allows && who == "all" || !allows && who == "none")
    })
}
/// The same, for whoever may ignore {{nobots}}: a page somebody is working on is still left alone.
/// Gives the template that says so.
pub fn in_use(t: &str) -> Option<String> {
    static BUSY: LazyLock<Regex> = LazyLock::new(|| {
        re(
            r"(?i)\{\{\s*(mee[ _]?bezig|in[ _]?use|in[ _]bearbeitung|en[ _]travaux|en[ _]cours|en[ _]desarrollo|em[ _]edição|редактирую|工事中|en[ _]uso|wip|w[ _]edycji|تحرر)\s*(?:\||\}\})",
        )
    });
    BUSY.captures(t).map(|c| format!("{{{{{}}}}}", &c[1]))
}

/// Special pages have no text of their own. The names on the largest wikis; English works everywhere.
pub fn is_special(title: &str) -> bool {
    let before = title
        .split_once(':')
        .map_or("", |x| x.0)
        .trim()
        .to_lowercase();
    [
        "special",
        "speciaal",
        "spezial",
        "spécial",
        "especial",
        "speciale",
        "specjalna",
        "служебная",
        "спеціальна",
        "speciel",
        "spesial",
        "toiminnot",
        "speciální",
        "speciális",
        "özel",
        "istimewa",
        "đặc biệt",
        "ειδικό",
        "специални",
        "特殊",
        "特別",
        "특수",
        "خاص",
        "ویژه",
        "מיוחד",
        "বিশেষ",
        "विशेष",
    ]
    .contains(&before.as_str())
}

pub fn mask(t: &str) -> Vec<bool> {
    let mut m = vec![false; t.len()];
    for r in BLOCKS.iter() {
        let mut from = 0;
        while let Some(x) = r.find_at(t, from) {
            // A tag in a comment does not start anything: what follows can be a real one.
            from = if m[x.start()] {
                x.start() + 1
            } else {
                m[x.range()].fill(true);
                x.end()
            };
        }
    }
    // Nested templates, tables and file links.
    let b = t.as_bytes();
    let mut batch: Vec<(u8, usize)> = vec![];
    // Only the outermost ones, filled in at the end: filling every level of deep nesting takes long.
    let mut outer: Vec<std::ops::Range<usize>> = vec![];
    let mut hide = |s: usize, e: usize| {
        while outer.last().is_some_and(|o| o.start > s) {
            outer.pop();
        }
        outer.push(s..e);
    };
    let mut i = 0;
    while i + 1 < b.len() {
        if m[i] {
            i += 1;
            continue;
        }
        match (b[i], b[i + 1]) {
            (b'{', b'{') => {
                batch.push((b'{', i));
                i += 2;
            }
            (b'{', b'|') => {
                batch.push((b'|', i));
                i += 2;
            }
            (b'[', b'[') => {
                let heading: String = t[i + 2..]
                    .chars()
                    .take(12)
                    .collect::<String>()
                    .to_lowercase();
                let media = [
                    "bestand:",
                    "file:",
                    "afbeelding:",
                    "image:",
                    "categorie:",
                    "category:",
                ]
                .iter()
                .any(|p| heading.trim_start().starts_with(p))
                    || MEDIA.with(|m| {
                        m.borrow()
                            .iter()
                            .any(|p| heading.trim_start().starts_with(p.as_str()))
                    });
                batch.push((if media { b'F' } else { b'[' }, i));
                i += 2;
            }
            (b'}', b'}') if matches!(batch.last(), Some((b'{', _))) => {
                hide(batch.pop().unwrap().1, i + 2);
                i += 2;
            }
            (b'|', b'}') if matches!(batch.last(), Some((b'|', _))) => {
                hide(batch.pop().unwrap().1, i + 2);
                i += 2;
            }
            (b']', b']') if matches!(batch.last(), Some((b'[' | b'F', _))) => {
                let (k, s) = batch.pop().unwrap();
                if k == b'F' {
                    hide(s, i + 2);
                }
                i += 2;
            }
            _ => i += 1,
        }
    }
    for o in outer {
        m[o].fill(true);
    }
    m
}

const ABBREVIATIONS: &[&str] = &[
    "bijv", "bv", "ca", "dr", "drs", "ir", "ing", "mr", "prof", "enz", "etc", "nr", "blz", "st",
    "resp", "incl", "excl", "max", "min", "mln", "mld", "vgl", "zgn", "jl", "sr", "jr", "nl",
    "circa", "o.a", "m.b.t", "t.o.v", "d.w.z", "a.d", "i.p.v", "m.a.w", "t/m", "jan", "feb", "mrt",
    "apr", "aug", "sept", "okt", "nov", "dec",
];

fn is_abbreviation(before: &str, language: &str) -> bool {
    // Eight characters are too long for an abbreviation already.
    let near = before
        .char_indices()
        .nth_back(7)
        .map_or(before, |(i, _)| &before[i..]);
    let w = near
        .rsplit(|c: char| c.is_whitespace() || "([|'".contains(c))
        .next()
        .unwrap_or("")
        .to_lowercase();
    w.chars().count() == 1 && w.chars().all(char::is_alphabetic)
        || if language == "nl" {
            ABBREVIATIONS.contains(&w.as_str())
        } else {
            signals::is_abbreviation(language, &w)
        }
        || (w.contains('.') && w.len() <= 7 && !w.chars().any(|c| c.is_ascii_digit()))
}

/// Whether a sentence can begin with this character, after a full stop and a space.
fn begins(c: char, language: &str) -> bool {
    c.is_uppercase()
        || c.is_ascii_digit()
        || "['\"“„(".contains(c)
        // Arabic, for example, has no capitals.
        || language != "nl" && ("«¿¡".contains(c) || c.is_alphabetic() && !c.is_lowercase())
}

/// Boundaries of sentences within one line, in bytes of the full text.
pub(crate) fn sentences(
    t: &str,
    m: &[bool],
    from: usize,
    until: usize,
    language: &str,
) -> Vec<(usize, usize)> {
    let mut out = vec![];
    let mut begin = from;
    let cs: Vec<(usize, char)> = t[from..until]
        .char_indices()
        .map(|(i, c)| (i + from, c))
        .collect();
    let mut k = 0;
    // A full stop within Chinese or Japanese quotation marks or brackets does not end the sentence around it.
    let mut inside = 0usize;
    while k < cs.len() {
        let (i, c) = cs[k];
        k += 1;
        match c {
            '「' | '『' | '（' => inside += 1,
            '」' | '』' | '）' => inside = inside.saturating_sub(1),
            _ => {}
        }
        // These need no space behind them.
        let wide = matches!(c, '。' | '！' | '？') && inside == 0;
        if m[i]
            || !(wide || matches!(c, '.' | '!' | '?' | '؟' | '۔'))
            || (c == '.' && is_abbreviation(&t[begin..i], language))
        {
            continue;
        }
        let mut j = k;
        while j < cs.len() && m[cs[j].0] {
            j += 1;
        }
        let end = cs.get(j).map_or(until, |x| x.0);
        let ok = match cs.get(j) {
            _ if wide => true,
            None => true,
            Some((_, w)) if w.is_whitespace() => {
                match cs[j..].iter().find(|x| !x.1.is_whitespace()) {
                    None => true,
                    Some((p, n)) => m[*p] || begins(*n, language),
                }
            }
            _ => false,
        };
        if ok {
            out.push((begin, end));
            while j < cs.len() && cs[j].1.is_whitespace() {
                j += 1;
            }
            begin = cs.get(j).map_or(until, |x| x.0);
            k = j;
        }
    }
    if begin < until {
        out.push((begin, until));
    }
    out
}

pub fn normal(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut gap = true;
    for c in s.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
            gap = false;
        } else if !gap {
            out.push(' ');
            gap = true;
        }
    }
    out.trim_end().to_string()
}

fn anchor(sentence: &str, a: usize, b: usize) -> String {
    let before = normal(&sentence[..a]);
    let after = normal(&sentence[b..]);
    let v: Vec<&str> = before.split(' ').filter(|x| !x.is_empty()).collect();
    let mut w: Vec<String> = v[v.len().saturating_sub(3)..]
        .iter()
        .map(|x| x.to_string())
        .collect();
    w.push(normal(&sentence[a..b]));
    w.extend(
        after
            .split(' ')
            .filter(|x| !x.is_empty())
            .take(3)
            .map(String::from),
    );
    w.join(" ")
}

pub fn skip(text: &str) -> bool {
    blocked(text) || is_redirect(text) || crate::templates::is_disambiguation(text)
}

/// Score of an expectation for a year that is over, and of a situation in a year long ago.
const EXPECTED: i64 = 90;
const DATED: i64 = 75;

/// What makes this sentence seem outdated: the score, and where the signal is. `clear` tells whether a place counts.
fn signal(
    sentence: &str,
    local: &Local,
    word: Option<&Regex>,
    year_now: i32,
    clear: impl Fn(usize) -> bool,
) -> Option<(i64, usize, usize)> {
    let mut best: Option<(i64, usize, usize)> = None;
    let mut take = |s: i64, x: usize, y: usize| {
        if best.is_none_or(|(o, _, _)| s > o) {
            best = Some((s, x, y));
        }
    };
    let other = signals::patterns(&local.language);
    let (future, dated) = if local.is_dutch() {
        (
            std::slice::from_ref(&*FUTURE),
            std::slice::from_ref(&*SHARED),
        )
    } else {
        other.map_or((&[][..], &[][..]), |p| (&p.future[..], &p.dated[..]))
    };
    for c in future.iter().flat_map(|r| r.captures_iter(sentence)) {
        let (g, j) = (c.get(0).unwrap(), c.get(1).unwrap());
        let year: i32 = j.as_str().parse().unwrap_or(9999);
        if clear(g.start())
            && clear(j.start())
            && year < year_now
            && !signals::in_the_past(&local.language, &sentence[..g.start()])
        {
            take(EXPECTED, g.start(), g.end());
        }
    }
    for c in dated.iter().flat_map(|r| r.captures_iter(sentence)) {
        let g = c.get(0).unwrap();
        let year: i32 = c[1].parse().unwrap_or(9999);
        if clear(g.start()) && year <= year_now - 3 {
            take(DATED, g.start(), g.end());
        }
    }
    let years = if signals::no_spaces(&local.language) {
        &*YEAR_WIDE
    } else {
        &*YEAR
    };
    for g in word.iter().flat_map(|w| w.find_iter(sentence)) {
        if clear(g.start()) {
            let old = years.captures_iter(sentence).any(|c| {
                let x = c.get(0).unwrap();
                let year = x.as_str().trim_end_matches('年').parse::<i32>();
                clear(x.start()) && year.unwrap_or(9999) <= year_now - 5
            });
            take(if old { 65 } else { 50 }, g.start(), g.end());
        }
    }
    best
}

/// The sentences that seem outdated, with the signal words and customs of the wiki.
pub fn find(text: &str, local: &Local, year_now: i32) -> Vec<Find> {
    if skip(text) {
        return vec![];
    }
    let _names = (!local.is_dutch()).then(|| Media::set(&local.media));
    let mut m = mask(text);
    // The same words for every page of a dump: building this takes longer than reading a page.
    thread_local! { static WORD: std::cell::RefCell<Option<Regex>> = const { std::cell::RefCell::new(None) }; }
    let word = signals::word_pattern(local).map(|source| {
        WORD.take()
            .filter(|w| w.as_str() == source)
            .unwrap_or_else(|| re(&source))
    });
    let wide = signals::no_spaces(&local.language).then_some(&*QUOTES_WIDE);
    for x in std::iter::once(&*QUOTES)
        .chain(wide)
        .flat_map(|r| r.find_iter(text))
    {
        // Only literal quotes; HTML attributes are already inside a block.
        m[x.range()].fill(true);
    }
    // Other scripts take more bytes for a letter.
    let length = |s: &str| {
        if local.is_dutch() {
            s.len()
        } else {
            s.chars().count()
        }
    };
    let mut out = vec![];
    let mut pos = 0;
    for line in text.split_inclusive('\n') {
        let start = pos;
        pos += line.len();
        let r = line.trim_end();
        let plain = r.trim_start_matches(['*', '#', ':', ';', ' ']);
        if plain.len() < 25 || r.starts_with(['=', '|', '!']) || r.starts_with("{|") {
            continue;
        }
        let from = start + (r.len() - plain.len());
        for (a, b) in sentences(text, &m, from, start + r.len(), &local.language) {
            let sentence = text[a..b].trim_end();
            if sentence.len() < 25 || length(sentence) > 1500 {
                continue;
            }
            let best = signal(sentence, local, word.as_ref(), year_now, |i| !m[a + i]);
            if let Some((score, x, y)) = best {
                out.push(Find {
                    sentence: sentence.into(),
                    paragraph: r.into(),
                    signal: sentence[x..y].into(),
                    anchor: anchor(sentence, x, y),
                    score,
                });
            }
        }
    }
    WORD.set(word);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn z(t: &str) -> Vec<Find> {
        find(t, &Local::dutch(FALLBACK_WORDS), 2026)
    }

    #[test]
    fn finds_sentence_with_footnote() {
        let v = z("Eerste zin hier. Het bedrijf telt momenteel 40 [[werknemer]]s.<ref name=\"a\">{{Citeer web|titel=X. Y}}</ref> Daarna nog een zin.");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].sentence, "Het bedrijf telt momenteel 40 [[werknemer]]s.<ref name=\"a\">{{Citeer web|titel=X. Y}}</ref>");
        assert_eq!(v[0].anchor, "het bedrijf telt momenteel 40 werknemer s");
    }
    #[test]
    fn pages_to_leave_alone() {
        for t in [
            "{{nobots}}",
            "{{Bots | deny=all}}",
            "{{bots|allow=none}}",
            "{{In use|1 uur}}",
            "{{mee_bezig}}",
        ] {
            assert!(blocked(t), "{t}");
        }
        for t in [
            "{{bots|allow=all}}",
            "{{bots|deny=none}}",
            "{{In use case}}",
        ] {
            assert!(!blocked(t), "{t}");
        }
        for t in [
            "#REDIRECT [[A]]",
            "#doorverwijzing[[A]]",
            "\n#WEITERLEITUNG: [[A]]",
            "#転送 [[A]]",
        ] {
            assert!(is_redirect(t), "{t}");
        }
        assert!(!is_redirect("# Eerste [[A]]"));
        assert_eq!(in_use("{{Mee bezig|x}}").unwrap(), "{{Mee bezig}}");
        assert!(is_special("Spécial:Recherche") && !is_special("Special K"));
    }
    #[test]
    fn future_in_past() {
        assert_eq!(
            z("De tramlijn zal naar verwachting in 2009 geopend worden.")[0].score,
            90
        );
        assert!(z("De tramlijn zal naar verwachting in 2031 geopend worden.").is_empty());
    }
    #[test]
    fn skips_blocks_and_quotes() {
        for t in [
            "{{Infobox|tekst=Dit is {{x}} momenteel het grootste bedrijf van het land.}}",
            "Hij zei: \"We zijn momenteel de grootste\" en vertrok daarna naar huis.",
            "<!-- momenteel staat dit in commentaar en dus niet in het artikel -->",
            "{|\n| momenteel een cel in een tabel met genoeg tekst\n|}",
            "[[Bestand:x.jpg|miniatuur|Het gebouw dat momenteel in [[Gent]] staat.]]",
            "== Momenteel een kopje dat lang genoeg is ==",
            "{{meebezig}}\nHet bedrijf telt momenteel veertig werknemers.",
        ] {
            assert!(z(t).is_empty(), "{t}");
        }
    }
    #[test]
    fn a_tag_in_a_comment_starts_nothing() {
        let t = "<!-- <ref> --> tekst <ref>bron</ref> einde";
        let m = mask(t);
        assert!(!m[t.find("tekst").unwrap()] && m[t.find("bron").unwrap()]);
        assert!(!m[t.find("einde").unwrap()]);
    }
    #[test]
    fn abbreviations_do_not_split() {
        let v = z("Het telt momenteel ca. 40 winkels, o.a. in Gent. En verder niets.");
        assert_eq!(
            v[0].sentence,
            "Het telt momenteel ca. 40 winkels, o.a. in Gent."
        );
    }
    #[test]
    fn broken_wikitext_never_panics() {
        for t in [
            "{{",
            "[[Bestand:é",
            "é.",
            "<ref>momenteel",
            "}} |} ]] momenteel iets met een ë en genoeg tekst…",
            "",
        ] {
            z(t);
        }
    }
}
