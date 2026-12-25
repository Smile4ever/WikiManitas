//! What the assessment of an article must know about a wiki: names of maintenance templates, of sections without
//! running text and of infoboxes. What the app is not sure of is left out, so that it never gives a wrong point.
use crate::signals::{self, Local};

/// Dutch has its own, longer known list, in which capitals count.
const MAINTENANCE: &[&str] = &[
    "Bron?",
    "Feit",
    "Bronvermelding gewenst",
    "Wiu",
    "Wiu2",
    "Twijfel",
    "NPOV",
    "POV",
    "Verouderd",
    "Wikify",
    "Meer bronnen",
    "Citation needed",
];
const ASIDE: &[&str] = &[
    "extern",
    "bron",
    "zie ook",
    "literatuur",
    "referentie",
    "noten",
    "voetnoten",
    "trivia",
    "galerij",
    "afbeelding",
];

struct Names {
    language: &'static str,
    /// Templates with which readers and editors ask for improvement, in lower case.
    maintenance: &'static [&'static str],
    /// Beginnings of headings, in lower case.
    aside: &'static [&'static str],
    /// What the name of every infobox contains, in lower case. Empty where many infoboxes have a name of their own.
    infobox: &'static [&'static str],
}

const NAMES: [Names; 13] = [
    Names {
        language: "en",
        maintenance: &[
            "citation needed",
            "cn",
            "fact",
            "unreferenced",
            "unsourced",
            "more citations needed",
            "refimprove",
            "one source",
            "no footnotes",
            "more footnotes needed",
            "blp sources",
            "blp unreferenced",
            "unreliable sources",
            "better source needed",
            "original research",
            "pov",
            "npov",
            "update",
            "out of date",
            "cleanup",
            "cleanup rewrite",
            "copy edit",
            "copyedit",
            "tone",
            "advert",
            "undue weight",
            "dubious",
            "clarify",
            "when",
            "who",
            "multiple issues",
            "primary sources",
            "disputed",
            "expand section",
            "lead too short",
            "very long",
        ],
        aside: &[
            "external link",
            "reference",
            "see also",
            "note",
            "footnote",
            "further reading",
            "bibliography",
            "source",
            "citation",
            "works cited",
            "literature",
            "gallery",
            "trivia",
            "explanatory note",
        ],
        infobox: &[
            "infobox",
            "taxobox",
            "speciesbox",
            "chembox",
            "drugbox",
            "geobox",
            "starbox",
        ],
    },
    Names {
        language: "de",
        maintenance: &[
            "belege fehlen",
            "belege",
            "überarbeiten",
            "veraltet",
            "lückenhaft",
            "neutralität",
            "unverständlich",
            "allgemeinverständlichkeit",
            "widerspruch",
        ],
        aside: &[
            "weblink",
            "einzelnachweis",
            "literatur",
            "siehe auch",
            "quelle",
            "anmerkung",
            "fußnote",
            "nachweis",
            "beleg",
            "galerie",
            "bilder",
            "trivia",
        ],
        infobox: &["infobox", "taxobox", "paläobox"],
    },
    Names {
        language: "fr",
        maintenance: &[
            "référence nécessaire",
            "refnec",
            "référence souhaitée",
            "refsou",
            "à sourcer",
            "section à sourcer",
            "sources secondaires",
            "à wikifier",
            "à recycler",
            "non neutre",
            "désaccord de neutralité",
            "promotionnel",
            "quand",
            "qui",
            "pas clair",
            "à vérifier",
            "mettre à jour",
            "à mettre à jour",
            "travail inédit",
        ],
        aside: &[
            "note",
            "référence",
            "voir aussi",
            "lien externe",
            "liens externes",
            "bibliographie",
            "annexe",
            "article connexe",
            "articles connexes",
            "source",
            "galerie",
            "anecdote",
        ],
        infobox: &["infobox", "saison de", "taxobox"],
    },
    Names {
        language: "es",
        maintenance: &[
            "cita requerida",
            "referencias",
            "referencias adicionales",
            "desactualizado",
            "wikificar",
            "no neutralidad",
            "problemas artículo",
            "promocional",
            "mal traducido",
            "copyedit",
            "fuente primaria",
            "publirreportaje",
        ],
        aside: &[
            "referencia",
            "enlace",
            "véase también",
            "vease también",
            "nota",
            "bibliografía",
            "fuente",
            "galería",
            "curiosidades",
        ],
        infobox: &["ficha", "infobox", "taxobox"],
    },
    Names {
        language: "it",
        maintenance: &[
            "f",
            "p",
            "nn",
            "w",
            "c",
            "e",
            "citazione necessaria",
            "senza fonte",
            "aggiornare",
            "organizzare",
            "recentismo",
            "chiarire",
            "correggere",
        ],
        aside: &[
            "note",
            "collegamenti esterni",
            "voci correlate",
            "altri progetti",
            "bibliografia",
            "galleria",
            "fonti",
            "curiosità",
        ],
        infobox: &[],
    },
    Names {
        language: "pt",
        maintenance: &[
            "carece de fontes",
            "sem fontes",
            "mais fontes",
            "mais notas",
            "sem notas",
            "parcial",
            "desatualizado",
            "wikificação",
            "wikificar",
            "reciclagem",
            "revisão",
            "fontes primárias",
            "pesquisa inédita",
            "publicidade",
            "contextualizar",
            "citação necessária",
        ],
        aside: &[
            "referência",
            "ligações externas",
            "ligação externa",
            "links externos",
            "ver também",
            "veja também",
            "nota",
            "bibliografia",
            "galeria",
            "fonte",
            "leitura",
            "curiosidades",
        ],
        infobox: &[
            "info/",
            "infobox",
            "infocaixa",
            "speciesbox",
            "taxobox",
            "taxocaixa",
        ],
    },
    Names {
        language: "pl",
        maintenance: &["dopracować", "fakt", "pov", "kto", "kiedy"],
        aside: &[
            "przypis",
            "bibliografia",
            "linki zewnętrzne",
            "zobacz też",
            "uwagi",
            "galeria",
            "literatura",
            "źródł",
        ],
        infobox: &["infobox"],
    },
    Names {
        language: "sv",
        maintenance: &[
            "källor",
            "källa behövs",
            "städa",
            "wikifiera",
            "uppdatera",
            "pov",
            "fotnoter",
            "vem",
            "när",
            "språkvård",
        ],
        aside: &[
            "referens",
            "extern",
            "se även",
            "käll",
            "not",
            "litteratur",
            "fotnot",
            "galleri",
            "bildgalleri",
            "vidare läsning",
            "bibliografi",
            "kommentar",
        ],
        infobox: &["infobox", "fakta", "taxobox", "geobox"],
    },
    Names {
        language: "ru",
        maintenance: &[
            "нет источников",
            "нет аи",
            "нет сносок",
            "источник?",
            "стиль",
            "переработать",
            "нейтральность",
            "нтз",
            "устарело",
            "обновить",
            "проверить",
            "значимость",
            "викифицировать",
            "дополнить раздел",
            "уточнить",
            "кто",
            "когда",
            "где",
            "rq",
            "плохой перевод",
            "реклама",
            "орисс",
            "спорно",
        ],
        aside: &[
            "примечани",
            "ссылки",
            "литература",
            "см. также",
            "смотри также",
            "источник",
            "галерея",
            "комментарии",
            "библиография",
        ],
        infobox: &[],
    },
    Names {
        language: "ja",
        maintenance: &[
            "出典の明記",
            "要出典",
            "要出典範囲",
            "出典無効",
            "独自研究",
            "複数の問題",
            "一次資料",
            "参照方法",
            "脚注の不足",
            "正確性",
            "観点",
            "更新",
            "要検証",
            "いつ",
            "誰",
            "誰2",
            "特筆性",
            "宣伝",
            "存命人物の出典明記",
            "要説明",
            "雑多な内容の箇条書き",
        ],
        aside: &[
            "脚注",
            "出典",
            "関連項目",
            "外部リンク",
            "参考文献",
            "参考資料",
            "注釈",
            "注記",
            "注",
            "参照",
            "ギャラリー",
            "関連書籍",
            "関連文献",
            "画像",
        ],
        infobox: &[],
    },
    Names {
        language: "zh",
        maintenance: &[
            "unreferenced",
            "refimprove",
            "來源請求",
            "来源请求",
            "fact",
            "cn",
            "citation needed",
            "npov",
            "pov",
            "update",
            "更新",
            "cleanup",
            "original research",
            "原創研究",
            "原创研究",
            "blpsources",
            "blp sources",
            "blpunsourced",
            "wikify",
            "notability",
            "advert",
            "tone",
            "multiple issues",
            "多個問題",
            "多个问题",
            "no footnotes",
            "expand",
        ],
        aside: &[
            "参考",
            "參考",
            "外部",
            "参见",
            "參見",
            "参看",
            "參看",
            "注释",
            "註釋",
            "注釋",
            "註解",
            "注解",
            "延伸",
            "相关条目",
            "相關條目",
            "脚注",
            "腳註",
            "資料來源",
            "资料来源",
            "來源",
            "来源",
            "圖片",
            "图片",
            "圖集",
            "图集",
        ],
        infobox: &[],
    },
    Names {
        language: "ar",
        maintenance: &[
            "لا مصدر",
            "بحاجة لمصدر",
            "بحاجة لمصادر أكثر",
            "قسم فارغ",
            "وثق المصدر",
        ],
        aside: &[
            "مراجع",
            "المراجع",
            "وصلات خارجية",
            "روابط خارجية",
            "انظر أيض",
            "طالع أيض",
            "مصادر",
            "المصادر",
            "هوامش",
            "الهوامش",
            "ملاحظات",
            "معرض صور",
        ],
        infobox: &["معلومات", "بطاقة", "ص.م", "infobox"],
    },
    Names {
        language: "id",
        maintenance: &[
            "citation needed",
            "butuh rujukan",
            "fact",
            "refimprove",
            "unreferenced",
            "noref",
            "rapikan",
            "cleanup",
            "wikify",
            "wikifikasi",
            "copyedit",
            "update",
            "pov",
            "npov",
        ],
        aside: &[
            "referensi",
            "pranala luar",
            "lihat pula",
            "lihat juga",
            "catatan",
            "daftar pustaka",
            "bacaan",
            "galeri",
            "sumber",
            "rujukan",
        ],
        infobox: &[
            "infobox",
            "kotak info",
            "kotakinfo",
            "drugbox",
            "desa",
            "kelurahan",
            "kecamatan",
            "taxobox",
            "chembox",
            "speciesbox",
            "geobox",
        ],
    },
];

