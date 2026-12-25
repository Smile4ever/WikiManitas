//! Sources in a translation: read a citation template of any wiki, and write it with the templates of another one.
//! In between, everything has the English names.
use super::{
    dates::{iso, month_year},
    target::Target,
};
use crate::{sources, templates::Template, wiki::Wiki, Res};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Web,
    News,
    Book,
    Journal,
}

/// The template of a wiki for one kind of source: English names of the parameters, and those of the wiki.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
struct Form {
    template: String,
    names: Vec<(String, String)>,
}
impl Form {
    /// From "title=titel;url": a name that is the same is written once.
    fn new(template: &str, names: &str) -> Self {
        let names = names.split(';').filter(|x| !x.is_empty()).map(|x| {
            let (a, b) = x.split_once('=').unwrap_or((x, x));
            (a.to_string(), b.to_string())
        });
        Self {
            template: template.into(),
            names: names.collect(),
        }
    }
    fn name(&self, english: &str) -> Option<&str> {
        self.names
            .iter()
            .find(|x| x.0 == english)
            .map(|x| x.1.as_str())
    }
}
/// How a wiki writes sources, in the order of `Kind`. Besides the English names there are:
/// `authors` for everybody in one parameter, `others` for all but the first, `last#` for number 2 and up,
/// `year` for only the year, `within` for the book a chapter is in, `page` for a single page,
/// `dead` and `alive` for "parameter:value" next to an archived copy.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Style {
    forms: Vec<Form>,
}

const ENGLISH: &str = "last;first;author;last#;first#;author#;title;url;date;access-date;language;archive-url;archive-date;quote;publisher;location;pages;page;doi;issn;trans-title;series;via;oclc";
const URL_STATUS: &str = ";dead=url-status:dead;alive=url-status:live";
const DUTCH: &str = "last=achternaam;first=voornaam;author=auteur;others=medeauteurs;title=titel;url;date=datum;access-date=bezochtdatum;language=taal;archive-url=archiefurl;archive-date=archiefdatum;quote=citaat;dead=dodeurl:ja;alive=dodeurl:nee";
const GERMAN: &str = "authors=autor;title=titel;url;work=werk;publisher=hrsg;date=datum;access-date=abruf;language=sprache;archive-url=archiv-url;archive-date=archiv-datum;pages=seiten;quote=zitat;dead=offline:1";
const LITERATUR: &str = "authors=Autor;editor=Hrsg;chapter=Titel;title=Titel;within=Sammelwerk;work=Sammelwerk;volume=Band;issue=Nummer;edition=Auflage;publisher=Verlag;location=Ort;date=Datum;isbn=ISBN;issn=ISSN;doi=DOI;pmid=PMID;pmc=PMC;pages=Seiten;language=Sprache;url=Online;access-date=Abruf;quote=Zitat";
const FRENCH: &str = "language=langue;last=nom1;first=prénom1;author=auteur1;last#=nom#;first#=prénom#;author#=auteur#;title=titre;publisher=éditeur;date;access-date=consulté le";
const SPANISH: &str = "last=apellido;first=nombre;author=autor;last#=apellido#;first#=nombre#;author#=autor#;title=título;url;date=fecha;access-date=fechaacceso;language=idioma;publisher=editorial;location=ubicación;archive-url=urlarchivo;archive-date=fechaarchivo;quote=cita;pages=páginas;page=página;alive=deadurl:no";
const ITALIAN: &str = "last=cognome;first=nome;author=autore;last#=cognome#;first#=nome#;author#=autore#;title=titolo;url;date=data;access-date=accesso;language=lingua;publisher=editore;archive-url=urlarchivio;archive-date=dataarchivio;quote=citazione;pages=pp;page=p;dead=urlmorto:sì;alive=urlmorto:no";
const PORTUGUESE: &str = "last=sobrenome;first=nome;author=autor;last#=sobrenome#;first#=nome#;author#=autor#;title=título;url;date=data;access-date=acessodata;language=língua;publisher=editora;archive-url=arquivourl;archive-date=arquivodata;quote=citação;pages=páginas;page=página;dead=urlmorta:sim;alive=urlmorta:não";
const POLISH: &str = "authors=autor;title=tytuł;url;date=data;access-date=data dostępu;language=język;archive-url=archiwum;archive-date=zarchiwizowano;pages=s;quote=cytat;doi;issn";
const SWEDISH: &str = "authors=författare;url;publisher=utgivare;access-date=hämtdatum;language=språk;pages=sid;quote=citat";
const ARABIC: &str = "last=الأخير;first=الأول;author=مؤلف;last#=الأخير#;first#=الأول#;author#=مؤلف#;title=عنوان;url=مسار;date=تاريخ;access-date=تاريخ الوصول;language=لغة;publisher=ناشر;archive-url=مسار أرشيف;archive-date=تاريخ أرشيف;pages=صفحات;page=صفحة;doi";

