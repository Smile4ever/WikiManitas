//! What differs between the language versions: names of magic words, and which corrections suit which wiki.
//! The names come from the messages files of MediaWiki.
use crate::habits;

/// Every name of DEFAULTSORT on the wikis with the most articles, for use in a pattern that ignores case.
pub const SORT_NAMES: &str = "DEFAULTSORT(?:KEY)?|DEFAULTCATEGORYSORT|STANDAARDSORTERING|SORTIERUNG|CLEF?DETRI|ORDENAR|CLAVEDEORDENPREDETERMINADO|ORDENDECATEGOR[IÍ]APREDETERMINAD[OA]|ORDENA[CÇ][AÃ]OPADR[AÃ]O|ORDEMPADR[AÃ]O|SORTUJ|DOMYŚLNIESORTUJ|STANDARDSORTERING|СОРТИРОВКА_ПО_УМОЛЧАНИЮ|КЛЮЧ_СОРТИРОВКИ|СТАНДАРТНЕ_СОРТУВАННЯ|КЛЮЧ_СОРТУВАННЯ|ORDENA|CLAUDETRIADA|KLÍČŘAZENÍ|URUTANBAKU|UBUR|默认排序|默認排序|预设排序|預設排序|デフォルトソート|СОРТКАТ|ΠΡΟΚΑΘΟΡΙΣΜΕΝΗΤΑΞΙΝΟΜΗΣΗ|ΚΛΕΙΔΙΠΡΟΚΑΘΟΡΙΣΜΕΝΗΣΤΑΞΙΝΟΜΗΣΗΣ|ΠΡΟΚΑΘΟΡΙΣΜΕΝΗΤΑΞΙΝΟΜΗΣΗΚΑΤΗΓΟΡΙΑΣ|ΠΡΟΚΤΑΞ|ترتیب|ترتیب‌پیش‌فرض|ترتیب_پیش_فرض|AAKKOSTUS|OLETUSAAKKOSTUS|מיון רגיל|RENDEZÉS|KULCS|기본정렬|SORTERINGSNYKEL|SORTERINGSNØKKEL|SORTAREIMPLICITA|CHEIESORTAREIMPLICITA|CATEGORIESORTAREIMPLICITA|VARSAYILANSIRALA|VARSAYILANSIRALAMAANAHTARI|VARSAYILANKATEGORİSIRALA|XẾP_MẶC_ĐỊNH|XẾPMẶCĐỊNH";

/// The language in the name of a wiki. Without a name it is the Dutch Wikipedia; the test wikis are in English.
pub fn language(host: &str) -> &str {
    match host.split('.').next().unwrap_or("") {
        "" => "nl",
        "test" | "test2" | "simple" => "en",
        x => x,
    }
}

/// Whether it is a Wikipedia. Other projects have other templates, also in the same language.
pub fn is_wikipedia(host: &str) -> bool {
    host.is_empty() || host.ends_with(".wikipedia.org")
}

/// Whether the habits of the Wikipedia in this language are in this file. Those of other wikis are learned: see `habits`.
pub fn is_known(host: &str) -> bool {
    [
        "nl", "en", "de", "fr", "es", "it", "pt", "pl", "sv", "ru", "ja", "zh", "ar", "id",
    ]
    .contains(&language(host))
}

