//! What the app itself writes in edit summaries, in the languages of the big Wikipedias.
//! The rules describe their work in English, the second column. Dutch comes first, because older versions wrote that: it is still understood. In both, {0} and {1} are the parts that change.
//! A new description of a rule needs a line here. More languages are in `phrases_more.rs` and
//! `phrases_further.rs`. Any other gets that of a related language, English, or what the user made of it (`wording.rs`).

use super::{phrases_further::FURTHER, phrases_more::MORE};

const LANGUAGES: [&str; 13] = [
    "en", "de", "fr", "es", "it", "pt", "pl", "sv", "ru", "ja", "zh", "ar", "id",
];

type Phrase = (&'static str, [&'static str; LANGUAGES.len()]);

/// The first line that fits counts, so the most general ones come last.
#[rustfmt::skip]
const PHRASES: &[Phrase] = &[
    // The standard corrections.
    ("externe links hersteld", ["fixed external links", "Weblinks korrigiert", "liens externes corrigés", "enlaces externos corregidos", "corretti collegamenti esterni", "ligações externas corrigidas", "poprawiono linki zewnętrzne", "rättade externa länkar", "исправлены внешние ссылки", "外部リンクを修正", "修正外部链接", "إصلاح الوصلات الخارجية", "memperbaiki pranala luar"]),
    ("webadressen hersteld", ["repaired web addresses", "Webadressen korrigiert", "adresses web corrigées", "direcciones web corregidas", "corretti indirizzi web", "endereços web corrigidos", "poprawiono adresy internetowe", "rättade webbadresser", "исправлены веб-адреса", "URLを修正", "修正网址", "إصلاح عناوين الويب", "memperbaiki alamat web"]),
    ("Wikipedia-adres als gewone link", ["Wikipedia address to wikilink", "Wikipedia-Adresse als interner Link", "adresse Wikipédia en lien interne", "dirección de Wikipedia como enlace interno", "indirizzo di Wikipedia come wikilink", "endereço da Wikipédia como ligação interna", "adres Wikipedii jako link wewnętrzny", "Wikipedia-adress till intern länk", "адрес Википедии заменён внутренней ссылкой", "ウィキペディアのURLを内部リンクに変更", "维基百科网址改为内部链接", "تحويل عنوان ويكيبيديا إلى وصلة داخلية", "alamat Wikipedia menjadi pranala internal"]),
    ("ISBN-notatie", ["ISBN format", "ISBN-Format", "format des ISBN", "formato de ISBN", "formato ISBN", "formato de ISBN", "format ISBN", "ISBN-format", "формат ISBN", "ISBNの書式", "ISBN格式", "تنسيق ISBN", "format ISBN"]),
    ("spatie voor voetnoot weg", ["removed space before footnote", "Leerzeichen vor Einzelnachweis entfernt", "espace avant la note retirée", "eliminado espacio antes de la referencia", "rimosso spazio prima della nota", "removido espaço antes da nota", "usunięto spację przed przypisem", "tog bort mellanslag före fotnot", "удалён пробел перед сноской", "脚注の前の空白を除去", "移除脚注前的空格", "إزالة المسافة قبل المرجع", "menghapus spasi sebelum catatan kaki"]),
    ("dubbele categorie weg", ["removed duplicate category", "doppelte Kategorie entfernt", "catégorie en double retirée", "eliminada categoría duplicada", "rimossa categoria duplicata", "removida categoria duplicada", "usunięto powtórzoną kategorię", "tog bort dubblerad kategori", "удалена повторная категория", "重複カテゴリを除去", "移除重复分类", "إزالة تصنيف مكرر", "menghapus kategori ganda"]),
    ("dubbele voetnoten samengevoegd", ["merged duplicate references", "doppelte Einzelnachweise zusammengefasst", "références en double fusionnées", "referencias duplicadas unificadas", "unite note duplicate", "referências duplicadas unificadas", "połączono powtórzone przypisy", "slog ihop dubblerade referenser", "объединены повторяющиеся сноски", "重複する脚注を統合", "合并重复的参考资料", "دمج المراجع المكررة", "menggabungkan referensi ganda"]),
    ("datumnotatie", ["date format", "Datumsformat", "format des dates", "formato de fechas", "formato delle date", "formato de datas", "format dat", "datumformat", "формат дат", "日付の書式", "日期格式", "تنسيق التواريخ", "format tanggal"]),
    ("datums in bronvermelding", ["dates in citations", "Datumsangaben in Einzelnachweisen", "dates dans les références", "fechas en las referencias", "date nelle note", "datas nas referências", "daty w przypisach", "datum i källhänvisningar", "даты в источниках", "出典の日付", "引用中的日期", "التواريخ في المراجع", "tanggal dalam referensi"]),
    ("DEFAULTSORT", ["DEFAULTSORT", "SORTIERUNG", "DEFAULTSORT", "ORDENAR", "DEFAULTSORT", "DEFAULTSORT", "DEFAULTSORT", "STANDARDSORTERING", "DEFAULTSORT", "DEFAULTSORT", "DEFAULTSORT", "DEFAULTSORT", "DEFAULTSORT"]),
    ("regeleinden hersteld", ["fixed line breaks", "Zeilenumbrüche korrigiert", "sauts de ligne corrigés", "saltos de línea corregidos", "corretti ritorni a capo", "quebras de linha corrigidas", "poprawiono podziały wierszy", "rättade radbrytningar", "исправлены переносы строк", "改行を修正", "修正换行", "إصلاح فواصل الأسطر", "memperbaiki pemisah baris"]),
    ("dubbel woord weg", ["removed duplicate word", "doppeltes Wort entfernt", "mot en double retiré", "eliminada palabra repetida", "rimossa parola ripetuta", "removida palavra repetida", "usunięto powtórzone słowo", "tog bort dubblerat ord", "удалено повторное слово", "重複した語を除去", "移除重复词语", "إزالة كلمة مكررة", "menghapus kata ganda"]),
    ("HTML-opmaak als wikitekst", ["HTML to wikitext", "HTML durch Wikitext ersetzt", "HTML remplacé par du wikicode", "HTML convertido en wikitexto", "HTML convertito in wikitesto", "HTML convertido em wikitexto", "zamieniono HTML na wikikod", "HTML till wikitext", "HTML заменён вики-разметкой", "HTMLをウィキテキストに変更", "HTML改为维基文本", "تحويل HTML إلى نص ويكي", "HTML menjadi teks wiki"]),
    ("tekencodes vervangen", ["replaced character codes", "Zeichencodes ersetzt", "codes de caractères remplacés", "códigos de caracteres reemplazados", "sostituiti codici di caratteri", "códigos de caracteres substituídos", "zamieniono kody znaków", "ersatte teckenkoder", "заменены коды символов", "文字参照を置換", "替换字符代码", "استبدال رموز المحارف", "mengganti kode karakter"]),
    ("links leesbaar gemaakt", ["readable links", "Links lesbar gemacht", "liens rendus lisibles", "enlaces legibles", "resi leggibili i wikilink", "ligações legíveis", "czytelne linki", "läsbara länkar", "ссылки приведены к читаемому виду", "リンクを読みやすい表記に変更", "链接改为可读形式", "جعل الوصلات مقروءة", "pranala dibuat mudah dibaca"]),
    ("links vereenvoudigd", ["simplified links", "Links vereinfacht", "liens simplifiés", "enlaces simplificados", "semplificati wikilink", "ligações simplificadas", "uproszczono linki", "förenklade länkar", "упрощены ссылки", "リンクを簡略化", "简化链接", "تبسيط الوصلات", "menyederhanakan pranala"]),
    ("naamruimten vertaald", ["translated namespaces", "Namensräume übersetzt", "espaces de noms traduits", "espacios de nombres traducidos", "tradotti i namespace", "espaços nominais traduzidos", "przetłumaczono przestrzenie nazw", "översatte namnrymder", "переведены пространства имён", "名前空間を翻訳", "翻译命名空间", "ترجمة النطاقات", "menerjemahkan ruang nama"]),
    ("opmaak kopjes", ["heading spacing", "Überschriften formatiert", "mise en forme des titres de section", "formato de los títulos de sección", "formattazione dei titoli di sezione", "formatação dos títulos de secção", "formatowanie nagłówków", "formaterade rubriker", "оформление заголовков", "見出しの書式", "标题格式", "تنسيق العناوين", "format judul bagian"]),
    ("spaties in sjablonen", ["spaces in templates", "Leerzeichen in Vorlagen", "espaces dans les modèles", "espacios en las plantillas", "spazi nei template", "espaços nas predefinições", "spacje w szablonach", "mellanslag i mallar", "пробелы в шаблонах", "テンプレート内の空白", "模板中的空格", "المسافات في القوالب", "spasi dalam templat"]),
    ("wikisyntaxis hersteld", ["repaired wiki syntax", "Wikisyntax korrigiert", "syntaxe wiki corrigée", "sintaxis wiki corregida", "corretta sintassi wiki", "sintaxe wiki corrigida", "poprawiono składnię wiki", "rättade wikisyntax", "исправлена вики-разметка", "ウィキ構文を修正", "修正维基语法", "إصلاح صياغة الويكي", "memperbaiki sintaks wiki"]),
    ("link naar zichzelf weg", ["removed link to itself", "Selbstlink entfernt", "lien vers la page elle-même retiré", "eliminado enlace a la propia página", "rimosso autolink", "removida ligação para a própria página", "usunięto link do tej samej strony", "tog bort länk till sidan själv", "удалена ссылка на саму страницу", "自己リンクを除去", "移除自我链接", "إزالة وصلة إلى الصفحة نفسها", "menghapus pranala ke halaman sendiri"]),
    ("titel vet", ["title in bold", "Titel fett", "titre en gras", "título en negrita", "titolo in grassetto", "título em negrito", "pogrubiono tytuł", "titeln i fetstil", "название выделено жирным", "記事名を太字に変更", "标题加粗", "العنوان بخط عريض", "judul ditebalkan"]),
    ("voetnoten na leesteken", ["footnotes after punctuation", "Einzelnachweise nach dem Satzzeichen", "notes après la ponctuation", "referencias tras la puntuación", "note dopo la punteggiatura", "notas após a pontuação", "przypisy po znaku interpunkcyjnym", "fotnoter efter skiljetecken", "сноски после знака препинания", "脚注を句読点の後に移動", "脚注移至标点之后", "المراجع بعد علامات الترقيم", "catatan kaki setelah tanda baca"]),
    ("voetnotenlijst toegevoegd", ["added list of footnotes", "Liste der Einzelnachweise hinzugefügt", "liste des références ajoutée", "añadida lista de referencias", "aggiunto elenco delle note", "adicionada lista de referências", "dodano listę przypisów", "lade till fotnotslista", "добавлен список примечаний", "脚注一覧を追加", "添加脚注列表", "إضافة قائمة المراجع", "menambahkan daftar catatan kaki"]),
    ("bronsjablonen hersteld", ["repaired citation templates", "Zitationsvorlagen korrigiert", "modèles de source corrigés", "plantillas de cita corregidas", "corretti template di citazione", "predefinições de citação corrigidas", "poprawiono szablony cytowania", "rättade källmallar", "исправлены шаблоны источников", "出典テンプレートを修正", "修正引用模板", "إصلاح قوالب الاستشهاد", "memperbaiki templat kutipan"]),
    ("gradentekens", ["degree signs", "Gradzeichen", "symboles de degré", "símbolos de grado", "simboli di grado", "símbolos de grau", "znaki stopnia", "gradtecken", "знаки градуса", "度記号", "度数符号", "علامات الدرجة", "tanda derajat"]),
    ("externe links als lijst", ["external links as a list", "Weblinks als Liste", "liens externes en liste", "enlaces externos en lista", "collegamenti esterni in elenco", "ligações externas em lista", "linki zewnętrzne jako lista", "externa länkar som lista", "внешние ссылки списком", "外部リンクを箇条書きに変更", "外部链接改为列表", "الوصلات الخارجية في قائمة", "pranala luar sebagai daftar"]),
    ("liggende streepjes", ["en dashes", "Halbgeviertstriche", "tirets demi-cadratins", "semirrayas", "trattini medi", "meias-riscas", "półpauzy", "tankstreck", "короткие тире", "enダッシュ", "连接号", "شرطات متوسطة", "tanda pisah"]),
    ("harde spaties", ["non-breaking spaces", "geschützte Leerzeichen", "espaces insécables", "espacios de no separación", "spazi unificatori", "espaços inseparáveis", "twarde spacje", "hårda mellanslag", "неразрывные пробелы", "改行しない空白", "不换行空格", "مسافات غير منقسمة", "spasi takputus"]),
    ("Engelse datums", ["date format", "Datumsformat", "format des dates", "formato de fechas", "formato delle date", "formato de datas", "format dat", "datumformat", "формат дат", "日付の書式", "日期格式", "تنسيق التواريخ", "format tanggal"]),
    ("opmaak categorieën", ["category layout", "Kategorien formatiert", "mise en forme des catégories", "formato de las categorías", "formattazione delle categorie", "formatação das categorias", "formatowanie kategorii", "formaterade kategorier", "оформление категорий", "カテゴリの書式", "分类格式", "تنسيق التصنيفات", "format kategori"]),
    ("categorieën onderaan", ["categories at the end", "Kategorien ans Ende", "catégories en fin de page", "categorías al final", "categorie in fondo", "categorias no fim", "kategorie na końcu", "kategorier sist", "категории в конце", "カテゴリを末尾に移動", "分类移至末尾", "التصنيفات في النهاية", "kategori di akhir"]),
    ("witruimte aangepast", ["whitespace", "Leerraum", "espaces", "espacios", "spazi", "espaços", "odstępy", "blanktecken", "пробелы", "空白", "空白", "مسافات", "spasi"]),
    // The other steps of a task.
    ("witruimte aangepast", ["whitespace", "Leerraum", "espaces", "espacios", "spazi", "espaços", "odstępy", "blanktecken", "пробелы", "空白", "空白", "مسافات", "spasi"]),
    ("tekst aangepast", ["changed text", "Text geändert", "texte modifié", "texto modificado", "testo modificato", "texto alterado", "zmieniono tekst", "ändrade text", "изменён текст", "文章を変更", "修改文字", "تعديل النص", "mengubah teks"]),
    ("bewerkt met een script", ["edited with a script", "mit einem Skript bearbeitet", "modifié avec un script", "editado con un script", "modificato con uno script", "editado com um script", "edycja za pomocą skryptu", "redigerat med ett skript", "правка с помощью скрипта", "スクリプトによる編集", "使用脚本编辑", "تعديل باستخدام سكربت", "disunting dengan skrip"]),
    ("tekst vooraan toegevoegd", ["added text at the top", "Text am Anfang hinzugefügt", "texte ajouté au début", "añadido texto al principio", "aggiunto testo all'inizio", "adicionado texto no início", "dodano tekst na początku", "lade till text i början", "добавлен текст в начало", "冒頭に文章を追加", "在开头添加文字", "إضافة نص في البداية", "menambahkan teks di awal"]),
    ("tekst achteraan toegevoegd", ["added text at the end", "Text am Ende hinzugefügt", "texte ajouté à la fin", "añadido texto al final", "aggiunto testo alla fine", "adicionado texto no fim", "dodano tekst na końcu", "lade till text i slutet", "добавлен текст в конец", "末尾に文章を追加", "在末尾添加文字", "إضافة نص في النهاية", "menambahkan teks di akhir"]),
    ("archieflink voor 1 dode link", ["archive link for 1 dead link", "Archivlink für 1 defekten Weblink", "lien d'archive pour 1 lien mort", "enlace de archivo para 1 enlace roto", "link archiviato per 1 collegamento interrotto", "ligação de arquivo para 1 ligação inativa", "dodano archiwum martwego linku", "arkivlänk för 1 död länk", "архивная ссылка для 1 мёртвой ссылки", "リンク切れ1件にアーカイブを追加", "为1个失效链接添加存档", "رابط أرشيف لوصلة مكسورة واحدة", "pranala arsip untuk 1 pranala mati"]),
    ("archieflinks voor {0} dode links", ["archive links for {0} dead links", "Archivlinks für {0} defekte Weblinks", "liens d'archive pour {0} liens morts", "enlaces de archivo para {0} enlaces rotos", "link archiviati per {0} collegamenti interrotti", "ligações de arquivo para {0} ligações inativas", "dodano archiwa martwych linków: {0}", "arkivlänkar för {0} döda länkar", "архивные ссылки для мёртвых ссылок: {0}", "リンク切れ{0}件にアーカイブを追加", "为{0}个失效链接添加存档", "روابط أرشيف للوصلات المكسورة: {0}", "pranala arsip untuk {0} pranala mati"]),
    // Ticking off a problem list, and going back.
    ("1 afgehandelde pagina doorgestreept", ["1 done page struck through", "1 erledigte Seite durchgestrichen", "1 page traitée barrée", "1 página resuelta tachada", "1 pagina completata barrata", "1 página resolvida riscada", "skreślono załatwione strony: 1", "strök 1 åtgärdad sida", "зачёркнуто обработанных страниц: 1", "対応済みの1ページに取り消し線", "划去1个已处理页面", "شطب الصفحات المنجزة: 1", "mencoret 1 halaman yang selesai"]),
    ("{0} afgehandelde pagina's doorgestreept", ["{0} done pages struck through", "{0} erledigte Seiten durchgestrichen", "{0} pages traitées barrées", "{0} páginas resueltas tachadas", "{0} pagine completate barrate", "{0} páginas resolvidas riscadas", "skreślono załatwione strony: {0}", "strök {0} åtgärdade sidor", "зачёркнуто обработанных страниц: {0}", "対応済みの{0}ページに取り消し線", "划去{0}个已处理页面", "شطب الصفحات المنجزة: {0}", "mencoret {0} halaman yang selesai"]),
    ("1 afgehandelde pagina van de lijst gehaald", ["1 done page removed from the list", "1 erledigte Seite von der Liste entfernt", "1 page traitée retirée de la liste", "1 página resuelta eliminada de la lista", "1 pagina completata rimossa dall'elenco", "1 página resolvida removida da lista", "usunięto z listy załatwione strony: 1", "tog bort 1 åtgärdad sida från listan", "удалено из списка обработанных страниц: 1", "対応済みの1ページを一覧から除去", "从列表移除1个已处理页面", "إزالة الصفحات المنجزة من القائمة: 1", "menghapus 1 halaman yang selesai dari daftar"]),
    ("{0} afgehandelde pagina's van de lijst gehaald", ["{0} done pages removed from the list", "{0} erledigte Seiten von der Liste entfernt", "{0} pages traitées retirées de la liste", "{0} páginas resueltas eliminadas de la lista", "{0} pagine completate rimosse dall'elenco", "{0} páginas resolvidas removidas da lista", "usunięto z listy załatwione strony: {0}", "tog bort {0} åtgärdade sidor från listan", "удалено из списка обработанных страниц: {0}", "対応済みの{0}ページを一覧から除去", "从列表移除{0}个已处理页面", "إزالة الصفحات المنجزة من القائمة: {0}", "menghapus {0} halaman yang selesai dari daftar"]),
    ("Eigen bewerking teruggedraaid", ["Reverted own edit", "Eigene Bearbeitung zurückgesetzt", "Annulation de ma propre modification", "Revertida edición propia", "Annullata modifica propria", "Revertida edição própria", "Wycofano własną edycję", "Återställde egen redigering", "Отмена собственной правки", "自分の編集を差し戻し", "回退自己的编辑", "التراجع عن تعديلي", "Mengembalikan suntingan sendiri"]),
    // {0} is the number of the revision and {1} the user. Every wiki knows the English name of the page.
    ("Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid", ["Undid revision {0} by [[Special:Contributions/{1}|{1}]]", "Änderung {0} von [[Special:Contributions/{1}|{1}]] rückgängig gemacht", "Annulation de la modification {0} de [[Special:Contributions/{1}|{1}]]", "Deshecha la edición {0} de [[Special:Contributions/{1}|{1}]]", "Annullata la modifica {0} di [[Special:Contributions/{1}|{1}]]", "Desfeita a edição {0} de [[Special:Contributions/{1}|{1}]]", "Anulowano wersję {0} autorstwa [[Special:Contributions/{1}|{1}]]", "Gjorde version {0} av [[Special:Contributions/{1}|{1}]] ogjord", "Отмена правки {0}, сделанной [[Special:Contributions/{1}|{1}]]", "[[Special:Contributions/{1}|{1}]] による版 {0} を取り消し", "撤销[[Special:Contributions/{1}|{1}]]的版本{0}", "التراجع عن التعديل {0} بواسطة [[Special:Contributions/{1}|{1}]]", "Membatalkan revisi {0} oleh [[Special:Contributions/{1}|{1}]]"]),
    // Templates, files and categories.
    ("sjabloon {0} verwijderd", ["template {0} removed", "Vorlage {0} entfernt", "modèle {0} retiré", "plantilla {0} eliminada", "template {0} rimosso", "predefinição {0} removida", "usunięto szablon {0}", "tog bort mallen {0}", "удалён шаблон {0}", "テンプレート {0} を除去", "移除模板 {0}", "إزالة قالب {0}", "menghapus templat {0}"]),
    ("sjabloon {0} gesubstitueerd", ["template {0} substituted", "Vorlage {0} substituiert", "modèle {0} substitué", "plantilla {0} sustituida (subst)", "template {0} sostituito (subst)", "predefinição {0} substituída (subst)", "podstawiono szablon {0}", "substituerade mallen {0}", "подстановка шаблона {0}", "テンプレート {0} をsubst展開", "替换引用模板 {0}", "نسخ قالب {0}", "subst templat {0}"]),
    ("sjabloon {0} → {1}", ["template {0} → {1}", "Vorlage {0} → {1}", "modèle {0} → {1}", "plantilla {0} → {1}", "template {0} → {1}", "predefinição {0} → {1}", "szablon {0} → {1}", "mall {0} → {1}", "шаблон {0} → {1}", "テンプレート {0} → {1}", "模板 {0} → {1}", "قالب {0} → {1}", "templat {0} → {1}"]),
    ("sjabloon {0} toegevoegd", ["template {0} added", "Vorlage {0} hinzugefügt", "modèle {0} ajouté", "plantilla {0} añadida", "template {0} aggiunto", "predefinição {0} adicionada", "dodano szablon {0}", "lade till mallen {0}", "добавлен шаблон {0}", "テンプレート {0} を追加", "添加模板 {0}", "إضافة قالب {0}", "menambahkan templat {0}"]),
    ("sjabloon {0} aangevuld", ["template {0} completed", "Vorlage {0} ergänzt", "modèle {0} complété", "plantilla {0} completada", "template {0} completato", "predefinição {0} completada", "uzupełniono szablon {0}", "kompletterade mallen {0}", "дополнен шаблон {0}", "テンプレート {0} を補完", "补充模板 {0}", "استكمال قالب {0}", "melengkapi templat {0}"]),
    ("links naar {0} verwijderd", ["removed links to {0}", "Links auf {0} entfernt", "liens vers {0} retirés", "eliminados enlaces a {0}", "rimossi collegamenti a {0}", "removidas ligações para {0}", "usunięto linki do {0}", "tog bort länkar till {0}", "удалены ссылки на {0}", "{0} へのリンクを除去", "移除指向 {0} 的链接", "إزالة الوصلات إلى {0}", "menghapus pranala ke {0}"]),
    ("bestand {0} verwijderd", ["file {0} removed", "Datei {0} entfernt", "fichier {0} retiré", "archivo {0} eliminado", "file {0} rimosso", "ficheiro {0} removido", "usunięto plik {0}", "tog bort filen {0}", "удалён файл {0}", "ファイル {0} を除去", "移除文件 {0}", "إزالة ملف {0}", "menghapus berkas {0}"]),
    ("bestand {0} in commentaar gezet", ["file {0} commented out", "Datei {0} auskommentiert", "fichier {0} mis en commentaire", "archivo {0} puesto en comentario", "file {0} commentato", "ficheiro {0} posto em comentário", "zakomentowano plik {0}", "kommenterade ut filen {0}", "закомментирован файл {0}", "ファイル {0} をコメントアウト", "注释掉文件 {0}", "تحويل ملف {0} إلى تعليق", "menjadikan berkas {0} komentar"]),
    ("bestand {0} → {1}", ["file {0} → {1}", "Datei {0} → {1}", "fichier {0} → {1}", "archivo {0} → {1}", "file {0} → {1}", "ficheiro {0} → {1}", "plik {0} → {1}", "fil {0} → {1}", "файл {0} → {1}", "ファイル {0} → {1}", "文件 {0} → {1}", "ملف {0} → {1}", "berkas {0} → {1}"]),
    ("categorie {0} verwijderd", ["category {0} removed", "Kategorie {0} entfernt", "catégorie {0} retirée", "categoría {0} eliminada", "categoria {0} rimossa", "categoria {0} removida", "usunięto kategorię {0}", "tog bort kategorin {0}", "удалена категория {0}", "カテゴリ {0} を除去", "移除分类 {0}", "إزالة تصنيف {0}", "menghapus kategori {0}"]),
    ("categorie {0} toegevoegd", ["category {0} added", "Kategorie {0} hinzugefügt", "catégorie {0} ajoutée", "categoría {0} añadida", "categoria {0} aggiunta", "categoria {0} adicionada", "dodano kategorię {0}", "lade till kategorin {0}", "добавлена категория {0}", "カテゴリ {0} を追加", "添加分类 {0}", "إضافة تصنيف {0}", "menambahkan kategori {0}"]),
    ("categorie {0} → {1}", ["category {0} → {1}", "Kategorie {0} → {1}", "catégorie {0} → {1}", "categoría {0} → {1}", "categoria {0} → {1}", "categoria {0} → {1}", "kategoria {0} → {1}", "kategori {0} → {1}", "категория {0} → {1}", "カテゴリ {0} → {1}", "分类 {0} → {1}", "تصنيف {0} → {1}", "kategori {0} → {1}"]),
    // What a rule took away or added, and the parameters of a template.
    ("'{0}' verwijderd", ["'{0}' removed", "'{0}' entfernt", "'{0}' retiré", "'{0}' eliminado", "'{0}' rimosso", "'{0}' removido", "usunięto '{0}'", "tog bort '{0}'", "удалено '{0}'", "'{0}' を除去", "移除'{0}'", "إزالة '{0}'", "menghapus '{0}'"]),
    ("'{0}' toegevoegd", ["'{0}' added", "'{0}' hinzugefügt", "'{0}' ajouté", "'{0}' añadido", "'{0}' aggiunto", "'{0}' adicionado", "dodano '{0}'", "lade till '{0}'", "добавлено '{0}'", "'{0}' を追加", "添加'{0}'", "إضافة '{0}'", "menambahkan '{0}'"]),
    ("{0}: {1} verwijderd", ["{0}: {1} removed", "{0}: {1} entfernt", "{0} : {1} retiré", "{0}: {1} eliminado", "{0}: {1} rimosso", "{0}: {1} removido", "{0}: usunięto {1}", "{0}: tog bort {1}", "{0}: удалено {1}", "{0}: {1} を除去", "{0}: 移除{1}", "{0}: إزالة {1}", "{0}: menghapus {1}"]),
    ("{0}: {1} ingevuld", ["{0}: {1} filled in", "{0}: {1} ausgefüllt", "{0} : {1} renseigné", "{0}: {1} completado", "{0}: {1} compilato", "{0}: {1} preenchido", "{0}: uzupełniono {1}", "{0}: fyllde i {1}", "{0}: заполнено {1}", "{0}: {1} を記入", "{0}: 填写{1}", "{0}: ملء {1}", "{0}: mengisi {1}"]),
];

