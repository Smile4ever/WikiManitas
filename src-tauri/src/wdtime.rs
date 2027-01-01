//! Moments the way Wikidata keeps them: also before our era, and as vague as a decade, a century or a millennium.
//! Checked against wikidata.org: there is no year zero and 44 BC is -0044; "7. century" is stored as +0700 with precision 7,
//! a decade by its first year, and everything before 1583 is in the Julian calendar unless somebody says otherwise.
use crate::{state::AppState, translate, wditem, wdlang, wdwrite, Res};
use regex::{Captures, Regex};
use serde::Serialize;
use serde_json::{json, Value};
use std::sync::LazyLock;
use tauri::State;

const GREGORIAN: &str = "http://www.wikidata.org/entity/Q1985727";
pub const JULIAN: &str = "http://www.wikidata.org/entity/Q1985786";
const DAY: i64 = 11;
const MONTH: i64 = 10;
const YEAR: i64 = 9;
const DECADE: i64 = 8;
const CENTURY: i64 = 7;
const MILLENNIUM: i64 = 6;

/// Month and day are zero if they are not known. `y` is never zero or negative.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct When {
    pub bc: bool,
    pub y: i32,
    pub m: u32,
    pub d: u32,
    pub precision: i64,
}

fn leap(bc: bool, y: i32, julian: bool) -> bool {
    // 1 BC is the year before 1, so 1 BC and 5 BC are leap years.
    let y = if bc { 1 - y } else { y };
    y % 4 == 0 && (julian || y % 100 != 0 || y % 400 == 0)
}
/// The number of a group of years: the 7th century is 7.
fn nth(y: i32, size: i32) -> i32 {
    (y - 1) / size + 1
}

impl When {
    fn day(bc: bool, y: i32, m: u32, d: u32) -> Option<Self> {
        let most = match m {
            2 => 29,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        let when = Self {
            bc,
            y,
            m,
            d,
            precision: YEAR + i64::from(m > 0) + i64::from(d > 0),
        };
        let real = (1..=99_999).contains(&y) && (bc || y < 10_000) && m <= 12 && d <= most;
        let leap = (m, d) != (2, 29) || leap(bc, y, true);
        (real && leap && (m > 0 || d == 0)).then_some(when)
    }
    fn vague(bc: bool, y: i32, precision: i64) -> Option<Self> {
        ((1..10_000).contains(&y)).then_some(Self {
            bc,
            y,
            m: 0,
            d: 0,
            precision,
        })
    }
    /// From a value of Wikidata. None if it is vaguer than a millennium, or unusual.
    pub fn of(v: &Value) -> Option<Self> {
        let t = v["time"].as_str()?;
        let (bc, t) = match t.strip_prefix('-') {
            Some(t) => (true, t),
            None => (false, t.trim_start_matches('+')),
        };
        let mut part = t.split(['-', 'T']).map(|x| x.parse::<u32>().ok());
        let (y, m, d) = (part.next()??, part.next()??, part.next()??);
        let y = i32::try_from(y).ok()?;
        match v["precision"].as_i64()? {
            DAY if d > 0 => Self::day(bc, y, m, d),
            MONTH if m > 0 => Self::day(bc, y, m, 0),
            YEAR => Self::day(bc, y, 0, 0),
            p @ MILLENNIUM..=DECADE => Self::vague(bc, y, p),
            _ => None,
        }
    }
    pub fn coarse(&self) -> bool {
        self.precision < YEAR
    }
    /// Before 1583 it matters which calendar is meant.
    pub fn early(&self) -> bool {
        self.bc || self.y < 1583
    }
    /// The value as Wikidata wants it. Without a choice, the calendar that Wikidata itself would take.
    pub fn value(&self, julian: Option<bool>) -> Res<Value> {
        let julian = julian.unwrap_or(self.early());
        if (self.m, self.d) == (2, 29) && !leap(self.bc, self.y, julian) {
            return Err("This day does not exist in this calendar.".into());
        }
        let sign = if self.bc { '-' } else { '+' };
        let time = format!("{sign}{:04}-{:02}-{:02}T00:00:00Z", self.y, self.m, self.d);
        Ok(
            json!({"time": time, "timezone": 0, "before": 0, "after": 0, "precision": self.precision, "calendarmodel": if julian { JULIAN } else { GREGORIAN }}),
        )
    }
    /// A way to write it that `read` understands again, in every language of the interface.
    pub fn plain(&self) -> String {
        let (y, m, d) = (self.y, self.m, self.d);
        match self.precision {
            DECADE..=DAY if self.bc => {
                wdlang::time("en", (y, m, d), self.precision, true).unwrap_or_default()
            }
            DAY => format!("{y:04}-{m:02}-{d:02}"),
            MONTH => format!("{y:04}-{m:02}"),
            YEAR => format!("{y:04}"),
            p => wdlang::time("en", (y, m, d), p, self.bc).unwrap_or_default(),
        }
    }
    /// In the words of a language, or else the way `plain` has it.
    pub fn words(&self, language: &str) -> String {
        wdlang::time(language, (self.y, self.m, self.d), self.precision, self.bc)
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| self.plain())
    }
    /// The first and last year of a decade, century or millennium.
    fn years(&self) -> Option<(Self, Self)> {
        let (low, high) = match self.precision {
            DECADE => (self.y / 10 * 10, self.y / 10 * 10 + 9),
            CENTURY => (nth(self.y, 100) * 100 - 99, nth(self.y, 100) * 100),
            MILLENNIUM => (nth(self.y, 1000) * 1000 - 999, nth(self.y, 1000) * 1000),
            _ => return None,
        };
        let year = |y: i32| Self {
            y: y.max(1),
            precision: YEAR,
            ..*self
        };
        Some(if self.bc {
            (year(high), year(low))
        } else {
            (year(low), year(high))
        })
    }
    /// Whether one can be the other, looking no closer than the vaguer of the two: 1950 fits 3 May 1950 and the 1950s.
    pub fn fits(&self, other: &Self) -> bool {
        let p = self.precision.min(other.precision);
        let key = |w: &Self| match p {
            MILLENNIUM => (nth(w.y, 1000), 0, 0),
            CENTURY => (nth(w.y, 100), 0, 0),
            DECADE => (w.y / 10, 0, 0),
            YEAR => (w.y, 0, 0),
            MONTH => (w.y, w.m, 0),
            _ => (w.y, w.m, w.d),
        };
        self.bc == other.bc && key(self) == key(other)
    }
    /// "1900s" can also be the whole century. Fine for somebody who sees what the app makes of it, not for a comparison.
    pub fn doubtful(&self) -> bool {
        self.precision == DECADE && self.y % 100 == 0
    }
}

