//! The summaries of `phrases.rs` in sixteen more languages, in the same order. The last one is what comes before a list of corrected spellings.
//! Written without somebody who speaks them; a correction is welcome.

pub const COUNT: usize = 63;

#[rustfmt::skip]
pub const MORE: &[(&str, [&str; COUNT])] = &[
    ("uk", [
        "виправлено зовнішні посилання", // externe links hersteld
        "виправлено вебадреси", // webadressen hersteld
        "адресу Вікіпедії замінено внутрішнім посиланням", // Wikipedia-adres als gewone link
        "формат ISBN", // ISBN-notatie
        "прибрано пробіл перед приміткою", // spatie voor voetnoot weg
        "прибрано повторну категорію", // dubbele categorie weg
        "об'єднано однакові примітки", // dubbele voetnoten samengevoegd
        "формат дати", // datumnotatie
        "дати в джерелах", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "виправлено розриви рядків", // regeleinden hersteld
        "прибрано повторене слово", // dubbel woord weg
        "HTML замінено вікірозміткою", // HTML-opmaak als wikitekst
        "замінено коди символів", // tekencodes vervangen
        "посилання зроблено читабельними", // links leesbaar gemaakt
        "спрощено посилання", // links vereenvoudigd
        "перекладено простори назв", // naamruimten vertaald
        "оформлення заголовків", // opmaak kopjes
        "пробіли в шаблонах", // spaties in sjablonen
        "виправлено вікісинтаксис", // wikisyntaxis hersteld
        "прибрано посилання на саму себе", // link naar zichzelf weg
        "назву виділено жирним", // titel vet
        "примітки після розділових знаків", // voetnoten na leesteken
        "додано список приміток", // voetnotenlijst toegevoegd
        "виправлено шаблони джерел", // bronsjablonen hersteld
        "знаки градуса", // gradentekens
        "зовнішні посилання списком", // externe links als lijst
        "тире в діапазонах", // liggende streepjes
        "нерозривні пробіли", // harde spaties
        "формат дати", // Engelse datums
        "оформлення категорій", // opmaak categorieën
        "категорії наприкінці", // categorieën onderaan
        "пробіли", // whitespace
        "пробіли", // witruimte aangepast
        "змінено текст", // tekst aangepast
        "відредаговано скриптом", // bewerkt met een script
        "додано текст на початку", // tekst vooraan toegevoegd
        "додано текст наприкінці", // tekst achteraan toegevoegd
        "архівне посилання для 1 мертвого посилання", // archieflink voor 1 dode link
        "архівні посилання для мертвих посилань: {0}", // archieflinks voor {0} dode links
        "викреслено 1 опрацьовану сторінку", // 1 afgehandelde pagina doorgestreept
        "викреслено опрацьовані сторінки: {0}", // {0} afgehandelde pagina's doorgestreept
        "1 опрацьовану сторінку вилучено зі списку", // 1 afgehandelde pagina van de lijst gehaald
        "опрацьовані сторінки вилучено зі списку: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Скасовано власне редагування", // Eigen bewerking teruggedraaid
        "Скасовано редагування {0} користувача [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "вилучено шаблон {0}", // sjabloon {0} verwijderd
        "підставлено шаблон {0}", // sjabloon {0} gesubstitueerd
        "шаблон {0} → {1}", // sjabloon {0} → {1}
        "додано шаблон {0}", // sjabloon {0} toegevoegd
        "доповнено шаблон {0}", // sjabloon {0} aangevuld
        "вилучено посилання на {0}", // links naar {0} verwijderd
        "вилучено файл {0}", // bestand {0} verwijderd
        "файл {0} закоментовано", // bestand {0} in commentaar gezet
        "файл {0} → {1}", // bestand {0} → {1}
        "вилучено категорію {0}", // categorie {0} verwijderd
        "додано категорію {0}", // categorie {0} toegevoegd
        "категорія {0} → {1}", // categorie {0} → {1}
        "вилучено '{0}'", // '{0}' verwijderd
        "додано '{0}'", // '{0}' toegevoegd
        "{0}: вилучено {1}", // {0}: {1} verwijderd
        "{0}: заповнено {1}", // {0}: {1} ingevuld
        "правопис: ", // spelling: 
    ]),
    ("ca", [
        "enllaços externs corregits", // externe links hersteld
        "adreces web corregides", // webadressen hersteld
        "adreça de la Viquipèdia com a enllaç intern", // Wikipedia-adres als gewone link
        "format de l'ISBN", // ISBN-notatie
        "espai abans de la referència eliminat", // spatie voor voetnoot weg
        "categoria duplicada eliminada", // dubbele categorie weg
        "referències duplicades fusionades", // dubbele voetnoten samengevoegd
        "format de data", // datumnotatie
        "dates a les referències", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "salts de línia corregits", // regeleinden hersteld
        "paraula repetida eliminada", // dubbel woord weg
        "HTML a wikitext", // HTML-opmaak als wikitekst
        "codis de caràcter substituïts", // tekencodes vervangen
        "enllaços llegibles", // links leesbaar gemaakt
        "enllaços simplificats", // links vereenvoudigd
        "espais de noms traduïts", // naamruimten vertaald
        "format dels encapçalaments", // opmaak kopjes
        "espais a les plantilles", // spaties in sjablonen
        "sintaxi wiki corregida", // wikisyntaxis hersteld
        "enllaç a si mateix eliminat", // link naar zichzelf weg
        "títol en negreta", // titel vet
        "referències després de la puntuació", // voetnoten na leesteken
        "llista de referències afegida", // voetnotenlijst toegevoegd
        "plantilles de citació corregides", // bronsjablonen hersteld
        "símbols de grau", // gradentekens
        "enllaços externs en llista", // externe links als lijst
        "guionets d'interval", // liggende streepjes
        "espais no separables", // harde spaties
        "format de data", // Engelse datums
        "format de les categories", // opmaak categorieën
        "categories al final", // categorieën onderaan
        "espais en blanc", // whitespace
        "espais en blanc", // witruimte aangepast
        "text modificat", // tekst aangepast
        "editat amb un script", // bewerkt met een script
        "text afegit al principi", // tekst vooraan toegevoegd
        "text afegit al final", // tekst achteraan toegevoegd
        "enllaç d'arxiu per a 1 enllaç trencat", // archieflink voor 1 dode link
        "enllaços d'arxiu per a {0} enllaços trencats", // archieflinks voor {0} dode links
        "1 pàgina feta ratllada", // 1 afgehandelde pagina doorgestreept
        "{0} pàgines fetes ratllades", // {0} afgehandelde pagina's doorgestreept
        "1 pàgina feta treta de la llista", // 1 afgehandelde pagina van de lijst gehaald
        "{0} pàgines fetes tretes de la llista", // {0} afgehandelde pagina's van de lijst gehaald
        "Edició pròpia revertida", // Eigen bewerking teruggedraaid
        "Desfeta la revisió {0} de [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "plantilla {0} eliminada", // sjabloon {0} verwijderd
        "plantilla {0} substituïda", // sjabloon {0} gesubstitueerd
        "plantilla {0} → {1}", // sjabloon {0} → {1}
        "plantilla {0} afegida", // sjabloon {0} toegevoegd
        "plantilla {0} completada", // sjabloon {0} aangevuld
        "enllaços a {0} eliminats", // links naar {0} verwijderd
        "fitxer {0} eliminat", // bestand {0} verwijderd
        "fitxer {0} comentat", // bestand {0} in commentaar gezet
        "fitxer {0} → {1}", // bestand {0} → {1}
        "categoria {0} eliminada", // categorie {0} verwijderd
        "categoria {0} afegida", // categorie {0} toegevoegd
        "categoria {0} → {1}", // categorie {0} → {1}
        "'{0}' eliminat", // '{0}' verwijderd
        "'{0}' afegit", // '{0}' toegevoegd
        "{0}: {1} eliminat", // {0}: {1} verwijderd
        "{0}: {1} emplenat", // {0}: {1} ingevuld
        "ortografia: ", // spelling: 
    ]),
    ("cs", [
        "opraveny externí odkazy", // externe links hersteld
        "opraveny webové adresy", // webadressen hersteld
        "adresa Wikipedie jako interní odkaz", // Wikipedia-adres als gewone link
        "formát ISBN", // ISBN-notatie
        "odstraněna mezera před poznámkou", // spatie voor voetnoot weg
        "odstraněna duplicitní kategorie", // dubbele categorie weg
        "sloučeny duplicitní reference", // dubbele voetnoten samengevoegd
        "formát data", // datumnotatie
        "data v citacích", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "opraveny konce řádků", // regeleinden hersteld
        "odstraněno zdvojené slovo", // dubbel woord weg
        "HTML na wikitext", // HTML-opmaak als wikitekst
        "nahrazeny kódy znaků", // tekencodes vervangen
        "čitelné odkazy", // links leesbaar gemaakt
        "zjednodušeny odkazy", // links vereenvoudigd
        "přeloženy jmenné prostory", // naamruimten vertaald
        "úprava nadpisů", // opmaak kopjes
        "mezery v šablonách", // spaties in sjablonen
        "opravena wikisyntaxe", // wikisyntaxis hersteld
        "odstraněn odkaz na sebe", // link naar zichzelf weg
        "název tučně", // titel vet
        "reference za interpunkcí", // voetnoten na leesteken
        "přidán seznam referencí", // voetnotenlijst toegevoegd
        "opraveny citační šablony", // bronsjablonen hersteld
        "znaky stupňů", // gradentekens
        "externí odkazy jako seznam", // externe links als lijst
        "pomlčky v rozsazích", // liggende streepjes
        "pevné mezery", // harde spaties
        "formát data", // Engelse datums
        "úprava kategorií", // opmaak categorieën
        "kategorie na konec", // categorieën onderaan
        "mezery", // whitespace
        "mezery", // witruimte aangepast
        "změněn text", // tekst aangepast
        "upraveno skriptem", // bewerkt met een script
        "přidán text na začátek", // tekst vooraan toegevoegd
        "přidán text na konec", // tekst achteraan toegevoegd
        "archivní odkaz pro 1 nefunkční odkaz", // archieflink voor 1 dode link
        "archivní odkazy pro nefunkční odkazy: {0}", // archieflinks voor {0} dode links
        "přeškrtnuta 1 hotová stránka", // 1 afgehandelde pagina doorgestreept
        "přeškrtnuto hotových stránek: {0}", // {0} afgehandelde pagina's doorgestreept
        "1 hotová stránka odstraněna ze seznamu", // 1 afgehandelde pagina van de lijst gehaald
        "ze seznamu odstraněno hotových stránek: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Vrácena vlastní editace", // Eigen bewerking teruggedraaid
        "Zrušena verze {0} od uživatele [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "odstraněna šablona {0}", // sjabloon {0} verwijderd
        "substituována šablona {0}", // sjabloon {0} gesubstitueerd
        "šablona {0} → {1}", // sjabloon {0} → {1}
        "přidána šablona {0}", // sjabloon {0} toegevoegd
        "doplněna šablona {0}", // sjabloon {0} aangevuld
        "odstraněny odkazy na {0}", // links naar {0} verwijderd
        "odstraněn soubor {0}", // bestand {0} verwijderd
        "soubor {0} zakomentován", // bestand {0} in commentaar gezet
        "soubor {0} → {1}", // bestand {0} → {1}
        "odstraněna kategorie {0}", // categorie {0} verwijderd
        "přidána kategorie {0}", // categorie {0} toegevoegd
        "kategorie {0} → {1}", // categorie {0} → {1}
        "odstraněno '{0}'", // '{0}' verwijderd
        "přidáno '{0}'", // '{0}' toegevoegd
        "{0}: odstraněno {1}", // {0}: {1} verwijderd
        "{0}: vyplněno {1}", // {0}: {1} ingevuld
        "pravopis: ", // spelling: 
    ]),
    ("fi", [
        "korjattu ulkoisia linkkejä", // externe links hersteld
        "korjattu verkko-osoitteita", // webadressen hersteld
        "Wikipedian osoite sisäiseksi linkiksi", // Wikipedia-adres als gewone link
        "ISBN-muoto", // ISBN-notatie
        "poistettu väli viitteen edestä", // spatie voor voetnoot weg
        "poistettu kahdentunut luokka", // dubbele categorie weg
        "yhdistetty samat viitteet", // dubbele voetnoten samengevoegd
        "päivämäärän muoto", // datumnotatie
        "viitteiden päivämäärät", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "korjattu rivinvaihtoja", // regeleinden hersteld
        "poistettu toistuva sana", // dubbel woord weg
        "HTML wikitekstiksi", // HTML-opmaak als wikitekst
        "korvattu merkkikoodeja", // tekencodes vervangen
        "linkit luettaviksi", // links leesbaar gemaakt
        "yksinkertaistettu linkkejä", // links vereenvoudigd
        "käännetty nimiavaruuksia", // naamruimten vertaald
        "otsikoiden muotoilu", // opmaak kopjes
        "mallineiden välilyönnit", // spaties in sjablonen
        "korjattu wikisyntaksia", // wikisyntaxis hersteld
        "poistettu linkki sivuun itseensä", // link naar zichzelf weg
        "nimi lihavoitu", // titel vet
        "viitteet välimerkkien jälkeen", // voetnoten na leesteken
        "lisätty viiteluettelo", // voetnotenlijst toegevoegd
        "korjattu viitemallineita", // bronsjablonen hersteld
        "astemerkit", // gradentekens
        "ulkoiset linkit luetteloksi", // externe links als lijst
        "ajatusviivat", // liggende streepjes
        "sitovat välilyönnit", // harde spaties
        "päivämäärän muoto", // Engelse datums
        "luokkien muotoilu", // opmaak categorieën
        "luokat loppuun", // categorieën onderaan
        "tyhjätila", // whitespace
        "tyhjätila", // witruimte aangepast
        "muutettu tekstiä", // tekst aangepast
        "muokattu skriptillä", // bewerkt met een script
        "lisätty tekstiä alkuun", // tekst vooraan toegevoegd
        "lisätty tekstiä loppuun", // tekst achteraan toegevoegd
        "arkistolinkki 1 kuolleelle linkille", // archieflink voor 1 dode link
        "arkistolinkki {0} kuolleelle linkille", // archieflinks voor {0} dode links
        "1 käsitelty sivu yliviivattu", // 1 afgehandelde pagina doorgestreept
        "{0} käsiteltyä sivua yliviivattu", // {0} afgehandelde pagina's doorgestreept
        "1 käsitelty sivu poistettu luettelosta", // 1 afgehandelde pagina van de lijst gehaald
        "{0} käsiteltyä sivua poistettu luettelosta", // {0} afgehandelde pagina's van de lijst gehaald
        "Kumottu oma muokkaus", // Eigen bewerking teruggedraaid
        "Kumottu käyttäjän [[Special:Contributions/{1}|{1}]] muokkaus {0}", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "poistettu malline {0}", // sjabloon {0} verwijderd
        "substituoitu malline {0}", // sjabloon {0} gesubstitueerd
        "malline {0} → {1}", // sjabloon {0} → {1}
        "lisätty malline {0}", // sjabloon {0} toegevoegd
        "täydennetty malline {0}", // sjabloon {0} aangevuld
        "poistettu linkit kohteeseen {0}", // links naar {0} verwijderd
        "poistettu tiedosto {0}", // bestand {0} verwijderd
        "tiedosto {0} kommentoitu pois", // bestand {0} in commentaar gezet
        "tiedosto {0} → {1}", // bestand {0} → {1}
        "poistettu luokka {0}", // categorie {0} verwijderd
        "lisätty luokka {0}", // categorie {0} toegevoegd
        "luokka {0} → {1}", // categorie {0} → {1}
        "poistettu '{0}'", // '{0}' verwijderd
        "lisätty '{0}'", // '{0}' toegevoegd
        "{0}: poistettu {1}", // {0}: {1} verwijderd
        "{0}: täytetty {1}", // {0}: {1} ingevuld
        "oikeinkirjoitus: ", // spelling: 
    ]),
    ("hu", [
        "külső hivatkozások javítása", // externe links hersteld
        "webcímek javítása", // webadressen hersteld
        "Wikipédia-cím belső hivatkozásként", // Wikipedia-adres als gewone link
        "ISBN-formátum", // ISBN-notatie
        "lábjegyzet előtti szóköz törölve", // spatie voor voetnoot weg
        "ismétlődő kategória törölve", // dubbele categorie weg
        "azonos lábjegyzetek összevonva", // dubbele voetnoten samengevoegd
        "dátumformátum", // datumnotatie
        "dátumok a forrásokban", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "sortörések javítása", // regeleinden hersteld
        "ismétlődő szó törölve", // dubbel woord weg
        "HTML wikiszöveggé alakítva", // HTML-opmaak als wikitekst
        "karakterkódok cserélve", // tekencodes vervangen
        "olvasható hivatkozások", // links leesbaar gemaakt
        "hivatkozások egyszerűsítve", // links vereenvoudigd
        "névterek lefordítva", // naamruimten vertaald
        "szakaszcímek formázása", // opmaak kopjes
        "szóközök a sablonokban", // spaties in sjablonen
        "wikiszintaxis javítása", // wikisyntaxis hersteld
        "önmagára mutató hivatkozás törölve", // link naar zichzelf weg
        "cím félkövérrel", // titel vet
        "lábjegyzetek az írásjelek után", // voetnoten na leesteken
        "lábjegyzetlista hozzáadva", // voetnotenlijst toegevoegd
        "forrássablonok javítása", // bronsjablonen hersteld
        "fokjelek", // gradentekens
        "külső hivatkozások listaként", // externe links als lijst
        "nagykötőjelek", // liggende streepjes
        "nem törhető szóközök", // harde spaties
        "dátumformátum", // Engelse datums
        "kategóriák formázása", // opmaak categorieën
        "kategóriák a végére", // categorieën onderaan
        "szóközök", // whitespace
        "szóközök", // witruimte aangepast
        "szöveg módosítva", // tekst aangepast
        "szkripttel szerkesztve", // bewerkt met een script
        "szöveg hozzáadva az elejére", // tekst vooraan toegevoegd
        "szöveg hozzáadva a végére", // tekst achteraan toegevoegd
        "archív hivatkozás 1 halott linkhez", // archieflink voor 1 dode link
        "archív hivatkozás {0} halott linkhez", // archieflinks voor {0} dode links
        "1 elintézett lap áthúzva", // 1 afgehandelde pagina doorgestreept
        "{0} elintézett lap áthúzva", // {0} afgehandelde pagina's doorgestreept
        "1 elintézett lap levéve a listáról", // 1 afgehandelde pagina van de lijst gehaald
        "{0} elintézett lap levéve a listáról", // {0} afgehandelde pagina's van de lijst gehaald
        "Saját szerkesztés visszavonva", // Eigen bewerking teruggedraaid
        "Visszavonva [[Special:Contributions/{1}|{1}]] szerkesztése (oldid: {0})", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "sablon törölve: {0}", // sjabloon {0} verwijderd
        "sablon beillesztve (subst): {0}", // sjabloon {0} gesubstitueerd
        "sablon: {0} → {1}", // sjabloon {0} → {1}
        "sablon hozzáadva: {0}", // sjabloon {0} toegevoegd
        "sablon kiegészítve: {0}", // sjabloon {0} aangevuld
        "hivatkozások törölve ide: {0}", // links naar {0} verwijderd
        "fájl törölve: {0}", // bestand {0} verwijderd
        "fájl megjegyzésbe téve: {0}", // bestand {0} in commentaar gezet
        "fájl: {0} → {1}", // bestand {0} → {1}
        "kategória törölve: {0}", // categorie {0} verwijderd
        "kategória hozzáadva: {0}", // categorie {0} toegevoegd
        "kategória: {0} → {1}", // categorie {0} → {1}
        "törölve: '{0}'", // '{0}' verwijderd
        "hozzáadva: '{0}'", // '{0}' toegevoegd
        "{0}: {1} törölve", // {0}: {1} verwijderd
        "{0}: {1} kitöltve", // {0}: {1} ingevuld
        "helyesírás: ", // spelling: 
    ]),
    ("tr", [
        "dış bağlantılar düzeltildi", // externe links hersteld
        "web adresleri düzeltildi", // webadressen hersteld
        "Vikipedi adresi iç bağlantı yapıldı", // Wikipedia-adres als gewone link
        "ISBN biçimi", // ISBN-notatie
        "dipnottan önceki boşluk kaldırıldı", // spatie voor voetnoot weg
        "yinelenen kategori kaldırıldı", // dubbele categorie weg
        "yinelenen kaynaklar birleştirildi", // dubbele voetnoten samengevoegd
        "tarih biçimi", // datumnotatie
        "kaynaklardaki tarihler", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "satır sonları düzeltildi", // regeleinden hersteld
        "yinelenen sözcük kaldırıldı", // dubbel woord weg
        "HTML vikimetne çevrildi", // HTML-opmaak als wikitekst
        "karakter kodları değiştirildi", // tekencodes vervangen
        "okunabilir bağlantılar", // links leesbaar gemaakt
        "bağlantılar sadeleştirildi", // links vereenvoudigd
        "ad alanları çevrildi", // naamruimten vertaald
        "başlık biçimi", // opmaak kopjes
        "şablonlardaki boşluklar", // spaties in sjablonen
        "vikisözdizimi düzeltildi", // wikisyntaxis hersteld
        "kendine verilen bağlantı kaldırıldı", // link naar zichzelf weg
        "başlık kalın yapıldı", // titel vet
        "dipnotlar noktalamadan sonra", // voetnoten na leesteken
        "kaynakça listesi eklendi", // voetnotenlijst toegevoegd
        "kaynak şablonları düzeltildi", // bronsjablonen hersteld
        "derece işaretleri", // gradentekens
        "dış bağlantılar liste yapıldı", // externe links als lijst
        "aralık çizgileri", // liggende streepjes
        "bölünemez boşluklar", // harde spaties
        "tarih biçimi", // Engelse datums
        "kategori düzeni", // opmaak categorieën
        "kategoriler sona alındı", // categorieën onderaan
        "boşluk düzeni", // whitespace
        "boşluk düzeni", // witruimte aangepast
        "metin değiştirildi", // tekst aangepast
        "betikle düzenlendi", // bewerkt met een script
        "başa metin eklendi", // tekst vooraan toegevoegd
        "sona metin eklendi", // tekst achteraan toegevoegd
        "1 ölü bağlantıya arşiv bağlantısı", // archieflink voor 1 dode link
        "{0} ölü bağlantıya arşiv bağlantısı", // archieflinks voor {0} dode links
        "tamamlanan 1 sayfanın üstü çizildi", // 1 afgehandelde pagina doorgestreept
        "tamamlanan {0} sayfanın üstü çizildi", // {0} afgehandelde pagina's doorgestreept
        "tamamlanan 1 sayfa listeden çıkarıldı", // 1 afgehandelde pagina van de lijst gehaald
        "tamamlanan {0} sayfa listeden çıkarıldı", // {0} afgehandelde pagina's van de lijst gehaald
        "Kendi değişikliği geri alındı", // Eigen bewerking teruggedraaid
        "[[Special:Contributions/{1}|{1}]] tarafından yapılan {0} sayılı değişiklik geri alındı", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "{0} şablonu kaldırıldı", // sjabloon {0} verwijderd
        "{0} şablonu yerine kondu", // sjabloon {0} gesubstitueerd
        "şablon {0} → {1}", // sjabloon {0} → {1}
        "{0} şablonu eklendi", // sjabloon {0} toegevoegd
        "{0} şablonu tamamlandı", // sjabloon {0} aangevuld
        "{0} bağlantıları kaldırıldı", // links naar {0} verwijderd
        "{0} dosyası kaldırıldı", // bestand {0} verwijderd
        "{0} dosyası yoruma alındı", // bestand {0} in commentaar gezet
        "dosya {0} → {1}", // bestand {0} → {1}
        "{0} kategorisi kaldırıldı", // categorie {0} verwijderd
        "{0} kategorisi eklendi", // categorie {0} toegevoegd
        "kategori {0} → {1}", // categorie {0} → {1}
        "'{0}' kaldırıldı", // '{0}' verwijderd
        "'{0}' eklendi", // '{0}' toegevoegd
        "{0}: {1} kaldırıldı", // {0}: {1} verwijderd
        "{0}: {1} dolduruldu", // {0}: {1} ingevuld
        "yazım: ", // spelling: 
    ]),
    ("ko", [
        "외부 링크 수정", // externe links hersteld
        "웹 주소 수정", // webadressen hersteld
        "위키백과 주소를 내부 링크로 변경", // Wikipedia-adres als gewone link
        "ISBN 형식", // ISBN-notatie
        "각주 앞 공백 제거", // spatie voor voetnoot weg
        "중복 분류 제거", // dubbele categorie weg
        "중복 각주 병합", // dubbele voetnoten samengevoegd
        "날짜 형식", // datumnotatie
        "출처의 날짜", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "줄바꿈 수정", // regeleinden hersteld
        "중복 단어 제거", // dubbel woord weg
        "HTML을 위키텍스트로 변경", // HTML-opmaak als wikitekst
        "문자 코드 변환", // tekencodes vervangen
        "링크를 읽기 쉽게 변경", // links leesbaar gemaakt
        "링크 단순화", // links vereenvoudigd
        "이름공간 번역", // naamruimten vertaald
        "문단 제목 형식", // opmaak kopjes
        "틀의 공백", // spaties in sjablonen
        "위키 문법 수정", // wikisyntaxis hersteld
        "자기 자신으로 가는 링크 제거", // link naar zichzelf weg
        "제목을 굵게", // titel vet
        "각주를 문장 부호 뒤로 이동", // voetnoten na leesteken
        "각주 목록 추가", // voetnotenlijst toegevoegd
        "출처 틀 수정", // bronsjablonen hersteld
        "도 기호", // gradentekens
        "외부 링크를 목록으로 정리", // externe links als lijst
        "범위 줄표", // liggende streepjes
        "줄바꿈 없는 공백", // harde spaties
        "날짜 형식", // Engelse datums
        "분류 정리", // opmaak categorieën
        "분류를 끝으로 이동", // categorieën onderaan
        "공백 정리", // whitespace
        "공백 정리", // witruimte aangepast
        "내용 수정", // tekst aangepast
        "스크립트로 편집", // bewerkt met een script
        "앞에 내용 추가", // tekst vooraan toegevoegd
        "끝에 내용 추가", // tekst achteraan toegevoegd
        "깨진 링크 1개에 보존 링크 추가", // archieflink voor 1 dode link
        "깨진 링크 {0}개에 보존 링크 추가", // archieflinks voor {0} dode links
        "처리한 문서 1개에 취소선", // 1 afgehandelde pagina doorgestreept
        "처리한 문서 {0}개에 취소선", // {0} afgehandelde pagina's doorgestreept
        "처리한 문서 1개를 목록에서 제거", // 1 afgehandelde pagina van de lijst gehaald
        "처리한 문서 {0}개를 목록에서 제거", // {0} afgehandelde pagina's van de lijst gehaald
        "자신의 편집을 되돌림", // Eigen bewerking teruggedraaid
        "[[Special:Contributions/{1}|{1}]]의 {0}판 편집을 되돌림", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "틀 제거: {0}", // sjabloon {0} verwijderd
        "틀 풀기: {0}", // sjabloon {0} gesubstitueerd
        "틀 {0} → {1}", // sjabloon {0} → {1}
        "틀 추가: {0}", // sjabloon {0} toegevoegd
        "틀 보완: {0}", // sjabloon {0} aangevuld
        "링크 제거: {0}", // links naar {0} verwijderd
        "파일 제거: {0}", // bestand {0} verwijderd
        "파일 주석 처리: {0}", // bestand {0} in commentaar gezet
        "파일 {0} → {1}", // bestand {0} → {1}
        "분류 제거: {0}", // categorie {0} verwijderd
        "분류 추가: {0}", // categorie {0} toegevoegd
        "분류 {0} → {1}", // categorie {0} → {1}
        "'{0}' 제거", // '{0}' verwijderd
        "'{0}' 추가", // '{0}' toegevoegd
        "{0}: {1} 제거", // {0}: {1} verwijderd
        "{0}: {1} 입력", // {0}: {1} ingevuld
        "맞춤법: ", // spelling: 
    ]),
    ("fa", [
        "اصلاح پیوندهای بیرونی", // externe links hersteld
        "اصلاح نشانی‌های وب", // webadressen hersteld
        "تبدیل نشانی ویکی‌پدیا به پیوند داخلی", // Wikipedia-adres als gewone link
        "قالب شابک", // ISBN-notatie
        "حذف فاصله پیش از پانویس", // spatie voor voetnoot weg
        "حذف رده تکراری", // dubbele categorie weg
        "ادغام پانویس‌های تکراری", // dubbele voetnoten samengevoegd
        "قالب تاریخ", // datumnotatie
        "تاریخ‌ها در منابع", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "اصلاح شکست خط‌ها", // regeleinden hersteld
        "حذف واژه تکراری", // dubbel woord weg
        "تبدیل HTML به ویکی‌متن", // HTML-opmaak als wikitekst
        "جایگزینی کد نویسه‌ها", // tekencodes vervangen
        "خواناسازی پیوندها", // links leesbaar gemaakt
        "ساده‌سازی پیوندها", // links vereenvoudigd
        "ترجمه فضاهای نام", // naamruimten vertaald
        "قالب عنوان بخش‌ها", // opmaak kopjes
        "فاصله در الگوها", // spaties in sjablonen
        "اصلاح نحو ویکی", // wikisyntaxis hersteld
        "حذف پیوند به خود", // link naar zichzelf weg
        "پررنگ کردن عنوان", // titel vet
        "پانویس‌ها پس از نشانه‌گذاری", // voetnoten na leesteken
        "افزودن فهرست پانویس‌ها", // voetnotenlijst toegevoegd
        "اصلاح الگوهای یادکرد", // bronsjablonen hersteld
        "نشانه درجه", // gradentekens
        "پیوندهای بیرونی به صورت فهرست", // externe links als lijst
        "خط تیره در بازه‌ها", // liggende streepjes
        "فاصله نشکن", // harde spaties
        "قالب تاریخ", // Engelse datums
        "چینش رده‌ها", // opmaak categorieën
        "رده‌ها در پایان", // categorieën onderaan
        "فاصله‌ها", // whitespace
        "فاصله‌ها", // witruimte aangepast
        "تغییر متن", // tekst aangepast
        "ویرایش با اسکریپت", // bewerkt met een script
        "افزودن متن در آغاز", // tekst vooraan toegevoegd
        "افزودن متن در پایان", // tekst achteraan toegevoegd
        "پیوند بایگانی برای ۱ پیوند مرده", // archieflink voor 1 dode link
        "پیوند بایگانی برای {0} پیوند مرده", // archieflinks voor {0} dode links
        "خط زدن ۱ صفحه انجام‌شده", // 1 afgehandelde pagina doorgestreept
        "خط زدن {0} صفحه انجام‌شده", // {0} afgehandelde pagina's doorgestreept
        "حذف ۱ صفحه انجام‌شده از فهرست", // 1 afgehandelde pagina van de lijst gehaald
        "حذف {0} صفحه انجام‌شده از فهرست", // {0} afgehandelde pagina's van de lijst gehaald
        "واگردانی ویرایش خود", // Eigen bewerking teruggedraaid
        "خنثی‌سازی ویرایش {0} از [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "حذف الگوی {0}", // sjabloon {0} verwijderd
        "جایگزینی الگوی {0}", // sjabloon {0} gesubstitueerd
        "الگو {0} → {1}", // sjabloon {0} → {1}
        "افزودن الگوی {0}", // sjabloon {0} toegevoegd
        "تکمیل الگوی {0}", // sjabloon {0} aangevuld
        "حذف پیوندها به {0}", // links naar {0} verwijderd
        "حذف پرونده {0}", // bestand {0} verwijderd
        "توضیح کردن پرونده {0}", // bestand {0} in commentaar gezet
        "پرونده {0} → {1}", // bestand {0} → {1}
        "حذف رده {0}", // categorie {0} verwijderd
        "افزودن رده {0}", // categorie {0} toegevoegd
        "رده {0} → {1}", // categorie {0} → {1}
        "حذف '{0}'", // '{0}' verwijderd
        "افزودن '{0}'", // '{0}' toegevoegd
        "{0}: حذف {1}", // {0}: {1} verwijderd
        "{0}: پر کردن {1}", // {0}: {1} ingevuld
        "املا: ", // spelling: 
    ]),
    ("vi", [
        "sửa liên kết ngoài", // externe links hersteld
        "sửa địa chỉ web", // webadressen hersteld
        "đổi địa chỉ Wikipedia thành liên kết trong", // Wikipedia-adres als gewone link
        "định dạng ISBN", // ISBN-notatie
        "bỏ khoảng trắng trước chú thích", // spatie voor voetnoot weg
        "bỏ thể loại trùng lặp", // dubbele categorie weg
        "gộp chú thích trùng lặp", // dubbele voetnoten samengevoegd
        "định dạng ngày tháng", // datumnotatie
        "ngày tháng trong chú thích nguồn", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "sửa ngắt dòng", // regeleinden hersteld
        "bỏ từ lặp lại", // dubbel woord weg
        "đổi HTML thành wikitext", // HTML-opmaak als wikitekst
        "thay mã ký tự", // tekencodes vervangen
        "làm liên kết dễ đọc", // links leesbaar gemaakt
        "đơn giản hóa liên kết", // links vereenvoudigd
        "dịch không gian tên", // naamruimten vertaald
        "định dạng đề mục", // opmaak kopjes
        "khoảng trắng trong bản mẫu", // spaties in sjablonen
        "sửa cú pháp wiki", // wikisyntaxis hersteld
        "bỏ liên kết đến chính trang", // link naar zichzelf weg
        "in đậm tên bài", // titel vet
        "chú thích sau dấu câu", // voetnoten na leesteken
        "thêm danh sách tham khảo", // voetnotenlijst toegevoegd
        "sửa bản mẫu chú thích nguồn", // bronsjablonen hersteld
        "ký hiệu độ", // gradentekens
        "liên kết ngoài thành danh sách", // externe links als lijst
        "gạch nối khoảng", // liggende streepjes
        "khoảng trắng không ngắt", // harde spaties
        "định dạng ngày tháng", // Engelse datums
        "trình bày thể loại", // opmaak categorieën
        "thể loại ở cuối", // categorieën onderaan
        "khoảng trắng", // whitespace
        "khoảng trắng", // witruimte aangepast
        "sửa nội dung", // tekst aangepast
        "sửa bằng script", // bewerkt met een script
        "thêm nội dung ở đầu", // tekst vooraan toegevoegd
        "thêm nội dung ở cuối", // tekst achteraan toegevoegd
        "thêm liên kết lưu trữ cho 1 liên kết hỏng", // archieflink voor 1 dode link
        "thêm liên kết lưu trữ cho {0} liên kết hỏng", // archieflinks voor {0} dode links
        "gạch bỏ 1 trang đã xong", // 1 afgehandelde pagina doorgestreept
        "gạch bỏ {0} trang đã xong", // {0} afgehandelde pagina's doorgestreept
        "bỏ 1 trang đã xong khỏi danh sách", // 1 afgehandelde pagina van de lijst gehaald
        "bỏ {0} trang đã xong khỏi danh sách", // {0} afgehandelde pagina's van de lijst gehaald
        "Hoàn tác sửa đổi của mình", // Eigen bewerking teruggedraaid
        "Đã hoàn tác sửa đổi {0} của [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "bỏ bản mẫu {0}", // sjabloon {0} verwijderd
        "thế bản mẫu {0}", // sjabloon {0} gesubstitueerd
        "bản mẫu {0} → {1}", // sjabloon {0} → {1}
        "thêm bản mẫu {0}", // sjabloon {0} toegevoegd
        "bổ sung bản mẫu {0}", // sjabloon {0} aangevuld
        "bỏ liên kết đến {0}", // links naar {0} verwijderd
        "bỏ tập tin {0}", // bestand {0} verwijderd
        "đưa tập tin {0} vào chú giải ẩn", // bestand {0} in commentaar gezet
        "tập tin {0} → {1}", // bestand {0} → {1}
        "bỏ thể loại {0}", // categorie {0} verwijderd
        "thêm thể loại {0}", // categorie {0} toegevoegd
        "thể loại {0} → {1}", // categorie {0} → {1}
        "bỏ '{0}'", // '{0}' verwijderd
        "thêm '{0}'", // '{0}' toegevoegd
        "{0}: bỏ {1}", // {0}: {1} verwijderd
        "{0}: điền {1}", // {0}: {1} ingevuld
        "chính tả: ", // spelling: 
    ]),
    ("ro", [
        "legături externe corectate", // externe links hersteld
        "adrese web corectate", // webadressen hersteld
        "adresă Wikipedia ca legătură internă", // Wikipedia-adres als gewone link
        "format ISBN", // ISBN-notatie
        "spațiu eliminat înaintea notei", // spatie voor voetnoot weg
        "categorie duplicată eliminată", // dubbele categorie weg
        "note duplicate unite", // dubbele voetnoten samengevoegd
        "formatul datei", // datumnotatie
        "date în citări", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "sfârșituri de rând corectate", // regeleinden hersteld
        "cuvânt repetat eliminat", // dubbel woord weg
        "HTML în wikitext", // HTML-opmaak als wikitekst
        "coduri de caractere înlocuite", // tekencodes vervangen
        "legături lizibile", // links leesbaar gemaakt
        "legături simplificate", // links vereenvoudigd
        "spații de nume traduse", // naamruimten vertaald
        "formatarea titlurilor de secțiune", // opmaak kopjes
        "spații în formate", // spaties in sjablonen
        "sintaxă wiki corectată", // wikisyntaxis hersteld
        "legătură către sine eliminată", // link naar zichzelf weg
        "titlu cu aldine", // titel vet
        "note după punctuație", // voetnoten na leesteken
        "listă de note adăugată", // voetnotenlijst toegevoegd
        "formate de citare corectate", // bronsjablonen hersteld
        "semne de grad", // gradentekens
        "legături externe ca listă", // externe links als lijst
        "linii de interval", // liggende streepjes
        "spații neseparabile", // harde spaties
        "formatul datei", // Engelse datums
        "aranjarea categoriilor", // opmaak categorieën
        "categorii la sfârșit", // categorieën onderaan
        "spații", // whitespace
        "spații", // witruimte aangepast
        "text modificat", // tekst aangepast
        "modificat cu un script", // bewerkt met een script
        "text adăugat la început", // tekst vooraan toegevoegd
        "text adăugat la sfârșit", // tekst achteraan toegevoegd
        "legătură de arhivă pentru 1 legătură moartă", // archieflink voor 1 dode link
        "legături de arhivă pentru legături moarte: {0}", // archieflinks voor {0} dode links
        "1 pagină rezolvată tăiată", // 1 afgehandelde pagina doorgestreept
        "pagini rezolvate tăiate: {0}", // {0} afgehandelde pagina's doorgestreept
        "1 pagină rezolvată scoasă din listă", // 1 afgehandelde pagina van de lijst gehaald
        "pagini rezolvate scoase din listă: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Modificare proprie anulată", // Eigen bewerking teruggedraaid
        "Anulată modificarea {0} făcută de [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "format eliminat: {0}", // sjabloon {0} verwijderd
        "format substituit: {0}", // sjabloon {0} gesubstitueerd
        "format {0} → {1}", // sjabloon {0} → {1}
        "format adăugat: {0}", // sjabloon {0} toegevoegd
        "format completat: {0}", // sjabloon {0} aangevuld
        "legături eliminate către {0}", // links naar {0} verwijderd
        "fișier eliminat: {0}", // bestand {0} verwijderd
        "fișier pus în comentariu: {0}", // bestand {0} in commentaar gezet
        "fișier {0} → {1}", // bestand {0} → {1}
        "categorie eliminată: {0}", // categorie {0} verwijderd
        "categorie adăugată: {0}", // categorie {0} toegevoegd
        "categorie {0} → {1}", // categorie {0} → {1}
        "'{0}' eliminat", // '{0}' verwijderd
        "'{0}' adăugat", // '{0}' toegevoegd
        "{0}: {1} eliminat", // {0}: {1} verwijderd
        "{0}: {1} completat", // {0}: {1} ingevuld
        "ortografie: ", // spelling: 
    ]),
    ("nb", [
        "rettet eksterne lenker", // externe links hersteld
        "rettet nettadresser", // webadressen hersteld
        "Wikipedia-adresse til intern lenke", // Wikipedia-adres als gewone link
        "ISBN-format", // ISBN-notatie
        "fjernet mellomrom foran fotnote", // spatie voor voetnoot weg
        "fjernet dobbel kategori", // dubbele categorie weg
        "slått sammen like referanser", // dubbele voetnoten samengevoegd
        "datoformat", // datumnotatie
        "datoer i kildehenvisninger", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "rettet linjeskift", // regeleinden hersteld
        "fjernet dobbelt ord", // dubbel woord weg
        "HTML til wikitekst", // HTML-opmaak als wikitekst
        "erstattet tegnkoder", // tekencodes vervangen
        "lesbare lenker", // links leesbaar gemaakt
        "forenklet lenker", // links vereenvoudigd
        "oversatt navnerom", // naamruimten vertaald
        "format på overskrifter", // opmaak kopjes
        "mellomrom i maler", // spaties in sjablonen
        "rettet wikisyntaks", // wikisyntaxis hersteld
        "fjernet lenke til siden selv", // link naar zichzelf weg
        "tittel i fet skrift", // titel vet
        "fotnoter etter tegnsetting", // voetnoten na leesteken
        "lagt til referanseliste", // voetnotenlijst toegevoegd
        "rettet kildemaler", // bronsjablonen hersteld
        "gradtegn", // gradentekens
        "eksterne lenker som liste", // externe links als lijst
        "tankestreker", // liggende streepjes
        "harde mellomrom", // harde spaties
        "datoformat", // Engelse datums
        "oppsett av kategorier", // opmaak categorieën
        "kategorier nederst", // categorieën onderaan
        "mellomrom", // whitespace
        "mellomrom", // witruimte aangepast
        "endret tekst", // tekst aangepast
        "redigert med et skript", // bewerkt met een script
        "lagt til tekst øverst", // tekst vooraan toegevoegd
        "lagt til tekst nederst", // tekst achteraan toegevoegd
        "arkivlenke for 1 død lenke", // archieflink voor 1 dode link
        "arkivlenker for {0} døde lenker", // archieflinks voor {0} dode links
        "strøket ut 1 ferdig side", // 1 afgehandelde pagina doorgestreept
        "strøket ut {0} ferdige sider", // {0} afgehandelde pagina's doorgestreept
        "fjernet 1 ferdig side fra listen", // 1 afgehandelde pagina van de lijst gehaald
        "fjernet {0} ferdige sider fra listen", // {0} afgehandelde pagina's van de lijst gehaald
        "Tilbakestilte egen redigering", // Eigen bewerking teruggedraaid
        "Fjernet revisjon {0} av [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "fjernet mal {0}", // sjabloon {0} verwijderd
        "substituerte mal {0}", // sjabloon {0} gesubstitueerd
        "mal {0} → {1}", // sjabloon {0} → {1}
        "la til mal {0}", // sjabloon {0} toegevoegd
        "fylte ut mal {0}", // sjabloon {0} aangevuld
        "fjernet lenker til {0}", // links naar {0} verwijderd
        "fjernet fil {0}", // bestand {0} verwijderd
        "kommenterte ut fil {0}", // bestand {0} in commentaar gezet
        "fil {0} → {1}", // bestand {0} → {1}
        "fjernet kategori {0}", // categorie {0} verwijderd
        "la til kategori {0}", // categorie {0} toegevoegd
        "kategori {0} → {1}", // categorie {0} → {1}
        "fjernet '{0}'", // '{0}' verwijderd
        "la til '{0}'", // '{0}' toegevoegd
        "{0}: fjernet {1}", // {0}: {1} verwijderd
        "{0}: fylte inn {1}", // {0}: {1} ingevuld
        "rettskriving: ", // spelling: 
    ]),
    ("da", [
        "rettede eksterne links", // externe links hersteld
        "rettede webadresser", // webadressen hersteld
        "Wikipedia-adresse til internt link", // Wikipedia-adres als gewone link
        "ISBN-format", // ISBN-notatie
        "fjernede mellemrum før fodnote", // spatie voor voetnoot weg
        "fjernede dobbelt kategori", // dubbele categorie weg
        "flettede ens fodnoter", // dubbele voetnoten samengevoegd
        "datoformat", // datumnotatie
        "datoer i kildehenvisninger", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "rettede linjeskift", // regeleinden hersteld
        "fjernede dobbelt ord", // dubbel woord weg
        "HTML til wikitekst", // HTML-opmaak als wikitekst
        "erstattede tegnkoder", // tekencodes vervangen
        "læsbare links", // links leesbaar gemaakt
        "forenklede links", // links vereenvoudigd
        "oversatte navnerum", // naamruimten vertaald
        "format på overskrifter", // opmaak kopjes
        "mellemrum i skabeloner", // spaties in sjablonen
        "rettede wikisyntaks", // wikisyntaxis hersteld
        "fjernede link til siden selv", // link naar zichzelf weg
        "titel med fed", // titel vet
        "fodnoter efter tegnsætning", // voetnoten na leesteken
        "tilføjede liste med fodnoter", // voetnotenlijst toegevoegd
        "rettede kildeskabeloner", // bronsjablonen hersteld
        "gradtegn", // gradentekens
        "eksterne links som liste", // externe links als lijst
        "tankestreger", // liggende streepjes
        "hårde mellemrum", // harde spaties
        "datoformat", // Engelse datums
        "opsætning af kategorier", // opmaak categorieën
        "kategorier nederst", // categorieën onderaan
        "mellemrum", // whitespace
        "mellemrum", // witruimte aangepast
        "ændrede tekst", // tekst aangepast
        "redigeret med et script", // bewerkt met een script
        "tilføjede tekst øverst", // tekst vooraan toegevoegd
        "tilføjede tekst nederst", // tekst achteraan toegevoegd
        "arkivlink til 1 dødt link", // archieflink voor 1 dode link
        "arkivlinks til {0} døde links", // archieflinks voor {0} dode links
        "stregede 1 færdig side ud", // 1 afgehandelde pagina doorgestreept
        "stregede {0} færdige sider ud", // {0} afgehandelde pagina's doorgestreept
        "fjernede 1 færdig side fra listen", // 1 afgehandelde pagina van de lijst gehaald
        "fjernede {0} færdige sider fra listen", // {0} afgehandelde pagina's van de lijst gehaald
        "Tilbagestillede egen redigering", // Eigen bewerking teruggedraaid
        "Fjernede version {0} af [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "fjernede skabelon {0}", // sjabloon {0} verwijderd
        "substituerede skabelon {0}", // sjabloon {0} gesubstitueerd
        "skabelon {0} → {1}", // sjabloon {0} → {1}
        "tilføjede skabelon {0}", // sjabloon {0} toegevoegd
        "udfyldte skabelon {0}", // sjabloon {0} aangevuld
        "fjernede links til {0}", // links naar {0} verwijderd
        "fjernede fil {0}", // bestand {0} verwijderd
        "udkommenterede fil {0}", // bestand {0} in commentaar gezet
        "fil {0} → {1}", // bestand {0} → {1}
        "fjernede kategori {0}", // categorie {0} verwijderd
        "tilføjede kategori {0}", // categorie {0} toegevoegd
        "kategori {0} → {1}", // categorie {0} → {1}
        "fjernede '{0}'", // '{0}' verwijderd
        "tilføjede '{0}'", // '{0}' toegevoegd
        "{0}: fjernede {1}", // {0}: {1} verwijderd
        "{0}: udfyldte {1}", // {0}: {1} ingevuld
        "stavning: ", // spelling: 
    ]),
    ("he", [
        "תיקון קישורים חיצוניים", // externe links hersteld
        "תיקון כתובות אינטרנט", // webadressen hersteld
        "כתובת ויקיפדיה הומרה לקישור פנימי", // Wikipedia-adres als gewone link
        "פורמט ISBN", // ISBN-notatie
        "הסרת רווח לפני הערת שוליים", // spatie voor voetnoot weg
        "הסרת קטגוריה כפולה", // dubbele categorie weg
        "איחוד הערות שוליים זהות", // dubbele voetnoten samengevoegd
        "פורמט תאריך", // datumnotatie
        "תאריכים בהערות שוליים", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "תיקון שבירות שורה", // regeleinden hersteld
        "הסרת מילה כפולה", // dubbel woord weg
        "המרת HTML לקוד ויקי", // HTML-opmaak als wikitekst
        "החלפת קודי תווים", // tekencodes vervangen
        "קישורים קריאים", // links leesbaar gemaakt
        "פישוט קישורים", // links vereenvoudigd
        "תרגום מרחבי שם", // naamruimten vertaald
        "עיצוב כותרות", // opmaak kopjes
        "רווחים בתבניות", // spaties in sjablonen
        "תיקון תחביר ויקי", // wikisyntaxis hersteld
        "הסרת קישור עצמי", // link naar zichzelf weg
        "הדגשת שם הערך", // titel vet
        "הערות שוליים אחרי סימני פיסוק", // voetnoten na leesteken
        "הוספת רשימת הערות שוליים", // voetnotenlijst toegevoegd
        "תיקון תבניות ציטוט", // bronsjablonen hersteld
        "סימני מעלות", // gradentekens
        "קישורים חיצוניים כרשימה", // externe links als lijst
        "קווים מפרידים בטווחים", // liggende streepjes
        "רווחים קשיחים", // harde spaties
        "פורמט תאריך", // Engelse datums
        "סידור קטגוריות", // opmaak categorieën
        "קטגוריות בסוף", // categorieën onderaan
        "רווחים", // whitespace
        "רווחים", // witruimte aangepast
        "שינוי טקסט", // tekst aangepast
        "עריכה באמצעות סקריפט", // bewerkt met een script
        "הוספת טקסט בהתחלה", // tekst vooraan toegevoegd
        "הוספת טקסט בסוף", // tekst achteraan toegevoegd
        "קישור ארכיון לקישור שבור אחד", // archieflink voor 1 dode link
        "קישורי ארכיון ל־{0} קישורים שבורים", // archieflinks voor {0} dode links
        "מחיקה בקו של דף אחד שטופל", // 1 afgehandelde pagina doorgestreept
        "מחיקה בקו של {0} דפים שטופלו", // {0} afgehandelde pagina's doorgestreept
        "הסרת דף אחד שטופל מהרשימה", // 1 afgehandelde pagina van de lijst gehaald
        "הסרת {0} דפים שטופלו מהרשימה", // {0} afgehandelde pagina's van de lijst gehaald
        "ביטול עריכה עצמית", // Eigen bewerking teruggedraaid
        "ביטול גרסה {0} של [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "הסרת התבנית {0}", // sjabloon {0} verwijderd
        "הצבת התבנית {0}", // sjabloon {0} gesubstitueerd
        "תבנית {0} → {1}", // sjabloon {0} → {1}
        "הוספת התבנית {0}", // sjabloon {0} toegevoegd
        "השלמת התבנית {0}", // sjabloon {0} aangevuld
        "הסרת קישורים אל {0}", // links naar {0} verwijderd
        "הסרת הקובץ {0}", // bestand {0} verwijderd
        "הפיכת הקובץ {0} להערה", // bestand {0} in commentaar gezet
        "קובץ {0} → {1}", // bestand {0} → {1}
        "הסרת הקטגוריה {0}", // categorie {0} verwijderd
        "הוספת הקטגוריה {0}", // categorie {0} toegevoegd
        "קטגוריה {0} → {1}", // categorie {0} → {1}
        "הסרת '{0}'", // '{0}' verwijderd
        "הוספת '{0}'", // '{0}' toegevoegd
        "{0}: הסרת {1}", // {0}: {1} verwijderd
        "{0}: מילוי {1}", // {0}: {1} ingevuld
        "כתיב: ", // spelling: 
    ]),
    ("el", [
        "διόρθωση εξωτερικών συνδέσμων", // externe links hersteld
        "διόρθωση διευθύνσεων ιστού", // webadressen hersteld
        "διεύθυνση της Βικιπαίδειας ως εσωτερικός σύνδεσμος", // Wikipedia-adres als gewone link
        "μορφή ISBN", // ISBN-notatie
        "αφαίρεση κενού πριν από παραπομπή", // spatie voor voetnoot weg
        "αφαίρεση διπλής κατηγορίας", // dubbele categorie weg
        "συγχώνευση διπλών παραπομπών", // dubbele voetnoten samengevoegd
        "μορφή ημερομηνίας", // datumnotatie
        "ημερομηνίες στις παραπομπές", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "διόρθωση αλλαγών γραμμής", // regeleinden hersteld
        "αφαίρεση διπλής λέξης", // dubbel woord weg
        "HTML σε κώδικα wiki", // HTML-opmaak als wikitekst
        "αντικατάσταση κωδικών χαρακτήρων", // tekencodes vervangen
        "ευανάγνωστοι σύνδεσμοι", // links leesbaar gemaakt
        "απλοποίηση συνδέσμων", // links vereenvoudigd
        "μετάφραση ονοματοχώρων", // naamruimten vertaald
        "μορφή επικεφαλίδων", // opmaak kopjes
        "κενά στα πρότυπα", // spaties in sjablonen
        "διόρθωση σύνταξης wiki", // wikisyntaxis hersteld
        "αφαίρεση συνδέσμου προς την ίδια σελίδα", // link naar zichzelf weg
        "τίτλος με έντονα", // titel vet
        "παραπομπές μετά τη στίξη", // voetnoten na leesteken
        "προσθήκη λίστας παραπομπών", // voetnotenlijst toegevoegd
        "διόρθωση προτύπων παραπομπής", // bronsjablonen hersteld
        "σύμβολα μοιρών", // gradentekens
        "εξωτερικοί σύνδεσμοι ως λίστα", // externe links als lijst
        "παύλες διαστημάτων", // liggende streepjes
        "αδιάσπαστα κενά", // harde spaties
        "μορφή ημερομηνίας", // Engelse datums
        "διάταξη κατηγοριών", // opmaak categorieën
        "κατηγορίες στο τέλος", // categorieën onderaan
        "κενά", // whitespace
        "κενά", // witruimte aangepast
        "αλλαγή κειμένου", // tekst aangepast
        "επεξεργασία με σκριπτ", // bewerkt met een script
        "προσθήκη κειμένου στην αρχή", // tekst vooraan toegevoegd
        "προσθήκη κειμένου στο τέλος", // tekst achteraan toegevoegd
        "σύνδεσμος αρχείου για 1 νεκρό σύνδεσμο", // archieflink voor 1 dode link
        "σύνδεσμοι αρχείου για {0} νεκρούς συνδέσμους", // archieflinks voor {0} dode links
        "διαγράμμιση 1 ολοκληρωμένης σελίδας", // 1 afgehandelde pagina doorgestreept
        "διαγράμμιση {0} ολοκληρωμένων σελίδων", // {0} afgehandelde pagina's doorgestreept
        "αφαίρεση 1 ολοκληρωμένης σελίδας από τη λίστα", // 1 afgehandelde pagina van de lijst gehaald
        "αφαίρεση {0} ολοκληρωμένων σελίδων από τη λίστα", // {0} afgehandelde pagina's van de lijst gehaald
        "Αναίρεση δικής μου επεξεργασίας", // Eigen bewerking teruggedraaid
        "Αναίρεση έκδοσης {0} από [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "αφαίρεση προτύπου {0}", // sjabloon {0} verwijderd
        "αντικατάσταση (subst) προτύπου {0}", // sjabloon {0} gesubstitueerd
        "πρότυπο {0} → {1}", // sjabloon {0} → {1}
        "προσθήκη προτύπου {0}", // sjabloon {0} toegevoegd
        "συμπλήρωση προτύπου {0}", // sjabloon {0} aangevuld
        "αφαίρεση συνδέσμων προς {0}", // links naar {0} verwijderd
        "αφαίρεση αρχείου {0}", // bestand {0} verwijderd
        "αρχείο {0} σε σχόλιο", // bestand {0} in commentaar gezet
        "αρχείο {0} → {1}", // bestand {0} → {1}
        "αφαίρεση κατηγορίας {0}", // categorie {0} verwijderd
        "προσθήκη κατηγορίας {0}", // categorie {0} toegevoegd
        "κατηγορία {0} → {1}", // categorie {0} → {1}
        "αφαίρεση '{0}'", // '{0}' verwijderd
        "προσθήκη '{0}'", // '{0}' toegevoegd
        "{0}: αφαίρεση {1}", // {0}: {1} verwijderd
        "{0}: συμπλήρωση {1}", // {0}: {1} ingevuld
        "ορθογραφία: ", // spelling: 
    ]),
    ("bg", [
        "поправени външни препратки", // externe links hersteld
        "поправени уеб адреси", // webadressen hersteld
        "адрес на Уикипедия като вътрешна препратка", // Wikipedia-adres als gewone link
        "формат на ISBN", // ISBN-notatie
        "премахнат интервал преди бележка", // spatie voor voetnoot weg
        "премахната повтаряща се категория", // dubbele categorie weg
        "обединени еднакви бележки", // dubbele voetnoten samengevoegd
        "формат на датата", // datumnotatie
        "дати в източниците", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "поправени нови редове", // regeleinden hersteld
        "премахната повторена дума", // dubbel woord weg
        "HTML към уикитекст", // HTML-opmaak als wikitekst
        "заменени кодове на знаци", // tekencodes vervangen
        "четливи препратки", // links leesbaar gemaakt
        "опростени препратки", // links vereenvoudigd
        "преведени именни пространства", // naamruimten vertaald
        "оформление на заглавия", // opmaak kopjes
        "интервали в шаблони", // spaties in sjablonen
        "поправен уикисинтаксис", // wikisyntaxis hersteld
        "премахната препратка към самата страница", // link naar zichzelf weg
        "заглавие с получер шрифт", // titel vet
        "бележки след препинателните знаци", // voetnoten na leesteken
        "добавен списък с бележки", // voetnotenlijst toegevoegd
        "поправени шаблони за източници", // bronsjablonen hersteld
        "знаци за градус", // gradentekens
        "външни препратки като списък", // externe links als lijst
        "тирета в интервали", // liggende streepjes
        "непрекъсваеми интервали", // harde spaties
        "формат на датата", // Engelse datums
        "оформление на категории", // opmaak categorieën
        "категории в края", // categorieën onderaan
        "празни знаци", // whitespace
        "празни знаци", // witruimte aangepast
        "променен текст", // tekst aangepast
        "редактирано със скрипт", // bewerkt met een script
        "добавен текст в началото", // tekst vooraan toegevoegd
        "добавен текст в края", // tekst achteraan toegevoegd
        "архивна препратка за 1 мъртва препратка", // archieflink voor 1 dode link
        "архивни препратки за мъртви препратки: {0}", // archieflinks voor {0} dode links
        "зачеркната 1 обработена страница", // 1 afgehandelde pagina doorgestreept
        "зачеркнати обработени страници: {0}", // {0} afgehandelde pagina's doorgestreept
        "1 обработена страница премахната от списъка", // 1 afgehandelde pagina van de lijst gehaald
        "обработени страници, премахнати от списъка: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Отменена собствена редакция", // Eigen bewerking teruggedraaid
        "Премахната редакция {0} на [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "премахнат шаблон {0}", // sjabloon {0} verwijderd
        "заместен шаблон {0}", // sjabloon {0} gesubstitueerd
        "шаблон {0} → {1}", // sjabloon {0} → {1}
        "добавен шаблон {0}", // sjabloon {0} toegevoegd
        "допълнен шаблон {0}", // sjabloon {0} aangevuld
        "премахнати препратки към {0}", // links naar {0} verwijderd
        "премахнат файл {0}", // bestand {0} verwijderd
        "файл {0} поставен в коментар", // bestand {0} in commentaar gezet
        "файл {0} → {1}", // bestand {0} → {1}
        "премахната категория {0}", // categorie {0} verwijderd
        "добавена категория {0}", // categorie {0} toegevoegd
        "категория {0} → {1}", // categorie {0} → {1}
        "премахнато '{0}'", // '{0}' verwijderd
        "добавено '{0}'", // '{0}' toegevoegd
        "{0}: премахнато {1}", // {0}: {1} verwijderd
        "{0}: попълнено {1}", // {0}: {1} ingevuld
        "правопис: ", // spelling: 
    ]),
    ("sk", [
        "opravené externé odkazy", // externe links hersteld
        "opravené webové adresy", // webadressen hersteld
        "adresa Wikipédie ako interný odkaz", // Wikipedia-adres als gewone link
        "formát ISBN", // ISBN-notatie
        "odstránená medzera pred poznámkou", // spatie voor voetnoot weg
        "odstránená duplicitná kategória", // dubbele categorie weg
        "zlúčené duplicitné referencie", // dubbele voetnoten samengevoegd
        "formát dátumu", // datumnotatie
        "dátumy v citáciách", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "opravené konce riadkov", // regeleinden hersteld
        "odstránené zdvojené slovo", // dubbel woord weg
        "HTML na wikitext", // HTML-opmaak als wikitekst
        "nahradené kódy znakov", // tekencodes vervangen
        "čitateľné odkazy", // links leesbaar gemaakt
        "zjednodušené odkazy", // links vereenvoudigd
        "preložené menné priestory", // naamruimten vertaald
        "úprava nadpisov", // opmaak kopjes
        "medzery v šablónach", // spaties in sjablonen
        "opravená wikisyntax", // wikisyntaxis hersteld
        "odstránený odkaz na seba", // link naar zichzelf weg
        "názov tučným písmom", // titel vet
        "referencie za interpunkciou", // voetnoten na leesteken
        "pridaný zoznam referencií", // voetnotenlijst toegevoegd
        "opravené citačné šablóny", // bronsjablonen hersteld
        "znaky stupňov", // gradentekens
        "externé odkazy ako zoznam", // externe links als lijst
        "pomlčky v rozsahoch", // liggende streepjes
        "pevné medzery", // harde spaties
        "formát dátumu", // Engelse datums
        "úprava kategórií", // opmaak categorieën
        "kategórie na koniec", // categorieën onderaan
        "medzery", // whitespace
        "medzery", // witruimte aangepast
        "zmenený text", // tekst aangepast
        "upravené skriptom", // bewerkt met een script
        "pridaný text na začiatok", // tekst vooraan toegevoegd
        "pridaný text na koniec", // tekst achteraan toegevoegd
        "archívny odkaz pre 1 nefunkčný odkaz", // archieflink voor 1 dode link
        "archívne odkazy pre nefunkčné odkazy: {0}", // archieflinks voor {0} dode links
        "prečiarknutá 1 hotová stránka", // 1 afgehandelde pagina doorgestreept
        "prečiarknuté hotové stránky: {0}", // {0} afgehandelde pagina's doorgestreept
        "1 hotová stránka odstránená zo zoznamu", // 1 afgehandelde pagina van de lijst gehaald
        "hotové stránky odstránené zo zoznamu: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Vrátená vlastná úprava", // Eigen bewerking teruggedraaid
        "Zrušená revízia {0} používateľa [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "odstránená šablóna {0}", // sjabloon {0} verwijderd
        "substituovaná šablóna {0}", // sjabloon {0} gesubstitueerd
        "šablóna {0} → {1}", // sjabloon {0} → {1}
        "pridaná šablóna {0}", // sjabloon {0} toegevoegd
        "doplnená šablóna {0}", // sjabloon {0} aangevuld
        "odstránené odkazy na {0}", // links naar {0} verwijderd
        "odstránený súbor {0}", // bestand {0} verwijderd
        "súbor {0} zakomentovaný", // bestand {0} in commentaar gezet
        "súbor {0} → {1}", // bestand {0} → {1}
        "odstránená kategória {0}", // categorie {0} verwijderd
        "pridaná kategória {0}", // categorie {0} toegevoegd
        "kategória {0} → {1}", // categorie {0} → {1}
        "odstránené '{0}'", // '{0}' verwijderd
        "pridané '{0}'", // '{0}' toegevoegd
        "{0}: odstránené {1}", // {0}: {1} verwijderd
        "{0}: vyplnené {1}", // {0}: {1} ingevuld
        "pravopis: ", // spelling: 
    ]),
];
