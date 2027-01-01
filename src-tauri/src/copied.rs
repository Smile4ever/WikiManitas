//! Does a sentence look like the text of its source? No network, no AI: only long rows of the same words count.
//! It says that two texts look alike, not who copied whom, nor whether that was allowed.
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::LazyLock;

lazy!(
    WORD,
    r"[\x{3040}-\x{30ff}\x{4e00}-\x{9fff}]|[[\p{L}\p{M}\p{N}]--[\x{3040}-\x{30ff}\x{4e00}-\x{9fff}]]+"
);
// What is quoted may be the same. Short ones are only words that somebody doubts.
static QUOTED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#""[^"]+"|“[^”]+”|„[^”“]+[”“]|«[^»]+»|»[^«]+«|「[^」]+」|『[^』]+』|(?:^|[\s(])[‘'](?:[^‘’']|\p{L}[’']\p{L})+[’'](?:[\s).,;:?!]|$)"#).unwrap()
});

/// Two passages that look alike, as they are written.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Copied {
    pub yours: String,
    pub theirs: String,
}

struct Word {
    /// In lower case. Empty where a quotation was.
    text: String,
    /// The line, and where in it.
    line: usize,
    at: Range<usize>,
    /// Starts with a small letter, or is in a script without capitals: probably no name.
    plain: bool,
    /// A comma follows, as in a list.
    comma: bool,
}
fn words(t: &str, line: usize, quoted: &[Range<usize>]) -> Vec<Word> {
    let mut out: Vec<Word> = vec![];
    for m in WORD.find_iter(t) {
        let at = m.range();
        if quoted.iter().any(|q| q.contains(&at.start)) {
            if out.last().is_none_or(|w| !w.text.is_empty()) {
                out.push(Word {
                    text: String::new(),
                    line,
                    at,
                    plain: false,
                    comma: false,
                });
            }
            continue;
        }
        let first = m.as_str().chars().next().unwrap_or(' ');
        out.push(Word {
            text: m.as_str().to_lowercase(),
            line,
            plain: first.is_alphabetic() && !first.is_uppercase(),
            comma: t[at.end..].starts_with([',', ';', '、', '،', '，', '؛']),
            at,
        });
    }
    out
}
/// Without signs that nobody sees, which would cut a word in two.
fn clean(t: &str) -> String {
    t.replace(['\u{ad}', '\u{200b}', '\u{2060}', '\u{feff}'], "")
}

/// Words that have to be the same in a row before a small difference may follow.
const START: usize = 4;
/// Words of each side that may differ in one place, such as a year or an extra adjective.
const GAP: usize = 2;
/// Characters of a passage that are shown.
const SHOWN: usize = 900;

/// The words of `a` that follow each other in `b` too, from these two places on, with small differences in between.
fn follow(a: &[Word], b: &[Word], mut i: usize, mut j: usize) -> (Vec<usize>, usize) {
    let same = |i: usize, j: usize| {
        i < a.len() && j < b.len() && !a[i].text.is_empty() && a[i].text == b[j].text
    };
    let mut out = vec![];
    let mut end = j;
    loop {
        while same(i, j) {
            out.push(i);
            (i, j) = (i + 1, j + 1);
            end = j;
        }
        let next = (1..=2 * GAP)
            .flat_map(|n| (0..=n).map(move |x| (x, n - x)))
            .filter(|(x, y)| *x <= GAP && *y <= GAP)
            .find(|(x, y)| {
                (0..3).all(|k| same(i + x + k, j + y + k))
                    && a[i..i + x].iter().all(|w| !w.text.is_empty())
            });
        let Some((x, y)) = next else {
            return (out, end);
        };
        (i, j) = (i + x, j + y);
    }
}

