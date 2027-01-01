//! What Wikidata looks like in each language: codes, dates, numbers, footnotes, and which field of an infobox belongs to which property.
//! What is not certain for a language is left out: then a date is shown as 1950-05-03 and a field is not recognised.
use crate::{db::Settings, habits, templatehelp};

/// The code that Wikidata uses for the language of a wiki. Some wikis have an older or a made-up one.
pub fn code(language: &str) -> &str {
    match language {
        "" | "simple" => "en",
        "no" => "nb",
        "als" => "gsw",
        "zh-yue" => "yue",
        "zh-min-nan" => "nan",
        "zh-classical" => "lzh",
        "be-x-old" => "be-tarask",
        "bat-smg" => "sgs",
        "roa-rup" => "rup",
        "fiu-vro" => "vro",
        l => l,
    }
}
/// The language on Wikidata of the wiki of these settings.
pub fn of(settings: &Settings) -> &str {
    code(settings.wikilanguage())
}
/// Languages whose names a reader of this one understands. Only where MediaWiki does the same.
pub fn related(language: &str) -> &'static [&'static str] {
    match language {
        "zh" => &["zh-hans", "zh-hant", "zh-cn", "zh-tw"],
        "yue" => &["zh-hant", "zh"],
        "wuu" | "gan" => &["zh-hans", "zh"],
        "nb" => &["nn"],
        "nn" => &["nb"],
        "gsw" | "bar" | "lb" | "nds" | "ksh" | "pfl" => &["de"],
        "li" | "zea" | "vls" | "nds-nl" | "fy" => &["nl"],
        "be-tarask" => &["be"],
        "be" => &["be-tarask"],
        "pt" => &["pt-br"],
        "pt-br" => &["pt"],
        "arz" | "ary" => &["ar"],
        "scn" | "lmo" | "pms" | "vec" | "nap" | "lij" | "fur" | "eml" => &["it"],
        "br" | "wa" | "pcd" => &["fr"],
        "ast" | "an" | "ext" => &["es"],
        "csb" | "szl" => &["pl"],
        "jv" | "su" | "min" | "ban" => &["id"],
        _ => &[],
    }
}
/// In which languages to look for a name: this one, what is close to it, the one for all languages, and English.
pub fn chain(language: &str) -> Vec<&str> {
    let mut out = vec![language];
    for l in related(language).iter().chain(&["mul", "en"]) {
        if !out.contains(l) {
            out.push(l);
        }
    }
    out
}
/// The name of the language in English, for the AI.
pub fn english_name(language: &str) -> Option<&'static str> {
    Some(match language {
        "nl" => "Dutch",
        "en" => "English",
        "de" => "German",
        "fr" => "French",
        "es" => "Spanish",
        "it" => "Italian",
        "pt" => "Portuguese",
        "pl" => "Polish",
        "sv" => "Swedish",
        "ru" => "Russian",
        "ja" => "Japanese",
        "zh" => "Chinese",
        "ar" => "Arabic",
        "id" => "Indonesian",
        "nb" => "Norwegian Bokmål",
        "nn" => "Norwegian Nynorsk",
        _ => return None,
    })
}

// ---------------------------------------------------------------- dates

