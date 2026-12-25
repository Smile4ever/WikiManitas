//! Citation templates of the largest Wikipedias, in the words of the English ones.
//! What the names mean comes from counting them in real articles of each wiki.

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