impl Style {
    fn new(web: Form, news: Form, book: Form, journal: Form) -> Self {
        Self {
            forms: vec![web, news, book, journal],
        }
    }
    /// The template for a web page, and its names for address, title, publisher and date of visit. The publisher may be empty.
    pub fn web(&self) -> Option<[String; 5]> {
        let f = self.form(Kind::Web)?;
        let name = |x: &str| f.name(x).map(String::from);
        Some([
            f.template.clone(),
            name("url")?,
            name("title")?,
            name("publisher").unwrap_or_default(),
            name("access-date")?,
        ])
    }
    pub fn is_empty(&self) -> bool {
        self.forms.iter().all(|f| f.template.is_empty())
    }
    /// The templates of the wikis that are built in. The names were counted in real articles.
    pub fn known(language: &str) -> Option<Self> {
        let f = |template: &str, shared: &str, own: &str| {
            Form::new(template, &format!("{shared};{own}"))
        };
        let paper = "volume;issue;pmid;pmc";
        Some(match language {
            "nl" => Self::new(
                f(
                    "Citeer web",
                    DUTCH,
                    "publisher=uitgever;work=werk;pages=paginas",
                ),
                f(
                    "Citeer nieuws",
                    DUTCH,
                    "publisher=uitgever;work=werk;pages=pagina's",
                ),
                f("Citeer boek", DUTCH, "publisher=uitgever;pages=pagina;isbn;doi;location=plaats;edition=editie;chapter=hoofdstuk"),
                f("Citeer tijdschrift", DUTCH, "work=tijdschrift;pages=pp;doi;issn;pmid;pmc;volume=jaargang;issue=nummer"),
            ),
            "en" | "ja" | "id" | "zh" | "ru" => return Some(Self::english(language)),
            "de" => {
                let paper = f("Literatur", LITERATUR, "");
                let web = f("Internetquelle", GERMAN, "");
                Self::new(web.clone(), web, paper.clone(), paper)
            }
            "fr" => {
                let paper = f("Article", FRENCH, "work=périodique;volume;issue=numéro;pages;issn;doi;pmid;url=lire en ligne");
                Self::new(
                    f("Lien web", FRENCH, "url;work=site;archive-url;archive-date;quote=citation;pages=page"),
                    paper.clone(),
                    f("Ouvrage", FRENCH, "location=lieu;isbn;doi;pages=passage;url=lire en ligne;chapter=titre chapitre;volume=tome"),
                    paper,
                )
            }
            "es" => Self::new(
                f("Cita web", SPANISH, "work=sitioweb"),
                f("Cita noticia", SPANISH, "work=periódico;issn"),
                f("Cita libro", SPANISH, "isbn;doi;edition=edición;chapter=capítulo;volume=volumen"),
                f("Cita publicación", SPANISH, "work=publicación;volume=volumen;issue=número;doi;issn;pmid;pmc"),
            ),
            "it" => Self::new(
                f("Cita web", ITALIAN, "work=sito"),
                f("Cita news", ITALIAN, "work=pubblicazione"),
                f("Cita libro", ITALIAN, "isbn;doi;location=città;edition=edizione;chapter=capitolo;volume"),
                f("Cita pubblicazione", ITALIAN, "work=rivista;volume;issue=numero;doi;issn;pmid;pmc"),
            ),
            "pt" => Self::new(
                f("Citar web", PORTUGUESE, "work=website"),
                f("Citar jornal", PORTUGUESE, "work=jornal;location=local"),
                f("Citar livro", PORTUGUESE, "location=local;isbn;doi;edition=edição;chapter=capítulo;volume"),
                f("Citar periódico", PORTUGUESE, "work=periódico;volume;issue=número;doi;issn;pmid;pmc"),
            ),
            "pl" => Self::new(
                f("Cytuj", POLISH, "work=opublikowany;publisher=opublikowany"),
                f("Cytuj", POLISH, "work=czasopismo"),
                f("Cytuj", POLISH, "publisher=wydawca;location=miejsce;isbn;edition=wydanie;chapter=rozdział;volume=tom"),
                f("Cytuj", POLISH, "work=czasopismo;volume=wolumin;issue=numer;pmid"),
            ),
            "sv" => Self::new(
                f("Webbref", SWEDISH, "title=titel;work=verk;date=datum;archive-url=arkivurl;archive-date=arkivdatum"),
                f("Tidningsref", SWEDISH, "title=rubrik;work=tidning;date=datum;archive-url=arkivurl;archive-date=arkivdatum;volume=volym;issue=nummer;issn"),
                f("Bokref", SWEDISH, "title=titel;location=utgivningsort;year=år;isbn;doi;chapter=kapitel;edition=upplaga"),
                f("Tidskriftsref", SWEDISH, "title=rubrik;work=tidskrift;year=år;volume=volym;issue=nummer;issn;doi"),
            ),
            "ar" => {
                let own = |x: &str| format!("{x}{URL_STATUS}");
                Self::new(
                    f("استشهاد ويب", ARABIC, &own("work=موقع")),
                    f("استشهاد بخبر", ARABIC, &own("work=صحيفة")),
                    f("استشهاد بكتاب", ARABIC, &own("isbn;location=مكان;edition=طبعة;chapter=الفصل;volume=المجلد")),
                    f("استشهاد بدورية محكمة", ARABIC, &own(&format!("work=صحيفة;volume=المجلد;issue=العدد;issn;{paper}"))),
                )
            }
            _ => return None,
        })
    }
    /// The wikis that use the English templates. Russian has its own for what is on paper.
    fn english(language: &str) -> Self {
        let status = match language {
            "zh" => ";dead=dead-url:yes;alive=dead-url:no",
            _ => URL_STATUS,
        };
        let f =
            |template: &str, own: &str| Form::new(template, &format!("{ENGLISH};{own}{status}"));
        let mut style = Self::new(
            f("cite web", "work=website"),
            f("cite news", "work=newspaper;agency"),
            f("cite book", "isbn;edition;chapter;volume;pmid;pmc;editor"),
            f("cite journal", "work=journal;volume;issue;pmid;pmc"),
        );
        if language == "ru" {
            let shared = "authors=автор;title=заглавие;url=ссылка;year=год;language=язык;publisher=издательство;location=место;pages=страницы;volume=том;doi;archive-url;archive-date";
            style.forms[2] = Form::new(
                "книга",
                &format!("{shared};isbn;edition=издание;chapter=часть"),
            );
            style.forms[3] =
                Form::new("статья", &format!("{shared};work=издание;issue=номер;issn"));
        }
        style
    }

