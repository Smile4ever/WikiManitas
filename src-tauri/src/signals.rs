//! How outdated sentences look in the languages of the big Wikipedias: signal words, phrases with a year,
//! abbreviations that do not end a sentence, and the edit summary for a new version.
//! Dutch keeps its own patterns in `scan.rs`. For a language that is not here, only your own signal words count.
use regex::Regex;
use std::sync::OnceLock;

/// What the search for outdated sentences must know about a wiki.
#[derive(Debug, Clone, Default)]
pub struct Local {
    pub host: String,
    /// Content language of the wiki.
    pub language: String,
    /// The signal words of the user for this wiki.
    pub words: Vec<String>,
    /// Beginnings of links to files and categories, such as "datei:".
    pub media: Vec<String>,
}

impl Local {
    /// The Dutch Wikipedia with these signal words.
    #[cfg(test)]
    pub fn dutch(words: &[&str]) -> Self {
        Self::of("nl.wikipedia.org", "nl", words)
    }
    #[cfg(test)]
    pub fn of(host: &str, language: &str, words: &[&str]) -> Self {
        let names = crate::customs::FILES
            .iter()
            .chain(&crate::customs::CATEGORIES);
        Self {
            host: host.into(),
            language: language.into(),
            words: words.iter().map(|w| w.to_string()).collect(),
            media: names.map(|n| format!("{n}:")).collect(),
        }
    }
    pub fn is_dutch(&self) -> bool {
        self.language == "nl"
    }
}

struct Language {
    code: &'static str,
    words: &'static [&'static str],
    /// An expectation, with the year as the first group. YEAR and GAP are filled in.
    future: &'static [&'static str],
    /// A situation with the year it was true in, such as "as of 2010".
    dated: &'static [&'static str],
    abbreviations: &'static [&'static str],
    /// Summary when the sentence no longer becomes outdated, and when it has new facts.
    summaries: [&'static str; 2],
}

/// Languages that write "18. Dezember": a full stop after one or two digits does not end a sentence.
const ORDINAL_STOP: &[&str] = &[
    "de", "da", "nb", "nn", "no", "fi", "pl", "cs", "sk", "hu", "hr", "sr", "sl", "bs", "et", "lv",
    "is", "tr",
];
const NO_SPACES: &[&str] = &["ja", "zh"];

/// Whether the language puts no spaces between words.
pub fn no_spaces(language: &str) -> bool {
    NO_SPACES.contains(&language)
}