/// Whether so many words in a row can hardly be chance. Names, numbers and lists do not count as writing.
fn enough(a: &[Word], same: &[usize], span: usize) -> bool {
    let n = same.len();
    let chars = |i: &usize| a[*i].text.chars().count();
    let letters = |r: fn(char) -> bool| {
        let has = |i: &&usize| a[**i].text.chars().next().is_some_and(r);
        same.iter().filter(has).count() * 2 > n
    };
    let wide = letters(|c| matches!(c, '\u{3040}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}'));
    let hangul = letters(|c| matches!(c, '\u{ac00}'..='\u{d7a3}'));
    let capitals = letters(|c| c.is_lowercase());
    // Vietnamese writes every syllable apart.
    let short = capitals && !wide && same.iter().map(chars).sum::<usize>() * 10 < n * 37;
    // How many words, how many letters a word needs to say something, and how many of those there have to be.
    let (least, long, telling) = match (wide, hangul, short, capitals) {
        (true, ..) => (30, 1, 12),
        (_, true, ..) => (8, 2, 5),
        (_, _, true, _) => (18, 3, 8),
        (.., true) => (12, 5, 5),
        _ => (12, 3, 6),
    };
    let own: HashSet<&str> = same
        .iter()
        .filter(|i| a[**i].plain && chars(i) >= long)
        .map(|i| a[*i].text.as_str())
        .collect();
    let commas = same.iter().filter(|i| a[**i].comma).count();
    let all = a.iter().filter(|w| !w.text.is_empty()).count();
    n >= least
        && own.len() >= telling
        && commas * if wide { 8 } else { 3 } < n
        && span * 5 <= n * 6
        && (n * 10 >= all * 6 || n * 2 >= least * 3)
}

fn passage(lines: &[String], words: &[Word]) -> String {
    let (Some(a), Some(b)) = (words.first(), words.last()) else {
        return String::new();
    };
    let piece = |n: usize| {
        let from = if n == a.line { a.at.start } else { 0 };
        let until = if n == b.line {
            b.at.end
        } else {
            lines[n].len()
        };
        &lines[n][from..until]
    };
    let all: Vec<&str> = (a.line..=b.line).map(piece).collect();
    let all = all.join(" ");
    if all.chars().count() > SHOWN {
        return all.chars().take(SHOWN).collect::<String>() + "…";
    }
    all
}