macro_rules! lazy {
    ($name:ident, $pattern:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($pattern).unwrap());
    };
}
/// A rank such as 7th, 7e, 7. or VII.
const NR: &str = r"(?:(\d{1,2})\s?(?:st|nd|rd|th|ste|de|e|er|ère|ème|[.ºª])?|(?-i:([IVXLC]+))(?:er|e|ère|ème|º)?)";

/// Takes the words for before or after the beginning of our era off a date.
fn era(s: &str) -> (Option<bool>, &str) {
    lazy!(
        BEFORE,
        r"(?i)\s*(?:v\.?\s*chr\.?|v\.\s*c\.|b\.?\s*c(?:\.?\s*e)?\.?|voor christus|before christ|av(?:ant|\.)?\s*j\.?\s*-?\s*c\.?|a\.\s*c\.|p\.\s*n\.\s*e\.?|f\.\s*kr\.?|до\s+н\.?\s*[эе]\.?|ق\.\s?م\.?|ईसा पूर्व|(?-i:TCN|SM))$"
    );
    lazy!(FIRST, r"^(?:紀元前|公元前|西元前|前|খ্রিস্টপূর্ব|ईसा पूर्व)\s*");
    lazy!(
        AFTER,
        r"(?i)\s*(?:n\.?\s*chr\.?|(?-i:AD|CE)|na christus|ap\.?\s*j\.?\s*-?\s*c\.?|d\.\s*c\.|e\.\s*kr\.?|н\.\s*[эе]\.?)$"
    );
    if let Some(m) = BEFORE.find(s).filter(|m| m.start() > 0) {
        return (Some(true), s[..m.start()].trim_end());
    }
    if let Some(m) = FIRST.find(s) {
        return (Some(true), &s[m.end()..]);
    }
    if let Some(m) = AFTER.find(s).filter(|m| m.start() > 0) {
        return (Some(false), s[..m.start()].trim_end());
    }
    match s.strip_prefix("AD ") {
        Some(rest) => (Some(false), rest.trim_start()),
        None => (None, s),
    }
}
fn number(c: &Captures) -> Option<i32> {
    if let Some(n) = c.get(1) {
        return n.as_str().parse().ok();
    }
    let n = c.get(2)?.as_str();
    (1..100).find(|i| wdlang::roman(*i) == n)
}
/// A decade, a century or a millennium.
fn vague(s: &str, era: Option<bool>) -> Option<When> {
    static LONG: LazyLock<[(Regex, i32, i64); 4]> = LazyLock::new(|| {
        let r = |p: String| Regex::new(&format!("(?i)^{p}$")).unwrap();
        [
            (
                r(format!(
                    r"(?:the\s+)?{NR}\s*(?:century|eeuw|jahrhundert|siècle|secolo|wiek|век|століття|世紀|世纪)"
                )),
                100,
                CENTURY,
            ),
            (
                r(format!(
                    r"(?:siglo|século|thế kỷ|abad(?:\s+ke)?\s*-?)\s*{NR}"
                )),
                100,
                CENTURY,
            ),
            (
                r(format!(
                    r"(?:the\s+)?{NR}\s*(?:millennium|jahrtausend|millénaire|milenio|mil[êé]nio|millennio|tysiąclecie|тысячелетие|千年紀|千年纪)"
                )),
                1000,
                MILLENNIUM,
            ),
            (
                r(format!(
                    r"(?:milenio|mil[êé]nio|milenium(?:\s+ke)?\s*-?)\s*{NR}"
                )),
                1000,
                MILLENNIUM,
            ),
        ]
    });
    lazy!(
        DECADES,
        r"(?i)^(?:(?:the\s+)?(\d{1,4})s|(?:jaren|années|anni|década de(?: los)?)\s+(\d{1,4})|(\d{1,4})er(?:\s+jahre)?|(\d{1,4})-[ех](?:\s+годы)?|(\d{1,4})年代|(\d{1,4})-an)$"
    );
    lazy!(NORDIC, r"(?i)^(\d{1,4})-tall?et$");
    let bc = era == Some(true);
    // "The 80s" are not those of the year 80.
    let whole = |y: &i32| *y > 0 && y % 10 == 0 && (era.is_some() || *y >= 100);
    for (r, size, precision) in LONG.iter() {
        if let Some(c) = r.captures(s) {
            let n = number(&c).filter(|n| (1..=if bc { 9999 } else { 3000 } / size).contains(n))?;
            return When::vague(bc, n * size, *precision);
        }
    }
    if let Some(c) = DECADES.captures(s) {
        let y = c.iter().skip(1).flatten().next()?.as_str().parse().ok();
        return When::vague(bc, y.filter(whole)?, DECADE);
    }
    let y = NORDIC.captures(s)?[1].parse().ok().filter(whole)?;
    // In Swedish and Norwegian the 1800s are the whole century.
    if y % 100 == 0 {
        When::vague(bc, y + 100, CENTURY)
    } else {
        When::vague(bc, y, DECADE)
    }
}
/// A day, month or year. A year of one or two digits only counts with its era.
fn exact(s: &str, era: Option<bool>) -> Option<When> {
    lazy!(ISO, r"^(\d{4})(?:-(\d{2})(?:-(\d{2}))?)?$");
    lazy!(
        ASIAN,
        r"^(\d{1,5})年(?:\s*(\d{1,2})月(?:\s*(\d{1,2})日)?)?$"
    );
    lazy!(
        WORDS,
        r"^(?:(\d{1,2})(?:\.?[º°]|\.|er)?\s+(?:de\s+)?)?(\p{L}{3,})\.?,?\s+(?:de\s+)?(\d{1,5})$"
    );
    lazy!(AMERICAN, r"^(\p{L}{3,})\.?\s+(\d{1,2}),?\s+(\d{1,5})$");
    lazy!(ALONE, r"^(\d{1,5})$");
    let n = |c: &Captures, i: usize| c.get(i).map_or(Some(0), |x| x.as_str().parse::<u32>().ok());
    let (y, m, d, digits) = if let Some(c) = ISO.captures(s).or_else(|| ASIAN.captures(s)) {
        (n(&c, 1)?, n(&c, 2)?, n(&c, 3)?, c[1].len())
    } else if let Some(c) = WORDS.captures(s) {
        (n(&c, 3)?, translate::month(&c[2])?, n(&c, 1)?, c[3].len())
    } else if let Some(c) = AMERICAN.captures(s) {
        (n(&c, 3)?, translate::month(&c[1])?, n(&c, 2)?, c[3].len())
    } else {
        let c = ALONE.captures(s).filter(|_| era.is_some())?;
        (n(&c, 1)?, 0, 0, 5)
    };
    if era.is_none() && digits < 3 {
        return None;
    }
    When::day(era == Some(true), y as i32, m, d)
}
/// -44 and -0044-03-15, as Wikidata writes it.
fn minus(s: &str) -> Option<When> {
    lazy!(R, r"^[-\x{2212}](\d{1,5})(?:-(\d{2})(?:-(\d{2}))?)?$");
    let c = R.captures(s)?;
    let n = |i: usize| match c.get(i) {
        Some(x) => x.as_str().parse::<u32>().ok().filter(|n| *n > 0),
        None => Some(0),
    };
    When::day(true, n(1)? as i32, n(2)?, n(3)?)
}
/// What is before our era, or vaguer than a year. Only if the whole text is that, so nothing is guessed out of a sentence.
pub fn special(s: &str) -> Option<When> {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let (era, rest) = era(&s);
    minus(&s)
        .or_else(|| vague(rest, era))
        .or_else(|| exact(rest, era).filter(|_| era.is_some()))
}
/// A date as somebody types it for Wikidata.
pub fn read(s: &str) -> Option<When> {
    special(s).or_else(|| exact(s.trim(), None)).or_else(|| {
        let (y, m, d) = wditem::day(s)?;
        When::day(false, y, m, d)
    })
}