const LANGUAGES: [Language; 13] = [
    Language {
        code: "en",
        words: &[
            "currently",
            "presently",
            "at present",
            "at the moment",
            "as of now",
            "recently",
            "nowadays",
            "until now",
            "in the near future",
            "at the time of writing",
        ],
        future: &[
            r"\b(?:is|are)\s+(?:expected|scheduled|planned|slated)\bGAPYEAR\b",
            r"\bset\s+to\s+(?:be|open|start|begin|close|move|become|take|return|release)\bGAPYEAR\b",
            r"\bwill\s+(?:also\s+|not\s+)?(?:be|have|open|start|begin|take|become|close|move|return|run|host|replace|release|remain|continue)\bGAPYEAR\b",
        ],
        dated: &[r"\bas\s+(?:of|at)\s+(?:[\w,]+\s+){0,3}YEAR\b"],
        abbreviations: &[
            "mr", "mrs", "ms", "dr", "prof", "st", "jr", "sr", "vs", "etc", "inc", "ltd", "co",
            "corp", "no", "nos", "vol", "ca", "approx", "est", "gen", "col", "lt", "sgt", "capt",
            "rev", "hon", "gov", "sen", "rep", "jan", "feb", "mar", "apr", "jun", "jul", "aug",
            "sep", "sept", "oct", "nov", "dec", "mt", "ft", "ave", "dept", "univ", "ed", "eds",
            "pp", "cf",
        ],
        summaries: [
            "Reworded a statement that becomes outdated",
            "Updated outdated information",
        ],
    },
    Language {
        code: "de",
        words: &[
            "derzeit",
            "momentan",
            "zurzeit",
            "gegenwärtig",
            "aktuell",
            "heutzutage",
            "kürzlich",
            "neuerdings",
            "demnächst",
            "in naher Zukunft",
            "bis heute",
            "bis dato",
            "seit kurzem",
            "vor kurzem",
        ],
        future: &[
            r"\b(?:soll|sollen)\bGAPYEAR\b[^.\n]{0,60}?\bwerden\b",
            r"\bvoraussichtlich\bGAPYEAR\b",
            r"\b(?:ist|sind)\s+(?:für|ab)\bGAPYEAR\b[^.\n]{0,40}?\b(?:geplant|vorgesehen)\b",
        ],
        // With a capital: "stand 1990" is also a verb.
        dated: &[r"\b(?-i:Stand):?\s+(?:[\w.]+\s+){0,2}YEAR\b"],
        abbreviations: &[
            "bzw", "ca", "dr", "prof", "st", "nr", "mio", "mrd", "evtl", "ggf", "inkl", "jh",
            "jhd", "usw", "vgl", "bspw", "sog", "geb", "gest", "verh", "hrsg", "abs", "bd", "str",
            "tel", "ing", "dipl", "max", "min", "jan", "feb", "mär", "apr", "jun", "jul", "aug",
            "sep", "sept", "okt", "nov", "dez", "hl", "frhr", "chr", "kath", "ev", "etc",
        ],
        summaries: [
            "Veraltende Formulierung zeitlich eingeordnet",
            "Veraltete Angaben aktualisiert",
        ],
    },
    Language {
        code: "fr",
        words: &[
            "actuellement",
            "en ce moment",
            "à l'heure actuelle",
            "récemment",
            "prochainement",
            "de nos jours",
            "à ce jour",
            "jusqu'à présent",
            "dans un avenir proche",
            "depuis peu",
            "pour l'instant",
        ],
        future: &[
            r"\b(?:devrait|devraient)\bGAPYEAR\b",
            r"\b(?:est|sont)\s+(?:prévue?s?|attendue?s?|programmée?s?|planifiée?s?)\bGAPYEAR\b",
        ],
        dated: &[r"\b(?:chiffres|données)\s+de\s+(?:\w+\s+)?YEAR\b"],
        abbreviations: &[
            "mm", "dr", "pr", "st", "ste", "av", "env", "etc", "vol", "éd", "pp", "cf", "jr", "ap",
            "apr", "janv", "févr", "avr", "juil", "sept", "oct", "nov", "déc", "bd", "al", "ch",
            "hab",
        ],
        summaries: [
            "Formulation périssable située dans le temps",
            "Mise à jour d'informations obsolètes",
        ],
    },
    Language {
        code: "es",
        words: &[
            "actualmente",
            "en la actualidad",
            "hoy en día",
            "recientemente",
            "próximamente",
            "en este momento",
            "hasta la fecha",
            "en un futuro próximo",
            "en un futuro cercano",
            "por el momento",
            "últimamente",
        ],
        future: &[
            r"\b(?:se\s+(?:espera|prevé)\s+que|está\s+previst[oa]|están\s+previst[oa]s|tiene\s+previsto|está\s+programad[oa]|están\s+programad[oa]s)\bGAPYEAR\b",
        ],
        dated: &[
            r"\b(?:datos|cifras)\s+de\s+(?:\w+\s+(?:de\s+)?)?YEAR\b",
            r"\ba\s+fecha\s+de\s+(?:\w+\s+){0,3}YEAR\b",
        ],
        abbreviations: &[
            "sr", "sra", "srta", "dr", "dra", "prof", "st", "sta", "sto", "av", "avda", "etc",
            "ej", "núm", "vol", "aprox", "ed", "pág", "págs", "cap", "gral", "tte", "cnel", "ing",
            "lic", "arq", "ee", "uu", "fco",
        ],
        summaries: [
            "Situada en el tiempo una frase que queda desactualizada",
            "Actualizada información obsoleta",
        ],
    },
    Language {
        code: "it",
        words: &[
            "attualmente",
            "recentemente",
            "di recente",
            "oggigiorno",
            "al giorno d'oggi",
            "ad oggi",
            "prossimamente",
            "nel prossimo futuro",
            "in questo momento",
            "per il momento",
        ],
        future: &[
            r"\b(?:è|sono)\s+(?:previst[oaie]|programmat[oaie]|attes[oaie])\bGAPYEAR\b",
            r"\b(?:dovrebbe|dovrebbero)\bGAPYEAR\b",
        ],
        dated: &[
            r"\bdati\s+(?:del|al)\s+(?:\w+\s+){0,2}YEAR\b",
            r"\baggiornat[oaie]\s+al\s+(?:\w+\s+){0,2}YEAR\b",
        ],
        abbreviations: &[
            "sig", "dott", "prof", "ing", "avv", "on", "etc", "ecc", "ss", "st", "art", "vol",
            "pag", "ca", "cfr", "nr", "circa", "sec", "mons", "arch", "sen", "gen", "col",
        ],
        summaries: [
            "Collocata nel tempo una frase destinata a invecchiare",
            "Aggiornate informazioni obsolete",
        ],
    },
    Language {
        code: "pt",
        words: &[
            "atualmente",
            "actualmente",
            "neste momento",
            "recentemente",
            "hoje em dia",
            "até o momento",
            "até ao momento",
            "em breve",
            "num futuro próximo",
            "em um futuro próximo",
            "por enquanto",
            "nos dias atuais",
            "ultimamente",
        ],
        future: &[
            r"\b(?:está\s+previst[oa]|estão\s+previst[oa]s|prevê-se|deverá|deverão|espera-se\s+que|está\s+programad[oa])\bGAPYEAR\b",
        ],
        dated: &[r"\b(?:dados|números)\s+de\s+(?:\w+\s+(?:de\s+)?)?YEAR\b"],
        abbreviations: &[
            "sr", "sra", "dr", "dra", "prof", "profa", "st", "sta", "sto", "av", "etc", "ex",
            "núm", "vol", "pág", "ed", "aprox", "cap", "gen", "eng",
        ],
        summaries: [
            "Situada no tempo uma frase que fica desatualizada",
            "Atualizada informação obsoleta",
        ],
    },
    Language {
        code: "pl",
        words: &[
            "obecnie",
            "aktualnie",
            "w chwili obecnej",
            "w tej chwili",
            "niedawno",
            "ostatnio",
            "w najbliższym czasie",
            "w najbliższej przyszłości",
            "w niedalekiej przyszłości",
            "do tej pory",
            "jak dotąd",
            "w dzisiejszych czasach",
        ],
        future: &[
            r"\b(?:ma|mają)\s+(?:zostać|być|powstać)\bGAPYEAR\b",
            r"\b(?:planowan[yae]\s+(?:jest|są)|(?:jest|są)\s+planowan[yae]|planuje\s+się)\bGAPYEAR\b",
        ],
        dated: &[r"\bstan\s+na\s+(?:[\w.]+\s+){0,3}YEAR\b"],
        abbreviations: &[
            "dr", "prof", "mgr", "inż", "ul", "al", "św", "tzw", "np", "itd", "itp", "ok", "nr",
            "tys", "mln", "mld", "wg", "ks", "gen", "płk", "kpt", "por", "red", "im", "godz",
            "ang", "łac", "niem", "fr", "hab", "pl", "ros", "max", "min", "zob", "str", "tj",
            "tzn", "bp", "abp", "kard", "śp",
        ],
        summaries: [
            "Umiejscowiono w czasie dezaktualizujące się zdanie",
            "Zaktualizowano nieaktualne informacje",
        ],
    },
    Language {
        code: "sv",
        words: &[
            "för närvarande",
            "nyligen",
            "i nuläget",
            "i dagsläget",
            "numera",
            "just nu",
            "inom kort",
            "hittills",
            "inom en snar framtid",
            "nuförtiden",
            "på senare tid",
        ],
        future: &[
            r"\b(?:beräknas|väntas|förväntas|planeras)\bGAPYEAR\b",
            r"\b(?:ska|skall)\s+(?:öppna|öppnas|byggas|invigas|starta|börja|släppas)\bGAPYEAR\b",
        ],
        dated: &[r"\bper\s+(?:den\s+)?\d{1,2}\s+\w+\s+YEAR\b"],
        abbreviations: &[
            "dr", "prof", "st", "ca", "nr", "kl", "resp", "etc", "osv", "mm", "jan", "feb", "apr",
            "aug", "sept", "okt", "nov", "dec", "milj", "mdr", "inkl", "exkl", "tel", "max", "min",
        ],
        summaries: [
            "Tidsbestämde formulering som blir inaktuell",
            "Uppdaterade inaktuell information",
        ],
    },
    Language {
        code: "ru",
        words: &[
            "в настоящее время",
            "в настоящий момент",
            "в данный момент",
            "на данный момент",
            "недавно",
            "в последнее время",
            "сейчас",
            "на сегодняшний день",
            "в ближайшее время",
            "в ближайшем будущем",
            "до сих пор",
        ],
        future: &[r"\b(?:планируется|планируются|ожидается|ожидаются)\bGAPYEAR\b"],
        dated: &[
            r"\bпо\s+состоянию\s+на\s+(?:[\w.]+\s+){0,3}YEAR\b",
            r"\bпо\s+данным\s+(?:на|за)\s+(?:[\w.]+\s+){0,2}YEAR\b",
        ],
        abbreviations: &[
            "гг",
            "вв",
            "им",
            "ул",
            "тыс",
            "млн",
            "млрд",
            "др",
            "пр",
            "руб",
            "см",
            "стр",
            "проф",
            "акад",
            "ген",
            "чел",
            "св",
            "род",
            "ум",
            "сокр",
            "англ",
            "нем",
            "фр",
            "лат",
            "итал",
            "исп",
            "янв",
            "февр",
            "апр",
            "авг",
            "сент",
            "окт",
            "нояб",
            "дек",
            "обл",
            "пос",
            "дер",
            "пл",
            "просп",
            "пер",
            "корп",
            "зав",
            "доц",
            "канд",
            "напр",
            "ред",
            "изд",
        ],
        summaries: [
            "Уточнено время в устаревающей формулировке",
            "Обновлены устаревшие сведения",
        ],
    },
    Language {
        code: "ja",
        words: &[
            "現在は",
            "現在も",
            "現在では",
            "現時点",
            "今のところ",
            "最近",
            "近年",
            "近日中",
            "近い将来",
            "昨今",
            "目下",
            "今日では",
        ],
        future: &[r"YEAR年[^。\n]{0,60}?(?:予定|見込み|見通し)(?:である|です|だ。|とな|とされ|。)"],
        dated: &[r"YEAR年(?:\d{1,2}月)?(?:\d{1,2}日)?(?:時点|現在)"],
        abbreviations: &[],
        summaries: [
            "古くなる表現を時点が分かる記述に変更",
            "古くなった情報を更新",
        ],
    },
    Language {
        code: "zh",
        words: &[
            "目前",
            "最近",
            "近期",
            "近日",
            "近来",
            "近來",
            "不久的将来",
            "不久的將來",
            "即将",
            "即將",
            "迄今",
            "当前",
            "當前",
            "现阶段",
            "現階段",
        ],
        future: &[
            r"(?:预计|預計|预期|預期|计划于|計劃於|计划在|計劃在|将于|將於|将在|將在)[^。\n]{0,30}?YEAR年",
        ],
        dated: &[r"(?:截至|截止)(?:到|于|於)?\s*YEAR年"],
        abbreviations: &[],
        summaries: ["为会过时的表述注明时间", "更新过时信息"],
    },
    Language {
        code: "ar",
        words: &[
            "حاليا",
            "حالياً",
            "حاليًا",
            "في الوقت الحالي",
            "في الوقت الراهن",
            "في الوقت الحاضر",
            "مؤخرا",
            "مؤخراً",
            "مؤخرًا",
            "حتى الآن",
            "في المستقبل القريب",
            "في الآونة الأخيرة",
            "في هذه الأيام",
        ],
        future: &[r"\bو?من\s+(?:المتوقع|المقرر|المنتظر|المخطط)\bGAPYEAR\b"],
        dated: &[r"\b(?:إحصائيات|إحصاءات|تقديرات|بيانات)\s+(?:عام|سنة)\s+YEAR\b"],
        abbreviations: &[],
        summaries: ["تحديد زمن عبارة قابلة للتقادم", "تحديث معلومات قديمة"],
    },
    Language {
        code: "id",
        words: &[
            "saat ini",
            "sekarang",
            "baru-baru ini",
            "belakangan ini",
            "akhir-akhir ini",
            "dewasa ini",
            "dalam waktu dekat",
            "hingga kini",
            "kini",
        ],
        future: &[r"\b(?:akan|direncanakan|dijadwalkan)\bGAPYEAR\b"],
        dated: &[
            r"\bper\s+(?:\d{1,2}\s+)?(?:\w+\s+)?YEAR\b",
            r"\bdata\s+(?:tahun\s+)?YEAR\b",
        ],
        abbreviations: &[
            "dr", "drs", "prof", "ir", "st", "jl", "no", "tgl", "tn", "ny", "kab", "kec", "kel",
            "prov", "dll", "dsb", "dst", "hj", "jend", "kol", "letkol", "brigjen", "mayjen",
            "letjen", "etc",
        ],
        summaries: [
            "Memperjelas waktu pada kalimat yang akan usang",
            "Memperbarui informasi yang usang",
        ],
    },
];