/// The months as they are in a full date.
fn months(language: &str) -> Option<&'static str> {
    Some(match language {
        "nl" => "januari februari maart april mei juni juli augustus september oktober november december",
        "en" => "January February March April May June July August September October November December",
        "de" => "Januar Februar März April Mai Juni Juli August September Oktober November Dezember",
        "fr" => "janvier février mars avril mai juin juillet août septembre octobre novembre décembre",
        "es" => "enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre",
        "it" => "gennaio febbraio marzo aprile maggio giugno luglio agosto settembre ottobre novembre dicembre",
        "pt" => "janeiro fevereiro março abril maio junho julho agosto setembro outubro novembro dezembro",
        "pl" => "stycznia lutego marca kwietnia maja czerwca lipca sierpnia września października listopada grudnia",
        "sv" => "januari februari mars april maj juni juli augusti september oktober november december",
        "ru" => "января февраля марта апреля мая июня июля августа сентября октября ноября декабря",
        "ar" => "يناير فبراير مارس أبريل مايو يونيو يوليو أغسطس سبتمبر أكتوبر نوفمبر ديسمبر",
        "id" => "Januari Februari Maret April Mei Juni Juli Agustus September Oktober November Desember",
        "nb" | "nn" => "januar februar mars april mai juni juli august september oktober november desember",
        _ => return None,
    })
}
/// The months without a day, where that is another form.
fn months_alone(language: &str) -> Option<&'static str> {
    match language {
        "pl" => Some("styczeń luty marzec kwiecień maj czerwiec lipiec sierpień wrzesień październik listopad grudzień"),
        "ru" => Some("январь февраль март апрель май июнь июль август сентябрь октябрь ноябрь декабрь"),
        l => months(l),
    }
}
/// Whether the app understands dates in words in this language. In others the same word can be another month.
pub fn reads_dates(language: &str) -> bool {
    months(language).is_some() || asian(language)
}
fn asian(language: &str) -> bool {
    ["ja", "zh"].contains(&language)
}
fn name(list: &'static str, month: u32) -> &'static str {
    list.split(' ').nth(month as usize - 1).unwrap_or("")
}
fn full(language: &str, (y, m, d): (i32, u32, u32)) -> Option<String> {
    if asian(language) {
        return Some(format!("{y}年{m}月{d}日"));
    }
    let m = name(months(language)?, m);
    Some(match language {
        "de" | "nb" | "nn" => format!("{d}. {m} {y}"),
        "es" | "pt" => format!("{d} de {m} de {y}"),
        "fr" if d == 1 => format!("1er {m} {y}"),
        "it" if d == 1 => format!("1º {m} {y}"),
        _ => format!("{d} {m} {y}"),
    })
}
fn month(language: &str, y: i32, m: u32) -> Option<String> {
    if asian(language) {
        return Some(format!("{y}年{m}月"));
    }
    let m = name(months_alone(language)?, m);
    Some(match language {
        "es" | "pt" => format!("{m} de {y}"),
        _ => format!("{m} {y}"),
    })
}
fn year(language: &str, y: i32) -> String {
    if asian(language) {
        format!("{y}年")
    } else {
        y.to_string()
    }
}
fn decade(language: &str, y: i32) -> Option<String> {
    let y = y / 10 * 10;
    Some(match language {
        "nl" => format!("jaren {y}"),
        "en" => format!("{y}s"),
        "de" => format!("{y}er Jahre"),
        "fr" => format!("années {y}"),
        "es" | "pt" => format!("década de {y}"),
        "it" => format!("anni {y}"),
        "sv" => format!("{y}-talet"),
        "ru" => format!("{y}-е"),
        "ja" | "zh" => format!("{y}年代"),
        "id" => format!("{y}-an"),
        _ => return None,
    })
}
pub(crate) fn roman(mut n: i32) -> String {
    let mut out = String::new();
    for (value, letters) in [
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while n >= value {
            out += letters;
            n -= value;
        }
    }
    out
}
fn ordinal(n: i32) -> String {
    let ending = match (n % 100, n % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{n}{ending}")
}
fn millennium(language: &str, y: i32) -> Option<String> {
    let n = (y - 1) / 1000 + 1;
    Some(match language {
        "nl" => format!("{n}e millennium"),
        "en" => format!("{} millennium", ordinal(n)),
        "de" => format!("{n}. Jahrtausend"),
        "fr" => format!("{}{} millénaire", roman(n), if n == 1 { "er" } else { "e" }),
        "es" => format!("{} milenio", roman(n)),
        "it" => format!("{} millennio", roman(n)),
        "pl" => format!("{} tysiąclecie", roman(n)),
        "ru" => format!("{} тысячелетие", roman(n)),
        _ => return None,
    })
}
fn century(language: &str, y: i32) -> Option<String> {
    let n = (y - 1) / 100 + 1;
    Some(match language {
        "nl" => format!("{n}e eeuw"),
        "en" => format!("{} century", ordinal(n)),
        "de" => format!("{n}. Jahrhundert"),
        "fr" => format!("{}{} siècle", roman(n), if n == 1 { "er" } else { "e" }),
        "es" => format!("siglo {}", roman(n)),
        "pt" => format!("século {}", roman(n)),
        "it" => format!("{} secolo", roman(n)),
        "pl" => format!("{} wiek", roman(n)),
        "ru" => format!("{} век", roman(n)),
        "sv" if n > 1 => format!("{}-talet", (n - 1) * 100),
        "ja" => format!("{n}世紀"),
        "zh" => format!("{n}世纪"),
        "id" => format!("abad ke-{n}"),
        _ => return None,
    })
}
/// What stands before and after a year before our era.
fn before_era(language: &str) -> Option<(&'static str, &'static str)> {
    Some(match language {
        "nl" => ("", " v.Chr."),
        "en" => ("", " BC"),
        "de" => ("", " v. Chr."),
        "fr" => ("", " av. J.-C."),
        "es" => ("", " a. C."),
        "it" | "pt" => ("", " a.C."),
        "pl" => ("", " p.n.e."),
        "sv" => ("", " f.Kr."),
        "nb" | "nn" => ("", " f.Kr."),
        "ru" => ("", " до н. э."),
        "ja" => ("紀元前", ""),
        "zh" => ("前", ""),
        "id" => ("", " SM"),
        _ => return None,
    })
}
/// A moment in words. `precision` is that of Wikidata: 11 is a day, 10 a month, 9 a year, 8 a decade, 7 a century and 6 a millennium.
/// `None`: the app does not know how this language writes it. An empty text: too vague to show.
pub fn time(language: &str, date: (i32, u32, u32), precision: i64, bc: bool) -> Option<String> {
    let (y, m, d) = date;
    if !reads_dates(language) {
        // Of a wiki that the app learned about, only a whole day is certain.
        let known = habits::of_language(language).filter(|_| !bc)?;
        return match precision {
            11 => known.day(crate::days::of(y, m, d)?),
            _ => None,
        };
    }
    let (before, after) = if bc { before_era(language)? } else { ("", "") };
    let valid = |d| crate::days::of(y, m, d).is_some();
    let text = match precision {
        11 if valid(d) => full(language, date)?,
        10 if valid(1) => month(language, y, m)?,
        9..=11 => year(language, y),
        8 if y < 10 => String::new(),
        8 => decade(language, y).unwrap_or_default(),
        7 => century(language, y).unwrap_or_default(),
        6 => millennium(language, y).unwrap_or_default(),
        _ if language == "nl" => format!("circa {y}"),
        _ => String::new(),
    };
    Some(if text.is_empty() {
        text
    } else {
        format!("{before}{text}{after}")
    })
}

// ---------------------------------------------------------------- numbers

/// What separates thousands, what comes before decimals, and from how many digits there is a separator.
fn signs(language: &str) -> Option<(char, char, usize)> {
    Some(match language {
        "nl" | "de" | "it" | "id" => ('.', ',', 5),
        "fr" | "es" | "pt" | "pl" | "sv" | "ru" | "nb" | "nn" => ('\u{a0}', ',', 5),
        "en" | "ja" | "zh" | "ar" => (',', '.', 4),
        l => return habits::of_language(l)?.signs(),
    })
}
/// An amount of Wikidata, such as +12345.5, the way this language writes it.
pub fn amount(s: &str, language: &str) -> String {
    let s = s.trim_start_matches('+');
    let Some((group, decimal, from)) = signs(language) else {
        return s.into();
    };
    let (min, s) = s.strip_prefix('-').map_or(("", s), |x| ("-", x));
    let (whole, rest) = s.split_once('.').unwrap_or((s, ""));
    let n = whole.len();
    let mut out = String::from(min);
    for (i, c) in whole.chars().enumerate() {
        if n >= from && i > 0 && (n - i) % 3 == 0 {
            out.push(group);
        }
        out.push(c);
    }
    if !rest.is_empty() {
        out.push(decimal);
        out += rest;
    }
    out
}
/// The other way round: a number in a text of this language, such as 265.086 or 12,5. `None` when in doubt.
pub fn number(s: &str, language: &str) -> Option<String> {
    let known = signs(language);
    let s = s.trim();
    let (sign, s) = s.strip_prefix('-').map_or(("+", s), |x| ("-", x));
    let (whole, rest) = match known.and_then(|k| s.split_once(k.1)) {
        Some((w, r)) => (w, Some(r)),
        None => (s, None),
    };
    let digits = |x: &str| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit());
    let space =
        |c: char| matches!(c, ' ' | '\u{a0}' | '\u{202f}') || known.is_some_and(|k| k.0 == c);
    let parts: Vec<&str> = whole.split(space).collect();
    let grouped =
        parts.len() == 1 || (parts[0].len() <= 3 && parts[1..].iter().all(|p| p.len() == 3));
    if !grouped || !parts.iter().all(|p| digits(p)) || rest.is_some_and(|r| !digits(r)) {
        return None;
    }
    let rest = rest.map_or(String::new(), |r| format!(".{r}"));
    Some(format!("{sign}{}{rest}", parts.concat()))
}
/// In 265,086 the comma can mean two things, unless it is what this language puts between thousands.
pub fn doubtful(s: &str, language: &str) -> bool {
    let s = s.trim().trim_start_matches('-');
    let Some((a, b)) = s.split_once(['.', ',']) else {
        return false;
    };
    let digits = |x: &str| x.bytes().all(|b| b.is_ascii_digit());
    let group = signs(language).map(|k| k.0);
    (1..=3).contains(&a.len())
        && !a.starts_with('0')
        && b.len() == 3
        && digits(a)
        && digits(b)
        && s[a.len()..].chars().next() != group
}
/// An amount for a field of an infobox: templates count with it, so without a separator for thousands.
pub fn for_template(raw: &str, language: &str) -> String {
    if ["pl", "ru"].contains(&language) {
        raw.replace('.', ",")
    } else {
        raw.into()
    }
}

// ---------------------------------------------------------------- footnotes

/// Template for a web page, and its parameters for the address, the title and the day of the visit.
fn cite(language: &str) -> Option<[&'static str; 4]> {
    Some(match language {
        "nl" => ["Citeer web", "url", "titel", "bezochtdatum"],
        "en" | "ru" | "ja" | "zh" | "id" => ["Cite web", "url", "title", "access-date"],
        "de" => ["Internetquelle", "url", "titel", "abruf"],
        "fr" => ["Lien web", "url", "titre", "consulté le"],
        "es" => ["Cita web", "url", "título", "fechaacceso"],
        "it" => ["Cita web", "url", "titolo", "accesso"],
        "pt" => ["Citar web", "url", "titulo", "acessodata"],
        "pl" => ["Cytuj", "url", "tytuł", "data dostępu"],
        "sv" => ["Webbref", "url", "titel", "hämtdatum"],
        "ar" => ["استشهاد ويب", "مسار", "عنوان", "تاريخ الوصول"],
        l => {
            let [name, url, title, _, visit] = habits::of_language(l)?.web()?;
            [name, url, title, visit]
        }
    })
}
/// A footnote with a web address. Without a title that is the address. `visited` is a full date such as 2025-02-03, or empty.
pub fn footnote(language: &str, url: &str, title: &str, visited: &str) -> String {
    let title = title
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("{{", "")
        .replace("}}", "")
        .replace('<', "&lt;");
    let url = url
        .replace('|', "%7C")
        .replace('{', "%7B")
        .replace('}', "%7D")
        .replace('<', "%3C")
        .replace(' ', "%20");
    let title = if title.is_empty() { url.clone() } else { title };
    let Some([template, address, heading, visit]) = cite(language) else {
        // This works on every wiki.
        let title = title.replace('[', "&#91;").replace(']', "&#93;");
        return format!("<ref>[{} {title}]</ref>", url.replace(']', "%5D"));
    };
    let title = title.replace('|', "{{!}}");
    let day = if visited.is_empty() {
        String::new()
    } else {
        format!(" |{visit}={visited}")
    };
    format!("<ref>{{{{{template} |{address}={url} |{heading}={title}{day}}}}}</ref>")
}

// ---------------------------------------------------------------- infoboxes

type Names = &'static [(&'static str, &'static str)];
/// Properties, and the names of fields that always mean this. Names without spaces, hyphens and underscores, in lower case.
/// Left out: fields that want a code or a bare name instead of a link, and names with more than one meaning.
/// Other wikis borrow many templates of the English one, so these names count everywhere.
const ENGLISH: Names = &[
    ("P569", "birthdate dateofbirth"),
    ("P19", "birthplace placeofbirth"),
    ("P570", "deathdate dateofdeath"),
    ("P20", "deathplace placeofdeath"),
    ("P18", "image photo"),
    ("P154", "logo"),
    ("P41", "imageflag"),
    ("P17 P27 P495", "country"),
    ("P106", "occupation"),
    ("P856", "website homepage"),
    ("P571", "founded foundation established inception"),
    ("P571 P1619", "built yearbuilt"),
    ("P1619", "opened openingdate"),
    ("P576", "dissolved defunct"),
    ("P112", "founder founders"),
    ("P159", "headquarters"),
    ("P127", "owner"),
    ("P452", "industry"),
    ("P1128", "numemployees"),
    ("P1082", "populationtotal population"),
    ("P2046", "areatotalkm2"),
    ("P2044", "elevationm"),
    ("P84", "architect architects"),
    ("P149", "architecturalstyle"),
    ("P136", "genre"),
    ("P57 P1037", "director"),
    ("P162", "producer producers"),
    ("P58 P50", "writer writers screenplay author"),
    ("P86", "music composer"),
    ("P161", "starring"),
    ("P123", "publisher"),
    ("P178", "developer"),
    ("P277", "programminglanguage"),
    ("P306 P400", "operatingsystem platform platforms"),
    ("P275", "license"),
    ("P364 P407", "language languages"),
    ("P26", "spouse"),
    ("P69", "almamater education"),
    ("P102", "party politicalparty"),
    ("P212", "isbn"),
    ("P137", "operator"),
    ("P176", "manufacturer"),
];
const GERMAN: Names = &[
    ("P569", "geburtsdatum geburtstag"),
    ("P19", "geburtsort"),
    ("P570", "sterbedatum todesdatum"),
    ("P20", "sterbeort todesort"),
    ("P18", "bild foto"),
    ("P94", "wappen"),
    ("P41", "flagge"),
    ("P495", "produktionsland"),
    ("P106", "beruf"),
    ("P856", "webseite"),
    ("P571", "gründung gründungsdatum"),
    ("P576", "auflösung auflösungsdatum"),
    ("P112", "gründer"),
    ("P159", "sitz hauptsitz"),
    ("P452", "branche"),
    ("P1128", "mitarbeiterzahl"),
    ("P1082", "einwohner"),
    ("P2046", "fläche"),
    ("P2044 P2048", "höhe"),
    ("P84", "architekt architekten"),
    ("P149", "baustil"),
    ("P57", "regie"),
    ("P162", "produzent"),
    ("P58", "drehbuch"),
    ("P86", "musik"),
    ("P123", "verlag"),
    ("P178", "entwickler"),
    ("P364", "originalsprache"),
    ("P102", "partei"),
    ("P176", "hersteller"),
    ("P137", "betreiber"),
];
const FRENCH: Names = &[
    ("P569", "datedenaissance"),
    ("P19", "lieudenaissance"),
    ("P570", "datededécès"),
    ("P20", "lieudedécès"),
    ("P94", "blason"),
    ("P41", "drapeau"),
    ("P17 P27 P495", "pays"),
    ("P495", "paysdorigine"),
    ("P106", "profession métier"),
    ("P856", "siteweb web siteinternet"),
    ("P571", "création datedecréation fondation"),
    ("P576", "dissolution datededissolution"),
    ("P112", "fondateur fondateurs"),
    ("P159", "siège siègesocial"),
    ("P127", "propriétaire"),
    ("P452", "secteurdactivité"),
    ("P1128", "effectif"),
    ("P1082", "population"),
    ("P2046", "superficie"),
    ("P2044", "altitude"),
    ("P84", "architecte"),
    ("P57", "réalisation réalisateur"),
    ("P162", "producteur"),
    ("P58", "scénario scénariste"),
    ("P86", "musique compositeur"),
    ("P123", "éditeur"),
    ("P178", "développeur"),
    ("P26", "conjoint"),
    ("P102", "parti partipolitique"),
    ("P6", "maire"),
    ("P364 P407", "langue"),
    ("P176", "fabricant"),
    ("P137", "exploitant"),
];
const SPANISH: Names = &[
    ("P569", "fechadenacimiento fechanacimiento"),
    ("P19", "lugardenacimiento lugarnacimiento"),
    ("P570", "fechadefallecimiento fechafallecimiento"),
    ("P20", "lugardefallecimiento lugarfallecimiento"),
    ("P18", "imagen"),
    ("P154", "logotipo"),
    ("P41", "bandera"),
    ("P94", "escudo"),
    ("P17 P27 P495", "país"),
    ("P495", "paísdeorigen"),
    ("P106", "ocupación"),
    ("P856", "páginaweb sitioweb web"),
    ("P571", "fundación fechadefundación"),
    ("P576", "disolución"),
    ("P112", "fundador fundadores"),
    ("P159", "sede sedecentral"),
    ("P127", "propietario"),
    ("P452", "industria"),
    ("P1128", "empleados"),
    ("P1082", "población"),
    ("P2046", "superficie"),
    ("P84", "arquitecto"),
    ("P149", "estiloarquitectónico"),
    ("P136", "género"),
    ("P162", "productor"),
    ("P58", "guion guionista"),
    ("P86", "música compositor"),
    ("P123", "editorial"),
    ("P178", "desarrollador"),
    ("P26", "cónyuge"),
    ("P102", "partidopolítico"),
    ("P69", "almamáter"),
    ("P364 P407", "idioma"),
    ("P176", "fabricante"),
    ("P137", "operador"),
];
const ITALIAN: Names = &[
    ("P569", "datadinascita"),
    ("P19", "luogodinascita"),
    ("P570", "datadimorte"),
    ("P20", "luogodimorte"),
    ("P18", "immagine"),
    ("P94", "stemma"),
    ("P41", "bandiera"),
    ("P17 P495", "paese"),
    ("P856", "sitoweb"),
    ("P571", "fondazione datafondazione"),
    ("P112", "fondatore fondatori"),
    ("P159", "sede"),
    ("P127", "proprietario"),
    ("P1128", "dipendenti"),
    ("P1082", "abitanti"),
    ("P2046", "superficie"),
    ("P2044", "altitudine"),
    ("P84", "architetto"),
    ("P57", "regista"),
    ("P162", "produttore"),
    ("P58", "sceneggiatore"),
    ("P86", "musicista"),
    ("P123", "editore"),
    ("P178", "sviluppo"),
    ("P102", "partito"),
    ("P364 P407", "lingua linguaoriginale"),
];
const PORTUGUESE: Names = &[
    ("P569", "datadenascimento nascimentodata datanascimento"),
    ("P19", "localdenascimento nascimentolocal localnascimento"),
    ("P570", "datadamorte datademorte mortedata datamorte"),
    ("P20", "localdamorte localdemorte mortelocal localmorte"),
    ("P18", "imagem"),
    ("P154", "logotipo"),
    ("P41", "bandeira"),
    ("P94", "brasão"),
    ("P17 P27 P495", "país"),
    ("P106", "ocupação profissão"),
    ("P856", "site páginaoficial"),
    ("P571", "fundação"),
    ("P112", "fundador fundadores"),
    ("P159", "sede"),
    ("P127", "proprietário"),
    ("P452", "indústria"),
    ("P1082", "população"),
    ("P2046", "área"),
    ("P2044", "altitude"),
    ("P84", "arquiteto"),
    ("P136", "género gênero"),
    ("P57 P1037", "direção"),
    ("P57", "realização"),
    ("P58", "roteiro argumento"),
    ("P86", "música"),
    ("P123", "editora"),
    ("P26", "cônjuge"),
    ("P102", "partido"),
    ("P364 P407", "idioma"),
    ("P6", "prefeito"),
];
const POLISH: Names = &[
    ("P569", "dataurodzenia"),
    ("P19", "miejsceurodzenia"),
    ("P570", "dataśmierci"),
    ("P20", "miejsceśmierci"),
    ("P18", "zdjęcie grafika"),
    ("P94", "herb"),
    ("P41", "flaga"),
    ("P106", "zawód"),
    ("P856", "www stronainternetowa"),
    ("P571", "datazałożenia"),
    ("P112", "założyciel"),
    ("P159", "siedziba"),
    ("P1082", "liczbaludności"),
    ("P84", "architekt"),
    ("P149", "stylarchitektoniczny"),
    ("P57", "reżyseria"),
    ("P58", "scenariusz"),
    ("P86", "muzyka"),
    ("P162 P176", "producent"),
    ("P102", "partia"),
];
const SWEDISH: Names = &[
    ("P569", "födelsedatum"),
    ("P19", "födelseort födelseplats"),
    ("P570", "dödsdatum"),
    ("P20", "dödsort dödsplats"),
    ("P18", "bild"),
    ("P154", "logotyp"),
    ("P17 P27 P495", "land"),
    ("P106", "yrke"),
    ("P856", "webbplats hemsida"),
    ("P571", "grundat grundad"),
    ("P112", "grundare"),
    ("P159", "huvudkontor"),
    ("P452", "bransch"),
    ("P1082", "folkmängd invånare"),
    ("P2046", "area yta"),
    ("P84", "arkitekt"),
    ("P57", "regi regissör"),
    ("P162 P176", "producent"),
    ("P58", "manus"),
    ("P86", "musik"),
    ("P123", "förlag"),
    ("P178", "utvecklare"),
    ("P26", "make maka"),
    ("P102", "parti"),
    ("P364 P407", "språk"),
];
const RUSSIAN: Names = &[
    ("P569", "датарождения"),
    ("P19", "месторождения"),
    ("P570", "датасмерти"),
    ("P20", "местосмерти"),
    ("P18", "изображение фото"),
    ("P154", "логотип"),
    ("P94", "герб"),
    ("P41", "флаг"),
    ("P17 P27 P495", "страна"),
    ("P27", "гражданство"),
    ("P106", "роддеятельности профессия"),
    ("P856", "сайт вебсайт"),
    ("P571", "датаоснования основание"),
    ("P576", "датароспуска датаупразднения"),
    ("P112", "основатель основатели"),
    ("P159", "штабквартира"),
    ("P452", "отрасль"),
    ("P1128", "числосотрудников"),
    ("P1082", "население"),
    ("P2046", "площадь"),
    ("P84", "архитектор"),
    ("P149", "архитектурныйстиль"),
    ("P136", "жанр"),
    ("P57", "режиссёр"),
    ("P58", "сценарист"),
    ("P162", "продюсер"),
    ("P86", "композитор"),
    ("P123", "издательство издатель"),
    ("P178", "разработчик"),
    ("P26", "супруг супруга"),
    ("P102", "партия"),
    ("P69", "альмаматер"),
    ("P364 P407", "язык"),
];
const JAPANESE: Names = &[
    ("P569", "生年月日"),
    ("P570", "没年月日"),
    ("P19", "出生地 生誕地"),
    ("P20", "死没地"),
    ("P18", "画像 画像ファイル"),
    ("P27", "国籍"),
    ("P17 P495", "国"),
    ("P106", "職業"),
    ("P856", "公式サイト ウェブサイト"),
    ("P571", "設立 設立年月日"),
    ("P159", "本社所在地"),
    ("P1128", "従業員数"),
    ("P1082", "人口"),
    ("P2046", "面積"),
    ("P2044", "標高"),
    ("P84", "建築家 設計者"),
    ("P57", "監督"),
    ("P58", "脚本"),
    ("P86", "音楽"),
    ("P123", "出版社"),
    ("P178", "開発元"),
    ("P102", "政党 所属政党"),
    ("P136", "ジャンル"),
    ("P26", "配偶者"),
];
/// Simplified and traditional.
const CHINESE: Names = &[
    ("P569", "出生日期"),
    ("P570", "逝世日期"),
    ("P19", "出生地 出生地点 出生地點"),
    ("P20", "逝世地 逝世地点 逝世地點"),
    ("P18", "图片 圖片 图像 圖像 照片"),
    ("P27", "国籍 國籍"),
    ("P17 P27 P495", "国家 國家"),
    ("P106", "职业 職業"),
    ("P856", "网站 網站 官方网站 官方網站"),
    ("P571", "成立 成立日期 成立时间 成立時間"),
    ("P112", "创始人 創始人 创办人 創辦人"),
    ("P159", "总部 總部"),
    ("P1082", "人口"),
    ("P2046", "面积 面積"),
    ("P84", "建筑师 建築師"),
    ("P57", "导演 導演"),
    ("P58", "编剧 編劇"),
    ("P123", "出版社 出版商"),
    ("P102", "政党 政黨"),
    ("P26", "配偶"),
    ("P364 P407", "语言 語言"),
];
const ARABIC: Names = &[
    ("P569", "تاريخالميلاد"),
    ("P19", "مكانالميلاد"),
    ("P570", "تاريخالوفاة"),
    ("P20", "مكانالوفاة"),
    ("P18", "صورة الصورة"),
    ("P27", "الجنسية"),
    ("P106", "المهنة"),
    ("P856", "الموقعالرسمي"),
    ("P112", "المؤسس"),
    ("P17 P27 P495", "البلد الدولة"),
    ("P1082", "عددالسكان"),
    ("P102", "الحزب"),
    ("P57", "المخرج"),
];
const INDONESIAN: Names = &[
    ("P569", "tanggallahir"),
    ("P19", "tempatlahir"),
    ("P570", "tanggalmeninggal tanggalwafat"),
    ("P20", "tempatmeninggal tempatwafat"),
    ("P18", "gambar foto"),
    ("P17 P27 P495", "negara"),
    ("P106", "pekerjaan"),
    ("P856", "situsweb"),
    ("P571", "didirikan"),
    ("P112", "pendiri"),
    ("P159", "kantorpusat"),
    ("P127", "pemilik"),
    ("P1082", "penduduk populasi"),
    ("P57", "sutradara"),
    ("P102", "partai"),
    ("P364 P407", "bahasa"),
];
fn names(language: &str) -> Names {
    match language {
        "de" => GERMAN,
        "fr" => FRENCH,
        "es" => SPANISH,
        "it" => ITALIAN,
        "pt" => PORTUGUESE,
        "pl" => POLISH,
        "sv" => SWEDISH,
        "ru" => RUSSIAN,
        "ja" => JAPANESE,
        "zh" => CHINESE,
        "ar" => ARABIC,
        "id" => INDONESIAN,
        _ => &[],
    }
}
/// A name without what differs between templates: "Birth_date" and "birth date" are the same.
pub fn plain(name: &str) -> String {
    let low = name.to_lowercase();
    low.chars().filter(|c| c.is_alphanumeric()).collect()
}
/// The properties that a field with this name can be about, on a wiki in this language.
pub fn properties(field: &str, language: &str) -> Vec<&'static str> {
    if language == "nl" {
        return templatehelp::property(field);
    }
    let n = plain(field);
    [names(language), ENGLISH]
        .into_iter()
        .flatten()
        .find(|x| x.1.split(' ').any(|y| y == n))
        .map_or(vec![], |x| x.0.split(' ').collect())
}
/// How a template with data about the subject is called on the largest wikis.
pub fn is_infobox(template: &str) -> bool {
    let n = template.to_lowercase().replace('_', " ");
    [
        "infobox",
        "ficha de ",
        "info/",
        "карточка",
        "基礎情報",
        "صندوق معلومات",
        "kotak info",
        "kotakinfo",
        "faktamall",
    ]
    .iter()
    .any(|x| n.contains(x))
}
/// A template for a source has an address, an author and a publisher too, but not those of the subject.
pub fn is_source(template: &str) -> bool {
    let n = template.to_lowercase();
    [
        "citeer",
        "cite",
        "citation",
        "cita ",
        "citar",
        "cytuj",
        "internetquelle",
        "literatur",
        "lien web",
        "ouvrage",
        "article",
        "chapitre",
        "link web",
        "webbref",
        "bokref",
        "tidningsref",
        "tidskriftsref",
        "obra citada",
        "книга",
        "статья",
        "публикация",
        "استشهاد",
    ]
    .iter()
    .any(|x| n.starts_with(x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_of_wikidata() {
        assert_eq!((code("no"), code("simple"), code("fr")), ("nb", "en", "fr"));
        assert_eq!((code("zh-yue"), code("bat-smg")), ("yue", "sgs"));
        assert_eq!(chain("nl"), ["nl", "mul", "en"]);
        assert_eq!(chain("en"), ["en", "mul"]);
        assert_eq!(chain("gsw"), ["gsw", "de", "mul", "en"]);
    }
    #[test]
    fn dates_per_language() {
        for (l, day, month) in [
            ("nl", "1 mei 1950", "mei 1950"),
            ("en", "1 May 1950", "May 1950"),
            ("de", "1. Mai 1950", "Mai 1950"),
            ("fr", "1er mai 1950", "mai 1950"),
            ("es", "1 de mayo de 1950", "mayo de 1950"),
            ("it", "1º maggio 1950", "maggio 1950"),
            ("pt", "1 de maio de 1950", "maio de 1950"),
            ("pl", "1 maja 1950", "maj 1950"),
            ("sv", "1 maj 1950", "maj 1950"),
            ("ru", "1 мая 1950", "май 1950"),
            ("ja", "1950年5月1日", "1950年5月"),
            ("zh", "1950年5月1日", "1950年5月"),
            ("ar", "1 مايو 1950", "مايو 1950"),
            ("id", "1 Mei 1950", "Mei 1950"),
        ] {
            let t = |p| time(l, (1950, 5, 1), p, false).unwrap();
            assert_eq!((t(11).as_str(), t(10).as_str()), (day, month));
        }
        // Every list has twelve months.
        for l in "nl en de fr es it pt pl sv ru ar id nb".split(' ') {
            for list in [months(l), months_alone(l)] {
                assert_eq!(list.unwrap().split(' ').count(), 12, "{l}");
            }
        }
        assert_eq!(time("cs", (1950, 5, 1), 11, false), None);
        assert_eq!(time("ar", (44, 3, 15), 11, true), None);
        let t = |l, y, p, bc| time(l, (y, 1, 1), p, bc).unwrap();
        assert_eq!(t("en", 1801, 7, false), "19th century");
        assert_eq!(t("en", 2001, 7, false), "21st century");
        assert_eq!(t("fr", 1801, 7, false), "XIXe siècle");
        assert_eq!(t("sv", 1801, 7, false), "1800-talet");
        assert_eq!(t("de", 1985, 8, false), "1980er Jahre");
        assert_eq!(t("ar", 1985, 8, false), "");
        assert_eq!(t("ja", 44, 9, true), "紀元前44年");
        assert_eq!(t("de", 44, 9, true), "44 v. Chr.");
        assert_eq!(t("fr", 700, 7, true), "VIIe siècle av. J.-C.");
        assert_eq!(t("ja", 700, 7, true), "紀元前7世紀");
        assert_eq!(t("en", 44, 8, true), "40s BC");
        assert_eq!(t("nl", 1001, 6, false), "2e millennium");
        assert_eq!(t("sv", 1001, 6, false), "");
    }
    #[test]
    fn numbers_per_language() {
        for (l, shown) in [
            ("nl", "12.345,5"),
            ("en", "12,345.5"),
            ("fr", "12\u{a0}345,5"),
            ("cs", "12345.5"),
        ] {
            assert_eq!(amount("+12345.5", l), shown);
        }
        assert_eq!(
            (amount("1234", "en"), amount("-1234", "de")),
            ("1,234".into(), "-1234".into())
        );
        let n = |s, l| number(s, l).unwrap_or_default();
        assert_eq!(n("265,086", "en"), "+265086");
        assert_eq!(n("265 086,5", "ru"), "+265086.5");
        assert_eq!(n("12.5", "ja"), "+12.5");
        assert_eq!(n("265086", "cs"), "+265086");
        for (s, l) in [
            ("265.086", "cs"),
            ("12,5", "en"),
            ("1.2", "de"),
            ("", "en"),
            ("1,,2", "fr"),
        ] {
            assert_eq!(number(s, l), None, "{s} {l}");
        }
        assert!(doubtful("265,086", "nl") && !doubtful("265.086", "nl"));
        assert!(doubtful("265.086", "en") && !doubtful("265,086", "en"));
        assert!(doubtful("265,086", "fr") && doubtful("265.086", "cs"));
        assert!(!doubtful("0,125", "nl") && !doubtful("12.5", "nl"));
        assert_eq!(for_template("156.2", "pl"), "156,2");
    }
    #[test]
    fn footnotes_per_language() {
        assert_eq!(
            footnote("de", "https://a.de", "A | B", "2025-02-03"),
            "<ref>{{Internetquelle |url=https://a.de |titel=A {{!}} B |abruf=2025-02-03}}</ref>"
        );
        assert_eq!(
            footnote("cs", "https://a.cz", "A [1]", "2025-02-03"),
            "<ref>[https://a.cz A &#91;1&#93;]</ref>"
        );
    }
    #[test]
    fn fields_of_infoboxes() {
        for (l, field, p) in [
            ("nl", "geboortedatum", "P569"),
            ("en", "birth_date", "P569"),
            ("de", "GEBURTSORT", "P19"),
            ("fr", "date de décès", "P570"),
            ("pt", "nascimento_local", "P19"),
            ("ru", "место рождения", "P19"),
            ("ar", "تاريخ_الميلاد", "P569"),
            ("cs", "image", "P18"),
        ] {
            assert_eq!(properties(field, l), [p], "{l} {field}");
        }
        assert_eq!(properties("built", "en"), ["P571", "P1619"]);
        assert!(properties("geboortedatum", "en").is_empty());
        assert!(properties("birth_date2", "en").is_empty());
        // Names are looked up in the form that `plain` makes, and nothing is there twice.
        for l in "de fr es it pt pl sv ru ja zh ar id en".split(' ') {
            let list = if l == "en" { ENGLISH } else { names(l) };
            let all: Vec<&str> = list.iter().flat_map(|x| x.1.split(' ')).collect();
            for (i, n) in all.iter().enumerate() {
                assert_eq!(plain(n), *n, "{l}");
                assert!(!all[..i].contains(n), "{l} {n}");
            }
        }
    }
    #[test]
    fn kinds_of_templates() {
        for n in [
            "Infobox person",
            "Ficha de persona",
            "Info/Biografia",
            "基礎情報 会社",
        ] {
            assert!(is_infobox(n) && !is_source(n), "{n}");
        }
        assert!(is_source("Cita web") && is_source("Книга") && !is_infobox("Personendaten"));
    }
}