/// The longest passage of a source that is nearly the same as the sentence.
pub fn find(sentence: &str, lines: &[String], title: &str) -> Option<Copied> {
    let sentence = clean(sentence);
    let quoted: Vec<Range<usize>> = QUOTED
        .find_iter(&sentence)
        .filter(|m| m.as_str().split_whitespace().count() > 2 || m.as_str().chars().count() > 24)
        .map(|m| m.range())
        .collect();
    let a = words(&sentence, 0, &quoted);
    let mut starts: HashMap<[&str; START], Vec<usize>> = HashMap::new();
    for (i, w) in a.windows(START).enumerate() {
        if w.iter().all(|w| !w.text.is_empty()) {
            let key = std::array::from_fn(|k| w[k].text.as_str());
            starts.entry(key).or_default().push(i);
        }
    }
    if starts.is_empty() {
        return None;
    }
    let lines: Vec<String> = lines.iter().map(|l| clean(l)).collect();
    let b: Vec<Word> = lines
        .iter()
        .enumerate()
        .flat_map(|(n, l)| words(l, n, &[]))
        .collect();
    let mut best: Option<(Vec<usize>, Range<usize>)> = None;
    for (j, w) in b.windows(START).enumerate() {
        let key: [&str; START] = std::array::from_fn(|k| w[k].text.as_str());
        for &i in starts.get(&key).into_iter().flatten() {
            // In the middle of a row that was looked at already.
            if i > 0 && j > 0 && a[i - 1].text == b[j - 1].text {
                continue;
            }
            let (same, end) = follow(&a, &b, i, j);
            let span = (same[same.len() - 1] + 1 - i).max(end - j);
            if best.as_ref().is_none_or(|x| x.0.len() < same.len()) && enough(&a, &same, span) {
                best = Some((same, j..end));
            }
        }
    }
    let (same, r) = best?;
    let (first, last) = (same[0], same[same.len() - 1]);
    // The title of the source or of a work may be named in full.
    let plain = |w: &[Word]| {
        w.iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let title = plain(&words(&clean(title), 0, &[]));
    if title.contains(&plain(&a[first..=last])) {
        return None;
    }
    Some(Copied {
        yours: sentence[a[first].at.start..a[last].at.end].into(),
        theirs: passage(&lines, &b[r]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn go(sentence: &str, source: &str) -> Option<Copied> {
        let lines: Vec<String> = source.lines().map(String::from).collect();
        find(sentence, &lines, "")
    }
    const S: &str = "The old mill was built on the eastern bank of the river and burned down during a violent storm.";
    #[test]
    fn finds_what_is_nearly_the_same() {
        // Over two lines, as in a PDF, with another word and a year.
        let c = go(
            S,
            "Menu\nAbout us. The old mill was built in 1820 on the eastern bank\nof the river and burned down during a violent storm. It was never rebuilt.",
        )
        .unwrap();
        assert!(c.yours.starts_with("The old mill") && c.yours.ends_with("violent storm"));
        assert_eq!(c.theirs, "The old mill was built in 1820 on the eastern bank of the river and burned down during a violent storm");
        assert!(go(&S.to_uppercase().to_lowercase(), S).is_some());
        // A part of a long sentence counts if that part is long itself.
        let long = format!("According to several local historians who studied the archives in great detail for many years and published about it, {}", S.to_lowercase());
        assert!(go(&long, S).is_some());
    }
    #[test]
    fn own_words_are_fine() {
        for (a, b) in [
            (S, "A storm destroyed the mill, which stood east of the river. It had been built long before."),
            ("He was a member of the House of Representatives from 1990 to 2000.", "Jansen was a member of the House of Representatives from 1990 to 2000 and lives in Ghent."),
            ("She is a professor at the University of California in Los Angeles and the Massachusetts Institute of Technology.", "Smith, a professor at the University of California in Los Angeles and the Massachusetts Institute of Technology, said"),
            ("It is a species of beetle in the family Carabidae. It was described by Bates in 1873.", "X is a species of beetle in the family Carabidae. It was described by Bates in 1873."),
            // A list.
            ("The region exports coffee, bananas, cotton, sugar, cocoa, rubber, timber, tobacco, leather, flowers, spices and tropical fruit.", "It exports coffee, bananas, cotton, sugar, cocoa, rubber, timber, tobacco, leather, flowers, spices and tropical fruit."),
            // Names and titles.
            ("The film won the Golden Palm, and starred John Smith, Mary Jones, Peter Brown, Anna White and George Black.", "Starring John Smith, Mary Jones, Peter Brown, Anna White and George Black."),
            ("", ""),
            ("Short.", "Short."),
        ] {
            assert_eq!(go(a, b), None, "{a}");
        }
    }
    #[test]
    fn quotations_and_titles_are_fine() {
        for (x, y) in [
            ("\"", "\""),
            ("“", "”"),
            ("„", "“"),
            ("« ", " »"),
            ("'", "'"),
            ("‘", "’"),
        ] {
            let t = format!(
                "According to the mayor {x}{}{y}, and nobody doubts that.",
                S.trim_end_matches('.')
            );
            assert_eq!(go(&t, S), None, "{t}");
        }
        // An apostrophe is no quotation, and a word between quotation marks does not hide the rest.
        assert!(go(
            &S.replace("old mill", "miller's \"old\" mill"),
            &S.replace("old mill", "miller’s old mill")
        )
        .is_some());
        assert_eq!(
            find(S, &[S.into()], &format!("{S} - The Mill Society")),
            None
        );
    }
    #[test]
    fn other_scripts() {
        let zh = "这座古老的磨坊建于河流的东岸，后来在一场猛烈的暴风雨中被完全烧毁，从此再也没有重新修建过。";
        assert!(go(zh, zh).is_some());
        assert_eq!(
            go(
                "他是中华人民共和国的政治家。",
                "他是中华人民共和国的政治家。"
            ),
            None
        );
        let ru = "Старая мельница была построена на восточном берегу реки и полностью сгорела во время сильной грозы.";
        assert!(go(ru, ru).is_some());
        let ar = "بنيت الطاحونة القديمة على الضفة الشرقية للنهر واحترقت بالكامل خلال عاصفة عنيفة ولم يتم إعادة بنائها";
        assert!(go(ar, ar).is_some());
        let hi = "पुरानी चक्की नदी के पूर्वी किनारे पर बनाई गई थी और एक भयंकर तूफान के दौरान पूरी तरह जल गई";
        assert!(go(hi, hi).is_some());
        let vi = "Nhà máy xay cũ được xây dựng ở bờ phía đông của dòng sông và bị cháy hoàn toàn trong một cơn bão dữ dội vào mùa đông.";
        assert!(go(vi, vi).is_some());
        let de = "Die alte Mühle wurde am östlichen Ufer des Flusses gebaut und brannte während eines heftigen Sturms vollständig nieder.";
        assert!(go(de, de).is_some());
    }
}
