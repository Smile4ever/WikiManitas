//! The wiki that a new article or a translation is for: its words, its names and how it writes sources.
use super::cites::Style;
use crate::{customs, habits};
use crate::{
    db::{Db, Settings, WikiChoice},
    state::AppState,
    wiki::Wiki,
    Res,
};
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::Mutex;

/// What the app itself writes in an article or a summary, in one language.
pub struct Words {
    pub code: &'static str,
    /// Name of the namespaces.
    pub file: &'static str,
    pub category: &'static str,
    pub user: &'static str,
    pub sort: &'static str,
    /// What shows the footnotes, and the heading above it. Without a heading the template makes one itself, or it is not known.
    pub list: &'static str,
    pub notes: &'static str,
    /// Sections that come after the footnotes.
    pub after: &'static [&'static str],
    /// Between the subject and what it is: '''X''' is
    pub is: &'static str,
    pub outline: &'static [&'static str],
    /// Summaries. {page} is the link to the source, {rev} its version.
    pub new: &'static str,
    pub part: &'static str,
    pub whole: &'static str,
    pub thousands: &'static str,
    pub decimal: &'static str,
    pub and: &'static str,
    pub or: &'static str,
    pub circa: &'static str,
    pub number: &'static str,
    pub none: &'static str,
    pub archive: &'static str,
}

