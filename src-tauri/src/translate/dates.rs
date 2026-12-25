//! Dates in many languages: reading them, and writing them the way citation templates want them.
const MONTHS: [[&str; 12]; 12] = [
    [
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
    ],
    [
        "januar",
        "februar",
        "märz",
        "april",
        "mai",
        "juni",
        "juli",
        "august",
        "september",
        "oktober",
        "november",
        "dezember",
    ],
    [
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
    ],
    [
        "januari",
        "februari",
        "maart",
        "april",
        "mei",
        "juni",
        "juli",
        "augustus",
        "september",
        "oktober",
        "november",
        "december",
    ],
    [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ],
    [
        "gennaio",
        "febbraio",
        "marzo",
        "aprile",
        "maggio",
        "giugno",
        "luglio",
        "agosto",
        "settembre",
        "ottobre",
        "novembre",
        "dicembre",
    ],
    [
        "janeiro",
        "fevereiro",
        "março",
        "abril",
        "maio",
        "junho",
        "julho",
        "agosto",
        "setembro",
        "outubro",
        "novembro",
        "dezembro",
    ],
    [
        "stycznia",
        "lutego",
        "marca",
        "kwietnia",
        "maja",
        "czerwca",
        "lipca",
        "sierpnia",
        "września",
        "października",
        "listopada",
        "grudnia",
    ],
    [
        "januari",
        "februari",
        "mars",
        "april",
        "maj",
        "juni",
        "juli",
        "augusti",
        "september",
        "oktober",
        "november",
        "december",
    ],
    [
        "января",
        "февраля",
        "марта",
        "апреля",
        "мая",
        "июня",
        "июля",
        "августа",
        "сентября",
        "октября",
        "ноября",
        "декабря",
    ],
    [
        "januari",
        "februari",
        "maret",
        "april",
        "mei",
        "juni",
        "juli",
        "agustus",
        "september",
        "oktober",
        "november",
        "desember",
    ],
    [
        "يناير",
        "فبراير",
        "مارس",
        "أبريل",
        "مايو",
        "يونيو",
        "يوليو",
        "أغسطس",
        "سبتمبر",
        "أكتوبر",
        "نوفمبر",
        "ديسمبر",
    ],
];
/// The number of a month, also shortened.
pub(crate) fn month(s: &str) -> Option<u32> {
    let s = s.to_lowercase();
    let short = s.chars().count() == 3 || ["sept", "janv", "févr", "juil"].contains(&s.as_str());
    MONTHS
        .iter()
        .find_map(|m| {
            m.iter()
                .position(|x| *x == s || (short && x.starts_with(&s)))
        })
        .map(|i| i as u32 + 1)
}
/// Full dates become YYYY-MM-DD, which the citation templates of every large wiki understand. A year or month stays.
pub fn iso(w: &str) -> String {
    lazy!(ASIAN, r"^(\d{4})年(\d{1,2})月(\d{1,2})日$");
    let w = w.trim();
    if let Some(c) = ASIAN.captures(w) {
        return iso(&format!("{}.{}.{}", &c[3], &c[2], &c[1]));
    }
    let w = w.trim_end_matches(" г.").trim_end_matches(" года");
    let parts: Vec<&str> = w
        .split([' ', ',', '.'])
        .filter(|x| !x.is_empty() && *x != "de")
        .collect();
    let n = |x: &str| x.parse::<u32>().ok();
    let d = match parts[..] {
        // 13.10.2009
        [a, b, j] if w.matches('.').count() == 2 && n(b).is_some() => Some((
            n(j).unwrap_or(0) as i32,
            n(b).unwrap_or(0),
            n(a).unwrap_or(0),
        )),
        [a, b, j] => month(b)
            .and_then(|m| {
                Some((
                    j.parse().ok()?,
                    m,
                    a.trim_end_matches("er")
                        .trim_end_matches(['º', '°'])
                        .parse()
                        .ok()?,
                ))
            })
            .or_else(|| month(a).and_then(|m| Some((j.parse().ok()?, m, b.parse().ok()?)))),
        _ => None,
    };
    d.and_then(|(j, m, d): (i32, u32, u32)| {
        (j > 999)
            .then(|| chrono::NaiveDate::from_ymd_opt(j, m, d))
            .flatten()
    })
    .map_or(w.to_string(), |d| d.to_string())
}

/// The languages of `MONTHS`, in the same order.
const LANGUAGES: [&str; 12] = [
    "en", "de", "fr", "nl", "es", "it", "pt", "pl", "sv", "ru", "id", "ar",
];
/// Polish and Russian write a month without a day differently.
const POLISH: [&str; 12] = [
    "styczeń",
    "luty",
    "marzec",
    "kwiecień",
    "maj",
    "czerwiec",
    "lipiec",
    "sierpień",
    "wrzesień",
    "październik",
    "listopad",
    "grudzień",
];
const RUSSIAN: [&str; 12] = [
    "январь",
    "февраль",
    "март",
    "апрель",
    "май",
    "июнь",
    "июль",
    "август",
    "сентябрь",
    "октябрь",
    "ноябрь",
    "декабрь",
];
/// "May 2009" in another language. `None` if it is something else, or if the language is not known.
pub fn month_year(w: &str, language: &str) -> Option<String> {
    lazy!(ASIAN, r"^(\d{4})年(\d{1,2})月$");
    lazy!(WORDS, r"^(\p{L}+)\.?,? (?:de )?(\d{4})(?: г\.| года)?$");
    let w = w.trim();
    let (m, year) = if let Some(c) = ASIAN.captures(w) {
        (c[2].parse::<usize>().ok()?, c[1].to_string())
    } else {
        let c = WORDS.captures(w)?;
        let name = c[1].to_lowercase();
        let alone = [POLISH, RUSSIAN]
            .iter()
            .find_map(|l| l.iter().position(|x| *x == name));
        let m = month(&name).map(|m| m as usize).or(alone.map(|i| i + 1))?;
        (m, c[2].to_string())
    };
    if matches!(language, "ja" | "zh") {
        return Some(format!("{year}年{m}月"));
    }
    let at = LANGUAGES.iter().position(|l| *l == language)?;
    let name = match language {
        "pl" => POLISH.get(m.checked_sub(1)?)?,
        "ru" => RUSSIAN.get(m.checked_sub(1)?)?,
        _ => MONTHS[at].get(m.checked_sub(1)?)?,
    };
    Some(match language {
        "en" | "de" | "id" => {
            let (first, rest) = name.split_at(name.chars().next()?.len_utf8());
            format!("{}{rest} {year}", first.to_uppercase())
        }
        "es" | "pt" => format!("{name} de {year}"),
        _ => format!("{name} {year}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_month_in_another_language() {
        for (from, to, want) in [
            ("May 2009", "de", Some("Mai 2009")),
            ("Mai 2009", "es", Some("mayo de 2009")),
            ("mayo de 2009", "en", Some("May 2009")),
            ("marzec 2009", "ru", Some("март 2009")),
            ("mars 2009", "pl", Some("marzec 2009")),
            ("2009年5月", "id", Some("Mei 2009")),
            ("Sept. 2009", "ja", Some("2009年9月")),
            ("May 2009", "fi", None),
            ("Spring 2009", "de", None),
            ("2009-05-03", "de", None),
            ("2009年13月", "en", None),
        ] {
            assert_eq!(month_year(from, to).as_deref(), want, "{from} {to}");
        }
    }
}
