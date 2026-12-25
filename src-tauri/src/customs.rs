//! What differs between the language versions: names of magic words, and which corrections suit which wiki.
//! The names come from the messages files of MediaWiki.

/// Every name of DEFAULTSORT on the wikis with the most articles, for use in a pattern that ignores case.
pub const SORT_NAMES: &str = "DEFAULTSORT(?:KEY)?|DEFAULTCATEGORYSORT|STANDAARDSORTERING|SORTIERUNG|CLEF?DETRI|ORDENAR|CLAVEDEORDENPREDETERMINADO|ORDENDECATEGOR[IÍ]APREDETERMINAD[OA]|ORDENA[CÇ][AÃ]OPADR[AÃ]O|ORDEMPADR[AÃ]O|SORTUJ|DOMYŚLNIESORTUJ|STANDARDSORTERING|СОРТИРОВКА_ПО_УМОЛЧАНИЮ|КЛЮЧ_СОРТИРОВКИ|URUTANBAKU|UBUR|默认排序|默認排序|预设排序|預設排序|デフォルトソート";

/// The language in the name of a wiki. Without a name it is the Dutch Wikipedia; the test wikis are in English.
pub fn language(host: &str) -> &str {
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
        // Counted in 50 articles per wiki. In French, Polish, Russian and Japanese the footnote comes first; in German the place has a meaning.
        "refs_after" => ["en", "nl", "es", "pt", "sv", "ar", "id"].contains(&l),
        // French, Spanish and Italian write years with a hyphen, Russian with a long dash.
        "dashes" => [
            "en", "nl", "de", "sv", "da", "no", "nn", "fi", "pl", "cs", "sk", "hu", "ar",
        ]
        .contains(&l),
        _ => true,
    }
}

/// Stub templates belong below the categories, in 16 of 17 counted articles in English and 17 of 19 in Indonesian. Elsewhere above them.
pub fn stubs_below(host: &str) -> bool {
    ["en", "id"].contains(&language(host))
}
/// On the Italian Wikipedia templates such as {{Bio}} add most categories.
pub fn categories_by_template(host: &str) -> bool {
    language(host) == "it"
}
/// With slashes or hyphens, 03-04-2020 can be two days. Only where both ways of writing are used.
pub fn dates_can_be_vague(host: &str) -> bool {
    ["en", "nl"].contains(&language(host))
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

/// Namespace names on the wikis with the most articles, in lower case.
pub const FILES: [&str; 27] = [
    "bestand",
    "file",
    "afbeelding",
    "image",
    "datei",
    "bild",
    "fichier",
    "archivo",
    "imagen",
    "immagine",
    "ficheiro",
    "arquivo",
    "imagem",
    "plik",
    "grafika",
    "fil",
    "файл",
    "изображение",
    "berkas",
    "gambar",
    "文件",
    "檔案",
    "ファイル",
    "画像",
    "ملف",
    "চিত্র",
    "चित्र",
];
pub const CATEGORIES: [&str; 16] = [
    "categorie",
    "category",
    "kategorie",
    "catégorie",
    "categoría",
    "categoria",
    "kategoria",
    "kategori",
    "категория",
    "категорія",
    "分类",
    "分類",
    "カテゴリ",
    "تصنيف",
    "বিষয়শ্রেণী",
    "श्रेणी",
];
const USERS: &[&str] = &[
    "gebruiker",
    "gebruikster",
    "user",
    "overleg gebruiker",
    "overleg gebruikster",
    "user talk",
    "benutzer",
    "benutzerin",
    "benutzer diskussion",
    "benutzerin diskussion",
    "utilisateur",
    "utilisatrice",
    "discussion utilisateur",
    "discussion utilisatrice",
    "usuario",
    "usuaria",
    "usuario discusión",
    "usuaria discusión",
    "utente",
    "discussioni utente",
    "usuário",
    "usuário(a)",
    "wikipedysta",
    "wikipedystka",
    "användare",
    "участник",
    "участница",
    "pengguna",
    "用户",
    "利用者",
];
const TEMPLATES: &[&str] = &[
    "sjabloon",
    "template",
    "vorlage",
    "modèle",
    "plantilla",
    "predefinição",
    "szablon",
    "mall",
    "шаблон",
    "templat",
    "模板",
    "テンプレート",
];

fn space(title: &str) -> String {
    let before = title.split_once(':').map_or("", |x| x.0);
    before.trim().replace('_', " ").to_lowercase()
}
pub fn is_category(title: &str) -> bool {
    CATEGORIES.contains(&space(title).as_str())
}
/// A file or a category, on any wiki.
pub fn is_media(title: &str) -> bool {
    let s = space(title);
    FILES.contains(&s.as_str()) || CATEGORIES.contains(&s.as_str())
}
pub fn is_user(title: &str) -> bool {
    USERS.contains(&space(title).as_str())
}
/// A talk page. The names on the largest wikis; English works everywhere.
pub fn is_talk(title: &str) -> bool {
    const TALK: [&str; 15] = [
        "talk",
        "overleg",
        "disku",
        "discu",
        "dyskusja",
        "обсужд",
        "обговор",
        "ノート",
        "トーク",
        "会話",
        "讨论",
        "討論",
        "نقاش",
        "bicara",
        "pembicaraan",
    ];
    let s = space(title);
    TALK.iter().any(|x| s.contains(x))
}
pub fn is_template(title: &str) -> bool {
    TEMPLATES.contains(&space(title).as_str())
}
/// Templates that mark a dead link.
pub const DEAD_LINK: [&str; 15] = [
    "dode link",
    "dead link",
    "verbroken link",
    "deadlink",
    "toter link",
    "lien brisé",
    "lien mort",
    "enlace roto",
    "ligação inativa",
    "недоступная ссылка",
    "martwy link",
    "collegamento interrotto",
    "リンク切れ",
    "失效連結",
    "وصلة مكسورة",
];
/// Templates that show the list of footnotes.
pub const FOOTNOTE_LIST: [&str; 13] = [
    "references",
    "reflist",
    "appendix",
    "referenties",
    "références",
    "références nombreuses",
    "references-small",
    "listaref",
    "referências",
    "przypisy",
    "примечания",
    "مراجع",
    "脚注リスト",
];
/// Whoever links to a title with this behind it wants the disambiguation page itself.
pub fn is_deliberate(title: &str) -> bool {
    let t = title.to_lowercase();
    [
        "(doorverwijspagina)",
        "(disambiguation)",
        "(begriffsklärung)",
        "(homonymie)",
        "(desambiguación)",
        "(disambigua)",
        "(desambiguação)",
        "(ujednoznacznienie)",
        "(olika betydelser)",
        "(значения)",
        "(disambiguasi)",
        "(消歧义)",
        "(消歧義)",
        "(曖昧さ回避)",
    ]
    .iter()
    .any(|x| t.contains(x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_in_other_languages() {
        assert!(is_media("Datei:X.jpg") && is_media("catégorie : X") && !is_media("Alien: X"));
        assert!(is_user("Benutzer_Diskussion:X") && !is_user("Benutzer"));
        assert!(is_template("Modèle:X") && !is_template("Fichier:X"));
        assert!(is_deliberate("Mercure (homonymie)") && !is_deliberate("Mercure (planète)"));
    }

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
