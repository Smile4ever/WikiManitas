//! What differs between the language versions: names of magic words, and which corrections suit which wiki.
//! The names come from the messages files of MediaWiki.

/// Every name of DEFAULTSORT on the wikis with the most articles, for use in a pattern that ignores case.
pub const SORT_NAMES: &str = "DEFAULTSORT(?:KEY)?|DEFAULTCATEGORYSORT|STANDAARDSORTERING|SORTIERUNG|CLEF?DETRI|ORDENAR|CLAVEDEORDENPREDETERMINADO|ORDENDECATEGOR[IÍ]APREDETERMINAD[OA]|ORDENA[CÇ][AÃ]OPADR[AÃ]O|ORDEMPADR[AÃ]O|SORTUJ|DOMYŚLNIESORTUJ|STANDARDSORTERING|СОРТИРОВКА_ПО_УМОЛЧАНИЮ|КЛЮЧ_СОРТИРОВКИ|URUTANBAKU|UBUR|默认排序|默認排序|预设排序|預設排序|デフォルトソート";

/// The language in the name of a wiki. Without a name it is the Dutch Wikipedia; the test wikis are in English.
fn language(host: &str) -> &str {
    match host.split('.').next().unwrap_or("") {
        "" => "nl",
        "test" | "test2" | "simple" => "en",
        x => x,
    }
}

/// Whether a correction fits the habits of a wiki. Unknown habits count as a no.
pub fn suits(fix: &str, host: &str) -> bool {
    let l = language(host);
    match fix {
        // In French, Spanish and Italian the footnote comes first; in German the place has a meaning.
        "refs_after" => ["en", "nl"].contains(&l),
        // French, Spanish and Italian write years with a hyphen, Russian with a long dash.
        "dashes" => [
            "en", "nl", "de", "sv", "da", "no", "nn", "fi", "pl", "cs", "sk", "hu",
        ]
        .contains(&l),
        _ => true,
    }
}

/// Whether the wiki makes this letter, right behind ]], part of the link. Only what is certain.
pub fn in_trail(host: &str, c: char) -> bool {
    let more = match language(host) {
        "zh" | "zh-yue" | "yue" | "zh-classical" | "wuu" | "gan" => return false,
        "nl" => "äöüïëéèà",
        "de" => "äöüß",
        "fr" => "àâçéèêîôûäëïöüùÇÉÂÊÎÔÛÄËÏÖÜÀÈÙ",
        "es" => "áéíóúñ",
        "it" => "àéèíîìóòúù",
        "sv" => "åäöéÅÄÖÉ",
        "pl" => "ęóąśłżźćńĘÓĄŚŁŻŹĆŃ",
        "ru" => "абвгдеёжзийклмнопрстуфхцчшщъыьэюя",
        _ => "",
    };
    c.is_ascii_lowercase() || more.contains(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn habits_per_wiki() {
        for (fix, host, yes) in [
            ("refs_after", "en.wikipedia.org", true),
            ("refs_after", "", true),
            ("refs_after", "fr.wikipedia.org", false),
            ("refs_after", "de.wikipedia.org", false),
            ("dashes", "de.wikipedia.org", true),
            ("dashes", "fr.wikipedia.org", false),
            ("br", "fr.wikipedia.org", true),
        ] {
            assert_eq!(suits(fix, host), yes, "{fix} {host}");
        }
        for (host, c, yes) in [
            ("en.wikipedia.org", 'é', false),
            ("de.wikipedia.org", 'ß', true),
            ("fr.wikipedia.org", 'ç', true),
            ("zh.wikipedia.org", 's', false),
        ] {
            assert_eq!(in_trail(host, c), yes, "{host} {c}");
        }
    }
}
