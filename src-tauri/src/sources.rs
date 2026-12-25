//! Citation templates of the largest Wikipedias, in the words of the English ones.
//! What the names mean comes from counting them in real articles of each wiki.
use crate::customs;

/// The English name of a citation template. `has` tells whether a parameter with one of these names is filled in.
pub fn template(name: &str, has: impl Fn(&[&str]) -> bool) -> Option<&'static str> {
    Some(match name.to_lowercase().as_str() {
        "cita web"
        | "cita testo"
        | "link web"
        | "citar web"
        | "cytuj stronę"
        | "webbref"
        | "استشهاد ويب"
        | "استشهاد بويب" => "cite web",
        "cita noticia"
        | "cita news"
        | "citar jornal"
        | "citar notícia"
        | "tidningsref"
        | "استشهاد بخبر" => "cite news",
        "cita libro"
        | "obra citada"
        | "citar livro"
        | "cytuj książkę"
        | "bokref"
        | "книга"
        | "استشهاد بكتاب" => "cite book",
        "cita publicación"
        | "cita pubblicazione"
        | "citar periódico"
        | "cytuj pismo"
        | "tidskriftsref"
        | "статья"
        | "публикация"
        | "استشهاد بدورية محكمة" => "cite journal",
        // One template for every kind of source.
        "cytuj" | "استشهاد" => {
            if has(&["czasopismo", "صحيفة"]) {
                "cite journal"
            } else if has(&["isbn", "ردمك"]) {
                "cite book"
            } else {
                "cite web"
            }
        }
        _ => return None,
    })
}

/// These call an address with an archive alive unless they say otherwise; the others the other way round.
pub fn alive_by_default(name: &str) -> bool {
    let n = name.to_lowercase();
    n.starts_with("cytuj")
        || [
            "internetquelle",
            "literatur",
            "lien web",
            "ouvrage",
            "article",
            "chapitre",
        ]
        .contains(&n.as_str())
}

/// Parameters that say whether the address is dead: yes or no in the language of the wiki.
pub fn is_dead(parameter: &str, value: &str) -> Option<bool> {
    match parameter {
        "url-status" | "حالة المسار" => Some(!["live", "حي"].contains(&value)),
        "dead-url" | "deadurl" | "urlmorto" | "urlmorta" => {
            let v = value.to_lowercase();
            Some(!(v.starts_with('n') || v == "não" || v == "false"))
        }
        "offline" | "brisé le" | "deadlinkdate" => Some(true),
        _ => None,
    }
}

/// The English name of a parameter without its number; other names stay as they are.
pub fn parameter(p: &str, book: bool) -> &str {
    match p {
        "título" | "titulo" | "titolo" | "tytuł" | "заглавие" | "عنوان" => "title",
        "ссылка" | "مسار" => "url",
        "apellido" | "apellidos" | "cognome" | "sobrenome" | "último" | "ultimo" | "nazwisko"
        | "efternamn" | "الأخير" => "last",
        "nombre" | "nombres" | "nome" | "primeiro" | "imię" | "förnamn" | "الأول" => "first",
        "autores" | "autore" | "författare" | "автор" | "مؤلف" => "author",
        "editorial"
        | "editore"
        | "editora"
        | "publicado"
        | "opublikowany"
        | "wydawca"
        | "utgivare"
        | "förlag"
        | "издательство"
        | "ناشر" => "publisher",
        "издание" if book => "edition",
        "publicación" | "revista" | "rivista" | "periódico" | "czasopismo" | "tidskrift"
        | "tidning" | "pub-periódica" | "издание" | "صحيفة" => "work",
        "sitioweb" | "obra" | "sito" | "opera" | "verk" | "praca" | "عمل" | "موقع" => "work",
        "fecha" | "año" | "data" | "anno" | "ano" | "rok" | "år" | "год" | "تاريخ" | "سنة" => {
            "date"
        }
        "fechaacceso"
        | "accesso"
        | "acessodata"
        | "data dostępu"
        | "hämtdatum"
        | "accessdate"
        | "дата обращения"
        | "تاريخ الوصول"
        | "تاريخ-الوصول" => "access-date",
        "idioma" | "lingua" | "língua" | "język" | "språk" | "язык" | "لغة" => "language",
        "urlarchivo" | "urlarchivio" | "arquivourl" | "archiwum" | "arkivurl" | "مسار أرشيف" => {
            "archive-url"
        }
        "fechaarchivo"
        | "dataarchivio"
        | "arquivodata"
        | "zarchiwizowano"
        | "arkivdatum"
        | "تاريخ أرشيف" => "archive-date",
        "páginas" | "página" | "pagine" | "pagina" | "strony" | "s" | "страницы" | "sid"
        | "sidor" | "صفحات" | "صفحة" => "pages",
        "cita" | "citazione" | "citação" | "cytat" | "citat" => "quote",
        "ubicación" | "lugar" | "città" | "local" | "miejsce" | "место" => "location",
        "edición" | "edizione" | "edição" | "wydanie" | "utgåva" => "edition",
        "capítulo" | "capitolo" | "rozdział" => "chapter",
        "volumen" | "wolumin" | "tom" | "том" | "المجلد" => "volume",
        "número" | "numero" | "numer" | "номер" | "выпуск" | "العدد" => "issue",
        x => x,
    }
}