pub struct Checklist<'a> {
    local: &'a Local,
    names: Option<&'static Names>,
}

impl<'a> Checklist<'a> {
    pub fn new(local: &'a Local) -> Self {
        Self {
            local,
            names: NAMES.iter().find(|n| n.language == local.language),
        }
    }
    /// On Wikidata, Commons or a dictionary a page needs no introduction, footnotes or infobox.
    pub fn encyclopedia(&self) -> bool {
        self.local.host.ends_with(".wikipedia.org") || !self.local.host.ends_with(".org")
    }
    pub fn is_dutch(&self) -> bool {
        self.local.is_dutch()
    }
    /// A length in characters. Chinese and Japanese say as much with two fifths of the characters.
    pub fn length(&self, characters: usize) -> usize {
        if signals::no_spaces(&self.local.language) {
            characters * 2 / 5
        } else {
            characters
        }
    }
    /// A template with which other editors asked for improvement.
    pub fn asks(&self, template: &str) -> bool {
        if self.is_dutch() {
            return MAINTENANCE.contains(&template);
        }
        let name = template.to_lowercase();
        self.names
            .is_some_and(|n| n.maintenance.contains(&name.as_str()))
    }
    /// A section without running text that needs a source.
    pub fn aside(&self, heading: &str) -> bool {
        let h = heading.to_lowercase();
        let begins = |list: &[&str]| list.iter().any(|x| h.starts_with(x));
        match self.names {
            _ if self.is_dutch() => begins(ASIDE),
            Some(n) => begins(n.aside),
            // Better a point too few than a wrong one.
            None => begins(ASIDE) || NAMES.iter().any(|n| begins(n.aside)),
        }
    }
    /// Whether the text has a footnote, also one that a template makes.
    pub fn has_footnote(&self, text: &str) -> bool {
        let l = text.to_lowercase();
        let has = |list: &[&str]| list.iter().any(|x| l.contains(x));
        has(&["<ref", "{{sfn", "{{r|", "{{refn"])
            || !self.is_dutch()
                && has(&[
                    "{{efn",
                    "{{harv",
                    "{{odn",
                    "{{#tag:ref",
                    "{{снп",
                    "{{sfm",
                    "{{r |",
                    "{{ref",
                ])
    }
    /// Whether an infobox is missing. Unknown counts as a no.
    pub fn lacks_infobox(&self, templates: &[String]) -> bool {
        if self.is_dutch() {
            return !templates.iter().any(|t| {
                let n = t.to_lowercase();
                n.contains("infobox") || n.starts_with("taxobox")
            });
        }
        let Some(n) = self.names.filter(|n| !n.infobox.is_empty()) else {
            return false;
        };
        // The German Wikipedia wants no infobox about a person in general.
        let person = self.local.language == "de" && templates.iter().any(|t| t == "Personendaten");
        !person
            && !templates
                .iter()
                .any(|t| n.infobox.iter().any(|x| t.to_lowercase().contains(x)))
    }
    /// A template that writes the first sentence itself, with the subject in bold.
    pub fn writes_introduction(&self, templates: &[String]) -> bool {
        self.local.language == "it" && templates.iter().any(|t| t == "Bio")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_per_wiki() {
        for n in &NAMES {
            for x in n.maintenance.iter().chain(n.aside).chain(n.infobox) {
                assert_eq!(*x, x.to_lowercase(), "{}", n.language);
            }
        }
        let on = |l: &str| Local::of(&format!("{l}.wikipedia.org"), l, &[]);
        let (de, it, fi, nl) = (on("de"), on("it"), on("fi"), on("nl"));
        let (de, it, fi, nl) = (
            Checklist::new(&de),
            Checklist::new(&it),
            Checklist::new(&fi),
            Checklist::new(&nl),
        );
        assert!(de.asks("Belege fehlen") && !de.asks("Wiu") && nl.asks("Wiu") && !fi.asks("Wiu"));
        assert!(de.aside("Einzelnachweise") && !nl.aside("Einzelnachweise"));
        assert!(!de.aside("Geschichte") && fi.aside("Referenser"));
        let t = |x: &str| vec![x.to_string()];
        assert!(de.lacks_infobox(&t("Coordinate")) && !de.lacks_infobox(&t("Infobox Fluss")));
        assert!(!de.lacks_infobox(&t("Personendaten")));
        // Where the app cannot know it, it says nothing.
        assert!(!it.lacks_infobox(&[]) && !fi.lacks_infobox(&[]) && nl.lacks_infobox(&[]));
        assert!(it.writes_introduction(&t("Bio")) && !de.writes_introduction(&t("Bio")));
        let commons = Local::of("commons.wikimedia.org", "en", &[]);
        assert!(!Checklist::new(&commons).encyclopedia() && nl.encyclopedia());
    }
}