    /// Asks a wiki which templates and parameters its editor uses for sources; otherwise whether it has the English ones.
    pub async fn learn(wiki: &Wiki) -> Res<Self> {
        let map: Value = wiki
            .templatecode("MediaWiki:Citoid-template-type-map.json")
            .await?
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        let mut forms = vec![];
        for kind in ["webpage", "newspaperArticle", "book", "journalArticle"] {
            let Some(name) = map[kind].as_str().or(map["webpage"].as_str()) else {
                break;
            };
            let v = wiki
                .query(&[
                    ("action", "templatedata"),
                    ("titles", &format!("Template:{name}")),
                    ("redirects", "1"),
                ])
                .await?;
            let doc = v["pages"].as_object().and_then(|o| o.values().next());
            forms.push(doc.map_or_else(Form::default, |d| from_citoid(name, &d["maps"]["citoid"])));
        }
        if forms.len() == 4 && !forms[0].template.is_empty() {
            return Ok(Self { forms });
        }
        let name = "Template:Cite web".to_string();
        let facts = wiki.facts(std::slice::from_ref(&name)).await?;
        let there = facts.get(&name).is_some_and(|f| !f.missing && !f.redirect);
        // Only the template that is certainly there, for every kind of source.
        Ok(if there {
            let web = Self::english("en").forms.swap_remove(0);
            Self {
                forms: vec![web; 4],
            }
        } else {
            Self::default()
        })
    }

    fn form(&self, kind: Kind) -> Option<&Form> {
        self.forms
            .get(kind as usize)
            .filter(|f| !f.template.is_empty())
    }
}
/// The names in the documentation of a template that Wikipedia's own editor uses.
fn from_citoid(template: &str, map: &Value) -> Form {
    let mut names: Vec<(String, String)> = vec![];
    let mut put = |english: &str, v: &Value| {
        if let Some(name) = v.as_str().filter(|x| !x.is_empty()) {
            if !names.iter().any(|x| x.0 == english) {
                names.push((english.into(), name.into()));
            }
        }
    };
    for (english, theirs) in [
        ("title", "title"),
        ("url", "url"),
        ("work", "publicationTitle"),
        ("work", "websiteTitle"),
        ("publisher", "publisher"),
        ("date", "date"),
        ("access-date", "accessDate"),
        ("language", "language"),
        ("archive-url", "archiveUrl"),
        ("archive-date", "archiveDate"),
        ("pages", "pages"),
        ("volume", "volume"),
        ("issue", "issue"),
        ("edition", "edition"),
        ("location", "place"),
        ("doi", "DOI"),
        ("pmid", "PMID"),
    ] {
        put(english, &map[theirs]);
    }
    put("isbn", &map["ISBN"][0]);
    put("issn", &map["ISSN"][0]);
    let author = &map["author"];
    if author[0].is_array() {
        put("first", &author[0][0]);
        put("last", &author[0][1]);
        for (n, a) in author.as_array().into_iter().flatten().enumerate().skip(1) {
            put(&format!("first{}", n + 1), &a[0]);
            put(&format!("last{}", n + 1), &a[1]);
        }
    } else {
        put("author", &author[0]);
        put("author", author);
    }
    // Without a title or address it is no use.
    let ok = ["title", "url"]
        .iter()
        .all(|x| names.iter().any(|n| n.0 == *x));
    Form {
        template: if ok { template.into() } else { String::new() },
        names,
    }
}

