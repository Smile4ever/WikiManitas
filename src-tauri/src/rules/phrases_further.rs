//! The summaries of `phrases.rs` in more languages, in the same order as `phrases_more.rs`.
//! Written without somebody who speaks them; a correction is welcome. For yet another language, see `wording.rs`.
use super::phrases_more::COUNT;

#[rustfmt::skip]
pub const FURTHER: &[(&str, [&str; COUNT])] = &[
    ("sr", [
        "исправљене спољашње везе", // externe links hersteld
        "исправљене веб-адресе", // webadressen hersteld
        "адреса Википедије у унутрашњу везу", // Wikipedia-adres als gewone link
        "формат ISBN-а", // ISBN-notatie
        "уклоњен размак испред фусноте", // spatie voor voetnoot weg
        "уклоњена дуплирана категорија", // dubbele categorie weg
        "спојене дуплиране референце", // dubbele voetnoten samengevoegd
        "формат датума", // datumnotatie
        "датуми у референцама", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "исправљени преломи редова", // regeleinden hersteld
        "уклоњена поновљена реч", // dubbel woord weg
        "HTML у викитекст", // HTML-opmaak als wikitekst
        "замењени кодови знакова", // tekencodes vervangen
        "читљиве везе", // links leesbaar gemaakt
        "поједностављене везе", // links vereenvoudigd
        "преведени именски простори", // naamruimten vertaald
        "уређивање наслова одељака", // opmaak kopjes
        "размаци у шаблонима", // spaties in sjablonen
        "исправљена викисинтакса", // wikisyntaxis hersteld
        "уклоњена веза ка самој страници", // link naar zichzelf weg
        "наслов подебљан", // titel vet
        "фусноте иза интерпункције", // voetnoten na leesteken
        "додат списак референци", // voetnotenlijst toegevoegd
        "исправљени шаблони за цитирање", // bronsjablonen hersteld
        "знаци за степен", // gradentekens
        "спољашње везе као списак", // externe links als lijst
        "цртице у распонима", // liggende streepjes
        "непреломиви размаци", // harde spaties
        "формат датума", // Engelse datums
        "уређивање категорија", // opmaak categorieën
        "категорије на крају", // categorieën onderaan
        "размаци", // whitespace
        "размаци", // witruimte aangepast
        "измењен текст", // tekst aangepast
        "уређено скриптом", // bewerkt met een script
        "додат текст на почетак", // tekst vooraan toegevoegd
        "додат текст на крај", // tekst achteraan toegevoegd
        "архивске везе за мртве везе: 1", // archieflink voor 1 dode link
        "архивске везе за мртве везе: {0}", // archieflinks voor {0} dode links
        "прецртане завршене странице: 1", // 1 afgehandelde pagina doorgestreept
        "прецртане завршене странице: {0}", // {0} afgehandelde pagina's doorgestreept
        "завршене странице уклоњене са списка: 1", // 1 afgehandelde pagina van de lijst gehaald
        "завршене странице уклоњене са списка: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Враћена сопствена измена", // Eigen bewerking teruggedraaid
        "Поништена измена {0} корисника [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "уклоњен шаблон {0}", // sjabloon {0} verwijderd
        "супституисан шаблон {0}", // sjabloon {0} gesubstitueerd
        "шаблон {0} → {1}", // sjabloon {0} → {1}
        "додат шаблон {0}", // sjabloon {0} toegevoegd
        "допуњен шаблон {0}", // sjabloon {0} aangevuld
        "уклоњене везе ка {0}", // links naar {0} verwijderd
        "уклоњена датотека {0}", // bestand {0} verwijderd
        "датотека {0} стављена у коментар", // bestand {0} in commentaar gezet
        "датотека {0} → {1}", // bestand {0} → {1}
        "уклоњена категорија {0}", // categorie {0} verwijderd
        "додата категорија {0}", // categorie {0} toegevoegd
        "категорија {0} → {1}", // categorie {0} → {1}
        "уклоњено '{0}'", // '{0}' verwijderd
        "додато '{0}'", // '{0}' toegevoegd
        "{0}: уклоњено {1}", // {0}: {1} verwijderd
        "{0}: попуњено {1}", // {0}: {1} ingevuld
        "правопис: ", // spelling:
    ]),
    ("hr", [
        "ispravljene vanjske poveznice", // externe links hersteld
        "ispravljene web-adrese", // webadressen hersteld
        "adresa Wikipedije u unutarnju poveznicu", // Wikipedia-adres als gewone link
        "oblik ISBN-a", // ISBN-notatie
        "uklonjen razmak ispred bilješke", // spatie voor voetnoot weg
        "uklonjena dvostruka kategorija", // dubbele categorie weg
        "spojene dvostruke reference", // dubbele voetnoten samengevoegd
        "oblik datuma", // datumnotatie
        "datumi u referencama", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "ispravljeni prijelomi redaka", // regeleinden hersteld
        "uklonjena ponovljena riječ", // dubbel woord weg
        "HTML u wikitekst", // HTML-opmaak als wikitekst
        "zamijenjeni kodovi znakova", // tekencodes vervangen
        "čitljive poveznice", // links leesbaar gemaakt
        "pojednostavljene poveznice", // links vereenvoudigd
        "prevedeni imenski prostori", // naamruimten vertaald
        "uređivanje naslova odlomaka", // opmaak kopjes
        "razmaci u predlošcima", // spaties in sjablonen
        "ispravljena wikisintaksa", // wikisyntaxis hersteld
        "uklonjena poveznica na samu stranicu", // link naar zichzelf weg
        "naslov podebljan", // titel vet
        "bilješke iza interpunkcije", // voetnoten na leesteken
        "dodan popis referenci", // voetnotenlijst toegevoegd
        "ispravljeni predlošci za citiranje", // bronsjablonen hersteld
        "znakovi za stupanj", // gradentekens
        "vanjske poveznice kao popis", // externe links als lijst
        "crtice u rasponima", // liggende streepjes
        "neprelomivi razmaci", // harde spaties
        "oblik datuma", // Engelse datums
        "uređivanje kategorija", // opmaak categorieën
        "kategorije na kraju", // categorieën onderaan
        "razmaci", // whitespace
        "razmaci", // witruimte aangepast
        "izmijenjen tekst", // tekst aangepast
        "uređeno skriptom", // bewerkt met een script
        "dodan tekst na početak", // tekst vooraan toegevoegd
        "dodan tekst na kraj", // tekst achteraan toegevoegd
        "arhivske poveznice za mrtve poveznice: 1", // archieflink voor 1 dode link
        "arhivske poveznice za mrtve poveznice: {0}", // archieflinks voor {0} dode links
        "prekrižene dovršene stranice: 1", // 1 afgehandelde pagina doorgestreept
        "prekrižene dovršene stranice: {0}", // {0} afgehandelde pagina's doorgestreept
        "dovršene stranice uklonjene s popisa: 1", // 1 afgehandelde pagina van de lijst gehaald
        "dovršene stranice uklonjene s popisa: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Vraćeno vlastito uređivanje", // Eigen bewerking teruggedraaid
        "Uklonjena izmjena {0} suradnika [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "uklonjen predložak {0}", // sjabloon {0} verwijderd
        "supstituiran predložak {0}", // sjabloon {0} gesubstitueerd
        "predložak {0} → {1}", // sjabloon {0} → {1}
        "dodan predložak {0}", // sjabloon {0} toegevoegd
        "dopunjen predložak {0}", // sjabloon {0} aangevuld
        "uklonjene poveznice na {0}", // links naar {0} verwijderd
        "uklonjena datoteka {0}", // bestand {0} verwijderd
        "datoteka {0} stavljena u komentar", // bestand {0} in commentaar gezet
        "datoteka {0} → {1}", // bestand {0} → {1}
        "uklonjena kategorija {0}", // categorie {0} verwijderd
        "dodana kategorija {0}", // categorie {0} toegevoegd
        "kategorija {0} → {1}", // categorie {0} → {1}
        "uklonjeno '{0}'", // '{0}' verwijderd
        "dodano '{0}'", // '{0}' toegevoegd
        "{0}: uklonjeno {1}", // {0}: {1} verwijderd
        "{0}: popunjeno {1}", // {0}: {1} ingevuld
        "pravopis: ", // spelling:
    ]),
    ("sl", [
        "popravljene zunanje povezave", // externe links hersteld
        "popravljeni spletni naslovi", // webadressen hersteld
        "naslov Wikipedije v notranjo povezavo", // Wikipedia-adres als gewone link
        "oblika ISBN", // ISBN-notatie
        "odstranjen presledek pred opombo", // spatie voor voetnoot weg
        "odstranjena podvojena kategorija", // dubbele categorie weg
        "združeni podvojeni sklici", // dubbele voetnoten samengevoegd
        "oblika datuma", // datumnotatie
        "datumi v sklicih", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "popravljeni prelomi vrstic", // regeleinden hersteld
        "odstranjena podvojena beseda", // dubbel woord weg
        "HTML v wikibesedilo", // HTML-opmaak als wikitekst
        "zamenjane kode znakov", // tekencodes vervangen
        "berljive povezave", // links leesbaar gemaakt
        "poenostavljene povezave", // links vereenvoudigd
        "prevedeni imenski prostori", // naamruimten vertaald
        "oblika naslovov razdelkov", // opmaak kopjes
        "presledki v predlogah", // spaties in sjablonen
        "popravljena wikiskladnja", // wikisyntaxis hersteld
        "odstranjena povezava nase", // link naar zichzelf weg
        "naslov krepko", // titel vet
        "opombe za ločili", // voetnoten na leesteken
        "dodan seznam sklicev", // voetnotenlijst toegevoegd
        "popravljene predloge za navajanje", // bronsjablonen hersteld
        "znaki za stopinje", // gradentekens
        "zunanje povezave kot seznam", // externe links als lijst
        "pomišljaji v razponih", // liggende streepjes
        "nedeljivi presledki", // harde spaties
        "oblika datuma", // Engelse datums
        "oblika kategorij", // opmaak categorieën
        "kategorije na koncu", // categorieën onderaan
        "presledki", // whitespace
        "presledki", // witruimte aangepast
        "spremenjeno besedilo", // tekst aangepast
        "urejeno s skriptom", // bewerkt met een script
        "dodano besedilo na začetek", // tekst vooraan toegevoegd
        "dodano besedilo na konec", // tekst achteraan toegevoegd
        "arhivske povezave za nedelujoče povezave: 1", // archieflink voor 1 dode link
        "arhivske povezave za nedelujoče povezave: {0}", // archieflinks voor {0} dode links
        "prečrtane opravljene strani: 1", // 1 afgehandelde pagina doorgestreept
        "prečrtane opravljene strani: {0}", // {0} afgehandelde pagina's doorgestreept
        "opravljene strani odstranjene s seznama: 1", // 1 afgehandelde pagina van de lijst gehaald
        "opravljene strani odstranjene s seznama: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Razveljavljeno lastno urejanje", // Eigen bewerking teruggedraaid
        "Razveljavljena redakcija {0} uporabnika [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "odstranjena predloga {0}", // sjabloon {0} verwijderd
        "nadomeščena predloga {0}", // sjabloon {0} gesubstitueerd
        "predloga {0} → {1}", // sjabloon {0} → {1}
        "dodana predloga {0}", // sjabloon {0} toegevoegd
        "dopolnjena predloga {0}", // sjabloon {0} aangevuld
        "odstranjene povezave na {0}", // links naar {0} verwijderd
        "odstranjena datoteka {0}", // bestand {0} verwijderd
        "datoteka {0} dana v komentar", // bestand {0} in commentaar gezet
        "datoteka {0} → {1}", // bestand {0} → {1}
        "odstranjena kategorija {0}", // categorie {0} verwijderd
        "dodana kategorija {0}", // categorie {0} toegevoegd
        "kategorija {0} → {1}", // categorie {0} → {1}
        "odstranjeno '{0}'", // '{0}' verwijderd
        "dodano '{0}'", // '{0}' toegevoegd
        "{0}: odstranjeno {1}", // {0}: {1} verwijderd
        "{0}: izpolnjeno {1}", // {0}: {1} ingevuld
        "pravopis: ", // spelling:
    ]),
    ("lt", [
        "pataisytos išorinės nuorodos", // externe links hersteld
        "pataisyti interneto adresai", // webadressen hersteld
        "Vikipedijos adresas pakeistas vidine nuoroda", // Wikipedia-adres als gewone link
        "ISBN formatas", // ISBN-notatie
        "pašalintas tarpas prieš išnašą", // spatie voor voetnoot weg
        "pašalinta pasikartojanti kategorija", // dubbele categorie weg
        "sujungtos vienodos išnašos", // dubbele voetnoten samengevoegd
        "datos formatas", // datumnotatie
        "datos šaltiniuose", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "pataisyti eilučių lūžiai", // regeleinden hersteld
        "pašalintas pasikartojantis žodis", // dubbel woord weg
        "HTML pakeista vikitekstu", // HTML-opmaak als wikitekst
        "pakeisti simbolių kodai", // tekencodes vervangen
        "įskaitomos nuorodos", // links leesbaar gemaakt
        "supaprastintos nuorodos", // links vereenvoudigd
        "išverstos vardų sritys", // naamruimten vertaald
        "antraščių tvarkymas", // opmaak kopjes
        "tarpai šablonuose", // spaties in sjablonen
        "pataisyta vikisintaksė", // wikisyntaxis hersteld
        "pašalinta nuoroda į save", // link naar zichzelf weg
        "pavadinimas paryškintas", // titel vet
        "išnašos po skyrybos ženklų", // voetnoten na leesteken
        "pridėtas išnašų sąrašas", // voetnotenlijst toegevoegd
        "pataisyti šaltinių šablonai", // bronsjablonen hersteld
        "laipsnių ženklai", // gradentekens
        "išorinės nuorodos sąrašu", // externe links als lijst
        "brūkšniai intervaluose", // liggende streepjes
        "jungiamieji tarpai", // harde spaties
        "datos formatas", // Engelse datums
        "kategorijų tvarkymas", // opmaak categorieën
        "kategorijos pabaigoje", // categorieën onderaan
        "tarpai", // whitespace
        "tarpai", // witruimte aangepast
        "pakeistas tekstas", // tekst aangepast
        "redaguota scenarijumi", // bewerkt met een script
        "pridėtas tekstas pradžioje", // tekst vooraan toegevoegd
        "pridėtas tekstas pabaigoje", // tekst achteraan toegevoegd
        "archyvo nuorodos neveikiančioms nuorodoms: 1", // archieflink voor 1 dode link
        "archyvo nuorodos neveikiančioms nuorodoms: {0}", // archieflinks voor {0} dode links
        "išbraukti atlikti puslapiai: 1", // 1 afgehandelde pagina doorgestreept
        "išbraukti atlikti puslapiai: {0}", // {0} afgehandelde pagina's doorgestreept
        "iš sąrašo pašalinti atlikti puslapiai: 1", // 1 afgehandelde pagina van de lijst gehaald
        "iš sąrašo pašalinti atlikti puslapiai: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Atšauktas savas keitimas", // Eigen bewerking teruggedraaid
        "Atšauktas naudotojo [[Special:Contributions/{1}|{1}]] keitimas {0}", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "pašalintas šablonas {0}", // sjabloon {0} verwijderd
        "įterptas šablono {0} turinys", // sjabloon {0} gesubstitueerd
        "šablonas {0} → {1}", // sjabloon {0} → {1}
        "pridėtas šablonas {0}", // sjabloon {0} toegevoegd
        "papildytas šablonas {0}", // sjabloon {0} aangevuld
        "pašalintos nuorodos į {0}", // links naar {0} verwijderd
        "pašalintas failas {0}", // bestand {0} verwijderd
        "failas {0} užkomentuotas", // bestand {0} in commentaar gezet
        "failas {0} → {1}", // bestand {0} → {1}
        "pašalinta kategorija {0}", // categorie {0} verwijderd
        "pridėta kategorija {0}", // categorie {0} toegevoegd
        "kategorija {0} → {1}", // categorie {0} → {1}
        "pašalinta '{0}'", // '{0}' verwijderd
        "pridėta '{0}'", // '{0}' toegevoegd
        "{0}: pašalinta {1}", // {0}: {1} verwijderd
        "{0}: užpildyta {1}", // {0}: {1} ingevuld
        "rašyba: ", // spelling:
    ]),
    ("lv", [
        "izlabotas ārējās saites", // externe links hersteld
        "izlabotas tīmekļa adreses", // webadressen hersteld
        "Vikipēdijas adrese kā iekšējā saite", // Wikipedia-adres als gewone link
        "ISBN formāts", // ISBN-notatie
        "noņemta atstarpe pirms atsauces", // spatie voor voetnoot weg
        "noņemta dubulta kategorija", // dubbele categorie weg
        "apvienotas vienādas atsauces", // dubbele voetnoten samengevoegd
        "datuma formāts", // datumnotatie
        "datumi atsaucēs", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "izlaboti rindu pārtraukumi", // regeleinden hersteld
        "noņemts atkārtots vārds", // dubbel woord weg
        "HTML uz vikitekstu", // HTML-opmaak als wikitekst
        "aizstāti rakstzīmju kodi", // tekencodes vervangen
        "lasāmas saites", // links leesbaar gemaakt
        "vienkāršotas saites", // links vereenvoudigd
        "iztulkotas vārdtelpas", // naamruimten vertaald
        "virsrakstu noformējums", // opmaak kopjes
        "atstarpes veidnēs", // spaties in sjablonen
        "izlabota vikisintakse", // wikisyntaxis hersteld
        "noņemta saite uz pašu lapu", // link naar zichzelf weg
        "nosaukums treknrakstā", // titel vet
        "atsauces aiz pieturzīmēm", // voetnoten na leesteken
        "pievienots atsauču saraksts", // voetnotenlijst toegevoegd
        "izlabotas atsauču veidnes", // bronsjablonen hersteld
        "grādu zīmes", // gradentekens
        "ārējās saites kā saraksts", // externe links als lijst
        "domuzīmes intervālos", // liggende streepjes
        "nedalāmās atstarpes", // harde spaties
        "datuma formāts", // Engelse datums
        "kategoriju noformējums", // opmaak categorieën
        "kategorijas beigās", // categorieën onderaan
        "atstarpes", // whitespace
        "atstarpes", // witruimte aangepast
        "mainīts teksts", // tekst aangepast
        "labots ar skriptu", // bewerkt met een script
        "pievienots teksts sākumā", // tekst vooraan toegevoegd
        "pievienots teksts beigās", // tekst achteraan toegevoegd
        "arhīva saites nestrādājošām saitēm: 1", // archieflink voor 1 dode link
        "arhīva saites nestrādājošām saitēm: {0}", // archieflinks voor {0} dode links
        "izsvītrotas pabeigtās lapas: 1", // 1 afgehandelde pagina doorgestreept
        "izsvītrotas pabeigtās lapas: {0}", // {0} afgehandelde pagina's doorgestreept
        "no saraksta noņemtas pabeigtās lapas: 1", // 1 afgehandelde pagina van de lijst gehaald
        "no saraksta noņemtas pabeigtās lapas: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Atcelts paša labojums", // Eigen bewerking teruggedraaid
        "Atcelta dalībnieka [[Special:Contributions/{1}|{1}]] versija {0}", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "noņemta veidne {0}", // sjabloon {0} verwijderd
        "aizstāta veidne {0}", // sjabloon {0} gesubstitueerd
        "veidne {0} → {1}", // sjabloon {0} → {1}
        "pievienota veidne {0}", // sjabloon {0} toegevoegd
        "papildināta veidne {0}", // sjabloon {0} aangevuld
        "noņemtas saites uz {0}", // links naar {0} verwijderd
        "noņemts fails {0}", // bestand {0} verwijderd
        "fails {0} ielikts komentārā", // bestand {0} in commentaar gezet
        "fails {0} → {1}", // bestand {0} → {1}
        "noņemta kategorija {0}", // categorie {0} verwijderd
        "pievienota kategorija {0}", // categorie {0} toegevoegd
        "kategorija {0} → {1}", // categorie {0} → {1}
        "noņemts '{0}'", // '{0}' verwijderd
        "pievienots '{0}'", // '{0}' toegevoegd
        "{0}: noņemts {1}", // {0}: {1} verwijderd
        "{0}: aizpildīts {1}", // {0}: {1} ingevuld
        "pareizrakstība: ", // spelling:
    ]),
    ("et", [
        "parandatud välislingid", // externe links hersteld
        "parandatud veebiaadressid", // webadressen hersteld
        "Vikipeedia aadress siselingiks", // Wikipedia-adres als gewone link
        "ISBN-i vorming", // ISBN-notatie
        "eemaldatud tühik viite eest", // spatie voor voetnoot weg
        "eemaldatud topeltkategooria", // dubbele categorie weg
        "ühendatud korduvad viited", // dubbele voetnoten samengevoegd
        "kuupäeva vorming", // datumnotatie
        "kuupäevad viidetes", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "parandatud reavahetused", // regeleinden hersteld
        "eemaldatud korduv sõna", // dubbel woord weg
        "HTML vikitekstiks", // HTML-opmaak als wikitekst
        "asendatud märgikoodid", // tekencodes vervangen
        "loetavad lingid", // links leesbaar gemaakt
        "lihtsustatud lingid", // links vereenvoudigd
        "tõlgitud nimeruumid", // naamruimten vertaald
        "pealkirjade vorming", // opmaak kopjes
        "tühikud mallides", // spaties in sjablonen
        "parandatud vikisüntaks", // wikisyntaxis hersteld
        "eemaldatud link iseendale", // link naar zichzelf weg
        "pealkiri rasvaselt", // titel vet
        "viited kirjavahemärgi järele", // voetnoten na leesteken
        "lisatud viidete loend", // voetnotenlijst toegevoegd
        "parandatud viitemallid", // bronsjablonen hersteld
        "kraadimärgid", // gradentekens
        "välislingid loendina", // externe links als lijst
        "mõttekriipsud vahemikes", // liggende streepjes
        "sidumistühikud", // harde spaties
        "kuupäeva vorming", // Engelse datums
        "kategooriate vorming", // opmaak categorieën
        "kategooriad lõppu", // categorieën onderaan
        "tühikud", // whitespace
        "tühikud", // witruimte aangepast
        "muudetud tekst", // tekst aangepast
        "redigeeritud skriptiga", // bewerkt met een script
        "lisatud tekst algusse", // tekst vooraan toegevoegd
        "lisatud tekst lõppu", // tekst achteraan toegevoegd
        "arhiivilingid katkistele linkidele: 1", // archieflink voor 1 dode link
        "arhiivilingid katkistele linkidele: {0}", // archieflinks voor {0} dode links
        "läbi kriipsutatud valmis leheküljed: 1", // 1 afgehandelde pagina doorgestreept
        "läbi kriipsutatud valmis leheküljed: {0}", // {0} afgehandelde pagina's doorgestreept
        "loendist eemaldatud valmis leheküljed: 1", // 1 afgehandelde pagina van de lijst gehaald
        "loendist eemaldatud valmis leheküljed: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Tühistatud enda muudatus", // Eigen bewerking teruggedraaid
        "Eemaldatud muudatus {0}, mille tegi [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "eemaldatud mall {0}", // sjabloon {0} verwijderd
        "asendatud mall {0}", // sjabloon {0} gesubstitueerd
        "mall {0} → {1}", // sjabloon {0} → {1}
        "lisatud mall {0}", // sjabloon {0} toegevoegd
        "täiendatud mall {0}", // sjabloon {0} aangevuld
        "eemaldatud lingid: {0}", // links naar {0} verwijderd
        "eemaldatud fail {0}", // bestand {0} verwijderd
        "fail {0} välja kommenteeritud", // bestand {0} in commentaar gezet
        "fail {0} → {1}", // bestand {0} → {1}
        "eemaldatud kategooria {0}", // categorie {0} verwijderd
        "lisatud kategooria {0}", // categorie {0} toegevoegd
        "kategooria {0} → {1}", // categorie {0} → {1}
        "eemaldatud '{0}'", // '{0}' verwijderd
        "lisatud '{0}'", // '{0}' toegevoegd
        "{0}: eemaldatud {1}", // {0}: {1} verwijderd
        "{0}: täidetud {1}", // {0}: {1} ingevuld
        "õigekiri: ", // spelling:
    ]),
    ("gl", [
        "ligazóns externas corrixidas", // externe links hersteld
        "enderezos web corrixidos", // webadressen hersteld
        "enderezo da Wikipedia a ligazón interna", // Wikipedia-adres als gewone link
        "formato do ISBN", // ISBN-notatie
        "eliminado o espazo antes da nota", // spatie voor voetnoot weg
        "eliminada a categoría duplicada", // dubbele categorie weg
        "unidas as referencias duplicadas", // dubbele voetnoten samengevoegd
        "formato de data", // datumnotatie
        "datas nas referencias", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "saltos de liña corrixidos", // regeleinden hersteld
        "eliminada a palabra repetida", // dubbel woord weg
        "HTML a texto wiki", // HTML-opmaak als wikitekst
        "códigos de caracteres substituídos", // tekencodes vervangen
        "ligazóns lexibles", // links leesbaar gemaakt
        "ligazóns simplificadas", // links vereenvoudigd
        "espazos de nomes traducidos", // naamruimten vertaald
        "formato das cabeceiras", // opmaak kopjes
        "espazos nos modelos", // spaties in sjablonen
        "sintaxe wiki corrixida", // wikisyntaxis hersteld
        "eliminada a ligazón á propia páxina", // link naar zichzelf weg
        "título en letra grosa", // titel vet
        "notas despois da puntuación", // voetnoten na leesteken
        "engadida a lista de referencias", // voetnotenlijst toegevoegd
        "modelos de cita corrixidos", // bronsjablonen hersteld
        "símbolos de grao", // gradentekens
        "ligazóns externas en lista", // externe links als lijst
        "trazos nos intervalos", // liggende streepjes
        "espazos duros", // harde spaties
        "formato de data", // Engelse datums
        "formato das categorías", // opmaak categorieën
        "categorías ao final", // categorieën onderaan
        "espazos", // whitespace
        "espazos", // witruimte aangepast
        "texto modificado", // tekst aangepast
        "editado cun script", // bewerkt met een script
        "engadido texto ao principio", // tekst vooraan toegevoegd
        "engadido texto ao final", // tekst achteraan toegevoegd
        "ligazóns de arquivo para ligazóns mortas: 1", // archieflink voor 1 dode link
        "ligazóns de arquivo para ligazóns mortas: {0}", // archieflinks voor {0} dode links
        "páxinas feitas riscadas: 1", // 1 afgehandelde pagina doorgestreept
        "páxinas feitas riscadas: {0}", // {0} afgehandelde pagina's doorgestreept
        "páxinas feitas retiradas da lista: 1", // 1 afgehandelde pagina van de lijst gehaald
        "páxinas feitas retiradas da lista: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Desfeita a edición propia", // Eigen bewerking teruggedraaid
        "Desfeita a revisión {0} de [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "eliminado o modelo {0}", // sjabloon {0} verwijderd
        "substituído o modelo {0}", // sjabloon {0} gesubstitueerd
        "modelo {0} → {1}", // sjabloon {0} → {1}
        "engadido o modelo {0}", // sjabloon {0} toegevoegd
        "completado o modelo {0}", // sjabloon {0} aangevuld
        "eliminadas as ligazóns a {0}", // links naar {0} verwijderd
        "eliminado o ficheiro {0}", // bestand {0} verwijderd
        "ficheiro {0} posto en comentario", // bestand {0} in commentaar gezet
        "ficheiro {0} → {1}", // bestand {0} → {1}
        "eliminada a categoría {0}", // categorie {0} verwijderd
        "engadida a categoría {0}", // categorie {0} toegevoegd
        "categoría {0} → {1}", // categorie {0} → {1}
        "eliminado '{0}'", // '{0}' verwijderd
        "engadido '{0}'", // '{0}' toegevoegd
        "{0}: eliminado {1}", // {0}: {1} verwijderd
        "{0}: completado {1}", // {0}: {1} ingevuld
        "ortografía: ", // spelling:
    ]),
    ("eu", [
        "kanpo estekak zuzenduta", // externe links hersteld
        "web helbideak zuzenduta", // webadressen hersteld
        "Wikipediako helbidea barne esteka bihurtuta", // Wikipedia-adres als gewone link
        "ISBN formatua", // ISBN-notatie
        "oharraren aurreko zuriunea kenduta", // spatie voor voetnoot weg
        "kategoria bikoiztua kenduta", // dubbele categorie weg
        "erreferentzia bikoiztuak batuta", // dubbele voetnoten samengevoegd
        "dataren formatua", // datumnotatie
        "erreferentzietako datak", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "lerro-jauziak zuzenduta", // regeleinden hersteld
        "hitz errepikatua kenduta", // dubbel woord weg
        "HTMLtik wikitestura", // HTML-opmaak als wikitekst
        "karaktere-kodeak ordezkatuta", // tekencodes vervangen
        "esteka irakurgarriak", // links leesbaar gemaakt
        "estekak sinplifikatuta", // links vereenvoudigd
        "izen-tarteak itzulita", // naamruimten vertaald
        "izenburuen formatua", // opmaak kopjes
        "zuriuneak txantiloietan", // spaties in sjablonen
        "wikisintaxia zuzenduta", // wikisyntaxis hersteld
        "orrialdera berera zihoan esteka kenduta", // link naar zichzelf weg
        "izenburua lodiz", // titel vet
        "oharrak puntuazioaren ondoren", // voetnoten na leesteken
        "erreferentzia zerrenda gehituta", // voetnotenlijst toegevoegd
        "aipu txantiloiak zuzenduta", // bronsjablonen hersteld
        "gradu ikurrak", // gradentekens
        "kanpo estekak zerrendan", // externe links als lijst
        "marratxoak tarteetan", // liggende streepjes
        "zuriune zatiezinak", // harde spaties
        "dataren formatua", // Engelse datums
        "kategorien formatua", // opmaak categorieën
        "kategoriak amaieran", // categorieën onderaan
        "zuriuneak", // whitespace
        "zuriuneak", // witruimte aangepast
        "testua aldatuta", // tekst aangepast
        "script batekin editatuta", // bewerkt met een script
        "testua gehituta hasieran", // tekst vooraan toegevoegd
        "testua gehituta amaieran", // tekst achteraan toegevoegd
        "artxiboko estekak hautsitako esteketarako: 1", // archieflink voor 1 dode link
        "artxiboko estekak hautsitako esteketarako: {0}", // archieflinks voor {0} dode links
        "egindako orrialdeak marratuta: 1", // 1 afgehandelde pagina doorgestreept
        "egindako orrialdeak marratuta: {0}", // {0} afgehandelde pagina's doorgestreept
        "egindako orrialdeak zerrendatik kenduta: 1", // 1 afgehandelde pagina van de lijst gehaald
        "egindako orrialdeak zerrendatik kenduta: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Norberaren aldaketa desegin da", // Eigen bewerking teruggedraaid
        "{0} berrikuspena desegin da ([[Special:Contributions/{1}|{1}]])", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "{0} txantiloia kenduta", // sjabloon {0} verwijderd
        "{0} txantiloia ordezkatuta", // sjabloon {0} gesubstitueerd
        "txantiloia {0} → {1}", // sjabloon {0} → {1}
        "{0} txantiloia gehituta", // sjabloon {0} toegevoegd
        "{0} txantiloia osatuta", // sjabloon {0} aangevuld
        "estekak kenduta: {0}", // links naar {0} verwijderd
        "{0} fitxategia kenduta", // bestand {0} verwijderd
        "{0} fitxategia iruzkin gisa jarrita", // bestand {0} in commentaar gezet
        "fitxategia {0} → {1}", // bestand {0} → {1}
        "{0} kategoria kenduta", // categorie {0} verwijderd
        "{0} kategoria gehituta", // categorie {0} toegevoegd
        "kategoria {0} → {1}", // categorie {0} → {1}
        "'{0}' kenduta", // '{0}' verwijderd
        "'{0}' gehituta", // '{0}' toegevoegd
        "{0}: {1} kenduta", // {0}: {1} verwijderd
        "{0}: {1} beteta", // {0}: {1} ingevuld
        "ortografia: ", // spelling:
    ]),
    ("eo", [
        "riparitaj eksteraj ligiloj", // externe links hersteld
        "riparitaj retadresoj", // webadressen hersteld
        "adreso de Vikipedio al interna ligilo", // Wikipedia-adres als gewone link
        "formo de ISBN", // ISBN-notatie
        "forigita spaceto antaŭ piednoto", // spatie voor voetnoot weg
        "forigita duobla kategorio", // dubbele categorie weg
        "kunigitaj duoblaj referencoj", // dubbele voetnoten samengevoegd
        "formo de dato", // datumnotatie
        "datoj en referencoj", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "riparitaj linisaltoj", // regeleinden hersteld
        "forigita ripetita vorto", // dubbel woord weg
        "HTML al vikiteksto", // HTML-opmaak als wikitekst
        "anstataŭigitaj signokodoj", // tekencodes vervangen
        "legeblaj ligiloj", // links leesbaar gemaakt
        "simpligitaj ligiloj", // links vereenvoudigd
        "tradukitaj nomspacoj", // naamruimten vertaald
        "formo de titoloj", // opmaak kopjes
        "spacetoj en ŝablonoj", // spaties in sjablonen
        "riparita vikisintakso", // wikisyntaxis hersteld
        "forigita ligilo al la paĝo mem", // link naar zichzelf weg
        "titolo grase", // titel vet
        "piednotoj post interpunkcio", // voetnoten na leesteken
        "aldonita listo de referencoj", // voetnotenlijst toegevoegd
        "riparitaj citaj ŝablonoj", // bronsjablonen hersteld
        "gradosignoj", // gradentekens
        "eksteraj ligiloj kiel listo", // externe links als lijst
        "streketoj en intervaloj", // liggende streepjes
        "nerompeblaj spacetoj", // harde spaties
        "formo de dato", // Engelse datums
        "formo de kategorioj", // opmaak categorieën
        "kategorioj ĉe la fino", // categorieën onderaan
        "spacetoj", // whitespace
        "spacetoj", // witruimte aangepast
        "ŝanĝita teksto", // tekst aangepast
        "redaktita per skripto", // bewerkt met een script
        "aldonita teksto komence", // tekst vooraan toegevoegd
        "aldonita teksto fine", // tekst achteraan toegevoegd
        "arkivaj ligiloj por mortaj ligiloj: 1", // archieflink voor 1 dode link
        "arkivaj ligiloj por mortaj ligiloj: {0}", // archieflinks voor {0} dode links
        "trastrekitaj finitaj paĝoj: 1", // 1 afgehandelde pagina doorgestreept
        "trastrekitaj finitaj paĝoj: {0}", // {0} afgehandelde pagina's doorgestreept
        "finitaj paĝoj forigitaj el la listo: 1", // 1 afgehandelde pagina van de lijst gehaald
        "finitaj paĝoj forigitaj el la listo: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Malfarita propra redakto", // Eigen bewerking teruggedraaid
        "Malfarita versio {0} de [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "forigita ŝablono {0}", // sjabloon {0} verwijderd
        "substituita ŝablono {0}", // sjabloon {0} gesubstitueerd
        "ŝablono {0} → {1}", // sjabloon {0} → {1}
        "aldonita ŝablono {0}", // sjabloon {0} toegevoegd
        "kompletigita ŝablono {0}", // sjabloon {0} aangevuld
        "forigitaj ligiloj al {0}", // links naar {0} verwijderd
        "forigita dosiero {0}", // bestand {0} verwijderd
        "dosiero {0} metita en komenton", // bestand {0} in commentaar gezet
        "dosiero {0} → {1}", // bestand {0} → {1}
        "forigita kategorio {0}", // categorie {0} verwijderd
        "aldonita kategorio {0}", // categorie {0} toegevoegd
        "kategorio {0} → {1}", // categorie {0} → {1}
        "forigita '{0}'", // '{0}' verwijderd
        "aldonita '{0}'", // '{0}' toegevoegd
        "{0}: forigita {1}", // {0}: {1} verwijderd
        "{0}: plenigita {1}", // {0}: {1} ingevuld
        "literumado: ", // spelling:
    ]),
    ("af", [
        "eksterne skakels reggemaak", // externe links hersteld
        "webadresse reggemaak", // webadressen hersteld
        "Wikipedia-adres as interne skakel", // Wikipedia-adres als gewone link
        "ISBN-formaat", // ISBN-notatie
        "spasie voor voetnoot verwyder", // spatie voor voetnoot weg
        "dubbele kategorie verwyder", // dubbele categorie weg
        "dubbele verwysings saamgevoeg", // dubbele voetnoten samengevoegd
        "datumformaat", // datumnotatie
        "datums in verwysings", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "reëlbreuke reggemaak", // regeleinden hersteld
        "dubbele woord verwyder", // dubbel woord weg
        "HTML na wikiteks", // HTML-opmaak als wikitekst
        "karakterkodes vervang", // tekencodes vervangen
        "leesbare skakels", // links leesbaar gemaakt
        "skakels vereenvoudig", // links vereenvoudigd
        "naamruimtes vertaal", // naamruimten vertaald
        "uitleg van opskrifte", // opmaak kopjes
        "spasies in sjablone", // spaties in sjablonen
        "wikisintaksis reggemaak", // wikisyntaxis hersteld
        "skakel na die bladsy self verwyder", // link naar zichzelf weg
        "titel in vetdruk", // titel vet
        "voetnote ná leestekens", // voetnoten na leesteken
        "lys verwysings bygevoeg", // voetnotenlijst toegevoegd
        "bronsjablone reggemaak", // bronsjablonen hersteld
        "graadtekens", // gradentekens
        "eksterne skakels as lys", // externe links als lijst
        "aandagstrepe in reekse", // liggende streepjes
        "vaste spasies", // harde spaties
        "datumformaat", // Engelse datums
        "uitleg van kategorieë", // opmaak categorieën
        "kategorieë onderaan", // categorieën onderaan
        "spasies", // whitespace
        "spasies", // witruimte aangepast
        "teks gewysig", // tekst aangepast
        "met 'n skrip gewysig", // bewerkt met een script
        "teks boaan bygevoeg", // tekst vooraan toegevoegd
        "teks onderaan bygevoeg", // tekst achteraan toegevoegd
        "argiefskakels vir dooie skakels: 1", // archieflink voor 1 dode link
        "argiefskakels vir dooie skakels: {0}", // archieflinks voor {0} dode links
        "afgehandelde bladsye deurgehaal: 1", // 1 afgehandelde pagina doorgestreept
        "afgehandelde bladsye deurgehaal: {0}", // {0} afgehandelde pagina's doorgestreept
        "afgehandelde bladsye van die lys verwyder: 1", // 1 afgehandelde pagina van de lijst gehaald
        "afgehandelde bladsye van die lys verwyder: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Eie wysiging ongedaan gemaak", // Eigen bewerking teruggedraaid
        "Wysiging {0} deur [[Special:Contributions/{1}|{1}]] ongedaan gemaak", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "sjabloon {0} verwyder", // sjabloon {0} verwijderd
        "sjabloon {0} vervang deur sy inhoud", // sjabloon {0} gesubstitueerd
        "sjabloon {0} → {1}", // sjabloon {0} → {1}
        "sjabloon {0} bygevoeg", // sjabloon {0} toegevoegd
        "sjabloon {0} aangevul", // sjabloon {0} aangevuld
        "skakels na {0} verwyder", // links naar {0} verwijderd
        "lêer {0} verwyder", // bestand {0} verwijderd
        "lêer {0} in kommentaar geplaas", // bestand {0} in commentaar gezet
        "lêer {0} → {1}", // bestand {0} → {1}
        "kategorie {0} verwyder", // categorie {0} verwijderd
        "kategorie {0} bygevoeg", // categorie {0} toegevoegd
        "kategorie {0} → {1}", // categorie {0} → {1}
        "'{0}' verwyder", // '{0}' verwijderd
        "'{0}' bygevoeg", // '{0}' toegevoegd
        "{0}: {1} verwyder", // {0}: {1} verwijderd
        "{0}: {1} ingevul", // {0}: {1} ingevuld
        "spelling: ", // spelling:
    ]),
    ("ms", [
        "membaiki pautan luar", // externe links hersteld
        "membaiki alamat web", // webadressen hersteld
        "alamat Wikipedia kepada pautan dalaman", // Wikipedia-adres als gewone link
        "format ISBN", // ISBN-notatie
        "membuang ruang sebelum nota kaki", // spatie voor voetnoot weg
        "membuang kategori berganda", // dubbele categorie weg
        "menggabungkan rujukan berganda", // dubbele voetnoten samengevoegd
        "format tarikh", // datumnotatie
        "tarikh dalam rujukan", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "membaiki pemisah baris", // regeleinden hersteld
        "membuang perkataan berulang", // dubbel woord weg
        "HTML kepada teks wiki", // HTML-opmaak als wikitekst
        "menggantikan kod aksara", // tekencodes vervangen
        "pautan mudah dibaca", // links leesbaar gemaakt
        "meringkaskan pautan", // links vereenvoudigd
        "menterjemah ruang nama", // naamruimten vertaald
        "format tajuk bahagian", // opmaak kopjes
        "ruang dalam templat", // spaties in sjablonen
        "membaiki sintaks wiki", // wikisyntaxis hersteld
        "membuang pautan ke laman sendiri", // link naar zichzelf weg
        "tajuk huruf tebal", // titel vet
        "nota kaki selepas tanda baca", // voetnoten na leesteken
        "menambah senarai rujukan", // voetnotenlijst toegevoegd
        "membaiki templat petikan", // bronsjablonen hersteld
        "simbol darjah", // gradentekens
        "pautan luar sebagai senarai", // externe links als lijst
        "tanda sempang julat", // liggende streepjes
        "ruang tanpa pisah", // harde spaties
        "format tarikh", // Engelse datums
        "format kategori", // opmaak categorieën
        "kategori di hujung", // categorieën onderaan
        "ruang kosong", // whitespace
        "ruang kosong", // witruimte aangepast
        "mengubah teks", // tekst aangepast
        "disunting dengan skrip", // bewerkt met een script
        "menambah teks di atas", // tekst vooraan toegevoegd
        "menambah teks di bawah", // tekst achteraan toegevoegd
        "pautan arkib untuk pautan mati: 1", // archieflink voor 1 dode link
        "pautan arkib untuk pautan mati: {0}", // archieflinks voor {0} dode links
        "laman siap dipotong: 1", // 1 afgehandelde pagina doorgestreept
        "laman siap dipotong: {0}", // {0} afgehandelde pagina's doorgestreept
        "laman siap dibuang daripada senarai: 1", // 1 afgehandelde pagina van de lijst gehaald
        "laman siap dibuang daripada senarai: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Membatalkan suntingan sendiri", // Eigen bewerking teruggedraaid
        "Membatalkan semakan {0} oleh [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "membuang templat {0}", // sjabloon {0} verwijderd
        "menggantikan templat {0} dengan kandungannya", // sjabloon {0} gesubstitueerd
        "templat {0} → {1}", // sjabloon {0} → {1}
        "menambah templat {0}", // sjabloon {0} toegevoegd
        "melengkapkan templat {0}", // sjabloon {0} aangevuld
        "membuang pautan ke {0}", // links naar {0} verwijderd
        "membuang fail {0}", // bestand {0} verwijderd
        "menjadikan fail {0} sebagai komen", // bestand {0} in commentaar gezet
        "fail {0} → {1}", // bestand {0} → {1}
        "membuang kategori {0}", // categorie {0} verwijderd
        "menambah kategori {0}", // categorie {0} toegevoegd
        "kategori {0} → {1}", // categorie {0} → {1}
        "membuang '{0}'", // '{0}' verwijderd
        "menambah '{0}'", // '{0}' toegevoegd
        "{0}: membuang {1}", // {0}: {1} verwijderd
        "{0}: mengisi {1}", // {0}: {1} ingevuld
        "ejaan: ", // spelling:
    ]),
    ("hi", [
        "बाहरी कड़ियाँ ठीक कीं", // externe links hersteld
        "वेब पते ठीक किए", // webadressen hersteld
        "विकिपीडिया पते को आंतरिक कड़ी बनाया", // Wikipedia-adres als gewone link
        "ISBN प्रारूप", // ISBN-notatie
        "पादटिप्पणी से पहले का रिक्त स्थान हटाया", // spatie voor voetnoot weg
        "दोहरी श्रेणी हटाई", // dubbele categorie weg
        "दोहरे संदर्भ मिलाए", // dubbele voetnoten samengevoegd
        "तिथि प्रारूप", // datumnotatie
        "संदर्भों में तिथियाँ", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "पंक्ति विराम ठीक किए", // regeleinden hersteld
        "दोहराया गया शब्द हटाया", // dubbel woord weg
        "HTML से विकिपाठ", // HTML-opmaak als wikitekst
        "वर्ण कोड बदले", // tekencodes vervangen
        "पठनीय कड़ियाँ", // links leesbaar gemaakt
        "कड़ियाँ सरल कीं", // links vereenvoudigd
        "नामस्थानों का अनुवाद", // naamruimten vertaald
        "शीर्षकों का स्वरूप", // opmaak kopjes
        "साँचों में रिक्त स्थान", // spaties in sjablonen
        "विकि सिंटैक्स ठीक किया", // wikisyntaxis hersteld
        "पृष्ठ की स्वयं से जुड़ी कड़ी हटाई", // link naar zichzelf weg
        "शीर्षक मोटे अक्षरों में", // titel vet
        "पादटिप्पणियाँ विराम चिह्न के बाद", // voetnoten na leesteken
        "संदर्भ सूची जोड़ी", // voetnotenlijst toegevoegd
        "संदर्भ साँचे ठीक किए", // bronsjablonen hersteld
        "डिग्री चिह्न", // gradentekens
        "बाहरी कड़ियाँ सूची के रूप में", // externe links als lijst
        "अवधियों में डैश", // liggende streepjes
        "अविभाज्य रिक्त स्थान", // harde spaties
        "तिथि प्रारूप", // Engelse datums
        "श्रेणियों का स्वरूप", // opmaak categorieën
        "श्रेणियाँ अंत में", // categorieën onderaan
        "रिक्त स्थान", // whitespace
        "रिक्त स्थान", // witruimte aangepast
        "पाठ बदला", // tekst aangepast
        "स्क्रिप्ट से संपादित", // bewerkt met een script
        "आरंभ में पाठ जोड़ा", // tekst vooraan toegevoegd
        "अंत में पाठ जोड़ा", // tekst achteraan toegevoegd
        "मृत कड़ियों के लिए पुरालेख कड़ियाँ: 1", // archieflink voor 1 dode link
        "मृत कड़ियों के लिए पुरालेख कड़ियाँ: {0}", // archieflinks voor {0} dode links
        "पूर्ण पृष्ठ काटे गए: 1", // 1 afgehandelde pagina doorgestreept
        "पूर्ण पृष्ठ काटे गए: {0}", // {0} afgehandelde pagina's doorgestreept
        "सूची से हटाए गए पूर्ण पृष्ठ: 1", // 1 afgehandelde pagina van de lijst gehaald
        "सूची से हटाए गए पूर्ण पृष्ठ: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "अपना संपादन पूर्ववत किया", // Eigen bewerking teruggedraaid
        "[[Special:Contributions/{1}|{1}]] द्वारा किया गया अवतरण {0} पूर्ववत किया", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "साँचा {0} हटाया", // sjabloon {0} verwijderd
        "साँचा {0} प्रतिस्थापित किया", // sjabloon {0} gesubstitueerd
        "साँचा {0} → {1}", // sjabloon {0} → {1}
        "साँचा {0} जोड़ा", // sjabloon {0} toegevoegd
        "साँचा {0} पूरा किया", // sjabloon {0} aangevuld
        "{0} की कड़ियाँ हटाईं", // links naar {0} verwijderd
        "चित्र {0} हटाया", // bestand {0} verwijderd
        "चित्र {0} को टिप्पणी में रखा", // bestand {0} in commentaar gezet
        "चित्र {0} → {1}", // bestand {0} → {1}
        "श्रेणी {0} हटाई", // categorie {0} verwijderd
        "श्रेणी {0} जोड़ी", // categorie {0} toegevoegd
        "श्रेणी {0} → {1}", // categorie {0} → {1}
        "'{0}' हटाया", // '{0}' verwijderd
        "'{0}' जोड़ा", // '{0}' toegevoegd
        "{0}: {1} हटाया", // {0}: {1} verwijderd
        "{0}: {1} भरा", // {0}: {1} ingevuld
        "वर्तनी: ", // spelling:
    ]),
    ("bn", [
        "বহিঃসংযোগ ঠিক করা হয়েছে", // externe links hersteld
        "ওয়েব ঠিকানা ঠিক করা হয়েছে", // webadressen hersteld
        "উইকিপিডিয়ার ঠিকানা থেকে অভ্যন্তরীণ সংযোগ", // Wikipedia-adres als gewone link
        "ISBN বিন্যাস", // ISBN-notatie
        "পাদটীকার আগের ফাঁকা স্থান অপসারণ", // spatie voor voetnoot weg
        "দ্বৈত বিষয়শ্রেণী অপসারণ", // dubbele categorie weg
        "একই তথ্যসূত্র একত্রীকরণ", // dubbele voetnoten samengevoegd
        "তারিখের বিন্যাস", // datumnotatie
        "তথ্যসূত্রে তারিখ", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "লাইন বিরতি সংশোধন", // regeleinden hersteld
        "পুনরাবৃত্ত শব্দ অপসারণ", // dubbel woord weg
        "HTML থেকে উইকিপাঠ্য", // HTML-opmaak als wikitekst
        "অক্ষর কোড প্রতিস্থাপন", // tekencodes vervangen
        "পাঠযোগ্য সংযোগ", // links leesbaar gemaakt
        "সংযোগ সরলীকরণ", // links vereenvoudigd
        "নামস্থান অনুবাদ", // naamruimten vertaald
        "শিরোনামের বিন্যাস", // opmaak kopjes
        "টেমপ্লেটে ফাঁকা স্থান", // spaties in sjablonen
        "উইকি সিনট্যাক্স সংশোধন", // wikisyntaxis hersteld
        "নিজ পাতার সংযোগ অপসারণ", // link naar zichzelf weg
        "শিরোনাম গাঢ়", // titel vet
        "যতিচিহ্নের পরে পাদটীকা", // voetnoten na leesteken
        "তথ্যসূত্র তালিকা যোগ", // voetnotenlijst toegevoegd
        "উদ্ধৃতি টেমপ্লেট সংশোধন", // bronsjablonen hersteld
        "ডিগ্রি চিহ্ন", // gradentekens
        "তালিকা আকারে বহিঃসংযোগ", // externe links als lijst
        "পরিসরে ড্যাশ", // liggende streepjes
        "অবিচ্ছেদ্য ফাঁকা স্থান", // harde spaties
        "তারিখের বিন্যাস", // Engelse datums
        "বিষয়শ্রেণীর বিন্যাস", // opmaak categorieën
        "শেষে বিষয়শ্রেণী", // categorieën onderaan
        "ফাঁকা স্থান", // whitespace
        "ফাঁকা স্থান", // witruimte aangepast
        "পাঠ্য পরিবর্তন", // tekst aangepast
        "স্ক্রিপ্ট দিয়ে সম্পাদিত", // bewerkt met een script
        "শুরুতে পাঠ্য যোগ", // tekst vooraan toegevoegd
        "শেষে পাঠ্য যোগ", // tekst achteraan toegevoegd
        "অকার্যকর সংযোগের জন্য আর্কাইভ সংযোগ: 1", // archieflink voor 1 dode link
        "অকার্যকর সংযোগের জন্য আর্কাইভ সংযোগ: {0}", // archieflinks voor {0} dode links
        "সম্পন্ন পাতা কেটে দেওয়া হয়েছে: 1", // 1 afgehandelde pagina doorgestreept
        "সম্পন্ন পাতা কেটে দেওয়া হয়েছে: {0}", // {0} afgehandelde pagina's doorgestreept
        "তালিকা থেকে সম্পন্ন পাতা অপসারণ: 1", // 1 afgehandelde pagina van de lijst gehaald
        "তালিকা থেকে সম্পন্ন পাতা অপসারণ: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "নিজের সম্পাদনা বাতিল", // Eigen bewerking teruggedraaid
        "[[Special:Contributions/{1}|{1}]]-এর করা {0} নং সংশোধন বাতিল", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "টেমপ্লেট {0} অপসারণ", // sjabloon {0} verwijderd
        "টেমপ্লেট {0} সাবস্টিটিউট", // sjabloon {0} gesubstitueerd
        "টেমপ্লেট {0} → {1}", // sjabloon {0} → {1}
        "টেমপ্লেট {0} যোগ", // sjabloon {0} toegevoegd
        "টেমপ্লেট {0} সম্পূর্ণ করা হয়েছে", // sjabloon {0} aangevuld
        "{0}-এর সংযোগ অপসারণ", // links naar {0} verwijderd
        "চিত্র {0} অপসারণ", // bestand {0} verwijderd
        "চিত্র {0} মন্তব্যে রাখা হয়েছে", // bestand {0} in commentaar gezet
        "চিত্র {0} → {1}", // bestand {0} → {1}
        "বিষয়শ্রেণী {0} অপসারণ", // categorie {0} verwijderd
        "বিষয়শ্রেণী {0} যোগ", // categorie {0} toegevoegd
        "বিষয়শ্রেণী {0} → {1}", // categorie {0} → {1}
        "'{0}' অপসারণ", // '{0}' verwijderd
        "'{0}' যোগ", // '{0}' toegevoegd
        "{0}: {1} অপসারণ", // {0}: {1} verwijderd
        "{0}: {1} পূরণ", // {0}: {1} ingevuld
        "বানান: ", // spelling:
    ]),
    ("th", [
        "แก้ไขแหล่งข้อมูลอื่น", // externe links hersteld
        "แก้ไขที่อยู่เว็บ", // webadressen hersteld
        "เปลี่ยนที่อยู่วิกิพีเดียเป็นลิงก์ภายใน", // Wikipedia-adres als gewone link
        "รูปแบบ ISBN", // ISBN-notatie
        "ลบช่องว่างหน้าเชิงอรรถ", // spatie voor voetnoot weg
        "ลบหมวดหมู่ซ้ำ", // dubbele categorie weg
        "รวมอ้างอิงที่ซ้ำกัน", // dubbele voetnoten samengevoegd
        "รูปแบบวันที่", // datumnotatie
        "วันที่ในอ้างอิง", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "แก้ไขการขึ้นบรรทัดใหม่", // regeleinden hersteld
        "ลบคำซ้ำ", // dubbel woord weg
        "เปลี่ยน HTML เป็นข้อความวิกิ", // HTML-opmaak als wikitekst
        "แทนที่รหัสอักขระ", // tekencodes vervangen
        "ทำให้ลิงก์อ่านง่าย", // links leesbaar gemaakt
        "ทำลิงก์ให้สั้นลง", // links vereenvoudigd
        "แปลเนมสเปซ", // naamruimten vertaald
        "จัดรูปแบบหัวข้อ", // opmaak kopjes
        "ช่องว่างในแม่แบบ", // spaties in sjablonen
        "แก้ไขไวยากรณ์วิกิ", // wikisyntaxis hersteld
        "ลบลิงก์ไปยังหน้าตัวเอง", // link naar zichzelf weg
        "ชื่อเรื่องเป็นตัวหนา", // titel vet
        "เชิงอรรถหลังเครื่องหมายวรรคตอน", // voetnoten na leesteken
        "เพิ่มรายการอ้างอิง", // voetnotenlijst toegevoegd
        "แก้ไขแม่แบบอ้างอิง", // bronsjablonen hersteld
        "เครื่องหมายองศา", // gradentekens
        "แหล่งข้อมูลอื่นเป็นรายการ", // externe links als lijst
        "ขีดในช่วงตัวเลข", // liggende streepjes
        "ช่องว่างไม่ตัดบรรทัด", // harde spaties
        "รูปแบบวันที่", // Engelse datums
        "จัดรูปแบบหมวดหมู่", // opmaak categorieën
        "หมวดหมู่ไว้ท้ายหน้า", // categorieën onderaan
        "ช่องว่าง", // whitespace
        "ช่องว่าง", // witruimte aangepast
        "เปลี่ยนข้อความ", // tekst aangepast
        "แก้ไขด้วยสคริปต์", // bewerkt met een script
        "เพิ่มข้อความด้านบน", // tekst vooraan toegevoegd
        "เพิ่มข้อความด้านล่าง", // tekst achteraan toegevoegd
        "ลิงก์คลังข้อมูลสำหรับลิงก์เสีย: 1", // archieflink voor 1 dode link
        "ลิงก์คลังข้อมูลสำหรับลิงก์เสีย: {0}", // archieflinks voor {0} dode links
        "ขีดฆ่าหน้าที่ทำเสร็จแล้ว: 1", // 1 afgehandelde pagina doorgestreept
        "ขีดฆ่าหน้าที่ทำเสร็จแล้ว: {0}", // {0} afgehandelde pagina's doorgestreept
        "นำหน้าที่ทำเสร็จแล้วออกจากรายการ: 1", // 1 afgehandelde pagina van de lijst gehaald
        "นำหน้าที่ทำเสร็จแล้วออกจากรายการ: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "ย้อนการแก้ไขของตนเอง", // Eigen bewerking teruggedraaid
        "ย้อนการแก้ไขที่ {0} โดย [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "ลบแม่แบบ {0}", // sjabloon {0} verwijderd
        "แทนที่แม่แบบ {0} ด้วยเนื้อหา", // sjabloon {0} gesubstitueerd
        "แม่แบบ {0} → {1}", // sjabloon {0} → {1}
        "เพิ่มแม่แบบ {0}", // sjabloon {0} toegevoegd
        "เติมข้อมูลแม่แบบ {0}", // sjabloon {0} aangevuld
        "ลบลิงก์ไปยัง {0}", // links naar {0} verwijderd
        "ลบไฟล์ {0}", // bestand {0} verwijderd
        "ใส่ไฟล์ {0} ไว้ในความเห็น", // bestand {0} in commentaar gezet
        "ไฟล์ {0} → {1}", // bestand {0} → {1}
        "ลบหมวดหมู่ {0}", // categorie {0} verwijderd
        "เพิ่มหมวดหมู่ {0}", // categorie {0} toegevoegd
        "หมวดหมู่ {0} → {1}", // categorie {0} → {1}
        "ลบ '{0}'", // '{0}' verwijderd
        "เพิ่ม '{0}'", // '{0}' toegevoegd
        "{0}: ลบ {1}", // {0}: {1} verwijderd
        "{0}: เติม {1}", // {0}: {1} ingevuld
        "ตัวสะกด: ", // spelling:
    ]),
    ("be", [
        "выпраўлены знешнія спасылкі", // externe links hersteld
        "выпраўлены вэб-адрасы", // webadressen hersteld
        "адрас Вікіпедыі заменены ўнутранай спасылкай", // Wikipedia-adres als gewone link
        "фармат ISBN", // ISBN-notatie
        "прыбраны прабел перад зноскай", // spatie voor voetnoot weg
        "прыбрана паўторная катэгорыя", // dubbele categorie weg
        "аб’яднаны аднолькавыя зноскі", // dubbele voetnoten samengevoegd
        "фармат даты", // datumnotatie
        "даты ў крыніцах", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "выпраўлены разрывы радкоў", // regeleinden hersteld
        "прыбрана паўторанае слова", // dubbel woord weg
        "HTML заменены вікітэкстам", // HTML-opmaak als wikitekst
        "заменены коды сімвалаў", // tekencodes vervangen
        "чытэльныя спасылкі", // links leesbaar gemaakt
        "спрошчаны спасылкі", // links vereenvoudigd
        "перакладзены прасторы назваў", // naamruimten vertaald
        "афармленне загалоўкаў", // opmaak kopjes
        "прабелы ў шаблонах", // spaties in sjablonen
        "выпраўлены вікісінтаксіс", // wikisyntaxis hersteld
        "прыбрана спасылка на саму сябе", // link naar zichzelf weg
        "назва тлустым шрыфтам", // titel vet
        "зноскі пасля знакаў прыпынку", // voetnoten na leesteken
        "дададзены спіс крыніц", // voetnotenlijst toegevoegd
        "выпраўлены шаблоны крыніц", // bronsjablonen hersteld
        "знакі градуса", // gradentekens
        "знешнія спасылкі спісам", // externe links als lijst
        "працяжнікі ў дыяпазонах", // liggende streepjes
        "непарыўныя прабелы", // harde spaties
        "фармат даты", // Engelse datums
        "афармленне катэгорый", // opmaak categorieën
        "катэгорыі ў канцы", // categorieën onderaan
        "прабелы", // whitespace
        "прабелы", // witruimte aangepast
        "зменены тэкст", // tekst aangepast
        "адрэдагавана скрыптам", // bewerkt met een script
        "дададзены тэкст у пачатку", // tekst vooraan toegevoegd
        "дададзены тэкст у канцы", // tekst achteraan toegevoegd
        "архіўныя спасылкі для мёртвых спасылак: 1", // archieflink voor 1 dode link
        "архіўныя спасылкі для мёртвых спасылак: {0}", // archieflinks voor {0} dode links
        "выкраслены апрацаваныя старонкі: 1", // 1 afgehandelde pagina doorgestreept
        "выкраслены апрацаваныя старонкі: {0}", // {0} afgehandelde pagina's doorgestreept
        "апрацаваныя старонкі прыбраны са спіса: 1", // 1 afgehandelde pagina van de lijst gehaald
        "апрацаваныя старонкі прыбраны са спіса: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Адменена ўласная праўка", // Eigen bewerking teruggedraaid
        "Адменена праўка {0} удзельніка [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "прыбраны шаблон {0}", // sjabloon {0} verwijderd
        "падстаўлены шаблон {0}", // sjabloon {0} gesubstitueerd
        "шаблон {0} → {1}", // sjabloon {0} → {1}
        "дададзены шаблон {0}", // sjabloon {0} toegevoegd
        "дапоўнены шаблон {0}", // sjabloon {0} aangevuld
        "прыбраны спасылкі на {0}", // links naar {0} verwijderd
        "прыбраны файл {0}", // bestand {0} verwijderd
        "файл {0} закаментаваны", // bestand {0} in commentaar gezet
        "файл {0} → {1}", // bestand {0} → {1}
        "прыбрана катэгорыя {0}", // categorie {0} verwijderd
        "дададзена катэгорыя {0}", // categorie {0} toegevoegd
        "катэгорыя {0} → {1}", // categorie {0} → {1}
        "прыбрана '{0}'", // '{0}' verwijderd
        "дададзена '{0}'", // '{0}' toegevoegd
        "{0}: прыбрана {1}", // {0}: {1} verwijderd
        "{0}: запоўнена {1}", // {0}: {1} ingevuld
        "правапіс: ", // spelling:
    ]),
    ("mk", [
        "поправени надворешни врски", // externe links hersteld
        "поправени мрежни адреси", // webadressen hersteld
        "адреса на Википедија во внатрешна врска", // Wikipedia-adres als gewone link
        "формат на ISBN", // ISBN-notatie
        "отстрането празно место пред фуснота", // spatie voor voetnoot weg
        "отстранета двојна категорија", // dubbele categorie weg
        "споени двојни наводи", // dubbele voetnoten samengevoegd
        "формат на датум", // datumnotatie
        "датуми во наводи", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "поправени прекини на редови", // regeleinden hersteld
        "отстранет повторен збор", // dubbel woord weg
        "HTML во викитекст", // HTML-opmaak als wikitekst
        "заменети кодови на знаци", // tekencodes vervangen
        "читливи врски", // links leesbaar gemaakt
        "поедноставени врски", // links vereenvoudigd
        "преведени именски простори", // naamruimten vertaald
        "уредување на наслови", // opmaak kopjes
        "празни места во шаблони", // spaties in sjablonen
        "поправена викисинтакса", // wikisyntaxis hersteld
        "отстранета врска кон самата страница", // link naar zichzelf weg
        "насловот задебелен", // titel vet
        "фусноти по интерпункција", // voetnoten na leesteken
        "додаден список на наводи", // voetnotenlijst toegevoegd
        "поправени шаблони за наведување", // bronsjablonen hersteld
        "знаци за степен", // gradentekens
        "надворешни врски како список", // externe links als lijst
        "црти во опсези", // liggende streepjes
        "непрекинливи празни места", // harde spaties
        "формат на датум", // Engelse datums
        "уредување на категории", // opmaak categorieën
        "категории на крајот", // categorieën onderaan
        "празни места", // whitespace
        "празни места", // witruimte aangepast
        "изменет текст", // tekst aangepast
        "уредено со скрипта", // bewerkt met een script
        "додаден текст на почетокот", // tekst vooraan toegevoegd
        "додаден текст на крајот", // tekst achteraan toegevoegd
        "архивски врски за мртви врски: 1", // archieflink voor 1 dode link
        "архивски врски за мртви врски: {0}", // archieflinks voor {0} dode links
        "прецртани завршени страници: 1", // 1 afgehandelde pagina doorgestreept
        "прецртани завршени страници: {0}", // {0} afgehandelde pagina's doorgestreept
        "завршени страници отстранети од списокот: 1", // 1 afgehandelde pagina van de lijst gehaald
        "завршени страници отстранети од списокот: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Откажано сопствено уредување", // Eigen bewerking teruggedraaid
        "Откажано уредувањето {0} на [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "отстранет шаблонот {0}", // sjabloon {0} verwijderd
        "заменет шаблонот {0} со содржината", // sjabloon {0} gesubstitueerd
        "шаблон {0} → {1}", // sjabloon {0} → {1}
        "додаден шаблонот {0}", // sjabloon {0} toegevoegd
        "дополнет шаблонот {0}", // sjabloon {0} aangevuld
        "отстранети врски кон {0}", // links naar {0} verwijderd
        "отстранета податотеката {0}", // bestand {0} verwijderd
        "податотеката {0} ставена во коментар", // bestand {0} in commentaar gezet
        "податотека {0} → {1}", // bestand {0} → {1}
        "отстранета категоријата {0}", // categorie {0} verwijderd
        "додадена категоријата {0}", // categorie {0} toegevoegd
        "категорија {0} → {1}", // categorie {0} → {1}
        "отстрането '{0}'", // '{0}' verwijderd
        "додадено '{0}'", // '{0}' toegevoegd
        "{0}: отстрането {1}", // {0}: {1} verwijderd
        "{0}: пополнето {1}", // {0}: {1} ingevuld
        "правопис: ", // spelling:
    ]),
    ("sq", [
        "u ndreqën lidhjet e jashtme", // externe links hersteld
        "u ndreqën adresat e internetit", // webadressen hersteld
        "adresa e Wikipedias në lidhje të brendshme", // Wikipedia-adres als gewone link
        "formati i ISBN-së", // ISBN-notatie
        "u hoq hapësira para shënimit", // spatie voor voetnoot weg
        "u hoq kategoria e dyfishtë", // dubbele categorie weg
        "u bashkuan referencat e dyfishta", // dubbele voetnoten samengevoegd
        "formati i datës", // datumnotatie
        "datat në referenca", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "u ndreqën ndarjet e rreshtave", // regeleinden hersteld
        "u hoq fjala e përsëritur", // dubbel woord weg
        "HTML në wikitekst", // HTML-opmaak als wikitekst
        "u zëvendësuan kodet e shkronjave", // tekencodes vervangen
        "lidhje të lexueshme", // links leesbaar gemaakt
        "u thjeshtuan lidhjet", // links vereenvoudigd
        "u përkthyen hapësirat e emrave", // naamruimten vertaald
        "formati i titujve", // opmaak kopjes
        "hapësirat në stampa", // spaties in sjablonen
        "u ndreq sintaksa wiki", // wikisyntaxis hersteld
        "u hoq lidhja te vetë faqja", // link naar zichzelf weg
        "titulli me të trasha", // titel vet
        "shënimet pas pikësimit", // voetnoten na leesteken
        "u shtua lista e referencave", // voetnotenlijst toegevoegd
        "u ndreqën stampat e citimit", // bronsjablonen hersteld
        "shenjat e gradës", // gradentekens
        "lidhjet e jashtme si listë", // externe links als lijst
        "vizat në intervale", // liggende streepjes
        "hapësira të pandashme", // harde spaties
        "formati i datës", // Engelse datums
        "formati i kategorive", // opmaak categorieën
        "kategoritë në fund", // categorieën onderaan
        "hapësirat", // whitespace
        "hapësirat", // witruimte aangepast
        "u ndryshua teksti", // tekst aangepast
        "redaktuar me skript", // bewerkt met een script
        "u shtua tekst në fillim", // tekst vooraan toegevoegd
        "u shtua tekst në fund", // tekst achteraan toegevoegd
        "lidhje arkivi për lidhje të vdekura: 1", // archieflink voor 1 dode link
        "lidhje arkivi për lidhje të vdekura: {0}", // archieflinks voor {0} dode links
        "faqe të përfunduara të shënuara me vizë: 1", // 1 afgehandelde pagina doorgestreept
        "faqe të përfunduara të shënuara me vizë: {0}", // {0} afgehandelde pagina's doorgestreept
        "faqe të përfunduara të hequra nga lista: 1", // 1 afgehandelde pagina van de lijst gehaald
        "faqe të përfunduara të hequra nga lista: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "U zhbë redaktimi vetjak", // Eigen bewerking teruggedraaid
        "U zhbë versioni {0} nga [[Special:Contributions/{1}|{1}]]", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "u hoq stampa {0}", // sjabloon {0} verwijderd
        "u zëvendësua stampa {0}", // sjabloon {0} gesubstitueerd
        "stampa {0} → {1}", // sjabloon {0} → {1}
        "u shtua stampa {0}", // sjabloon {0} toegevoegd
        "u plotësua stampa {0}", // sjabloon {0} aangevuld
        "u hoqën lidhjet te {0}", // links naar {0} verwijderd
        "u hoq skeda {0}", // bestand {0} verwijderd
        "skeda {0} u vu në koment", // bestand {0} in commentaar gezet
        "skeda {0} → {1}", // bestand {0} → {1}
        "u hoq kategoria {0}", // categorie {0} verwijderd
        "u shtua kategoria {0}", // categorie {0} toegevoegd
        "kategoria {0} → {1}", // categorie {0} → {1}
        "u hoq '{0}'", // '{0}' verwijderd
        "u shtua '{0}'", // '{0}' toegevoegd
        "{0}: u hoq {1}", // {0}: {1} verwijderd
        "{0}: u plotësua {1}", // {0}: {1} ingevuld
        "drejtshkrimi: ", // spelling:
    ]),
    ("az", [
        "xarici keçidlər düzəldildi", // externe links hersteld
        "veb ünvanlar düzəldildi", // webadressen hersteld
        "Vikipediya ünvanı daxili keçidə çevrildi", // Wikipedia-adres als gewone link
        "ISBN formatı", // ISBN-notatie
        "istinaddan əvvəlki boşluq silindi", // spatie voor voetnoot weg
        "təkrar kateqoriya silindi", // dubbele categorie weg
        "təkrar istinadlar birləşdirildi", // dubbele voetnoten samengevoegd
        "tarix formatı", // datumnotatie
        "istinadlarda tarixlər", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "sətir sonları düzəldildi", // regeleinden hersteld
        "təkrar söz silindi", // dubbel woord weg
        "HTML vikimətnə çevrildi", // HTML-opmaak als wikitekst
        "simvol kodları əvəz edildi", // tekencodes vervangen
        "oxunaqlı keçidlər", // links leesbaar gemaakt
        "keçidlər sadələşdirildi", // links vereenvoudigd
        "ad fəzaları tərcümə edildi", // naamruimten vertaald
        "başlıqların formatı", // opmaak kopjes
        "şablonlarda boşluqlar", // spaties in sjablonen
        "viki sintaksisi düzəldildi", // wikisyntaxis hersteld
        "səhifənin özünə keçidi silindi", // link naar zichzelf weg
        "başlıq qalın şriftlə", // titel vet
        "istinadlar durğu işarəsindən sonra", // voetnoten na leesteken
        "istinad siyahısı əlavə edildi", // voetnotenlijst toegevoegd
        "istinad şablonları düzəldildi", // bronsjablonen hersteld
        "dərəcə işarələri", // gradentekens
        "xarici keçidlər siyahı şəklində", // externe links als lijst
        "aralıqlarda tirelər", // liggende streepjes
        "bölünməz boşluqlar", // harde spaties
        "tarix formatı", // Engelse datums
        "kateqoriyaların formatı", // opmaak categorieën
        "kateqoriyalar sonda", // categorieën onderaan
        "boşluqlar", // whitespace
        "boşluqlar", // witruimte aangepast
        "mətn dəyişdirildi", // tekst aangepast
        "skriptlə redaktə edildi", // bewerkt met een script
        "əvvələ mətn əlavə edildi", // tekst vooraan toegevoegd
        "sona mətn əlavə edildi", // tekst achteraan toegevoegd
        "ölü keçidlər üçün arxiv keçidləri: 1", // archieflink voor 1 dode link
        "ölü keçidlər üçün arxiv keçidləri: {0}", // archieflinks voor {0} dode links
        "üstündən xətt çəkilən tamamlanmış səhifələr: 1", // 1 afgehandelde pagina doorgestreept
        "üstündən xətt çəkilən tamamlanmış səhifələr: {0}", // {0} afgehandelde pagina's doorgestreept
        "siyahıdan çıxarılan tamamlanmış səhifələr: 1", // 1 afgehandelde pagina van de lijst gehaald
        "siyahıdan çıxarılan tamamlanmış səhifələr: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Öz redaktəsi geri qaytarıldı", // Eigen bewerking teruggedraaid
        "[[Special:Contributions/{1}|{1}]] tərəfindən edilmiş {0} dəyişikliyi geri qaytarıldı", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "{0} şablonu silindi", // sjabloon {0} verwijderd
        "{0} şablonu məzmunu ilə əvəz edildi", // sjabloon {0} gesubstitueerd
        "şablon {0} → {1}", // sjabloon {0} → {1}
        "{0} şablonu əlavə edildi", // sjabloon {0} toegevoegd
        "{0} şablonu tamamlandı", // sjabloon {0} aangevuld
        "keçidlər silindi: {0}", // links naar {0} verwijderd
        "{0} faylı silindi", // bestand {0} verwijderd
        "{0} faylı şərhə salındı", // bestand {0} in commentaar gezet
        "fayl {0} → {1}", // bestand {0} → {1}
        "{0} kateqoriyası silindi", // categorie {0} verwijderd
        "{0} kateqoriyası əlavə edildi", // categorie {0} toegevoegd
        "kateqoriya {0} → {1}", // categorie {0} → {1}
        "'{0}' silindi", // '{0}' verwijderd
        "'{0}' əlavə edildi", // '{0}' toegevoegd
        "{0}: {1} silindi", // {0}: {1} verwijderd
        "{0}: {1} dolduruldu", // {0}: {1} ingevuld
        "orfoqrafiya: ", // spelling:
    ]),
    ("hy", [
        "ուղղվել են արտաքին հղումները", // externe links hersteld
        "ուղղվել են կայքերի հասցեները", // webadressen hersteld
        "Վիքիպեդիայի հասցեն՝ ներքին հղում", // Wikipedia-adres als gewone link
        "ISBN-ի ձևաչափ", // ISBN-notatie
        "հեռացվել է ծանոթագրությունից առաջ բացատը", // spatie voor voetnoot weg
        "հեռացվել է կրկնվող կատեգորիան", // dubbele categorie weg
        "միավորվել են կրկնվող ծանոթագրությունները", // dubbele voetnoten samengevoegd
        "ամսաթվի ձևաչափ", // datumnotatie
        "ամսաթվերը ծանոթագրություններում", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "ուղղվել են տողադարձերը", // regeleinden hersteld
        "հեռացվել է կրկնվող բառը", // dubbel woord weg
        "HTML-ը՝ վիքիտեքստ", // HTML-opmaak als wikitekst
        "փոխարինվել են նիշերի կոդերը", // tekencodes vervangen
        "ընթեռնելի հղումներ", // links leesbaar gemaakt
        "պարզեցվել են հղումները", // links vereenvoudigd
        "թարգմանվել են անվանատարածքները", // naamruimten vertaald
        "վերնագրերի ձևավորում", // opmaak kopjes
        "բացատներ կաղապարներում", // spaties in sjablonen
        "ուղղվել է վիքիշարահյուսությունը", // wikisyntaxis hersteld
        "հեռացվել է ինքն իրեն հղումը", // link naar zichzelf weg
        "անվանումը՝ թավատառ", // titel vet
        "ծանոթագրությունները կետադրությունից հետո", // voetnoten na leesteken
        "ավելացվել է ծանոթագրությունների ցանկ", // voetnotenlijst toegevoegd
        "ուղղվել են աղբյուրների կաղապարները", // bronsjablonen hersteld
        "աստիճանի նշաններ", // gradentekens
        "արտաքին հղումները՝ ցանկով", // externe links als lijst
        "գծիկներ միջակայքերում", // liggende streepjes
        "չընդհատվող բացատներ", // harde spaties
        "ամսաթվի ձևաչափ", // Engelse datums
        "կատեգորիաների ձևավորում", // opmaak categorieën
        "կատեգորիաները վերջում", // categorieën onderaan
        "բացատներ", // whitespace
        "բացատներ", // witruimte aangepast
        "փոխվել է տեքստը", // tekst aangepast
        "խմբագրվել է սկրիպտով", // bewerkt met een script
        "տեքստ է ավելացվել սկզբում", // tekst vooraan toegevoegd
        "տեքստ է ավելացվել վերջում", // tekst achteraan toegevoegd
        "արխիվային հղումներ չաշխատող հղումների համար՝ 1", // archieflink voor 1 dode link
        "արխիվային հղումներ չաշխատող հղումների համար՝ {0}", // archieflinks voor {0} dode links
        "ջնջագծված ավարտված էջեր՝ 1", // 1 afgehandelde pagina doorgestreept
        "ջնջագծված ավարտված էջեր՝ {0}", // {0} afgehandelde pagina's doorgestreept
        "ցանկից հեռացված ավարտված էջեր՝ 1", // 1 afgehandelde pagina van de lijst gehaald
        "ցանկից հեռացված ավարտված էջեր՝ {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "Հետ է շրջվել սեփական խմբագրումը", // Eigen bewerking teruggedraaid
        "Հետ է շրջվել [[Special:Contributions/{1}|{1}]] մասնակցի {0} խմբագրումը", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "հեռացվել է {0} կաղապարը", // sjabloon {0} verwijderd
        "տեղադրվել է {0} կաղապարի պարունակությունը", // sjabloon {0} gesubstitueerd
        "կաղապար {0} → {1}", // sjabloon {0} → {1}
        "ավելացվել է {0} կաղապարը", // sjabloon {0} toegevoegd
        "լրացվել է {0} կաղապարը", // sjabloon {0} aangevuld
        "հեռացվել են հղումները դեպի {0}", // links naar {0} verwijderd
        "հեռացվել է {0} պատկերը", // bestand {0} verwijderd
        "{0} պատկերը դրվել է մեկնաբանության մեջ", // bestand {0} in commentaar gezet
        "պատկեր {0} → {1}", // bestand {0} → {1}
        "հեռացվել է {0} կատեգորիան", // categorie {0} verwijderd
        "ավելացվել է {0} կատեգորիան", // categorie {0} toegevoegd
        "կատեգորիա {0} → {1}", // categorie {0} → {1}
        "հեռացվել է '{0}'", // '{0}' verwijderd
        "ավելացվել է '{0}'", // '{0}' toegevoegd
        "{0}: հեռացվել է {1}", // {0}: {1} verwijderd
        "{0}: լրացվել է {1}", // {0}: {1} ingevuld
        "ուղղագրություն: ", // spelling:
    ]),
    ("ka", [
        "გასწორდა გარე ბმულები", // externe links hersteld
        "გასწორდა ვებ-მისამართები", // webadressen hersteld
        "ვიკიპედიის მისამართი შიდა ბმულად", // Wikipedia-adres als gewone link
        "ISBN-ის ფორმატი", // ISBN-notatie
        "წაიშალა ჰარი სქოლიომდე", // spatie voor voetnoot weg
        "წაიშალა გამეორებული კატეგორია", // dubbele categorie weg
        "გაერთიანდა ერთნაირი სქოლიოები", // dubbele voetnoten samengevoegd
        "თარიღის ფორმატი", // datumnotatie
        "თარიღები წყაროებში", // datums in bronvermelding
        "DEFAULTSORT", // DEFAULTSORT
        "გასწორდა სტრიქონის გადატანები", // regeleinden hersteld
        "წაიშალა გამეორებული სიტყვა", // dubbel woord weg
        "HTML ვიკიტექსტად", // HTML-opmaak als wikitekst
        "შეიცვალა სიმბოლოების კოდები", // tekencodes vervangen
        "იკითხებადი ბმულები", // links leesbaar gemaakt
        "გამარტივდა ბმულები", // links vereenvoudigd
        "ითარგმნა სახელთა სივრცეები", // naamruimten vertaald
        "სათაურების გაფორმება", // opmaak kopjes
        "ჰარები თარგებში", // spaties in sjablonen
        "გასწორდა ვიკისინტაქსი", // wikisyntaxis hersteld
        "წაიშალა ბმული საკუთარ თავზე", // link naar zichzelf weg
        "სათაური მუქი შრიფტით", // titel vet
        "სქოლიოები პუნქტუაციის შემდეგ", // voetnoten na leesteken
        "დაემატა სქოლიოების სია", // voetnotenlijst toegevoegd
        "გასწორდა წყაროს თარგები", // bronsjablonen hersteld
        "გრადუსის ნიშნები", // gradentekens
        "გარე ბმულები სიის სახით", // externe links als lijst
        "ტირეები შუალედებში", // liggende streepjes
        "უწყვეტი ჰარები", // harde spaties
        "თარიღის ფორმატი", // Engelse datums
        "კატეგორიების გაფორმება", // opmaak categorieën
        "კატეგორიები ბოლოში", // categorieën onderaan
        "ჰარები", // whitespace
        "ჰარები", // witruimte aangepast
        "შეიცვალა ტექსტი", // tekst aangepast
        "რედაქტირდა სკრიპტით", // bewerkt met een script
        "დაემატა ტექსტი დასაწყისში", // tekst vooraan toegevoegd
        "დაემატა ტექსტი ბოლოში", // tekst achteraan toegevoegd
        "საარქივო ბმულები მკვდარი ბმულებისთვის: 1", // archieflink voor 1 dode link
        "საარქივო ბმულები მკვდარი ბმულებისთვის: {0}", // archieflinks voor {0} dode links
        "გადახაზული დასრულებული გვერდები: 1", // 1 afgehandelde pagina doorgestreept
        "გადახაზული დასრულებული გვერდები: {0}", // {0} afgehandelde pagina's doorgestreept
        "სიიდან ამოღებული დასრულებული გვერდები: 1", // 1 afgehandelde pagina van de lijst gehaald
        "სიიდან ამოღებული დასრულებული გვერდები: {0}", // {0} afgehandelde pagina's van de lijst gehaald
        "გაუქმდა საკუთარი ცვლილება", // Eigen bewerking teruggedraaid
        "გაუქმდა [[Special:Contributions/{1}|{1}]]-ის ცვლილება {0}", // Wijziging {0} door [[Speciaal:Bijdragen/{1}|{1}]] teruggedraaid
        "წაიშალა თარგი {0}", // sjabloon {0} verwijderd
        "ჩაისვა თარგის {0} შიგთავსი", // sjabloon {0} gesubstitueerd
        "თარგი {0} → {1}", // sjabloon {0} → {1}
        "დაემატა თარგი {0}", // sjabloon {0} toegevoegd
        "შეივსო თარგი {0}", // sjabloon {0} aangevuld
        "წაიშალა ბმულები: {0}", // links naar {0} verwijderd
        "წაიშალა ფაილი {0}", // bestand {0} verwijderd
        "ფაილი {0} მოთავსდა კომენტარში", // bestand {0} in commentaar gezet
        "ფაილი {0} → {1}", // bestand {0} → {1}
        "წაიშალა კატეგორია {0}", // categorie {0} verwijderd
        "დაემატა კატეგორია {0}", // categorie {0} toegevoegd
        "კატეგორია {0} → {1}", // categorie {0} → {1}
        "წაიშალა '{0}'", // '{0}' verwijderd
        "დაემატა '{0}'", // '{0}' toegevoegd
        "{0}: წაიშალა {1}", // {0}: {1} verwijderd
        "{0}: შეივსო {1}", // {0}: {1} ingevuld
        "ორთოგრაფია: ", // spelling:
    ]),
];