/// What says that the address itself is dead.
#[derive(Clone, Copy)]
pub enum Dead {
    /// This parameter with this value.
    Word(&'static str, &'static str),
    /// This parameter with the day on which it was found dead.
    Today(&'static str),
    /// The template has nothing for it, or shows the archive anyway.
    Nothing,
}
impl Dead {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Word(n, _) | Self::Today(n) => n,
            Self::Nothing => "",
        }
    }
}

/// Parameters that belong together: address of the archived version, its date, and what marks the dead address.
pub struct Spelling {
    pub archive: &'static str,
    pub date: &'static str,
    pub dead: Dead,
}
/// How a group of citation templates takes an archived version. Names in `templates` are in lower case.
pub struct Style {
    pub templates: &'static [&'static str],
    pub url: &'static str,
    /// Day of the visit, as `fold` makes it.
    pub accessed: &'static [&'static str],
    /// The first one, unless the article itself uses another.
    pub spellings: &'static [Spelling],
    /// More parameters with an archived version, as `fold` makes them.
    pub archives: &'static [&'static str],
    /// More parameters that would contradict the new ones, as `fold` makes them.
    pub drop: &'static [&'static str],
    /// The template only takes dates as YYYY-MM-DD.
    pub iso: bool,
    /// Mark the address as dead only if the article does so in other places.
    pub careful: bool,
}

/// Parameter names without capitals, hyphens and spaces, because most are known in several spellings.
pub fn fold(name: &str) -> String {
    name.to_lowercase().replace(['-', ' ', '_'], "")
}