#[derive(Serialize)]
pub struct Reading {
    /// What the app makes of it. Empty for a plain date, which needs no explanation.
    text: String,
    /// The calendar matters.
    early: bool,
    /// The calendar that Wikidata would take.
    julian: bool,
}
/// How a text in a date field is understood, in the language of the reader. With `wiki`, as in the language of that wiki.
#[tauri::command]
pub fn wd_time(
    state: State<'_, AppState>,
    text: String,
    language: String,
    wiki: Option<String>,
) -> Res<Option<Reading>> {
    let when = match wiki {
        Some(w) => wdwrite::when(&text, wdlang::of(&state.db().settings()?.for_wiki(&w)?)),
        None => read(&text),
    };
    Ok(when.map(|w| reading(&w, wdlang::code(&language))))
}
fn reading(w: &When, language: &str) -> Reading {
    let years = w.years().map_or(String::new(), |(a, b)| {
        format!(" ({} – {})", a.words(language), b.words(language))
    });
    let text = if w.coarse() || w.early() {
        w.words(language) + &years
    } else {
        String::new()
    };
    Reading {
        text,
        early: w.early() && !w.coarse(),
        julian: w.early(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time(s: &str) -> Option<(String, i64)> {
        let v = read(s)?.value(None).unwrap();
        let t = v["time"].as_str()?.strip_suffix("T00:00:00Z")?.to_string();
        Some((t, v["precision"].as_i64()?))
    }

    #[test]
    fn what_was_understood_before_stays_the_same() {
        for (s, t, p) in [
            ("1950-05-03", "+1950-05-03", 11),
            ("1950-05", "+1950-05-00", 10),
            ("1950", "+1950-00-00", 9),
            ("0843", "+0843-00-00", 9),
            ("1950-00-00", "+1950-00-00", 9),
            (" 3 May 1950 ", "+1950-05-03", 11),
            ("3 mei 1950", "+1950-05-03", 11),
            ("May 3, 1950", "+1950-05-03", 11),
            ("May 1950", "+1950-05-00", 10),
            ("3 mei 843", "+0843-05-03", 11),
            ("1950年5月3日", "+1950-05-03", 11),
        ] {
            assert_eq!(time(s), Some((t.into(), p)), "{s}");
        }
        for s in [
            "about 1950",
            "1950-02-31",
            "1950-13",
            "44",
            "980",
            "0000",
            "-0",
            "0 BC",
            "x",
            "",
            "BC",
            "3/5/1950",
            "1950-1960",
            "50s",
            "jaren 80",
            "1985s",
            "0th century",
            "45th century",
            "XIIII century",
            "31 April 44 BC",
            "1950 v",
            "7th",
            "century",
            "123456 BC",
            "Gent, 44 BC of 45 BC",
            "-44-3-15",
            "-0044-00-15",
        ] {
            assert_eq!(read(s), None, "{s}");
        }
    }
    #[test]
    fn before_our_era() {
        for s in [
            "44 BC",
            "44 BCE",
            "44 b.c.",
            "44BC",
            "44 v.Chr.",
            "44 v. Chr.",
            "44 voor Christus",
            "44 av. J.-C.",
            "44 avant J.-C.",
            "44 a. C.",
            "44 a.C.",
            "44 p.n.e.",
            "44 f.Kr.",
            "44 до н. э.",
            "44 до н.е.",
            "紀元前44年",
            "前44年",
            "公元前44年",
            "44 SM",
            "44 TCN",
            "-44",
            "-0044",
            "\u{2212}44",
        ] {
            assert_eq!(time(s), Some(("-0044-00-00".into(), 9)), "{s}");
        }
        for s in [
            "15 March 44 BC",
            "March 15, 44 BC",
            "15 maart 44 v.Chr.",
            "15. März 44 v. Chr.",
            "15 mars 44 av. J.-C.",
            "15 de marzo de 44 a. C.",
            "15 марта 44 до н. э.",
            "前44年3月15日",
            "-0044-03-15",
            "-44-03-15",
            "0044-03-15 BC",
        ] {
            assert_eq!(time(s), Some(("-0044-03-15".into(), 11)), "{s}");
        }
        assert_eq!(time("March 44 BC"), Some(("-0044-03-00".into(), 10)));
        assert_eq!(time("12000 BC"), Some(("-12000-00-00".into(), 9)));
        for s in ["AD 14", "14 AD", "14 CE", "14 n. Chr.", "14 н. э."] {
            assert_eq!(time(s), Some(("+0014-00-00".into(), 9)), "{s}");
        }
    }
    #[test]
    fn vaguer_than_a_year() {
        for s in [
            "7th century",
            "the 7th century",
            "7. century",
            "7e eeuw",
            "7de eeuw",
            "VIIe siècle",
            "7. Jahrhundert",
            "siglo VII",
            "século VII",
            "VII secolo",
            "VII wiek",
            "VII век",
            "600-talet",
            "7世紀",
            "7世纪",
            "abad ke-7",
            "thế kỷ 7",
            "7TH CENTURY",
        ] {
            assert_eq!(time(s), Some(("+0700-00-00".into(), 7)), "{s}");
        }
        for s in [
            "7th century BC",
            "7e eeuw v.Chr.",
            "VIIe siècle av. J.-C.",
            "siglo VII a. C.",
            "VII век до н. э.",
            "紀元前7世紀",
        ] {
            assert_eq!(time(s), Some(("-0700-00-00".into(), 7)), "{s}");
        }
        for s in [
            "1980s",
            "the 1980s",
            "jaren 1980",
            "années 1980",
            "1980er Jahre",
            "década de 1980",
            "anni 1980",
            "1980-talet",
            "1980-е",
            "1980-е годы",
            "1980年代",
            "1980-an",
        ] {
            assert_eq!(time(s), Some(("+1980-00-00".into(), 8)), "{s}");
        }
        assert_eq!(time("40s BC"), Some(("-0040-00-00".into(), 8)));
        assert_eq!(time("1900s"), Some(("+1900-00-00".into(), 8)));
        assert!(read("1900s").unwrap().doubtful() && !read("1980s").unwrap().doubtful());
        assert_eq!(time("2nd millennium"), Some(("+2000-00-00".into(), 6)));
        assert_eq!(time("IIe millénaire"), Some(("+2000-00-00".into(), 6)));
        assert_eq!(time("2nd millennium BC"), Some(("-2000-00-00".into(), 6)));
    }
    #[test]
    fn calendars() {
        let julian = |s: &str, j| {
            read(s)
                .unwrap()
                .value(j)
                .map(|v| v["calendarmodel"] == JULIAN)
        };
        assert_eq!(julian("1582-10-20", None), Ok(true));
        assert_eq!(julian("1583", None), Ok(false));
        assert_eq!(julian("44 BC", None), Ok(true));
        assert_eq!(julian("7th century", None), Ok(true));
        assert_eq!(julian("19th century", None), Ok(false));
        assert_eq!(julian("44 BC", Some(false)), Ok(false));
        assert_eq!(julian("1700-03-01", Some(true)), Ok(true));
        // 1500 and 1 BC had a leap day in the Julian calendar, 1500 not in the Gregorian one.
        assert_eq!(julian("1500-02-29", None), Ok(true));
        assert!(julian("1500-02-29", Some(false)).is_err() && julian("1900-02-29", None).is_err());
        assert_eq!(julian("29 February 1 BC", None), Ok(true));
        assert_eq!(read("29 February 2 BC"), None);
    }
    #[test]
    fn values_of_wikidata() {
        let of =
            |t: &str, p: i64| When::of(&json!({"time": format!("{t}T00:00:00Z"), "precision": p}));
        // What the app writes in a field is read back as the same value.
        for (t, p, plain) in [
            ("-0044-03-15", 11, "15 March 44 BC"),
            ("-0100-07-12", 10, "July 100 BC"),
            ("-0063-00-00", 9, "63 BC"),
            ("-0040-00-00", 8, "40s BC"),
            ("-0700-00-00", 7, "7th century BC"),
            ("-1000-00-00", 6, "1st millennium BC"),
            ("+0700-00-00", 7, "7th century"),
            ("+1980-00-00", 8, "1980s"),
            ("+2000-00-00", 6, "2nd millennium"),
            ("+0014-08-19", 11, "0014-08-19"),
            ("+1950-05-00", 10, "1950-05"),
        ] {
            let w = of(t, p).unwrap();
            assert_eq!(w.plain(), plain);
            assert_eq!(read(plain), Some(w), "{plain}");
        }
        // Wikidata has other years in the same century too, and shows them the same.
        for (t, plain) in [
            ("+0601", "7th century"),
            ("+0650", "7th century"),
            ("+0701", "8th century"),
            ("-0333", "4th century BC"),
        ] {
            assert_eq!(of(&format!("{t}-00-00"), 7).unwrap().plain(), plain);
        }
        assert_eq!(of("+1001-00-00", 6).unwrap().plain(), "2nd millennium");
        assert_eq!(of("-13798000000-00-00", 3), None);
        assert_eq!(of("+1950-00-00", 11), None);
    }
    #[test]
    fn what_the_reader_sees() {
        let r = |s: &str, l: &str| reading(&read(s).unwrap(), l).text;
        assert_eq!(r("1950-05-03", "en"), "");
        assert_eq!(r("-0044-03-15", "en"), "15 March 44 BC");
        assert_eq!(r("-44", "nl"), "44 v.Chr.");
        assert_eq!(r("7th century", "en"), "7th century (601 – 700)");
        assert_eq!(
            r("7th century BC", "fr"),
            "VIIe siècle av. J.-C. (700 av. J.-C. – 601 av. J.-C.)"
        );
        assert_eq!(r("1900s", "en"), "1900s (1900 – 1909)");
        assert_eq!(r("40s BC", "hi"), "40s BC (49 BC – 40 BC)");
        let x = reading(&read("7th century").unwrap(), "en");
        assert!(x.julian && !x.early);
    }
    #[test]
    fn compared_no_closer_than_the_vaguer() {
        let f = |a: &str, b: &str| read(a).unwrap().fits(&read(b).unwrap());
        assert!(
            f("1950", "1950-05-03")
                && f("1950s", "1955")
                && f("7th century", "0700")
                && f("44 BC", "15 March 44 BC")
        );
        assert!(
            !f("44 BC", "0044")
                && !f("7th century", "0701")
                && !f("1950-05", "1950-06-01")
                && !f("1st century", "44 BC")
        );
    }
}