fn find(code: &str) -> Option<&'static Language> {
    LANGUAGES.iter().find(|l| l.code == code)
}

/// The signal words a wiki starts with. Empty if the app does not know the language.
pub fn words(language: &str) -> Vec<String> {
    let list = if language == "nl" {
        crate::scan::FALLBACK_WORDS
    } else {
        find(language).map_or(&[][..], |l| l.words)
    };
    list.iter().map(|w| w.to_string()).collect()
}

/// Edit summary for a sentence that no longer becomes outdated (`dated`), or that got new facts.
pub fn summary(language: &str, dated: bool) -> &'static str {
    if language == "nl" {
        return if dated {
            "Verouderde formulering tijdvast gemaakt"
        } else {
            "Verouderde informatie bijgewerkt"
        };
    }
    find(language).unwrap_or(&LANGUAGES[0]).summaries[usize::from(!dated)]
}

/// An abbreviation, in lower case and without its last full stop.
pub fn is_abbreviation(language: &str, word: &str) -> bool {
    let ordinal = ORDINAL_STOP.contains(&language)
        && (1..=2).contains(&word.len())
        && word.bytes().all(|b| b.is_ascii_digit());
    ordinal
        || find(language)
            .unwrap_or(&LANGUAGES[0])
            .abbreviations
            .contains(&word)
}