const ENGLISH_NAMES: &[&str] = &[
    "cite web",
    "cite news",
    "cite journal",
    "cite magazine",
    "cite book",
    "cite press release",
    "cite report",
    "cite conference",
    "cite thesis",
    "cite encyclopedia",
    "cite av media",
    "cite speech",
    "cite interview",
    "cite podcast",
    "citation",
];
const fn same(archive: &'static str, date: &'static str, dead: Dead) -> Spelling {
    Spelling {
        archive,
        date,
        dead,
    }
}
const PLAIN: Style = Style {
    templates: ENGLISH_NAMES,
    url: "url",
    accessed: &["accessdate"],
    spellings: &[
        same(
            "archive-url",
            "archive-date",
            Dead::Word("url-status", "dead"),
        ),
        same(
            "archiveurl",
            "archivedate",
            Dead::Word("url-status", "dead"),
        ),
    ],
    archives: &[],
    drop: &["deadurl"],
    iso: false,
    careful: false,
};
static DUTCH: [Style; 1] = [Style {
    templates: &["citeer web", "cite web"],
    accessed: &["bezochtdatum", "accessdate"],
    spellings: &[same(
        "archiefurl",
        "archiefdatum",
        Dead::Word("dodeurl", "ja"),
    )],
    archives: &["archiveurl"],
    drop: &["archivedate", "deadurl"],
    ..PLAIN
}];
static ENGLISH: [Style; 1] = [PLAIN];
static UNKNOWN: [Style; 1] = [Style {
    careful: true,
    ..PLAIN
}];
static GERMAN: [Style; 2] = [
    Style {
        templates: &["internetquelle"],
        accessed: &["abruf", "zugriff"],
        spellings: &[same(
            "archiv-url",
            "archiv-datum",
            Dead::Word("offline", "ja"),
        )],
        drop: &[],
        iso: true,
        ..PLAIN
    },
    // The German {{cite web}} knows "offline" too, and no other status.
    Style {
        templates: &["cite web"],
        spellings: &[
            same("archive-url", "archive-date", Dead::Word("offline", "yes")),
            same("archiveurl", "archivedate", Dead::Word("offline", "yes")),
        ],
        drop: &[],
        iso: true,
        ..PLAIN
    },
];
static FRENCH: [Style; 1] = [Style {
    templates: &["lien web"],
    accessed: &["consultéle", "accessdate"],
    spellings: &[
        same("archive-url", "archive-date", Dead::Today("brisé le")),
        same("archiveurl", "archivedate", Dead::Today("brisé le")),
    ],
    drop: &[],
    ..PLAIN
}];
static SPANISH: [Style; 2] = [
    Style {
        templates: &["cita web", "cita noticia", "cita libro", "cita publicación"],
        accessed: &["fechaacceso", "accessdate"],
        spellings: &[same(
            "urlarchivo",
            "fechaarchivo",
            Dead::Word("deadurl", "yes"),
        )],
        archives: &["archiveurl"],
        drop: &["archivedate", "urlstatus"],
        ..PLAIN
    },
    Style {
        accessed: &["accessdate", "fechaacceso"],
        spellings: &[
            same("archive-url", "archive-date", Dead::Word("deadurl", "yes")),
            same("archiveurl", "archivedate", Dead::Word("deadurl", "yes")),
            same("urlarchivo", "fechaarchivo", Dead::Word("deadurl", "yes")),
        ],
        drop: &["urlstatus"],
        ..PLAIN
    },
];
static ITALIAN: [Style; 1] = [Style {
    templates: &[
        "cita web",
        "cita news",
        "cita testo",
        "cita libro",
        "cita pubblicazione",
    ],
    accessed: &["accesso"],
    spellings: &[same(
        "urlarchivio",
        "dataarchivio",
        Dead::Word("urlmorto", "sì"),
    )],
    drop: &[],
    ..PLAIN
}];
static PORTUGUESE: [Style; 1] = [Style {
    templates: &[
        "citar web",
        "citar jornal",
        "citar notícia",
        "citar periódico",
        "citar livro",
    ],
    accessed: &["acessodata"],
    spellings: &[
        same("arquivourl", "arquivodata", Dead::Word("urlmorta", "sim")),
        same("arquivo-url", "arquivo-data", Dead::Word("urlmorta", "sim")),
    ],
    // Only the time stamp of the Wayback Machine.
    archives: &["wayb"],
    drop: &["urlmorto"],
    ..PLAIN
}];
static POLISH: [Style; 1] = [Style {
    templates: &["cytuj", "cytuj stronę"],
    accessed: &["datadostępu"],
    spellings: &[same("archiwum", "zarchiwizowano", Dead::Nothing)],
    drop: &[],
    ..PLAIN
}];
static SWEDISH: [Style; 1] = [Style {
    templates: &["webbref"],
    accessed: &["hämtdatum"],
    spellings: &[same("arkivurl", "arkivdatum", Dead::Nothing)],
    drop: &[],
    ..PLAIN
}];
static RUSSIAN: [Style; 2] = [
    PLAIN,
    Style {
        templates: &["книга", "статья"],
        url: "ссылка",
        accessed: &[],
        spellings: &[
            same("archive-url", "archive-date", Dead::Nothing),
            same("archiveurl", "archivedate", Dead::Nothing),
        ],
        archives: &["архив"],
        drop: &[],
        ..PLAIN
    },
];
static CHINESE: [Style; 1] = [Style {
    spellings: &[
        same("archive-url", "archive-date", Dead::Word("dead-url", "yes")),
        same(
            "archive-url",
            "archive-date",
            Dead::Word("url-status", "dead"),
        ),
        same("archiveurl", "archivedate", Dead::Word("deadurl", "yes")),
    ],
    drop: &[],
    ..PLAIN
}];
static ARABIC: [Style; 1] = [Style {
    templates: &[
        "استشهاد ويب",
        "استشهاد بويب",
        "استشهاد بخبر",
        "استشهاد بكتاب",
        "استشهاد",
    ],
    url: "مسار",
    accessed: &["تاريخالوصول"],
    spellings: &[
        same(
            "مسار أرشيف",
            "تاريخ أرشيف",
            Dead::Word("حالة المسار", "dead"),
        ),
        same(
            "مسار-الأرشيف",
            "تاريخ-الأرشيف",
            Dead::Word("حالة المسار", "dead"),
        ),
    ],
    archives: &["archiveurl"],
    drop: &["archivedate", "urlstatus"],
    ..PLAIN
}];