/// A source with English names, in the order it was written.
#[derive(Debug, Default)]
pub struct Cited {
    fields: Vec<(String, String)>,
    /// Second and later authors: number, first and last name.
    others: Vec<(u32, String, String)>,
    dead: Option<bool>,
}
impl Cited {
    /// For a footnote the app makes itself.
    pub fn new(fields: &[(&str, &str)]) -> Self {
        let filled = fields.iter().filter(|x| !x.1.trim().is_empty());
        Self {
            fields: filled.map(|x| (x.0.into(), x.1.into())).collect(),
            ..Self::default()
        }
    }
    fn get(&self, name: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|x| x.0 == name)
            .map(|x| x.1.as_str())
    }
}

/// The kind of source if this is a citation template of any wiki.
/// {{Citation}} and {{Ouvrage}} are for every kind of source; the parameters tell which.
pub fn kind_of(s: &Template, t: &str) -> Option<Kind> {
    let has = |names: &[&str]| {
        s.params.iter().any(|p| {
            names.contains(&p.name.to_lowercase().as_str())
                && p.after_is.is_some_and(|b| !t[b..p.end].trim().is_empty())
        })
    };
    if s.name.eq_ignore_ascii_case("citation") && has(&["title"]) {
        return Some(if has(&["journal", "magazine"]) {
            Kind::Journal
        } else if has(&["newspaper"]) {
            Kind::News
        } else if has(&["isbn", "publisher"]) || !has(&["url"]) {
            Kind::Book
        } else {
            Kind::Web
        });
    }
    by_name(&s.name).or_else(|| sources::template(&s.name, has).and_then(by_name))
}
pub fn by_name(name: &str) -> Option<Kind> {
    Some(match name.to_lowercase().as_str() {
        "cite web" | "cite press release" | "cite report" | "cite av media" | "cite tweet"
        | "cite podcast" | "internetquelle" | "lien web" | "lien brisé" | "citeer web" => {
            Kind::Web
        }
        "cite news" | "citeer nieuws" => Kind::News,
        "cite book" | "cite encyclopedia" | "cite thesis" | "cite conference" | "literatur"
        | "ouvrage" | "chapitre" | "citeer boek" => Kind::Book,
        "cite journal" | "cite magazine" | "article" | "citeer tijdschrift" => Kind::Journal,
        _ => return None,
    })
}
/// The English name of an English, German, French or Dutch parameter. `None`: leave it out.
fn parameter(kind: Kind, p: &str) -> Option<&'static str> {
    let (journal, book) = (kind == Kind::Journal, kind == Kind::Book);
    Some(match p {
        "url" | "lire en ligne" | "online" => "url",
        "title" | "titre" | "titel" => "title",
        "last" | "surname" | "nom" | "achternaam" => "last",
        "first" | "given" | "prénom" | "voornaam" => "first",
        "author" | "authors" | "auteur" | "autor" => "author",
        "publisher" | "éditeur" | "hrsg" | "verlag" | "uitgever" => "publisher",
        "journal" | "magazine" | "périodique" | "sammelwerk" | "work" | "werk" | "tijdschrift"
            if journal =>
        {
            "work"
        }
        "work" | "website" | "newspaper" | "site" | "werk" | "agency" if !journal && !book => {
            "work"
        }
        "date" | "année" | "datum" | "jahr" | "year" | "jaar" => "date",
        "access-date" | "accessdate" | "consulté le" | "consulté" | "abruf" | "zugriff"
        | "bezochtdatum" => "access-date",
        "language" | "langue" | "sprache" | "lang" | "taal" => "language",
        "archive-url" | "archiveurl" | "archiv-url" | "archiefurl" => "archive-url",
        "archive-date" | "archivedate" | "archiv-datum" | "archiefdatum" => "archive-date",
        "page" | "pages" | "seite" | "seiten" | "passage" | "p" | "pp" | "pagina" | "paginas"
        | "pagina's" => "pages",
        "quote" | "zitat" | "citation" | "citaat" => "quote",
        "isbn" => "isbn",
        "doi" => "doi",
        "issn" => "issn",
        "pmid" => "pmid",
        "pmc" => "pmc",
        "location" | "lieu" | "ort" | "plaats" => "location",
        "edition" | "auflage" | "editie" => "edition",
        "chapter" | "kapitel" | "titre chapitre" | "hoofdstuk" => "chapter",
        "volume" | "band" | "tome" | "jaargang" => "volume",
        "issue" | "number" | "numéro" | "nummer" => "issue",
        "trans-title" => "trans-title",
        "series" => "series",
        "via" => "via",
        "oclc" => "oclc",
        _ => return None,
    })
}
/// The value of the first parameter with one of these names that is filled in.
fn filled<'a>(s: &Template, t: &'a str, names: &[&str]) -> Option<&'a str> {
    names.iter().find_map(|name| {
        s.params
            .iter()
            .filter(|p| p.name.to_lowercase() == *name)
            .filter_map(|p| Some(t[p.after_is?..p.end].trim()))
            .find(|w| !w.is_empty())
    })
}
/// {{Literatur}} is for books and magazines. The second value: Titel is a chapter in the book Sammelwerk.
fn german_source(s: &Template, t: &str) -> (bool, bool) {
    let given = |name: &str| filled(s, t, &[name]).is_some();
    let within = s.name.eq_ignore_ascii_case("literatur") && given("sammelwerk");
    let book = given("isbn") || given("verlag") || given("auflage");
    (within && !book, within && book)
}
/// French, Italian and Russian sources can have the day, month and year apart.
fn date_in_parts(s: &Template, t: &str) -> Option<String> {
    let (m, y) = (
        filled(s, t, &["mois", "mes", "mese", "mês", "месяц"])?,
        filled(s, t, &["année", "año", "anno", "ano", "год"])?,
    );
    let Some(d) = filled(s, t, &["jour", "día", "giorno", "dia", "день", "число"]) else {
        return m.parse::<u32>().is_err().then(|| format!("{m} {y}"));
    };
    Some(match m.parse::<u32>() {
        Ok(_) => iso(&format!("{d}.{m}.{y}")),
        Err(_) => iso(&format!("{d} {m} {y}")),
    })
}