const NBSP: &str = "\u{a0}";
/// Works on every wiki: MediaWiki itself knows the English names.
const ENGLISH: Words = Words {
    code: "en",
    file: "File",
    category: "Category",
    user: "User",
    sort: "DEFAULTSORT",
    list: "{{Reflist}}",
    notes: "References",
    after: &["Further reading", "External links"],
    is: " is ",
    outline: &["History", "Characteristics"],
    new: "new article",
    part: "partly translated from {page}, revision {rev}; see its history for attribution",
    whole: "Translated from {page}, revision {rev}; see its history for attribution",
    thousands: ",",
    decimal: ".",
    and: " and ",
    or: " or ",
    circa: "c.",
    number: "no.",
    none: "–",
    archive: "archive",
};
/// For a language that is not in the list: no heading in the wrong language.
const OTHER: Words = Words {
    code: "",
    list: "<references />",
    notes: "",
    after: &[],
    is: " ",
    outline: &[],
    ..ENGLISH
};
const WORDS: [Words; 14] = [
    ENGLISH,
    Words {
        code: "nl",
        file: "Bestand",
        category: "Categorie",
        user: "Gebruiker",
        sort: "DEFAULTSORT",
        list: "{{References}}",
        notes: "",
        after: &[],
        is: " is ",
        outline: &["Geschiedenis", "Kenmerken"],
        new: "nieuw artikel",
        part: "deels vertaald vanaf {page}",
        whole: "Vertaald vanaf {page}, versie {rev}",
        thousands: ".",
        decimal: ",",
        and: " en ",
        or: " of ",
        circa: "ca.",
        number: "nr.",
        none: "n.v.t.",
        archive: "archief",
    },
    Words {
        code: "de",
        file: "Datei",
        category: "Kategorie",
        user: "Benutzer",
        sort: "SORTIERUNG",
        list: "<references />",
        notes: "Einzelnachweise",
        after: &[],
        is: " ist ",
        outline: &["Geschichte", "Merkmale"],
        new: "neuer Artikel",
        part: "teilweise übersetzt aus {page}, Version {rev}",
        whole: "Übersetzt aus {page}, Version {rev}",
        thousands: ".",
        decimal: ",",
        and: " und ",
        or: " oder ",
        circa: "ca.",
        number: "Nr.",
        archive: "Archiv",
        ..ENGLISH
    },
    Words {
        code: "fr",
        file: "Fichier",
        category: "Catégorie",
        user: "Utilisateur",
        list: "{{Références}}",
        notes: "Notes et références",
        after: &["Voir aussi", "Annexes", "Bibliographie", "Liens externes"],
        is: " est ",
        outline: &["Histoire", "Caractéristiques"],
        new: "nouvel article",
        part: "partiellement traduit de {page}, version {rev}",
        whole: "Traduit de {page}, version {rev}",
        thousands: NBSP,
        decimal: ",",
        and: " et ",
        or: " ou ",
        circa: "vers",
        number: "n°",
        archive: "archive",
        ..ENGLISH
    },
    Words {
        code: "es",
        file: "Archivo",
        category: "Categoría",
        user: "Usuario",
        list: "{{listaref}}",
        notes: "Referencias",
        after: &["Bibliografía", "Enlaces externos"],
        is: " es ",
        outline: &["Historia", "Características"],
        new: "artículo nuevo",
        part: "traducido parcialmente de {page}, versión {rev}",
        whole: "Traducido de {page}, versión {rev}",
        thousands: NBSP,
        decimal: ",",
        and: " y ",
        or: " o ",
        circa: "c.",
        number: "n.º",
        archive: "archivo",
        ..ENGLISH
    },
    Words {
        code: "it",
        file: "File",
        category: "Categoria",
        user: "Utente",
        list: "<references />",
        notes: "Note",
        after: &[
            "Bibliografia",
            "Voci correlate",
            "Altri progetti",
            "Collegamenti esterni",
        ],
        is: " è ",
        outline: &["Storia", "Caratteristiche"],
        new: "nuova voce",
        part: "parzialmente tradotto da {page}, versione {rev}",
        whole: "Tradotto da {page}, versione {rev}",
        thousands: ".",
        decimal: ",",
        and: " e ",
        or: " o ",
        circa: "ca.",
        number: "n.",
        archive: "archivio",
        ..ENGLISH
    },
    Words {
        code: "pt",
        file: "Ficheiro",
        category: "Categoria",
        user: "Usuário(a)",
        // This template makes the heading itself.
        list: "{{Referências}}",
        notes: "",
        after: &["Bibliografia", "Ligações externas"],
        is: " é ",
        outline: &["História", "Características"],
        new: "novo artigo",
        part: "parcialmente traduzido de {page}, versão {rev}",
        whole: "Traduzido de {page}, versão {rev}",
        thousands: ".",
        decimal: ",",
        and: " e ",
        or: " ou ",
        circa: "c.",
        number: "n.º",
        archive: "arquivo",
        ..ENGLISH
    },
    Words {
        code: "pl",
        file: "Plik",
        category: "Kategoria",
        user: "Wikipedysta",
        sort: "SORTUJ",
        list: "{{Przypisy}}",
        notes: "Przypisy",
        after: &["Bibliografia", "Linki zewnętrzne"],
        is: " – ",
        outline: &["Historia", "Charakterystyka"],
        new: "nowy artykuł",
        part: "częściowo przetłumaczone z {page}, wersja {rev}",
        whole: "Przetłumaczone z {page}, wersja {rev}",
        thousands: NBSP,
        decimal: ",",
        and: " i ",
        or: " lub ",
        circa: "ok.",
        number: "nr",
        archive: "archiwum",
        ..ENGLISH
    },
    Words {
        code: "sv",
        file: "Fil",
        category: "Kategori",
        user: "Användare",
        sort: "STANDARDSORTERING",
        list: "<references />",
        notes: "Källor",
        after: &["Externa länkar"],
        is: " är ",
        outline: &["Historia", "Beskrivning"],
        new: "ny artikel",
        part: "delvis översatt från {page}, version {rev}",
        whole: "Översatt från {page}, version {rev}",
        thousands: NBSP,
        decimal: ",",
        and: " och ",
        or: " eller ",
        circa: "ca",
        number: "nr",
        archive: "arkiv",
        ..ENGLISH
    },
    Words {
        code: "ru",
        file: "Файл",
        category: "Категория",
        user: "Участник",
        list: "{{примечания}}",
        notes: "Примечания",
        after: &["Литература", "Ссылки"],
        is: " — ",
        outline: &["История", "Описание"],
        new: "новая статья",
        part: "частичный перевод {page}, версия {rev}",
        whole: "Перевод {page}, версия {rev}",
        thousands: NBSP,
        decimal: ",",
        and: " и ",
        or: " или ",
        circa: "ок.",
        number: "№",
        archive: "архив",
        ..ENGLISH
    },
    Words {
        code: "ja",
        file: "ファイル",
        user: "利用者",
        notes: "脚注",
        after: &["参考文献", "関連項目", "外部リンク"],
        is: "は、",
        outline: &["概要", "歴史"],
        new: "新規作成",
        part: "{page}（oldid={rev}）の一部を翻訳",
        whole: "{page}（oldid={rev}）を翻訳",
        and: "と",
        or: "または",
        circa: "約",
        archive: "アーカイブ",
        ..ENGLISH
    },
    Words {
        code: "zh",
        notes: "参考资料",
        after: &["外部链接", "外部連結"],
        is: "是",
        outline: &["历史", "特点"],
        new: "新条目",
        part: "部分翻译自{page}，版本{rev}",
        whole: "翻译自{page}，版本{rev}",
        and: "和",
        or: "或",
        circa: "约",
        archive: "存档",
        ..ENGLISH
    },
    Words {
        code: "ar",
        file: "ملف",
        category: "تصنيف",
        user: "مستخدم",
        list: "{{مراجع}}",
        notes: "مراجع",
        after: &["وصلات خارجية", "روابط خارجية"],
        is: " هو ",
        outline: &["التاريخ", "الوصف"],
        new: "مقالة جديدة",
        part: "مترجمة جزئيًا من {page}، نسخة {rev}",
        whole: "مترجمة من {page}، نسخة {rev}",
        and: " و",
        or: " أو ",
        circa: "حوالي",
        number: "رقم",
        archive: "أرشيف",
        ..ENGLISH
    },
    Words {
        code: "id",
        file: "Berkas",
        category: "Kategori",
        user: "Pengguna",
        notes: "Referensi",
        after: &["Bacaan lanjutan", "Pranala luar"],
        is: " adalah ",
        outline: &["Sejarah", "Karakteristik"],
        new: "artikel baru",
        part: "sebagian diterjemahkan dari {page}, revisi {rev}",
        whole: "Diterjemahkan dari {page}, revisi {rev}",
        thousands: ".",
        decimal: ",",
        and: " dan ",
        or: " atau ",
        circa: "ca.",
        archive: "arsip",
        ..ENGLISH
    },
];

