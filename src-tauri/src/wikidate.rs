//! Dates as each Wikipedia writes them in its articles: names of months, their order and capitals.
use crate::habits;
use chrono::{Datelike, NaiveDate};
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

/// With the capitals of the language itself. In Polish and Russian in the form that follows a day.
const MONTHS: [(&str, &str); 12] = [
    ("nl", "januari februari maart april mei juni juli augustus september oktober november december"),
    ("en", "January February March April May June July August September October November December"),
    ("de", "Januar Februar März April Mai Juni Juli August September Oktober November Dezember"),
    ("fr", "janvier février mars avril mai juin juillet août septembre octobre novembre décembre"),
    ("es", "enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre"),
    ("it", "gennaio febbraio marzo aprile maggio giugno luglio agosto settembre ottobre novembre dicembre"),
    ("pt", "janeiro fevereiro março abril maio junho julho agosto setembro outubro novembro dezembro"),
    ("pl", "stycznia lutego marca kwietnia maja czerwca lipca sierpnia września października listopada grudnia"),
    ("sv", "januari februari mars april maj juni juli augusti september oktober november december"),
    ("ru", "января февраля марта апреля мая июня июля августа сентября октября ноября декабря"),
    ("id", "Januari Februari Maret April Mei Juni Juli Agustus September Oktober November Desember"),
    ("ar", "يناير فبراير مارس أبريل مايو يونيو يوليو أغسطس سبتمبر أكتوبر نوفمبر ديسمبر"),
];

fn months(language: &str) -> Option<Vec<&'static str>> {
    MONTHS
        .iter()
        .find(|m| m.0 == language)
        .map(|m| m.1.split(' ').collect())
        .or_else(|| habits::of_language(language)?.months())
}

/// Whether an English month has the same name in this language, such as "september" in Swedish.
pub fn same_as_english(language: &str, month: u32) -> bool {
    let name = |l: &str| Some(months(l)?.get(month as usize - 1)?.to_lowercase());
    language != "en" && name(language).is_some_and(|m| Some(m) == name("en"))
}

/// Day, month and year in words, as in an article. In an unknown language YYYY-MM-DD.
pub fn full(language: &str, d: NaiveDate) -> String {
    let (day, year) = (d.day(), d.year());
    if ["ja", "zh"].contains(&language) {
        return format!("{year}年{}月{day}日", d.month());
    }
    if let Some(text) = habits::of_language(language).and_then(|h| h.day(d)) {
        return text;
    }
    let Some(names) = months(language) else {
        return d.to_string();
    };
    let month = names[d.month0() as usize];
    match language {
        "de" => format!("{day}. {month} {year}"),
        "es" | "pt" => format!("{day} de {month} de {year}"),
        "fr" if day == 1 => format!("1er {month} {year}"),
        "it" if day == 1 => format!("1º {month} {year}"),
        _ => format!("{day} {month} {year}"),
    }
}

/// July 3, 2023
pub fn american(d: NaiveDate) -> String {
    d.format("%B %-d, %Y").to_string()
}

/// The date in the notation of another date in the same template. Without an example, or with only digits, YYYY-MM-DD.
pub fn like(language: &str, example: &str, d: NaiveDate) -> String {
    if !example.chars().any(char::is_alphabetic) {
        return d.to_string();
    }
    if example.contains('年') {
        return full("ja", d);
    }
    let low = example.to_lowercase();
    let has = |l: &str| {
        months(l).is_some_and(|names| names.iter().any(|m| low.contains(&m.to_lowercase())))
    };
    // On the Dutch Wikipedia every date in words is a Dutch one.
    if language == "nl" || (language != "en" && has(language)) {
        return full(language, d);
    }
    if !has("en") {
        return d.to_string();
    }
    if example.trim_start().starts_with(char::is_alphabetic) {
        american(d)
    } else {
        full("en", d)
    }
}

/// A day, month and year in words, per language. Only languages of which the capitals and the order are certain.
static WRITTEN: LazyLock<HashMap<&str, Regex>> = LazyLock::new(|| {
    MONTHS
        .iter()
        .filter(|m| m.0 != "ar")
        .map(|(language, names)| {
            let names = names.replace(' ', "|");
            let pattern = match *language {
                "de" => format!(r"(?i)\b(\d{{1,2}})(\. )({names})( )(\d{{4}})\b"),
                "es" | "pt" => format!(r"(?i)\b(\d{{1,2}})( de )({names})( de )(\d{{4}})\b"),
                _ => format!(r"(?i)\b(\d{{1,2}})( )({names})( )(\d{{4}})\b"),
            };
            (*language, Regex::new(&pattern).unwrap())
        })
        .collect()
});
pub fn written(language: &str) -> Option<&'static Regex> {
    WRITTEN
        .get(language)
        .or_else(|| habits::of_language(language)?.written())
}
/// 03 Mei 2009 becomes 3 mei 2009. `c` is a match of `written`.
pub fn tidied(language: &str, c: &regex::Captures) -> Option<String> {
    let day = c[1].parse::<u32>().ok().filter(|d| (1..=31).contains(d))?;
    let low = c[3].to_lowercase();
    let month = months(language)?
        .into_iter()
        .find(|m| m.to_lowercase() == low)?;
    // Older Portuguese spelling has capitals, and that may stay.
    let month = if language == "pt" { &c[3] } else { month };
    Some(format!("{day}{}{month}{}{}", &c[2], &c[4], &c[5]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_in_every_language() {
        let d = NaiveDate::from_ymd_opt(2009, 5, 1).unwrap();
        for (l, s) in [
            ("nl", "1 mei 2009"),
            ("en", "1 May 2009"),
            ("de", "1. Mai 2009"),
            ("fr", "1er mai 2009"),
            ("es", "1 de mayo de 2009"),
            ("it", "1º maggio 2009"),
            ("pt", "1 de maio de 2009"),
            ("pl", "1 maja 2009"),
            ("sv", "1 maj 2009"),
            ("ru", "1 мая 2009"),
            ("ja", "2009年5月1日"),
            ("zh", "2009年5月1日"),
            ("ar", "1 مايو 2009"),
            ("id", "1 Mei 2009"),
            ("fi", "2009-05-01"),
        ] {
            assert_eq!(full(l, d), s, "{l}");
        }
        assert!(MONTHS.iter().all(|m| m.1.split(' ').count() == 12));
    }

    #[test]
    fn follows_the_example() {
        let d = NaiveDate::from_ymd_opt(2009, 5, 3).unwrap();
        for (l, example, s) in [
            ("nl", "15 July 2013", "3 mei 2009"),
            ("nl", "24-02-2021", "2009-05-03"),
            ("en", "July 4, 2010", "May 3, 2009"),
            ("en", "17 August 2023", "3 May 2009"),
            ("en", "", "2009-05-03"),
            ("id", "August 21, 2013", "May 3, 2009"),
            ("id", "12 Mei 2025", "3 Mei 2009"),
            ("de", "13. Mai 2009", "3. Mai 2009"),
            ("ja", "2017年10月2日", "2009年5月3日"),
            ("fi", "3. toukokuuta 2009", "2009-05-03"),
        ] {
            assert_eq!(like(l, example, d), s, "{l} {example}");
        }
    }
}