/// What a citation template says, with the kind of source it turns out to be.
fn read(s: &Template, t: &str, kind: Kind, dutch: bool) -> (Kind, Cited) {
    lazy!(ADDRESS, r"https?://[^\s\[\]|]+");
    let (article, chapter) = german_source(s, t);
    let kind = if article { Kind::Journal } else { kind };
    let paper = s.name.eq_ignore_ascii_case("literatur");
    let mut c = Cited {
        dead: sources::alive_by_default(&s.name).then_some(false),
        ..Cited::default()
    };
    if let Some(d) = date_in_parts(s, t) {
        c.fields.push(("date".into(), d));
    }
    for p in &s.params {
        let Some(b) = p.after_is else { continue };
        let w = t[b..p.end].trim();
        if w.is_empty() {
            continue;
        }
        let name = p.name.to_lowercase();
        if let Some(d) = sources::is_dead(&name, w) {
            c.dead = Some(d);
            continue;
        }
        if name == "dodeurl" {
            c.dead = Some(w.to_lowercase().starts_with('j'));
            continue;
        }
        let (stem, nr) = name.split_at(name.trim_end_matches(|c: char| c.is_ascii_digit()).len());
        // "nombre2" is "first2", and "nome1" is "first".
        let stem = sources::parameter(stem, kind == Kind::Book);
        let name = if ["", "1"].contains(&nr) { stem } else { &name };
        let person = parameter(kind, stem).filter(|x| ["last", "first", "author"].contains(x));
        if let (Ok(nr @ 2..), Some(which)) = (nr.parse::<u32>(), person) {
            let at = c.others.iter().position(|x| x.0 == nr).unwrap_or_else(|| {
                c.others.push((nr, String::new(), String::new()));
                c.others.len() - 1
            });
            match which {
                "first" => c.others[at].1 = w.into(),
                _ => c.others[at].2 = w.into(),
            }
            continue;
        }
        if name == "medeauteurs" {
            c.others.push((2, String::new(), w.into()));
            continue;
        }
        let n = match name {
            "titel" if chapter => "chapter",
            "sammelwerk" if chapter => "title",
            // The one who put a book together; on the Dutch Wikipedia this goes with the publisher.
            "hrsg" if paper && !dutch => "editor",
            // A press agency is not the newspaper.
            "agency" if !dutch => "agency",
            _ => match parameter(kind, name) {
                Some(n) => n,
                None => continue,
            },
        };
        // "Online" can also be a link with a text, or no address at all.
        let w = if n == "url" && !w.starts_with("http") {
            match ADDRESS.find(w) {
                Some(a) => a.as_str(),
                None if name == "url" => w,
                None => continue,
            }
        } else {
            w
        };
        if c.get(n).is_some() {
            continue;
        }
        let value = if n.ends_with("date") {
            iso(w)
        } else {
            w.to_string()
        };
        c.fields.push((n.into(), value));
    }
    c.others.sort_by_key(|x| x.0);
    (kind, c)
}

/// The code of a language that is written in full in one of the large languages.
fn language_code(w: &str) -> &str {
    const FULL: [(&str, &str); 7] = [
        ("en", "english engels englisch anglais inglés inglese inglês angielski engelska английский 英語 英语 الإنجليزية"),
        ("de", "german duits deutsch allemand alemán tedesco alemão niemiecki tyska немецкий ドイツ語 德语"),
        ("fr", "french frans französisch français francés francese francês francuski franska французский フランス語 法语"),
        ("es", "spanish spaans spanisch espagnol español spagnolo espanhol hiszpański spanska испанский スペイン語 西班牙语"),
        ("it", "italian italiaans italienisch italien italiano włoski italienska итальянский イタリア語 意大利语"),
        ("nl", "dutch nederlands niederländisch néerlandais neerlandés olandese holandês niderlandzki nederländska нидерландский オランダ語 荷兰语"),
        ("ru", "russian russisch russe ruso russo rosyjski ryska русский ロシア語 俄语"),
    ];
    let low = w.to_lowercase();
    FULL.iter()
        .find(|x| x.1.split(' ').any(|n| n == low))
        .map_or(w, |x| x.0)
}