/// The citation templates of a wiki that can hold an archived version. Elsewhere only the English names, if a page uses them.
pub fn styles(host: &str) -> &'static [Style] {
    if !customs::is_wikipedia(host) {
        return &UNKNOWN;
    }
    match customs::language(host) {
        "nl" => &DUTCH,
        "en" | "ja" | "id" => &ENGLISH,
        "de" => &GERMAN,
        "fr" => &FRENCH,
        "es" => &SPANISH,
        "it" => &ITALIAN,
        "pt" => &PORTUGUESE,
        "pl" => &POLISH,
        "sv" => &SWEDISH,
        "ru" => &RUSSIAN,
        "zh" => &CHINESE,
        "ar" => &ARABIC,
        _ => &UNKNOWN,
    }
}

/// How a wiki adds an archived version to a link that is in no template.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Plain {
    /// The archived version takes the place of the address.
    Instead,
    /// {{Webarchive|url=(archive)|date=(date)}} behind the link
    Webarchive,
    /// {{Wayback|url=(address)|date=(time stamp)}} behind the link
    Wayback,
    /// {{Webarchiv|url=(address)|wayback=(time stamp)|text=…}} in place of the link
    Webarchiv,
}
pub fn plain(host: &str) -> Plain {
    if !customs::is_wikipedia(host) || host.starts_with("test") {
        return Plain::Instead;
    }
    match customs::language(host) {
        "en" | "it" | "pt" | "ja" | "zh" | "ar" | "id" => Plain::Webarchive,
        "es" | "sv" | "ru" => Plain::Wayback,
        "de" => Plain::Webarchiv,
        _ => Plain::Instead,
    }
}

/// Whether a template cites a source on this wiki.
pub fn is_citation(language: &str, name: &str) -> bool {
    let n = name.to_lowercase();
    let own: &[&str] = match language {
        "nl" => return n.starts_with("citeer") || n.starts_with("cite "),
        "de" => &["internetquelle", "literatur"],
        "fr" => &["lien web", "article", "ouvrage", "chapitre"],
        _ => &[],
    };
    n.starts_with("cite ") || own.contains(&n.as_str()) || template(&n, |_| false).is_some()
}