/// The patterns of a language, with the year as the first group.
pub struct Patterns {
    pub future: Vec<Regex>,
    pub dated: Vec<Regex>,
}

pub fn patterns(language: &str) -> Option<&'static Patterns> {
    static READY: [OnceLock<Patterns>; LANGUAGES.len()] =
        [const { OnceLock::new() }; LANGUAGES.len()];
    let k = LANGUAGES.iter().position(|l| l.code == language)?;
    Some(READY[k].get_or_init(|| {
        let all = |list: &[&str]| {
            list.iter()
                .map(|p| {
                    // "18. Dezember" is no end of a sentence.
                    let p = p
                        .replace("GAP", r"(?:[^.\n]|\b\d{1,2}\.){0,90}?")
                        .replace(r"?YEAR", r"?\b((?:19|20)\d\d)")
                        .replace("YEAR", r"((?:19|20)\d\d)");
                    let p = if no_spaces(language) {
                        p.replace(r"\b", "")
                    } else {
                        p
                    };
                    Regex::new(&format!("(?i){p}")).expect("valid regex")
                })
                .collect()
        };
        Patterns {
            future: all(LANGUAGES[k].future),
            dated: all(LANGUAGES[k].dated),
        }
    }))
}

/// "It was expected" says nothing about now. Only Arabic puts that before the words of a pattern.
pub fn in_the_past(language: &str, before: &str) -> bool {
    let word = before.split_whitespace().next_back().unwrap_or("");
    language == "ar" && ["كان", "وكان", "كانت", "وكانت"].contains(&word)
}