/// What is left out or filled in on wikis other than the Dutch one.
fn tidied(mut kind: Kind, mut c: Cited, to: &Target, language: Option<&str>) -> (Kind, Cited) {
    let has = |c: &Cited, n: &str| c.get(n).is_some();
    if !has(&c, "url") {
        // Without an address it is something on paper.
        if kind == Kind::Web
            || (kind == Kind::News && to.style.form(Kind::News) == to.style.form(Kind::Web))
        {
            kind = if has(&c, "work") {
                Kind::Journal
            } else {
                Kind::Book
            };
        }
        c.fields.retain(|x| x.0 != "access-date");
    }
    // A template for articles in a newspaper or magazine needs its name.
    if matches!(kind, Kind::News | Kind::Journal) && has(&c, "url") && !has(&c, "work") {
        if let (Some(f), Some(web)) = (to.style.form(kind), to.style.form(Kind::Web)) {
            if f.template != "cite news" && f.template != web.template {
                kind = Kind::Web;
            }
        }
    }
    // Without a place for an archived copy, that is the address if the page is gone.
    let keeps = to
        .style
        .form(kind)
        .is_none_or(|f| f.name("archive-url").is_some());
    if !keeps && c.dead != Some(false) {
        if let Some(copy) = c.get("archive-url").map(String::from) {
            c.fields
                .iter_mut()
                .filter(|x| x.0 == "url")
                .for_each(|x| x.1.clone_from(&copy));
        }
    }
    if let (None, Some(l)) = (c.get("language"), language) {
        c.fields.push(("language".into(), l.into()));
    }
    for x in &mut c.fields {
        match x.0.as_str() {
            "language" => x.1 = language_code(&x.1).into(),
            "date" => {
                if let Some(d) = month_year(&x.1, &to.language) {
                    x.1 = d;
                }
            }
            _ => {}
        }
    }
    c.fields.retain(|x| x.0 != "language" || x.1 != to.language);
    (kind, c)
}

/// First and last name of everybody after the first author.
fn joined(others: &[(u32, String, String)]) -> String {
    let all: Vec<String> = others
        .iter()
        .map(|(_, first, last)| format!("{first} {last}").trim().to_string())
        .collect();
    all.join(", ")
}

/// Writes a source the way the wiki does. `language` is the language of the source if it does not say so itself.
pub fn write(kind: Kind, c: Cited, to: &Target, language: Option<&str>) -> String {
    let (kind, c) = if to.dutch {
        (kind, c)
    } else {
        tidied(kind, c, to, language)
    };
    let Some(form) = to.style.form(kind) else {
        return plain(&c);
    };
    let mut out: Vec<(String, String)> = vec![];
    let mut put = |name: &str, value: String| {
        if !value.is_empty() && !out.iter().any(|x| x.0 == name) {
            out.push((name.into(), value));
        }
    };
    let people = form.name("authors").map(|name| (name, everybody(&c)));
    for (n, w) in &c.fields {
        let n = n.as_str();
        if let (Some((name, all)), "last" | "first" | "author") = (&people, n) {
            put(name, all.clone());
            continue;
        }
        if n == "title" && c.get("chapter").is_some() {
            if let Some(name) = form.name("within") {
                put(name, w.clone());
                continue;
            }
        }
        if n == "date" {
            if let Some(name) = form.name("year") {
                lazy!(YEAR, r"\d{4}");
                put(
                    name,
                    YEAR.find(w).map_or(String::new(), |y| y.as_str().into()),
                );
                continue;
            }
        }
        let single = n == "pages" && w.bytes().all(|b| b.is_ascii_digit());
        let name = form.name("page").filter(|_| single).or(form.name(n));
        if let Some(name) = name {
            put(name, w.clone());
        }
    }
    if let Some(name) = form.name("others").filter(|_| !c.others.is_empty()) {
        put(name, joined(&c.others));
    }
    if people.is_none() && form.name("others").is_none() {
        more_authors(form, &c, &mut put);
    }
    if let (true, Some(l), Some(name)) = (to.dutch, language, form.name("language")) {
        put(name, l.into());
    }
    if c.get("archive-url").is_some() && form.name("archive-url").is_some() {
        let which = if c.dead.unwrap_or(true) {
            "dead"
        } else {
            "alive"
        };
        if let Some((name, value)) = form.name(which).and_then(|x| x.split_once(':')) {
            put(name, value.into());
        }
    }
    format!(
        "{{{{{} |{}}}}}",
        form.template,
        out.iter()
            .map(|(n, w)| format!("{n}={w}"))
            .collect::<Vec<_>>()
            .join(" |")
    )
}
/// Everybody in one line, for templates with one parameter for all authors.
fn everybody(c: &Cited) -> String {
    let name = |n| c.get(n).unwrap_or("");
    let first = match c.get("author") {
        Some(a) => a.to_string(),
        None => format!("{} {}", name("first"), name("last")).trim().into(),
    };
    [first, joined(&c.others)]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}