/// Summaries for a new article, a partial and a whole translation in more languages. The rest of what the app writes there is learned.
#[rustfmt::skip]
const SUMMARIES: [(&str, [&str; 3]); 36] = [
    ("uk", ["нова стаття", "частковий переклад {page}, версія {rev}", "Переклад {page}, версія {rev}"]),
    ("ca", ["article nou", "traduït parcialment de {page}, versió {rev}", "Traduït de {page}, versió {rev}"]),
    ("cs", ["nový článek", "částečně přeloženo z {page}, verze {rev}", "Přeloženo z {page}, verze {rev}"]),
    ("fi", ["uusi artikkeli", "osittain käännetty sivusta {page}, versio {rev}", "Käännetty sivusta {page}, versio {rev}"]),
    ("hu", ["új szócikk", "részben fordítás innen: {page}, változat: {rev}", "Fordítás innen: {page}, változat: {rev}"]),
    ("tr", ["yeni madde", "kısmen {page} sayfasından çevrildi, sürüm {rev}", "{page} sayfasından çevrildi, sürüm {rev}"]),
    ("ko", ["새 문서", "{page} {rev}판의 일부를 번역", "{page} {rev}판을 번역"]),
    ("fa", ["مقاله تازه", "ترجمه بخشی از {page}، نسخه {rev}", "ترجمه از {page}، نسخه {rev}"]),
    ("vi", ["bài mới", "dịch một phần từ {page}, phiên bản {rev}", "Dịch từ {page}, phiên bản {rev}"]),
    ("ro", ["articol nou", "tradus parțial din {page}, versiunea {rev}", "Tradus din {page}, versiunea {rev}"]),
    ("nb", ["ny artikkel", "delvis oversatt fra {page}, versjon {rev}", "Oversatt fra {page}, versjon {rev}"]),
    ("da", ["ny artikel", "delvist oversat fra {page}, version {rev}", "Oversat fra {page}, version {rev}"]),
    ("he", ["ערך חדש", "תרגום חלקי של {page}, גרסה {rev}", "תרגום של {page}, גרסה {rev}"]),
    ("el", ["νέο λήμμα", "μερική μετάφραση από {page}, έκδοση {rev}", "Μετάφραση από {page}, έκδοση {rev}"]),
    ("bg", ["нова статия", "частичен превод от {page}, версия {rev}", "Превод от {page}, версия {rev}"]),
    ("sk", ["nový článok", "čiastočne preložené z {page}, verzia {rev}", "Preložené z {page}, verzia {rev}"]),
    ("sr", ["нови чланак", "делимично преведено са {page}, верзија {rev}", "Преведено са {page}, верзија {rev}"]),
    ("hr", ["novi članak", "djelomično prevedeno s {page}, inačica {rev}", "Prevedeno s {page}, inačica {rev}"]),
    ("sl", ["nov članek", "delno prevedeno iz {page}, redakcija {rev}", "Prevedeno iz {page}, redakcija {rev}"]),
    ("lt", ["naujas straipsnis", "iš dalies išversta iš {page}, versija {rev}", "Išversta iš {page}, versija {rev}"]),
    ("lv", ["jauns raksts", "daļēji tulkots no {page}, versija {rev}", "Tulkots no {page}, versija {rev}"]),
    ("et", ["uus artikkel", "osaliselt tõlgitud leheküljelt {page}, versioon {rev}", "Tõlgitud leheküljelt {page}, versioon {rev}"]),
    ("gl", ["artigo novo", "traducido en parte de {page}, revisión {rev}", "Traducido de {page}, revisión {rev}"]),
    ("eu", ["artikulu berria", "zati bat hemendik itzulita: {page}, {rev} berrikuspena", "Hemendik itzulita: {page}, {rev} berrikuspena"]),
    ("eo", ["nova artikolo", "parte tradukita el {page}, versio {rev}", "Tradukita el {page}, versio {rev}"]),
    ("af", ["nuwe artikel", "gedeeltelik vertaal vanaf {page}, weergawe {rev}", "Vertaal vanaf {page}, weergawe {rev}"]),
    ("ms", ["rencana baharu", "sebahagiannya diterjemah daripada {page}, semakan {rev}", "Diterjemah daripada {page}, semakan {rev}"]),
    ("hi", ["नया लेख", "{page} से आंशिक अनुवाद, अवतरण {rev}", "{page} से अनुवाद, अवतरण {rev}"]),
    ("bn", ["নতুন নিবন্ধ", "{page} থেকে আংশিক অনূদিত, সংস্করণ {rev}", "{page} থেকে অনূদিত, সংস্করণ {rev}"]),
    ("th", ["บทความใหม่", "แปลบางส่วนจาก {page} รุ่น {rev}", "แปลจาก {page} รุ่น {rev}"]),
    ("be", ["новы артыкул", "частковы пераклад {page}, версія {rev}", "Пераклад {page}, версія {rev}"]),
    ("mk", ["нова статија", "делумно преведено од {page}, преработка {rev}", "Преведено од {page}, преработка {rev}"]),
    ("sq", ["artikull i ri", "përkthyer pjesërisht nga {page}, versioni {rev}", "Përkthyer nga {page}, versioni {rev}"]),
    ("az", ["yeni məqalə", "qismən {page} səhifəsindən tərcümə edilib, versiya {rev}", "{page} səhifəsindən tərcümə edilib, versiya {rev}"]),
    ("hy", ["նոր հոդված", "մասնակի թարգմանություն՝ {page}, տարբերակ {rev}", "Թարգմանություն՝ {page}, տարբերակ {rev}"]),
    ("ka", ["ახალი სტატია", "ნაწილობრივ ითარგმნა გვერდიდან {page}, ვერსია {rev}", "ითარგმნა გვერდიდან {page}, ვერსია {rev}"]),
];
/// Those three in this language, or one that its readers understand.
pub fn summaries(language: &str) -> [&'static str; 3] {
    let known = crate::rules::phrases::known(language);
    let more = SUMMARIES.iter().find(|s| s.0 == known).map(|s| s.1);
    more.unwrap_or_else(|| {
        let w = WORDS.iter().find(|w| w.code == known).unwrap_or(&ENGLISH);
        [w.new, w.part, w.whole]
    })
}
/// The words for a wiki that is not in `WORDS`, with what the app learned about it. Stays in memory, once per wiki.
fn learned(host: &str, language: &str) -> &'static Words {
    static MADE: Mutex<BTreeMap<String, &'static Words>> = Mutex::new(BTreeMap::new());
    let known = habits::of(host);
    let code = crate::wdlang::code(language);
    let key = format!("{host} {code} {}", known.map_or("", |k| k.learned()));
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(w) = made.get(&key) {
        return w;
    }
    let base = WORDS.iter().find(|w| w.code == code).unwrap_or(&OTHER);
    // Names of chapters and templates are those of this wiki, not of the Wikipedia in the language.
    let mut w = Words {
        // What only one Wikipedia does goes by this code. Without spaces between words, it still matters elsewhere.
        code: if ["ja", "zh"].contains(&base.code) {
            base.code
        } else {
            ""
        },
        file: ENGLISH.file,
        category: ENGLISH.category,
        user: ENGLISH.user,
        sort: ENGLISH.sort,
        list: OTHER.list,
        notes: "",
        after: &[],
        outline: &[],
        ..*base
    };
    [w.new, w.part, w.whole] = summaries(language);
    if let Some(k) = known {
        (w.file, w.category, w.user, w.sort) = (k.file(), k.category(), k.user(), k.sort());
        if k.signs().is_some() {
            (w.thousands, w.decimal) = k.numbers();
        }
        if let Some(f) = k.footnotes() {
            (w.list, w.notes) = (f.list, f.heading);
            w.after = k.chapters();
        }
    }
    let w: &'static Words = Box::leak(Box::new(w));
    made.insert(key, w);
    w
}