/// The first words of a list of corrections from a spelling list.
const SPELLING: Phrase = (
    "spelling: ",
    [
        "spelling: ",
        "Rechtschreibung: ",
        "orthographe : ",
        "ortografía: ",
        "ortografia: ",
        "ortografia: ",
        "ortografia: ",
        "stavning: ",
        "орфография: ",
        "表記: ",
        "拼写: ",
        "إملاء: ",
        "ejaan: ",
    ],
);

/// Languages whose readers understand another one that has summaries, as the wikis themselves have it for their messages.
/// Next to those of `wdlang::related`, which also counts for names.
fn understood(language: &str) -> &'static str {
    match language {
        "ab" | "av" | "ba" | "ce" | "cv" | "inh" | "koi" | "krc" | "kv" | "lbe" | "lez" | "mdf"
        | "mhr" | "mrj" | "myv" | "os" | "sah" | "tt" | "tyv" | "udm" | "xal" => "ru",
        "rue" => "uk",
        "be-tarask" => "be",
        "bs" | "sh" => "hr",
        "gag" => "tr",
        "ltg" => "lv",
        "sgs" => "lt",
        "vro" => "et",
        "glk" | "mzn" => "fa",
        "yi" => "he",
        "bh" | "bho" | "mai" | "awa" => "hi",
        "bpy" => "bn",
        "xmf" => "ka",
        "hyw" => "hy",
        "pnt" => "el",
        "rup" => "ro",
        "ay" | "gn" | "lad" | "nah" | "qu" => "es",
        "mwl" => "pt",
        "oc" => "ca",
        "co" | "sc" => "it",
        "frp" | "ht" | "ln" | "wo" => "fr",
        "dsb" | "frr" | "hsb" | "pdc" | "rm" | "stq" => "de",
        "fo" | "kl" => "da",
        "srn" => "nl",
        "ace" | "bug" | "map-bms" => "id",
        "lzh" | "za" => "zh",
        _ => "",
    }
}
/// The first of these languages that the app has summaries in: the language itself, or one that its readers understand.
pub fn known(language: &str) -> &'static str {
    let language = crate::wdlang::code(language);
    std::iter::once(language)
        .chain(crate::wdlang::related(language).iter().copied())
        .chain([understood(language)])
        .find_map(|l| {
            let more = MORE.iter().chain(FURTHER).map(|m| m.0);
            let mut all = LANGUAGES.into_iter().chain(["nl"]).chain(more);
            all.find(|x| *x == l)
        })
        .unwrap_or("en")
}
/// `n` is the place in `PHRASES`; the one behind the last is `SPELLING`.
fn in_language(n: usize, language: &str) -> &'static str {
    if let Some(m) = MORE.iter().chain(FURTHER).find(|m| m.0 == language) {
        return m.1[n];
    }
    let (dutch, texts) = PHRASES.get(n).unwrap_or(&SPELLING);
    if language == "nl" {
        return dutch;
    }
    // English is the first column.
    texts[LANGUAGES.iter().position(|l| *l == language).unwrap_or(0)]
}
/// Every text in English, with the one in this language or a language that its readers understand.
pub fn all(language: &str) -> Vec<(&'static str, &'static str)> {
    let language = known(language);
    (0..=PHRASES.len())
        .map(|n| (in_language(n, "en"), in_language(n, language)))
        .collect()
}
/// The text for a wiki in this language. What the user chose comes first.
fn written(n: usize, language: &str) -> &'static str {
    crate::wording::own(language, in_language(n, "en"))
        .unwrap_or_else(|| in_language(n, known(language)))
}