/// Numbered parameters for the other authors.
fn more_authors(form: &Form, c: &Cited, put: &mut impl FnMut(&str, String)) {
    for (nr, first, last) in &c.others {
        let name = |n: &str| {
            let own = form.name(&format!("{n}{nr}")).map(String::from);
            own.or_else(|| {
                let pattern = form.name(&format!("{n}#"))?;
                Some(pattern.replace('#', &nr.to_string()))
            })
        };
        // Without a first name it can be a whole name, or an organisation.
        match (first.is_empty(), name("author")) {
            (true, Some(author)) => put(&author, last.clone()),
            _ => {
                if let (Some(f), Some(l)) = (name("first"), name("last")) {
                    put(&l, last.clone());
                    put(&f, first.clone());
                }
            }
        }
    }
}
/// For a wiki without templates that the app knows.
fn plain(c: &Cited) -> String {
    let title = c.get("title").or(c.get("url")).unwrap_or("");
    let title = match c.get("url") {
        Some(u) => format!(
            "[{u} {}]",
            title.replace('[', "&#91;").replace(']', "&#93;")
        ),
        None => format!("''{title}''"),
    };
    let more = [
        "work",
        "publisher",
        "volume",
        "issue",
        "date",
        "pages",
        "isbn",
        "doi",
    ];
    let mut out = vec![everybody(c), title];
    out.extend(more.iter().filter_map(|n| {
        let w = c.get(n)?;
        Some(match *n {
            "isbn" => format!("ISBN {w}"),
            "doi" => format!("doi:{w}"),
            _ => w.into(),
        })
    }));
    out.retain(|x| !x.is_empty());
    out.join(", ")
}

/// The same source with the templates of the other wiki.
pub fn quote(s: &Template, t: &str, kind: Kind, to: &Target, language: &str) -> String {
    let (kind, c) = read(s, t, kind, to.dutch);
    write(kind, c, to, Some(language))
}

/// Text without what would break a template.
pub fn field(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("{{", "")
        .replace("}}", "")
        .replace('|', "{{!}}")
        .replace('<', "&lt;")
}