/// Parameters with a date in the citation templates of a wiki, in lower case. Empty where English dates belong or nothing is certain.
pub fn date_parameters(language: &str) -> &'static [&'static str] {
    match language {
        "nl" => &["datum", "bezochtdatum", "archiefdatum"],
        "de" => &["datum", "abruf", "zugriff", "archiv-datum"],
        "fr" => &["consulté le"],
        "es" => &["fecha", "fechaacceso", "fechaarchivo"],
        "it" => &["data", "accesso", "dataarchivio"],
        "pt" => &["data", "acessodata", "arquivodata"],
        "pl" => &["data", "data dostępu", "zarchiwizowano"],
        "sv" => &["datum", "hämtdatum", "arkivdatum"],
        // Russian articles use the English names.
        "ru" => &["date"],
        _ => &[],
    }
}

/// The template for a web page with its parameters, in the form of TemplateData. For when a wiki does not document them.
pub fn web(language: &str) -> Option<(&'static str, serde_json::Value)> {
    let english = ["title", "url", "website", "date", "access-date", "language"];
    // Title, address, site, date, visit and language; then the author.
    let (name, p, author): (_, [&str; 6], &[&str]) = match language {
        "en" | "ja" | "zh" | "id" => ("Cite web", english, &["first", "last"]),
        "ru" => (
            "cite web",
            ["title", "url", "website", "date", "access-date", "lang"],
            &["first", "last"],
        ),
        "de" => (
            "Internetquelle",
            ["titel", "url", "werk", "datum", "abruf", "sprache"],
            &["autor"],
        ),
        "fr" => (
            "Lien web",
            ["titre", "url", "site", "date", "consulté le", "langue"],
            &["prénom1", "nom1"],
        ),
        "es" => (
            "Cita web",
            [
                "título",
                "url",
                "sitioweb",
                "fecha",
                "fechaacceso",
                "idioma",
            ],
            &["nombre", "apellidos"],
        ),
        "it" => (
            "Cita web",
            ["titolo", "url", "sito", "data", "accesso", "lingua"],
            &["autore"],
        ),
        "pt" => (
            "Citar web",
            ["título", "url", "website", "data", "acessodata", "língua"],
            &["primeiro", "ultimo"],
        ),
        "pl" => (
            "Cytuj",
            [
                "tytuł",
                "url",
                "opublikowany",
                "data",
                "data dostępu",
                "język",
            ],
            &["autor"],
        ),
        "sv" => (
            "Webbref",
            ["titel", "url", "verk", "datum", "hämtdatum", "språk"],
            &["förnamn", "efternamn"],
        ),
        "ar" => (
            "استشهاد بويب",
            ["عنوان", "مسار", "موقع", "تاريخ", "تاريخ الوصول", "لغة"],
            &["الأول", "الأخير"],
        ),
        _ => return None,
    };
    let who = match author {
        [one] => serde_json::json!([one]),
        both => serde_json::json!([both]),
    };
    let order: Vec<&str> = [p[1], p[0]]
        .into_iter()
        .chain(author.iter().copied())
        .chain(p[2..].iter().copied())
        .collect();
    let map = serde_json::json!({"title": p[0], "url": p[1], "websiteTitle": p[2], "publicationTitle": p[2], "date": p[3], "accessDate": p[4], "language": p[5], "author": who});
    Some((
        name,
        serde_json::json!({"paramOrder": order, "maps": {"citoid": map}}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_in_other_languages() {
        let none = |_: &[&str]| false;
        assert_eq!(template("Cita web", none), Some("cite web"));
        assert_eq!(
            template("Cytuj", |x| x.contains(&"isbn")),
            Some("cite book")
        );
        assert_eq!(template("Taxobox", none), None);
        assert_eq!(
            (parameter("издание", true), parameter("издание", false)),
            ("edition", "work")
        );
        assert_eq!(is_dead("urlmorta", "não"), Some(false));
        assert_eq!(is_dead("deadurl", "sí"), Some(true));
        assert_eq!(is_dead("url", "x"), None);
    }
}