/// Puts the values in the places {0} and {1}. In one pass, so a value may contain such a mark itself.
fn fill(pattern: &str, values: &[&str]) -> String {
    let mut out = String::new();
    for (n, part) in pattern.split('{').enumerate() {
        match part.split_once('}') {
            Some((number, rest)) if n > 0 => {
                let value = number.parse().ok().and_then(|i: usize| values.get(i));
                out.push_str(value.copied().unwrap_or(""));
                out.push_str(rest);
            }
            _ => out.push_str(part),
        }
    }
    out
}

/// The values of {0} and {1}, if the text has the form of this pattern.
fn values<'a>(pattern: &str, text: &'a str) -> Option<Vec<&'a str>> {
    let mut parts = pattern
        .split('{')
        .enumerate()
        .map(|(n, p)| if n == 0 { p } else { &p[2..] });
    let mut rest = text.strip_prefix(parts.next()?)?;
    let parts: Vec<&str> = parts.collect();
    let Some((last, middle)) = parts.split_last() else {
        return rest.is_empty().then(Vec::new);
    };
    let mut out = vec![];
    for m in middle {
        let (value, behind) = rest.split_once(m)?;
        out.push(value);
        rest = behind;
    }
    out.push(rest.strip_suffix(last)?);
    Some(out)
}