/// Whether a correction fits the habits of a wiki. Unknown habits count as a no.
pub fn suits(fix: &str, host: &str) -> bool {
    let l = language(host);
    if let Some(yes) = habits::of(host).and_then(|h| h.suits(fix)) {
        return yes;
    }
    match fix {
        "wiki_address" => is_wikipedia(host),
        "dates" => crate::wikidate::written(l).is_some(),
        "citationdates" => is_wikipedia(host) && !crate::sources::date_parameters(l).is_empty(),
        "duplicate_word" => !doubles(l).is_empty(),
        "ref_list" => footnotes(host).is_some(),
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

/// Words that are never right twice in a row, not even with a name or a clause behind them.
/// German has none: "ein im im Jahr 1900 gebauten Haus" is right. In French "à la une une photo" is.
pub fn doubles(language: &str) -> &'static [&'static str] {
    match language {
        "nl" => &["de", "een", "en"],
        "en" => &["the", "an", "and"],
        "fr" => &["les", "et", "dans"],
        "es" => &["el", "los", "las", "en"],
        "it" => &["il", "un", "nel"],
        "pt" => &["os", "em"],
        "pl" => &["się", "oraz"],
        "sv" => &["och"],
        "ru" => &["на", "для", "или"],
        "id" => &["dan", "yang", "dari"],
        _ => &[],
    }
}

/// Where a wiki has its list of footnotes.
pub struct Footnotes {
    /// Empty if the template makes its own heading.
    pub heading: &'static str,
    pub list: &'static str,
    /// Headings, in lower case, of the chapters that come after it.
    pub before: &'static [&'static str],
}
/// The Dutch list has no heading and always comes at the end. None if the habits are not known.
pub fn footnotes(host: &str) -> Option<Footnotes> {
    if let Some(h) = habits::of(host) {
        return h.footnotes();
    }
    if !is_wikipedia(host) {
        return None;
    }
    let (heading, list, before): (_, _, &[&str]) = match language(host) {
        "nl" => ("", "{{Appendix}}", &[]),
        "en" => (
            "References",
            "{{Reflist}}",
            &["further reading", "external links", "external link"],
        ),
        "de" => ("Einzelnachweise", "<references />", &[]),
        "fr" => (
            "Notes et références",
            "{{Références}}",
            &[
                "annexes",
                "voir aussi",
                "bibliographie",
                "liens externes",
                "lien externe",
            ],
        ),
        "es" => (
            "Referencias",
            "{{listaref}}",
            &["bibliografía", "enlaces externos", "enlace externo"],
        ),
        "it" => (
            "Note",
            "<references/>",
            &[
                "bibliografia",
                "voci correlate",
                "altri progetti",
                "collegamenti esterni",
            ],
        ),
        "pt" => (
            "",
            "{{Referências}}",
            &["bibliografia", "ligações externas"],
        ),
        "pl" => (
            "Przypisy",
            "{{Przypisy}}",
            &["bibliografia", "linki zewnętrzne"],
        ),
        "sv" => ("Referenser", "<references/>", &["externa länkar"]),
        "ru" => ("Примечания", "{{примечания}}", &["литература", "ссылки"]),
        "ja" => (
            "脚注",
            "{{Reflist}}",
            &["参考文献", "関連項目", "外部リンク"],
        ),
        "zh" => (
            "参考资料",
            "{{Reflist}}",
            &["外部链接", "外部連結", "延伸阅读", "延伸閱讀"],
        ),
        "ar" => ("مراجع", "{{مراجع}}", &["وصلات خارجية"]),
        "id" => ("Referensi", "{{Reflist}}", &["pranala luar"]),
        _ => return None,
    };
    Some(Footnotes {
        heading,
        list,
        before,
    })
}
/// The name of DEFAULTSORT that articles of this wiki use.
pub fn sort_name(host: &str) -> &'static str {
    if let Some(h) = habits::of(host) {
        return h.sort();
    }
    match language(host) {
        "de" => "SORTIERUNG",
        "es" => "ORDENAR",
        "pl" => "SORTUJ",
        "sv" => "STANDARDSORTERING",
        _ => "DEFAULTSORT",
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
    if let Some(h) = habits::of(host) {
        return h.in_trail(c);
    }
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
    let s = space(title);
    CATEGORIES.contains(&s.as_str()) || habits::is_category(&s)
}
/// A file or a category, on any wiki.
pub fn is_media(title: &str) -> bool {
    let s = space(title);
    FILES.contains(&s.as_str()) || habits::is_file(&s) || is_category(title)
}
pub fn is_user(title: &str) -> bool {
    let s = space(title);
    USERS.contains(&s.as_str()) || habits::is_user(&s)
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
    let s = space(title);
    TEMPLATES.contains(&s.as_str()) || habits::is_template(&s)
}
/// Templates that mark a dead link.
pub const DEAD_LINK: [&str; 17] = [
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
    "död länk",
    "pranala mati",
];
/// Templates that show an archived version of the link in front of them.
pub const ARCHIVED_LINK: [&str; 7] = [
    "webarchive",
    "wayback",
    "webarchiv",
    "lien archive",
    "deprecated archive",
    "архивировано",
    "أرشيف الويب",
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

    /// On the Dutch Wikipedia nothing is left out.
    #[test]
    fn every_fix_suits_dutch() {
        for f in crate::rules::fixes::FIXES {
            assert!(
                suits(f.id, "") && suits(f.id, "nl.wikipedia.org"),
                "{}",
                f.id
            );
        }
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
            ("dates", "de.wikipedia.org", true),
            ("dates", "ja.wikipedia.org", false),
            ("citationdates", "en.wikipedia.org", false),
            ("duplicate_word", "de.wikipedia.org", false),
            ("duplicate_word", "en.wikipedia.org", true),
            ("ref_list", "fi.wikipedia.org", false),
            ("ref_list", "nl.wiktionary.org", false),
            ("wiki_address", "commons.wikimedia.org", false),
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