/// English names of languages, for the AI.
const NAMES: [(&str, &str); 44] = [
    ("nl", "Dutch"),
    ("en", "English"),
    ("de", "German"),
    ("fr", "French"),
    ("es", "Spanish"),
    ("it", "Italian"),
    ("pt", "Portuguese"),
    ("pl", "Polish"),
    ("sv", "Swedish"),
    ("ru", "Russian"),
    ("ja", "Japanese"),
    ("zh", "Chinese"),
    ("ar", "Arabic"),
    ("id", "Indonesian"),
    ("uk", "Ukrainian"),
    ("vi", "Vietnamese"),
    ("fa", "Persian"),
    ("ca", "Catalan"),
    ("tr", "Turkish"),
    ("cs", "Czech"),
    ("ko", "Korean"),
    ("fi", "Finnish"),
    ("hu", "Hungarian"),
    ("ro", "Romanian"),
    ("nb", "Norwegian (bokmål)"),
    ("no", "Norwegian (bokmål)"),
    ("nn", "Norwegian (nynorsk)"),
    ("da", "Danish"),
    ("he", "Hebrew"),
    ("sr", "Serbian"),
    ("hr", "Croatian"),
    ("bg", "Bulgarian"),
    ("sk", "Slovak"),
    ("sl", "Slovenian"),
    ("lt", "Lithuanian"),
    ("lv", "Latvian"),
    ("et", "Estonian"),
    ("el", "Greek"),
    ("hi", "Hindi"),
    ("bn", "Bengali"),
    ("ur", "Urdu"),
    ("eu", "Basque"),
    ("gl", "Galician"),
    ("af", "Afrikaans"),
];