/// "… (3×)" in two parts.
fn times(a: &str) -> Option<(&str, &str)> {
    let (what, times) = a.rsplit_once(" (")?;
    let n = times.strip_suffix("×)")?;
    n.bytes()
        .all(|b| b.is_ascii_digit())
        .then_some((what, times))
}

/// A description by the app in the language of the wiki. Your own descriptions stay as they are.
pub fn translate(action: &str, language: &str) -> String {
    if let Some((what, times)) = times(action) {
        return format!("{} ({times}", translate(what, language));
    }
    if let Some(list) = action.strip_prefix(SPELLING.0) {
        return format!("{}{list}", written(PHRASES.len(), language));
    }
    PHRASES
        .iter()
        .enumerate()
        .find_map(|(n, p)| {
            let found = values(p.1[0], action).or_else(|| values(p.0, action))?;
            Some(fill(written(n, language), &found))
        })
        .unwrap_or_else(|| action.into())
}

/// The summary for undoing somebody's edit, for a wiki that does not give its own text.
pub fn undone(rev: i64, user: &str, language: &str) -> String {
    translate(
        &format!("Undid revision {rev} by [[Special:Contributions/{user}|{user}]]"),
        language,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A place that is missing or typed wrongly would lose a title in the summary.
    #[test]
    fn every_language_has_the_same_places() {
        assert_eq!(PHRASES.len() + 1, super::super::phrases_more::COUNT);
        for (n, (dutch, _)) in PHRASES.iter().enumerate() {
            for language in LANGUAGES
                .iter()
                .copied()
                .chain(MORE.iter().chain(FURTHER).map(|m| m.0))
            {
                let text = in_language(n, language);
                assert!(!text.is_empty(), "{language}: {dutch}");
                for place in ["{0}", "{1}"] {
                    assert_eq!(
                        dutch.contains(place),
                        text.contains(place),
                        "{language}: {text}"
                    );
                }
                assert_eq!(
                    text.matches('{').count(),
                    dutch.matches('{').count(),
                    "{text}"
                );
            }
        }
    }

    #[test]
    fn summaries_in_the_language_of_the_wiki() {
        for (language, action, expected) in [
            ("nl", "categorie A verwijderd", "categorie A verwijderd"),
            ("de", "categorie A verwijderd", "Kategorie A entfernt"),
            ("pl", "sjabloon A → B (2×)", "szablon A → B (2×)"),
            ("fr", "Infobox: naam ingevuld", "Infobox : naam renseigné"),
            ("sv", "'x: y' toegevoegd", "lade till 'x: y'"),
            (
                "ja",
                "archieflinks voor 3 dode links",
                "リンク切れ3件にアーカイブを追加",
            ),
            ("es", "spelling: a → b, c → d", "ortografía: a → b, c → d"),
            (
                "ru",
                "2 afgehandelde pagina's van de lijst gehaald",
                "удалено из списка обработанных страниц: 2",
            ),
            // A language without its own column, and a description by the user.
            ("ga", "titel vet", "title in bold"),
            ("sr", "titel vet", "наслов подебљан"),
            ("bs", "titel vet", "naslov podebljan"),
            ("tt", "titel vet", "название выделено жирным"),
            ("tr", "titel vet", "başlık kalın yapıldı"),
            ("no", "categorie A verwijderd", "fjernet kategori A"),
            ("uk", "spelling: a → b", "правопис: a → b"),
            // Languages whose readers understand another one.
            ("als", "categorie A verwijderd", "Kategorie A entfernt"),
            ("li", "titel vet", "titel vet"),
            ("de", "Jan verwijderd", "Jan verwijderd"),
            ("de", "bestand {1}.jpg verwijderd", "Datei {1}.jpg entfernt"),
        ] {
            assert_eq!(translate(action, language), expected);
        }
    }

    #[test]
    fn undoing_names_the_user() {
        assert_eq!(
            undone(7, "X", "xx"),
            "Undid revision 7 by [[Special:Contributions/X|X]]"
        );
        assert_eq!(
            undone(7, "X", "de"),
            "Änderung 7 von [[Special:Contributions/X|X]] rückgängig gemacht"
        );
        assert_eq!(
            undone(7, "X", "nl"),
            "Wijziging 7 door [[Speciaal:Bijdragen/X|X]] teruggedraaid"
        );
    }
}