/// The pattern for the signal words of a wiki.
pub fn word_pattern(local: &Local) -> Option<String> {
    let alt: Vec<String> = local
        .words
        .iter()
        .map(|w| w.trim())
        .filter(|w| !w.is_empty())
        .map(regex::escape)
        .collect();
    if alt.is_empty() {
        return None;
    }
    let alt = alt.join("|");
    Some(match local.language.as_str() {
        "nl" => format!(r"(?i)\b(?:{alt})\b"),
        l if no_spaces(l) => format!("(?i)(?:{alt})"),
        // "and" is written against the word.
        "ar" => format!(r"(?i)\b[وف]?(?:{alt})\b"),
        _ => format!(r"(?i)\b(?:{})\b", alt.replace('\'', "['’]")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::find;

    fn found(language: &str, text: &str) -> Vec<(String, i64)> {
        let host = format!("{language}.wikipedia.org");
        let mut local = Local::of(&host, language, &[]);
        local.words = words(language);
        find(text, &local, 2026)
            .into_iter()
            .map(|f| {
                assert!(text.contains(&f.sentence));
                (f.sentence, f.score)
            })
            .collect()
    }

    #[test]
    fn every_language_has_working_patterns() {
        for l in &LANGUAGES {
            let p = patterns(l.code).unwrap();
            assert!(!p.future.is_empty() && !p.dated.is_empty(), "{}", l.code);
            assert!(!l.words.is_empty() && l.summaries.iter().all(|s| !s.is_empty()));
            for w in l.abbreviations {
                assert_eq!(*w, w.to_lowercase(), "{}", l.code);
            }
        }
        assert!(patterns("fi").is_none() && words("fi").is_empty());
        assert_eq!(words("nl").len(), 11);
        assert_eq!(summary("fi", false), "Updated outdated information");
    }

    #[test]
    fn signals_in_every_language() {
        #[rustfmt::skip]
        let cases = [
            ("en", "First one here. The club currently has 300 members. Another one.", "The club currently has 300 members.", 50),
            ("en", "The new line is expected to open in 2009 near the station.", "The new line is expected to open in 2009 near the station.", 90),
            ("en", "As of January 2010, the town had 300 inhabitants.", "As of January 2010, the town had 300 inhabitants.", 75),
            ("de", "Am 18. Dezember begann es. Die Strecke soll am 3. Mai 2009 eröffnet werden. Ende.", "Die Strecke soll am 3. Mai 2009 eröffnet werden.", 90),
            ("de", "Der Verein hat 300 Mitglieder (Stand: 31. Dezember 2010).", "Der Verein hat 300 Mitglieder (Stand: 31. Dezember 2010).", 75),
            ("fr", "Le club compte à l’heure actuelle trois cents membres.", "Le club compte à l’heure actuelle trois cents membres.", 50),
            ("fr", "La ligne devrait ouvrir en 2009 près de la gare.", "La ligne devrait ouvrir en 2009 près de la gare.", 90),
            ("es", "Fue fundado allí. ¿Quién es? El club cuenta actualmente con 300 socios.", "El club cuenta actualmente con 300 socios.", 50),
            ("es", "Se espera que la línea abra en 2009 cerca de allí.", "Se espera que la línea abra en 2009 cerca de allí.", 90),
            ("it", "La linea dovrebbe aprire nel 2009 vicino alla stazione.", "La linea dovrebbe aprire nel 2009 vicino alla stazione.", 90),
            ("pt", "A linha deverá abrir em 2009 perto da estação.", "A linha deverá abrir em 2009 perto da estação.", 90),
            ("pl", "Klub liczy 300 członków (stan na 31 grudnia 2010).", "Klub liczy 300 członków (stan na 31 grudnia 2010).", 75),
            ("pl", "Linia ma zostać otwarta w 2009 roku obok dworca.", "Linia ma zostać otwarta w 2009 roku obok dworca.", 90),
            ("sv", "Klubben har för närvarande trehundra medlemmar.", "Klubben har för närvarande trehundra medlemmar.", 50),
            ("ru", "Открытие линии планируется в 2009 году рядом со станцией.", "Открытие линии планируется в 2009 году рядом со станцией.", 90),
            ("ja", "開業は古い。新しい路線は2009年に開業する予定である。次の文。", "新しい路線は2009年に開業する予定である。", 90),
            ("ja", "人口は300人である(2010年4月1日現在)。", "人口は300人である(2010年4月1日現在)。", 75),
            ("ja", "学校は廃校となり、現在は閉鎖されている。", "学校は廃校となり、現在は閉鎖されている。", 50),
            ("zh", "这是第一句。该线路预计于2009年开通运营。第三句。", "该线路预计于2009年开通运营。", 90),
            ("zh", "俱樂部目前有三百名會員。這是另一句話。", "俱樂部目前有三百名會員。", 50),
            ("ar", "هذه جملة أولى. يضم النادي حالياً ثلاثمائة عضو. هذه جملة أخرى.", "يضم النادي حالياً ثلاثمائة عضو.", 50),
            ("ar", "ومن المتوقع أن يفتتح الخط في عام 2009 قرب المحطة.", "ومن المتوقع أن يفتتح الخط في عام 2009 قرب المحطة.", 90),
            ("id", "Jalur ini akan dibuka pada tahun 2009 di dekat stasiun.", "Jalur ini akan dibuka pada tahun 2009 di dekat stasiun.", 90),
        ];
        for (language, text, sentence, score) in cases {
            assert_eq!(found(language, text), [(sentence.into(), score)], "{text}");
        }
    }

    #[test]
    fn what_is_not_outdated() {
        for (language, text) in [
            (
                "en",
                "The line is expected to open in 2031 near the station.",
            ),
            ("en", "In his will of 1955 he left everything to the town."),
            (
                "de",
                "Das Haus stand 1990 noch vor dem alten Bahnhof der Stadt.",
            ),
            (
                "de",
                "Er soll 1890 in dieser Stadt gestorben sein, sagt man.",
            ),
            (
                "de",
                "[[Datei:X.jpg|mini|Das Gebäude, das derzeit in [[Gent]] steht.]]",
            ),
            ("ja", "路線は2009年に開業する予定だったが、中止された。"),
            ("ja", "彼は「現在は幸せである」と語ったことで知られている。"),
            (
                "ar",
                "وكان من المتوقع أن يفتتح الخط في عام 2009 قرب المحطة.",
            ),
            // Dutch words say nothing on another wiki, and the other way round.
            (
                "en",
                "Het bedrijf telt momenteel veertig werknemers in totaal.",
            ),
            (
                "nl",
                "The club currently has 300 members in this very town.",
            ),
            (
                "fi",
                "The club currently has 300 members in this very town.",
            ),
        ] {
            assert_eq!(found(language, text), [], "{text}");
        }
    }

    #[test]
    fn abbreviations_per_language() {
        let one = |l: &str, t: &str| assert_eq!(found(l, t), [(t.to_string(), 50)], "{t}");
        one("en", "The company is currently led by Mr. Smith of Texas.");
        one(
            "de",
            "Das Dorf hat derzeit ca. 300 Einwohner, z. B. Bauern.",
        );
        one(
            "fr",
            "Il vit actuellement av. Foch avec Mme Durand à Paris.",
        );
        one("ru", "Сейчас здесь живёт 300 тыс. Человек немного меньше.");
    }
}