/// For tests: the first template in a text, for another wiki.
#[cfg(test)]
fn first(text: &str, from: &str, to: &str) -> String {
    let s = &crate::templates::every(text)[0];
    let kind = kind_of(s, text).expect("a source");
    quote(s, text, kind, &Target::named(to), from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const WEB: &str = "{{cite web|last=Doe|first=J.|last2=Roe|first2=K.|title=T|url=http://a.be|website=W|date=May 3, 2009|access-date=1 June 2010|archive-url=http://b.be|archive-date=2 June 2010|url-status=live}}";

    #[test]
    fn a_web_page_on_every_wiki() {
        for (to, want) in [
            ("de", "{{Internetquelle |autor=J. Doe, K. Roe |titel=T |url=http://a.be |werk=W |datum=2009-05-03 |abruf=2010-06-01 |archiv-url=http://b.be |archiv-datum=2010-06-02 |sprache=en}}"),
            ("fr", "{{Lien web |nom1=Doe |prénom1=J. |titre=T |url=http://a.be |site=W |date=2009-05-03 |consulté le=2010-06-01 |archive-url=http://b.be |archive-date=2010-06-02 |langue=en |nom2=Roe |prénom2=K.}}"),
            ("es", "{{Cita web |apellido=Doe |nombre=J. |título=T |url=http://a.be |sitioweb=W |fecha=2009-05-03 |fechaacceso=2010-06-01 |urlarchivo=http://b.be |fechaarchivo=2010-06-02 |idioma=en |apellido2=Roe |nombre2=K. |deadurl=no}}"),
            ("it", "{{Cita web |cognome=Doe |nome=J. |titolo=T |url=http://a.be |sito=W |data=2009-05-03 |accesso=2010-06-01 |urlarchivio=http://b.be |dataarchivio=2010-06-02 |lingua=en |cognome2=Roe |nome2=K. |urlmorto=no}}"),
            ("pt", "{{Citar web |sobrenome=Doe |nome=J. |título=T |url=http://a.be |website=W |data=2009-05-03 |acessodata=2010-06-01 |arquivourl=http://b.be |arquivodata=2010-06-02 |língua=en |sobrenome2=Roe |nome2=K. |urlmorta=não}}"),
            ("pl", "{{Cytuj |autor=J. Doe, K. Roe |tytuł=T |url=http://a.be |opublikowany=W |data=2009-05-03 |data dostępu=2010-06-01 |archiwum=http://b.be |zarchiwizowano=2010-06-02 |język=en}}"),
            ("sv", "{{Webbref |författare=J. Doe, K. Roe |titel=T |url=http://a.be |verk=W |datum=2009-05-03 |hämtdatum=2010-06-01 |arkivurl=http://b.be |arkivdatum=2010-06-02 |språk=en}}"),
            ("ja", "{{cite web |last=Doe |first=J. |title=T |url=http://a.be |website=W |date=2009-05-03 |access-date=2010-06-01 |archive-url=http://b.be |archive-date=2010-06-02 |language=en |last2=Roe |first2=K. |url-status=live}}"),
            ("fi", "J. Doe, K. Roe, [http://a.be T], W, 2009-05-03"),
        ] {
            assert_eq!(first(WEB, "en", to), want);
        }
        assert!(first(WEB, "en", "zh").ends_with("|dead-url=no}}"));
        assert!(first(WEB, "en", "ar")
            .starts_with("{{استشهاد ويب |الأخير=Doe |الأول=J. |عنوان=T |مسار=http://a.be"));
    }

    #[test]
    fn dutch_german_and_french_as_the_source() {
        for (from, to, text, want) in [
            ("nl", "en", "{{Citeer web|url=http://a.be|titel=T|werk=W|bezochtdatum=2010-06-01|taal=nl|archiefurl=http://b.be|dodeurl=ja|medeauteurs=K. Roe}}",
             "{{cite web |url=http://a.be |title=T |website=W |access-date=2010-06-01 |language=nl |archive-url=http://b.be |author2=K. Roe |url-status=dead}}"),
            ("nl", "en", "{{Citeer boek|achternaam=A|voornaam=B|titel=T|uitgever=U|plaats=P|pagina=5|datum=mei 2009|taal=en}}",
             "{{cite book |last=A |first=B |title=T |publisher=U |location=P |page=5 |date=May 2009}}"),
            ("nl", "de", "{{Citeer tijdschrift|titel=T|tijdschrift=J|jaargang=3|nummer=2|pp=4-5|url=http://a.be}}",
             "{{Literatur |Titel=T |Sammelwerk=J |Band=3 |Nummer=2 |Seiten=4-5 |Online=http://a.be |Sprache=nl}}"),
            ("de", "fr", "{{Literatur |Autor=A |Hrsg=H |Titel=T |Verlag=V |Ort=O |ISBN=1 |Datum=2009 |Seiten=4}}",
             "{{Ouvrage |auteur1=A |titre=T |éditeur=V |lieu=O |isbn=1 |date=2009 |passage=4 |langue=de}}"),
            ("de", "en", "{{Literatur |Autor=A |Titel=K |Sammelwerk=B |Hrsg=H |Verlag=V}}",
             "{{cite book |author=A |chapter=K |title=B |editor=H |publisher=V |language=de}}"),
            ("en", "de", "{{cite book|title=B|chapter=K|publisher=P}}",
             "{{Literatur |Sammelwerk=B |Titel=K |Verlag=P |Sprache=en}}"),
            ("en", "ru", "{{cite book|title=B|date=3 May 2009|author=A|language=Russian}}",
             "{{книга |заглавие=B |год=2009 |автор=A}}"),
            ("en", "fr", "{{cite news|title=T|url=http://a.be|agency=AP}}",
             "{{Lien web |titre=T |url=http://a.be |langue=en}}"),
            ("en", "de", "{{cite news|title=T|newspaper=N|access-date=2010-01-01}}",
             "{{Literatur |Titel=T |Sammelwerk=N |Sprache=en}}"),
            ("en", "fr", "{{cite journal|title=T|journal=J|url=http://a.be|archive-url=http://b.be}}",
             "{{Article |titre=T |périodique=J |lire en ligne=http://b.be |langue=en}}"),
        ] {
            assert_eq!(first(text, from, to), want);
        }
    }

    #[test]
    fn names_from_the_wiki_itself() {
        let map = json!({"title": "otsikko", "url": "osoite", "websiteTitle": "sivusto", "accessDate": "viitattu", "author": [["etunimi", "sukunimi"], ["etunimi2", "sukunimi2"]], "ISBN": ["isbn"]});
        let form = from_citoid("Verkkoviite", &map);
        let mut to = Target::named("fi");
        to.style = Style {
            forms: vec![form; 4],
        };
        let s = &crate::templates::every(WEB)[0];
        assert_eq!(
            quote(s, WEB, Kind::Web, &to, "en"),
            "{{Verkkoviite |sukunimi=Doe |etunimi=J. |otsikko=T |osoite=http://a.be |sivusto=W |viitattu=2010-06-01 |sukunimi2=Roe |etunimi2=K.}}"
        );
        assert!(from_citoid("X", &json!({"url": "u"})).template.is_empty());
    }
}