pub struct Target {
    /// Code of the wiki in links between languages, such as "en" or "no".
    pub code: String,
    /// Name of the wiki on Wikidata, as in "enwiki" or "dewikivoyage".
    site: String,
    project: &'static str,
    /// Its server.
    pub host: String,
    /// Code of the language itself.
    pub language: String,
    /// The Dutch Wikipedia has {{Appendix}} and other habits of its own.
    pub dutch: bool,
    pub words: &'static Words,
    /// Every name of the namespace for categories that the wiki gave.
    categories: Vec<String>,
    pub style: Style,
}
impl Target {
    /// The Dutch Wikipedia.
    pub fn dutch() -> Self {
        Self::new("nl.wikipedia.org", "nl", None)
    }
    /// `other` is None for the Dutch Wikipedia itself.
    fn new(host: &str, language: &str, other: Option<&WikiChoice>) -> Self {
        let dutch = other.is_none();
        let own = customs::is_wikipedia(host) || dutch;
        let words = WORDS
            .iter()
            .find(|w| own && w.code == language && (dutch || w.code != "nl"))
            .unwrap_or_else(|| learned(host, language));
        // The templates of a Wiktionary can differ from those of the Wikipedia in that language.
        let known = host.ends_with(".wikipedia.org") && (dutch || language != "nl");
        Self {
            code: host.split('.').next().unwrap_or("").into(),
            site: site(host),
            host: host.into(),
            project: project(host).map_or("Wikipedia", |p| p.1),
            language: language.into(),
            dutch,
            words,
            categories: other.map(|o| o.cat.clone()).unwrap_or_default(),
            style: if known {
                Style::known(language).unwrap_or_default()
            } else {
                Style::default()
            },
        }
    }
    /// For tests: a Wikipedia by its language.
    #[cfg(test)]
    pub fn named(code: &str) -> Self {
        let choice = WikiChoice::default();
        Self::new(
            &format!("{code}.wikipedia.org"),
            code,
            (code != "nl").then_some(&choice),
        )
    }
    /// Whether the app knows the names of the namespaces of this Wikipedia.
    pub fn is_built_in(code: &str) -> bool {
        WORDS.iter().any(|w| w.code == code)
    }
    /// What is known without asking the wiki anything.
    pub fn of(db: &Db, settings: &Settings) -> Res<Self> {
        let host = settings.real_host();
        let mut t = Self::new(&host, settings.wikilanguage(), settings.other.as_ref());
        if t.style.is_empty() {
            if let Some(kept) = db.value(&key(&host))? {
                t.style = serde_json::from_str(&kept).unwrap_or_default();
            }
        }
        Ok(t)
    }
    /// The same, and asks a wiki that is not built in once which templates it has for sources.
    pub async fn learned(state: &AppState, settings: &Settings) -> Res<Self> {
        let mut t = Self::of(&state.db(), settings)?;
        if t.style.is_empty() {
            let wiki = Wiki::new(&settings.api_url, &settings.user)?;
            // Without an answer, sources get no template; that is right on every wiki.
            t.style = Style::learn(&wiki).await.unwrap_or_default();
            if !t.style.is_empty() {
                let text = serde_json::to_string(&t.style).map_err(crate::db::db_error)?;
                state.db().set_value(&key(&settings.real_host()), &text)?;
            }
        }
        Ok(t)
    }
    /// Name of the language in English, for the AI.
    pub fn name(&self) -> String {
        NAMES.iter().find(|x| x.0 == self.language).map_or_else(
            || format!("the language with code {}", self.language),
            |x| x.1.into(),
        )
    }
    /// Name of the project, such as Wikivoyage.
    pub fn project(&self) -> &'static str {
        self.project
    }
    pub fn site(&self) -> String {
        self.site.clone()
    }
    /// "Categorie:X" for a category without its namespace.
    pub fn category(&self, name: &str) -> String {
        format!("{}:{name}", self.words.category)
    }
    /// The name of a category without its namespace, from what somebody typed.
    pub fn bare_category(&self, typed: &str) -> Res<String> {
        let t = typed.trim().trim_matches(['[', ']', ':']).trim();
        let link = format!("[[{t}");
        let name = match self.category_link().find(&link) {
            Some(m) => &link[m.end()..],
            None => t,
        };
        let name = name.replace('_', " ").trim().to_string();
        if name.is_empty() || name.contains(['|', '[', ']', '{', '}', '<', '>', '#', '\n']) {
            return Err("Enter the name of one category.".into());
        }
        Ok(name)
    }
    /// The start of a link that puts a page in a category; group 1 is the name with the colon.
    pub fn category_link(&self) -> Regex {
        let names: Vec<String> = crate::customs::CATEGORIES
            .iter()
            .map(|x| x.to_string())
            .chain(self.categories.iter().map(|x| regex::escape(x)))
            .collect();
        let r = format!(r"(?i)\[\[\s*((?:{})\s*:)", names.join("|"));
        Regex::new(&r).expect("escaped names")
    }
    /// Link to the source article in a summary.
    fn filled(&self, text: &str, language: &str, source: &str, rev: i64) -> String {
        text.replace("{rev}", &rev.to_string())
            .replace("{page}", &format!("[[:{language}:{source}]]"))
    }
    /// One of the summaries: `n` is its place in `summaries`. What the user chose comes first.
    fn chosen(&self, n: usize) -> &'static str {
        let standard = [self.words.new, self.words.part, self.words.whole][n];
        crate::wording::own(&self.language, summaries("en")[n]).unwrap_or(standard)
    }
    /// Summary for a new article.
    pub fn new_summary(&self) -> &'static str {
        self.chosen(0)
    }
    /// Summary for an article that is a translation.
    pub fn whole(&self, language: &str, source: &str, rev: i64) -> String {
        self.filled(self.chosen(2), language, source, rev)
    }
    /// The same if it is only a part.
    pub fn part(&self, language: &str, source: &str, rev: i64) -> String {
        self.filled(self.chosen(1), language, source, rev)
    }
    /// The line that credits the authors in the article itself, where that is the custom. Elsewhere the summary does.
    pub fn credit(&self, language: &str, source: &str, rev: i64, day: &str) -> String {
        let source = source.replace('=', "{{=}}");
        match self.words.code {
            "nl" => format!("* {{{{Bronvermelding anderstalige Wikipedia|taal={language}|titel={source}|oldid={rev}|datum={day}}}}}"),
            "fr" => format!("{{{{Traduction/Référence|{language}|{source}|{rev}}}}}"),
            "pt" => format!("{{{{Tradução/ref|{language}|{source}|{rev}}}}}"),
            _ => String::new(),
        }
    }
    /// Template for the talk page, where that is the custom. `own` is the first version here.
    pub fn talk(&self, language: &str, source: &str, rev: i64, own: Option<i64>) -> String {
        if self.words.code != "en" {
            return String::new();
        }
        let own = own.map_or(String::new(), |r| format!("|insertversion={r}"));
        format!(
            "{{{{Translated page|{language}|{}|version={rev}{own}}}}}",
            source.replace('=', "{{=}}")
        )
    }
    /// Whether a sort key in one language is of use in this one: not if the letters differ.
    pub fn sorts_like(&self, language: &str) -> bool {
        self.dutch || letters(&self.language) == letters(language)
    }
}
/// Name of a wiki on Wikidata.
fn site(host: &str) -> String {
    let (code, project) = host.split_once('.').unwrap_or((host, ""));
    let project = project.trim_end_matches(".org");
    let project = if project == "wikipedia" {
        "wiki"
    } else {
        project
    };
    format!("{}{project}", code.replace('-', "_"))
}
/// The projects with a wiki per language, of which a page can be translated into another language.
const PROJECTS: [(&str, &str); 8] = [
    ("wikipedia", "Wikipedia"),
    ("wikivoyage", "Wikivoyage"),
    ("wikibooks", "Wikibooks"),
    ("wikinews", "Wikinews"),
    ("wikiquote", "Wikiquote"),
    ("wikisource", "Wikisource"),
    ("wikiversity", "Wikiversity"),
    ("wiktionary", "Wiktionary"),
];
/// The project of a wiki: its part of the address and its name. None if it has no versions in other languages.
pub fn project(host: &str) -> Option<(&'static str, &'static str)> {
    let name = host.strip_suffix(".org")?.split_once('.')?.1;
    PROJECTS.iter().find(|p| p.0 == name).copied()
}
fn key(host: &str) -> String {
    format!("cites {host}")
}
fn letters(language: &str) -> &str {
    match language {
        "ru" | "uk" | "be" | "be-tarask" | "bg" | "mk" | "sr" | "kk" | "ky" | "tt" | "ba"
        | "cv" | "ce" | "mn" | "tg" => "cyrillic",
        "ar" | "fa" | "ur" | "arz" | "ckb" | "ps" | "azb" | "sd" => "arabic",
        "zh" | "zh-yue" | "yue" | "wuu" | "gan" | "zh-classical" => "chinese",
        "ja" | "ko" | "he" | "el" | "hi" | "bn" | "ta" | "te" | "th" | "ka" | "hy" | "mr" => {
            language
        }
        _ => "latin",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_per_wiki() {
        let t = |c| Target::named(c);
        assert_eq!(
            t("de").whole("en", "X", 5),
            "Übersetzt aus [[:en:X]], Version 5"
        );
        assert_eq!(
            t("mt").part("en", "X", 5),
            "partly translated from [[:en:X]], revision 5; see its history for attribution"
        );
        assert_eq!(
            t("fi").whole("en", "X", 5),
            "Käännetty sivusta [[:en:X]], versio 5"
        );
        assert_eq!(
            t("fr").credit("en", "A=B", 5, "x"),
            "{{Traduction/Référence|en|A{{=}}B|5}}"
        );
        assert_eq!(
            t("en").talk("de", "X", 5, Some(9)),
            "{{Translated page|de|X|version=5|insertversion=9}}"
        );
        assert!(t("de").talk("en", "X", 5, None).is_empty());
        assert_eq!(
            (t("ja").name(), t("xx").name()),
            ("Japanese".into(), "the language with code xx".into())
        );
        assert_eq!(t("de").site(), "dewiki");
        assert_eq!(site("zh-min-nan.wikivoyage.org"), "zh_min_nanwikivoyage");
        assert_eq!(project("de.wikivoyage.org").unwrap().1, "Wikivoyage");
        assert!(project("commons.wikimedia.org").is_none());
        assert!(t("de").sorts_like("en") && !t("ja").sorts_like("en") && t("ru").sorts_like("uk"));
        assert!(t("nl").sorts_like("ru"));
    }

    #[test]
    fn a_dutch_wiki_that_is_not_the_wikipedia() {
        let choice = WikiChoice::default();
        let t = Target::new("nl.wiktionary.org", "nl", Some(&choice));
        assert!(!t.dutch && t.style.is_empty() && t.words.category == "Category");
        let t = Target::new("en.wiktionary.org", "en", Some(&choice));
        assert!(t.style.is_empty());
        // The credit templates are those of the Wikipedias.
        let t = Target::new("fr.wikivoyage.org", "fr", Some(&choice));
        assert!(t.credit("en", "X", 5, "x").is_empty());
        assert_eq!(
            t.part("en", "X", 5),
            "partiellement traduit de [[:en:X]], version 5"
        );
    }
}
