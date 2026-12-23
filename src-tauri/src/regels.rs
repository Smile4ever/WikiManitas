//! Bewerkingsregels in de stijl van AutoWikiBrowser. Puur tekst in, tekst uit: geen netwerk.
use crate::{scan, sjablonen};
use regex::{Captures, Regex};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Regel {
    pub zoek: String,
    pub door: String,
    pub regex: bool,
    pub hoofdletters: bool,
    pub aan: bool,
    /// Alleen kleine regels geraakt? Dan kan de pagina worden overgeslagen.
    pub klein: bool,
    pub notitie: String,
    /// Voorwaarden op de tekst waarop de regel werkt: de pagina, het sjabloon of de treffer erboven.
    pub als_bevat: String,
    pub als_niet_bevat: String,
    /// Alleen binnen dit sjabloon.
    pub in_sjabloon: String,
    /// Zo vaak herhalen als er nog iets verandert.
    pub herhaal: u32,
    /// Regels die alleen op de gevonden tekst werken.
    pub sub: Vec<Regel>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Taak {
    pub regels: Vec<Regel>,
    /// Sjablonen, voetnoten, linkdoelen, bestanden, citaten en URL's met rust laten.
    pub beschermen: bool,
    pub fixes: Vec<String>,
    pub cat_erbij: Vec<String>,
    pub cat_weg: Vec<String>,
    /// "Oud > Nieuw" per regel.
    pub cat_vervang: Vec<String>,
    pub vooraan: String,
    pub achteraan: String,
    pub dode_links: bool,
    /// Ook gewone externe links en voetnoten met alleen een adres.
    pub dode_links_kaal: bool,
    /// De AI voorbeelden geven van wat je eerder afkeurde of aanpaste.
    pub ai_leren: bool,
    pub sjablonen: Vec<sjablonen::Actie>,
    /// "Oud.jpg > Nieuw.jpg" per regel; niets na > verwijdert het bestand.
    pub bestanden: Vec<String>,
    /// Wikipagina met <Typo>-regels.
    pub typo_pagina: String,
    /// Links naar doorverwijspagina's laten oplossen.
    pub dp: bool,
    pub dp_ai: bool,
    /// Alleen deze doorverwijspagina's; leeg is allemaal.
    pub dp_alleen: Vec<String>,
    /// Pagina's met een van deze sjablonen overslaan.
    pub sla_sjablonen_over: Vec<String>,
    /// Overslaan als iemand anders de pagina zo recent bewerkte; 0 is uit.
    pub recent_uren: u32,
    pub min_tekens: usize,
    pub max_tekens: usize,
    pub ai_opdracht: String,
    pub moet_bevatten: String,
    pub mag_niet_bevatten: String,
    pub voorwaarde_regex: bool,
    pub doorverwijzingen_overslaan: bool,
    pub alleen_klein_overslaan: bool,
    pub samenvatting: String,
    pub kleine_wijziging: bool,
    /// Namen van naamruimten op een andere wiki; niet bewaard.
    #[serde(skip)]
    pub ruimten: Option<Ruimten>,
}
/// Hoe categorieën en bestanden op een andere wiki heten.
#[derive(Debug, Clone)]
pub struct Ruimten {
    cat: Regex,
    catnaam: String,
    bestand: Vec<String>,
}
impl Ruimten {
    pub fn nieuw(cat: &[String], bestand: &[String]) -> Self {
        let mut namen: Vec<String> = cat.iter().filter(|c| !c.trim().is_empty()).map(|c| regex::escape(c.trim()).replace(' ', "[ _]")).collect();
        namen.push("category".into());
        Self {
            cat: Regex::new(&format!(r"(?i)\[\[\s*(?:{})\s*:\s*([^\]|\n]+?)\s*(\|[^\]\n]*)?\]\]", namen.join("|"))).unwrap_or_else(|_| CAT.clone()),
            catnaam: cat.first().filter(|c| !c.trim().is_empty()).cloned().unwrap_or_else(|| "Category".into()),
            bestand: bestand.iter().chain(cat).map(|b| format!("{}:", b.trim().to_lowercase())).collect(),
        }
    }
}
thread_local! { static HIER: std::cell::RefCell<Option<(Regex, String)>> = const { std::cell::RefCell::new(None) }; }
fn cat_re() -> Regex {
    HIER.with(|h| h.borrow().as_ref().map(|x| x.0.clone())).unwrap_or_else(|| CAT.clone())
}
fn cat_link(rest: &str) -> String {
    HIER.with(|h| format!("[[{}:{rest}]]", h.borrow().as_ref().map_or("Categorie", |x| &x.1)))
}
/// Zet de namen van de andere wiki klaar en ruimt ze op, ook als er onderweg iets misgaat.
struct Tijdelijk;
impl Tijdelijk {
    fn zet(r: Option<&Ruimten>) -> Self {
        HIER.with(|h| *h.borrow_mut() = r.map(|r| (r.cat.clone(), r.catnaam.clone())));
        scan::extra_media(r.map(|r| r.bestand.clone()).unwrap_or_default());
        Self
    }
}
impl Drop for Tijdelijk {
    fn drop(&mut self) {
        HIER.with(|h| *h.borrow_mut() = None);
        scan::extra_media(vec![]);
    }
}
/// Vaste correcties die niet van het Nederlands of van nlwiki afhangen.
pub const OVERAL: &[&str] = &["externe_link", "ref_spatie", "dubbele_cat", "dubbele_refs", "br", "links", "kopjes", "witregels"];

impl Default for Taak {
    fn default() -> Self {
        Self {
            regels: vec![], beschermen: true, fixes: vec![], cat_erbij: vec![], cat_weg: vec![], cat_vervang: vec![],
            vooraan: String::new(), achteraan: String::new(), dode_links: false, dode_links_kaal: false, ai_leren: true,
            sjablonen: vec![], bestanden: vec![], typo_pagina: String::new(), dp: false, dp_ai: false, dp_alleen: vec![],
            sla_sjablonen_over: ["Meebezig", "In gebruik", "Wiu", "Wiu2", "Nuweg"].map(String::from).to_vec(),
            recent_uren: 0, min_tekens: 0, max_tekens: 0, ai_opdracht: String::new(),
            moet_bevatten: String::new(), mag_niet_bevatten: String::new(), voorwaarde_regex: false,
            doorverwijzingen_overslaan: true, alleen_klein_overslaan: true, samenvatting: String::new(), kleine_wijziging: false, ruimten: None,
        }
    }
}

#[derive(Debug, Default)]
pub struct Uitkomst {
    pub tekst: String,
    pub acties: Vec<String>,
    /// Welke onderdelen van de taak iets veranderden, voor het overzicht van je beoordelingen.
    pub oorzaken: Vec<String>,
    /// Er is meer veranderd dan opmaak of kleine regels.
    pub inhoudelijk: bool,
    pub meldingen: Vec<String>,
}

pub struct Titel<'a>(pub &'a str);
impl Titel<'_> {
    /// Sleutelwoorden van AWB, zodat bestaande regels blijven werken.
    fn invullen(&self, s: &str) -> String {
        if !s.contains("%%") {
            return s.into();
        }
        let (ruimte, naam) = match self.0.split_once(':') {
            Some((r, n)) if !n.starts_with(' ') => (r, n),
            _ => ("", self.0),
        };
        let vandaag = crate::voorstel::datum_nl(chrono::Local::now().date_naive());
        [("title", self.0), ("fullpagename", self.0), ("pagename", naam), ("namespace", ruimte), ("titel", self.0), ("datum", vandaag.as_str())]
            .iter().fold(s.to_string(), |t, (k, v)| t.replace(&format!("%%{k}%%"), v))
    }
}

/// Vervangtekst met de $-regels van .NET: "$1s" is groep 1 gevolgd door een s.
fn uitbreiden(door: &str, c: &fancy_regex::Captures) -> String {
    let mut uit = String::new();
    let mut i = door.char_indices().peekable();
    while let Some((p, ch)) = i.next() {
        if ch != '$' {
            uit.push(ch);
            continue;
        }
        let rest = &door[p + 1..];
        if rest.starts_with('$') {
            uit.push('$');
            i.next();
        } else if rest.starts_with('&') {
            uit.push_str(c.get(0).map_or("", |m| m.as_str()));
            i.next();
        } else if let Some((naam, _)) = rest.strip_prefix('{').and_then(|r| r.split_once('}')) {
            let g = naam.parse().ok().and_then(|n: usize| c.get(n)).or_else(|| c.name(naam));
            uit.push_str(g.map_or("", |m| m.as_str()));
            for _ in 0..naam.chars().count() + 2 {
                i.next();
            }
        } else {
            let n = rest.bytes().take_while(u8::is_ascii_digit).count();
            // Het langste getal dat een bestaande groep aanduidt.
            match (1..=n.min(2)).rev().find_map(|l| rest[..l].parse::<usize>().ok().filter(|g| *g < c.len()).map(|g| (l, g))) {
                Some((l, g)) => {
                    uit.push_str(c.get(g).map_or("", |m| m.as_str()));
                    for _ in 0..l {
                        i.next();
                    }
                }
                None => uit.push('$'),
            }
        }
    }
    uit
}

pub fn kort(s: &str, max: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > max { format!("{}…", s.chars().take(max - 1).collect::<String>()) } else { s }
}

/// Korte omschrijving voor de samenvatting, bijvoorbeeld "definitif → definitief".
fn beschrijf(oud: &str, nieuw: &str) -> String {
    let kort = |s: &str| kort(s, 40);
    match (kort(oud), kort(nieuw)) {
        (o, n) if n.is_empty() && !o.is_empty() => format!("'{o}' verwijderd"),
        (o, n) if o.is_empty() && !n.is_empty() => format!("'{n}' toegevoegd"),
        (o, n) if o == n => "witruimte aangepast".into(),
        (o, n) => format!("{o} → {n}"),
    }
}

fn ontsnap(s: &str) -> String {
    s.replace("\\n", "\n").replace("\\t", "\t")
}

static CACHE: LazyLock<Mutex<HashMap<String, Arc<fancy_regex::Regex>>>> = LazyLock::new(Default::default);

fn regex_voor(p: String) -> Result<Arc<fancy_regex::Regex>, String> {
    let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(r) = c.get(&p) {
        return Ok(r.clone());
    }
    // Spellinglijsten tellen duizenden patronen; die horen niet per pagina opnieuw gebouwd te worden.
    if c.len() > 20_000 {
        c.clear();
    }
    let r = Arc::new(fancy_regex::RegexBuilder::new(&p).backtrack_limit(500_000).build().map_err(|e| e.to_string())?);
    c.insert(p, r.clone());
    Ok(r)
}

fn patroon(zoek: &str, regex: bool, hoofdletters: bool, t: &Titel) -> Result<Arc<fancy_regex::Regex>, String> {
    let zoek = t.invullen(zoek);
    let p = if regex { zoek.clone() } else { fancy_regex::escape(&ontsnap(&zoek)).into_owned() };
    regex_voor(format!("{}{p}", if hoofdletters { "" } else { "(?i)" })).map_err(|e| format!("Regel '{zoek}' is geen geldige reguliere expressie: {e}"))
}

pub fn compileer(r: &Regel, t: &Titel) -> Result<Arc<fancy_regex::Regex>, String> {
    patroon(&r.zoek, r.regex, r.hoofdletters, t)
}

/// Alle fouten in een regel, zijn voorwaarden en zijn subregels.
pub fn fouten(r: &Regel, diep: usize) -> Vec<String> {
    if !r.aan {
        return vec![];
    }
    let t = Titel("Voorbeeld");
    let mut v: Vec<String> = [&r.zoek, &r.als_bevat, &r.als_niet_bevat].iter().filter(|p| !p.is_empty()).filter_map(|p| patroon(p, r.regex, r.hoofdletters, &t).err()).collect();
    if diep >= 5 {
        v.push("Subregels kunnen hoogstens vijf niveaus diep.".into());
    } else {
        v.extend(r.sub.iter().flat_map(|s| fouten(s, diep + 1)));
    }
    v
}

fn pas_regel_toe(tekst: &str, r: &Regel, t: &Titel, streng: bool) -> Result<(String, usize, String), String> {
    if r.in_sjabloon.trim().is_empty() {
        return op_bereik(tekst, r, t, streng);
    }
    let (mut uit, mut n, mut eerste) = (tekst.to_string(), 0, String::new());
    // Alleen buitenste exemplaren: geneste zitten daar al in.
    let mut bereik: Vec<std::ops::Range<usize>> = vec![];
    for s in sjablonen::met_naam(tekst, &r.in_sjabloon) {
        if bereik.last().is_none_or(|b| s.begin >= b.end) {
            bereik.push(s.begin..s.eind);
        }
    }
    for b in bereik.into_iter().rev() {
        let (nieuw, k, e) = op_bereik(&tekst[b.clone()], r, t, false)?;
        if k > 0 {
            uit.replace_range(b, &nieuw);
            n += k;
            eerste = e;
        }
    }
    Ok((uit, n, eerste))
}

fn op_bereik(tekst: &str, r: &Regel, t: &Titel, streng: bool) -> Result<(String, usize, String), String> {
    let zwaar = || format!("Regel '{}' is te zwaar voor deze pagina", r.zoek);
    let bevat = |p: &str| -> Result<bool, String> { patroon(p, r.regex, r.hoofdletters, t)?.is_match(tekst).map_err(|_| zwaar()) };
    if (!r.als_bevat.is_empty() && !bevat(&r.als_bevat)?) || (!r.als_niet_bevat.is_empty() && bevat(&r.als_niet_bevat)?) {
        return Ok((tekst.into(), 0, String::new()));
    }
    let (mut uit, mut n, mut eerste) = (tekst.to_string(), 0, String::new());
    for _ in 0..r.herhaal.clamp(1, 50) {
        let (nieuw, k, e) = een_keer(&uit, r, t, streng)?;
        if k == 0 {
            break;
        }
        if n == 0 {
            eerste = e;
        }
        n += k;
        uit = nieuw;
    }
    Ok((uit, n, eerste))
}

/// Past subregels toe op een stuk gevonden tekst.
fn subregels(stuk: String, r: &Regel, t: &Titel) -> Result<String, String> {
    let mut s = stuk;
    for sub in r.sub.iter().filter(|x| x.aan && (!x.zoek.is_empty() || !x.sub.is_empty())) {
        s = pas_regel_toe(&s, sub, t, false)?.0;
    }
    Ok(s)
}

fn een_keer(tekst: &str, r: &Regel, t: &Titel, streng: bool) -> Result<(String, usize, String), String> {
    if r.zoek.is_empty() {
        let nieuw = subregels(tekst.into(), r, t)?;
        let n = (nieuw != tekst) as usize;
        return Ok((nieuw, n, if n > 0 { "tekst aangepast".into() } else { String::new() }));
    }
    let re = compileer(r, t)?;
    let door = ontsnap(&t.invullen(&r.door));
    // Zonder vervangtekst laten subregels de treffer zelf staan.
    let behoud = door.is_empty() && r.sub.iter().any(|s| s.aan);
    let mut m: Option<Vec<bool>> = None;
    let (mut uit, mut laatste, mut n, mut eerste) = (String::new(), 0, 0, String::new());
    for c in re.captures_iter(tekst) {
        let c = c.map_err(|_| format!("Regel '{}' is te zwaar voor deze pagina", r.zoek))?;
        let g = c.get(0).unwrap();
        // Het masker is duur en meestal is er geen treffer.
        let m = m.get_or_insert_with(|| scan::masker_voor_bewerken(tekst, streng));
        if m[g.start()..g.end()].iter().any(|x| *x) || (g.start() == g.end() && g.start() < m.len() && m[g.start()]) {
            continue;
        }
        let nieuw = if behoud { g.as_str().to_string() } else if r.regex { uitbreiden(&door, &c) } else { door.clone() };
        let nieuw = subregels(nieuw, r, t)?;
        if nieuw != g.as_str() {
            if n == 0 {
                eerste = beschrijf(g.as_str(), &nieuw);
            }
            n += 1;
        }
        uit.push_str(&tekst[laatste..g.start()]);
        uit.push_str(&nieuw);
        laatste = g.end();
    }
    uit.push_str(&tekst[laatste..]);
    Ok((uit, n, eerste))
}

pub struct Fix {
    pub id: &'static str,
    pub naam: &'static str,
    /// Tekst voor de bewerkingssamenvatting.
    pub kort: &'static str,
    /// Verandert alleen de wikitekst, niet wat lezers zien.
    pub cosmetisch: bool,
}
pub const FIXES: &[Fix] = &[
    Fix { id: "externe_link", naam: "Dubbele haken rond externe links herstellen", kort: "externe links hersteld", cosmetisch: false },
    Fix { id: "ref_spatie", naam: "Spatie tussen leesteken en voetnoot weghalen", kort: "spatie voor voetnoot weg", cosmetisch: false },
    Fix { id: "dubbele_cat", naam: "Dubbele categorieën weghalen", kort: "dubbele categorie weg", cosmetisch: false },
    Fix { id: "dubbele_refs", naam: "Identieke voetnoten samenvoegen", kort: "dubbele voetnoten samengevoegd", cosmetisch: false },
    Fix { id: "datums", naam: "Datums: 03 Mei 2009 wordt 3 mei 2009", kort: "datumnotatie", cosmetisch: false },
    Fix { id: "citeerdatums", naam: "Engelse datums in Citeer-sjablonen: 3 May 2009 wordt 2009-05-03", kort: "datums in bronvermelding", cosmetisch: false },
    Fix { id: "sortering", naam: "Gelijke sorteersleutels in alle categorieën vervangen door DEFAULTSORT", kort: "DEFAULTSORT", cosmetisch: true },
    Fix { id: "br", naam: "Foute regeleinden zoals </br> herstellen", kort: "regeleinden hersteld", cosmetisch: false },
    Fix { id: "dubbel_woord", naam: "Dubbele woorden zoals 'de de' weghalen", kort: "dubbel woord weg", cosmetisch: false },
    Fix { id: "links", naam: "Links vereenvoudigen: [[Gent|Gent]] wordt [[Gent]]", kort: "links vereenvoudigd", cosmetisch: true },
    Fix { id: "naamruimte", naam: "Engelse naamruimten vertalen (File, Image, Category)", kort: "naamruimten vertaald", cosmetisch: true },
    Fix { id: "kopjes", naam: "Spaties rond kopjes gelijkmaken", kort: "opmaak kopjes", cosmetisch: true },
    Fix { id: "witregels", naam: "Overtollige witregels en spaties op regeleinden weghalen", kort: "witruimte", cosmetisch: true },
];

macro_rules! lazy {
    ($n:ident, $r:expr) => { static $n: LazyLock<Regex> = LazyLock::new(|| Regex::new($r).unwrap()); };
}
lazy!(EXT, r"\[\[\s*(https?://[^\s\[\]|]+)(?:[\s|]+([^\[\]]*))?\]\]");
lazy!(REFSP, r"([.,;:!?])[ \t]+(<ref[\s>])");
lazy!(BR, r"(?i)</br\s*/?>|<br\s*\\>|<br\.>|<\s+br\s*/?>");
lazy!(PIPE, r"\[\[([^\[\]|#:\n]+)\|([^\[\]|\n]+)\]\]");
lazy!(NS, r"(?i)\[\[\s*(file|image|afbeelding|category)\s*:\s*");
lazy!(KOP, r"(?m)^(={2,6})[ \t]*([^=\n](?:[^\n]*?[^=\n])?)[ \t]*(={2,6})[ \t]*$");
lazy!(EIND, r"(?m)[ \t]+$");
lazy!(WIT, r"\n{4,}");
lazy!(CAT, r"(?i)\[\[\s*(?:categorie|category)\s*:\s*([^\]|\n]+?)\s*(\|[^\]\n]*)?\]\]");
// Bewust een korte lijst: woorden als 'dat dat' en 'die die' kunnen juist zijn.
static DUBBEL: LazyLock<fancy_regex::Regex> = LazyLock::new(|| fancy_regex::Regex::new(r"\b(de|het|een|van|en|in|op|met|voor|door|bij|tot|naar)[ \t]+\1\b").unwrap());

fn vervang(t: &str, re: &Regex, streng: bool, f: impl Fn(&Captures) -> Option<String>) -> String {
    let m = scan::masker_voor_bewerken(t, streng);
    re.replace_all(t, |c: &Captures| {
        let g = c.get(0).unwrap();
        if m[g.start()] { g.as_str().to_string() } else { f(c).unwrap_or_else(|| g.as_str().to_string()) }
    }).into_owned()
}

fn eerste_hoofd(s: &str) -> String {
    let s = s.replace('_', " ");
    let s = s.trim();
    let mut c = s.chars();
    c.next().map_or(String::new(), |e| e.to_uppercase().chain(c).collect())
}

fn vereenvoudig_link(c: &Captures) -> Option<String> {
    let (doel, label) = (c[1].trim(), &c[2]);
    if eerste_hoofd(doel) == eerste_hoofd(label) && label.trim() == label {
        return Some(format!("[[{label}]]"));
    }
    // De Nederlandse linktrail plakt kleine letters na ]] aan de link.
    let n = doel.chars().count();
    let (kop, staart): (String, String) = (label.chars().take(n).collect(), label.chars().skip(n).collect());
    let trail = !staart.is_empty() && staart.chars().all(|x| x.is_ascii_lowercase() || "äöüïëéèà".contains(x));
    (trail && eerste_hoofd(doel) == eerste_hoofd(&kop)).then(|| format!("[[{kop}]]{staart}"))
}

pub fn pas_fix_toe(id: &str, t: &str) -> String {
    match id {
        "externe_link" => vervang(t, &EXT, false, |c| Some(match c.get(2).map(|m| m.as_str().trim()).filter(|s| !s.is_empty()) {
            Some(l) => format!("[{} {l}]", &c[1]),
            None => format!("[{}]", &c[1]),
        })),
        "ref_spatie" => {
            // Het masker verbergt voetnoten zelf; het leesteken ervoor niet.
            vervang(t, &REFSP, false, |c| Some(format!("{}{}", &c[1], &c[2])))
        }
        "br" => vervang(t, &BR, false, |_| Some("<br />".into())),
        "links" => vervang(t, &PIPE, false, vereenvoudig_link),
        "naamruimte" => vervang(t, &NS, false, |c| Some(if c[1].eq_ignore_ascii_case("category") { "[[Categorie:" } else { "[[Bestand:" }.into())),
        "kopjes" => vervang(t, &KOP, false, |c| (c[1] == c[3]).then(|| format!("{} {} {}", &c[1], c[2].trim(), &c[1]))),
        "witregels" => {
            let t = vervang(t, &EIND, false, |_| Some(String::new()));
            vervang(&t, &WIT, false, |_| Some("\n\n".into()))
        }
        "dubbel_woord" => {
            let m = scan::masker_voor_bewerken(t, true);
            DUBBEL.replace_all(t, |c: &fancy_regex::Captures| {
                let g = c.get(0).unwrap();
                if m[g.start()] { g.as_str().to_string() } else { c[1].to_string() }
            }).into_owned()
        }
        "dubbele_refs" => dubbele_refs(t),
        "sortering" => sortering(t),
        "datums" => vervang(t, &DATUM, true, |c| {
            let maand = c[2].to_lowercase();
            let dag = c[1].parse::<u32>().ok().filter(|d| (1..=31).contains(d))?;
            Some(format!("{dag} {maand} {}", &c[3]))
        }),
        "citeerdatums" => citeerdatums(t),
        "dubbele_cat" => {
            let m = scan::masker_voor_bewerken(t, false);
            let mut gezien = HashSet::new();
            let mut uit = String::new();
            let mut l = 0;
            for c in cat_re().captures_iter(t) {
                let g = c.get(0).unwrap();
                if m[g.start()] || gezien.insert(eerste_hoofd(&c[1])) {
                    continue;
                }
                uit.push_str(&t[l..g.start()]);
                l = g.end();
                if uit.ends_with('\n') && t[l..].starts_with('\n') {
                    l += 1;
                }
            }
            uit.push_str(&t[l..]);
            uit
        }
        _ => t.into(),
    }
}

lazy!(DATUM, r"(?i)\b(\d{1,2}) (januari|februari|maart|april|mei|juni|juli|augustus|september|oktober|november|december) (\d{4})\b");
lazy!(REF, r#"(?is)<ref(?:\s+name\s*=\s*("[^"]*"|'[^']*'|[^\s"'>/]+))?\s*>(.*?)</ref\s*>"#);
lazy!(REFNAAM, r#"(?i)<ref\s+name\s*=\s*("[^"]*"|'[^']*'|[^\s"'>/]+)"#);
lazy!(REFBLOK, r"(?is)<references\b[^>]*[^/>]?>.*?</references\s*>");

/// Voegt voetnoten samen met exact dezelfde inhoud. Voetnoten met een groep blijven ongemoeid.
fn dubbele_refs(t: &str) -> String {
    let m = scan::masker_voor_bewerken(t, false);
    let blokken: Vec<_> = REFBLOK.find_iter(t).map(|x| x.range()).collect();
    let kaal = |s: &str| s.trim_matches(['"', '\'']).to_string();
    let mut namen: HashSet<String> = REFNAAM.captures_iter(t).map(|c| kaal(&c[1])).collect();
    let mut groepen: Vec<(String, Vec<(std::ops::Range<usize>, Option<String>)>)> = vec![];
    for c in REF.captures_iter(t) {
        let g = c.get(0).unwrap();
        let inhoud = c[2].trim().to_string();
        let laag = inhoud.to_lowercase();
        if m[g.start()] || blokken.iter().any(|b| b.contains(&g.start())) || inhoud.chars().count() < 15 || laag.starts_with("idem") || laag.starts_with("ibid") {
            continue;
        }
        let e = (g.range(), c.get(1).map(|n| kaal(n.as_str())));
        match groepen.iter_mut().find(|x| x.0 == inhoud) {
            Some(x) => x.1.push(e),
            None => groepen.push((inhoud, vec![e])),
        }
    }
    let mut wijzig = vec![];
    for (inhoud, plekken) in groepen.into_iter().filter(|g| g.1.len() > 1) {
        let naam = plekken[0].1.clone().or_else(|| plekken.iter().find_map(|p| p.1.clone())).unwrap_or_else(|| {
            let n = (1..).map(|i| format!("Bron{i}")).find(|n| !namen.contains(n)).unwrap();
            namen.insert(n.clone());
            n
        });
        if naam.contains('"') {
            continue;
        }
        wijzig.push((plekken[0].0.clone(), format!("<ref name=\"{naam}\">{inhoud}</ref>")));
        for (r, n) in &plekken[1..] {
            // Een andere naam kan elders in gebruik zijn.
            if n.as_ref().is_none_or(|n| *n == naam) {
                wijzig.push((r.clone(), format!("<ref name=\"{naam}\" />")));
            }
        }
    }
    if wijzig.len() < 2 {
        return t.into();
    }
    wijzig.sort_by_key(|w| std::cmp::Reverse(w.0.start));
    let mut uit = t.to_string();
    for (r, n) in wijzig {
        uit.replace_range(r, &n);
    }
    uit
}

fn sortering(t: &str) -> String {
    let laag = t.to_lowercase();
    if laag.contains("{{defaultsort") || laag.contains("{{standaardsortering") {
        return t.into();
    }
    let m = scan::masker_voor_bewerken(t, false);
    let re = cat_re();
    let cats: Vec<_> = re.captures_iter(t).filter(|c| !m[c.get(0).unwrap().start()]).collect();
    let sleutel = |c: &Captures| c.get(2).map(|x| x.as_str()[1..].trim().to_string()).unwrap_or_default();
    let Some(s) = cats.first().map(&sleutel) else { return t.into() };
    if cats.len() < 2 || s.chars().filter(|c| c.is_alphabetic()).count() < 2 || cats.iter().any(|c| sleutel(c) != s) {
        return t.into();
    }
    let uit = vervang(t, &re, false, |c| Some(cat_link(&c[1])));
    let b = cats[0].get(0).unwrap().start();
    format!("{}{{{{DEFAULTSORT:{s}}}}}\n{}", &uit[..b], &uit[b..])
}

fn citeerdatums(t: &str) -> String {
    lazy!(EN1, r"(?i)^(\d{1,2}) (january|february|march|april|may|june|july|august|september|october|november|december),? (\d{4})$");
    lazy!(EN2, r"(?i)^(january|february|march|april|may|june|july|august|september|october|november|december) (\d{1,2}),? (\d{4})$");
    const MAANDEN: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
    let maand = |s: &str| MAANDEN.iter().position(|m| *m == s.to_lowercase()).map(|i| i as u32 + 1);
    let mut plekken = vec![];
    for s in sjablonen::alle(t).iter().filter(|s| s.naam.starts_with("Citeer")) {
        for p in s.params.iter().filter(|p| ["datum", "bezochtdatum", "archiefdatum"].contains(&p.naam.as_str())) {
            let Some(b) = p.na_is else { continue };
            let ruw = &t[b..p.eind];
            let w = ruw.trim();
            let d = EN1.captures(w).and_then(|c| Some((c[3].parse().ok()?, maand(&c[2])?, c[1].parse().ok()?)))
                .or_else(|| EN2.captures(w).and_then(|c| Some((c[3].parse().ok()?, maand(&c[1])?, c[2].parse().ok()?))));
            if let Some(d) = d.and_then(|(j, m, d)| chrono::NaiveDate::from_ymd_opt(j, m, d)) {
                let v = b + ruw.len() - ruw.trim_start().len();
                plekken.push((v..v + w.len(), d.to_string()));
            }
        }
    }
    let mut uit = t.to_string();
    plekken.sort_by_key(|p| std::cmp::Reverse(p.0.start));
    for (r, n) in plekken {
        uit.replace_range(r, &n);
    }
    uit
}

fn cat_naam(s: &str) -> String {
    let s = s.trim().trim_start_matches("[[").trim_end_matches("]]");
    let kop = s.split_once(':').map(|(k, x)| (cat_re().is_match(&format!("[[{k}:x]]")) || k.trim().eq_ignore_ascii_case("categorie"), x));
    let kaal = kop.filter(|k| k.0).map_or(s, |x| x.1);
    eerste_hoofd(kaal)
}

fn categorieen(t: &str) -> Vec<String> {
    let m = scan::masker_voor_bewerken(t, false);
    cat_re().captures_iter(t).filter(|c| !m[c.get(0).unwrap().start()]).map(|c| eerste_hoofd(&c[1])).collect()
}

fn cat_weg(t: &str, naam: &str) -> String {
    let m = scan::masker_voor_bewerken(t, false);
    let (mut uit, mut l) = (String::new(), 0);
    for c in cat_re().captures_iter(t) {
        let g = c.get(0).unwrap();
        if m[g.start()] || eerste_hoofd(&c[1]) != naam {
            continue;
        }
        uit.push_str(&t[l..g.start()]);
        l = g.end();
        if (uit.is_empty() || uit.ends_with('\n')) && t[l..].starts_with('\n') {
            l += 1;
        }
    }
    uit.push_str(&t[l..]);
    uit
}

fn cat_erbij(t: &str, naam: &str) -> String {
    let m = scan::masker_voor_bewerken(t, false);
    let regel = cat_link(naam);
    match cat_re().find_iter(t).filter(|g| !m[g.start()]).last() {
        Some(g) => format!("{}\n{regel}{}", &t[..g.end()], &t[g.end()..]),
        None => format!("{}\n\n{regel}", t.trim_end()),
    }
}

/// Waarom een pagina niet in aanmerking komt, of None.
pub fn overslaan(t: &Taak, tekst: &str) -> Result<Option<String>, String> {
    let n = tekst.chars().count();
    if t.min_tekens > 0 && n < t.min_tekens {
        return Ok(Some("Korter dan het minimum".into()));
    }
    if t.max_tekens > 0 && n > t.max_tekens {
        return Ok(Some("Langer dan het maximum".into()));
    }
    if scan::is_doorverwijzing(tekst) && t.doorverwijzingen_overslaan {
        return Ok(Some("Doorverwijzing".into()));
    }
    if scan::geblokkeerd(tekst) {
        return Ok(Some("Bevat {{nobots}} of {{meebezig}}".into()));
    }
    let mijden: Vec<String> = t.sla_sjablonen_over.iter().map(|s| sjablonen::naam_van(s)).filter(|s| !s.is_empty()).collect();
    if let Some(s) = sjablonen::alle(tekst).into_iter().find(|s| mijden.contains(&s.naam)) {
        return Ok(Some(format!("Bevat het sjabloon {}", s.naam)));
    }
    let bevat = |p: &str| -> Result<bool, String> {
        let r = Regel { zoek: p.into(), regex: t.voorwaarde_regex, ..Default::default() };
        compileer(&r, &Titel(""))?.is_match(tekst).map_err(|_| "Voorwaarde is te zwaar voor deze pagina".into())
    };
    if !t.moet_bevatten.is_empty() && !bevat(&t.moet_bevatten)? {
        return Ok(Some("Bevat de vereiste tekst niet".into()));
    }
    if !t.mag_niet_bevatten.is_empty() && bevat(&t.mag_niet_bevatten)? {
        return Ok(Some("Bevat uitgesloten tekst".into()));
    }
    Ok(None)
}

pub fn pas_toe(t: &Taak, titel: &str, tekst: &str, typos: &[Regel]) -> Uitkomst {
    let _ruimten = Tijdelijk::zet(t.ruimten.as_ref());
    let titel = Titel(titel);
    let mut u = Uitkomst { tekst: tekst.into(), ..Default::default() };
    for r in t.regels.iter().filter(|r| r.aan && (!r.zoek.is_empty() || !r.sub.is_empty())) {
        match pas_regel_toe(&u.tekst, r, &titel, t.beschermen) {
            Ok((nieuw, n, eerste)) if n > 0 => {
                let naam = if !r.notitie.is_empty() { r.notitie.clone() } else { eerste };
                u.acties.push(if n > 1 { format!("{naam} ({n}×)") } else { naam });
                u.inhoudelijk |= !r.klein;
                u.oorzaken.push(format!("Regel: {}", if r.notitie.is_empty() { kort(&format!("{} → {}", r.zoek, r.door), 60) } else { r.notitie.clone() }));
                u.tekst = nieuw;
            }
            Ok(_) => {}
            Err(e) => u.meldingen.push(e),
        }
    }
    let mut spelling = vec![];
    for r in typos {
        // Klopt de "fout" in de titel zelf, dan is het waarschijnlijk een naam.
        if compileer(r, &titel).is_ok_and(|x| x.is_match(titel.0).unwrap_or(true)) {
            continue;
        }
        if let Ok((nieuw, n, eerste)) = pas_regel_toe(&u.tekst, r, &titel, true) {
            if n > 0 && nieuw != u.tekst {
                u.tekst = nieuw;
                spelling.push(eerste);
            }
        }
    }
    if !spelling.is_empty() {
        u.inhoudelijk = true;
        u.oorzaken.push("Spellinglijst".into());
        u.acties.push(format!("spelling: {}", spelling.join(", ")));
    }
    for f in FIXES.iter().filter(|f| t.fixes.iter().any(|x| x == f.id)) {
        let nieuw = pas_fix_toe(f.id, &u.tekst);
        if nieuw != u.tekst {
            u.acties.push(f.kort.into());
            u.oorzaken.push(format!("Correctie: {}", f.kort));
            u.inhoudelijk |= !f.cosmetisch;
            u.tekst = nieuw;
        }
    }
    let stap = |u: &mut Uitkomst, nieuw: String, actie: String, oorzaak: &str| {
        if nieuw != u.tekst {
            u.tekst = nieuw;
            u.acties.push(actie);
            if !u.oorzaken.iter().any(|o| o == oorzaak) {
                u.oorzaken.push(oorzaak.into());
            }
            u.inhoudelijk = true;
        }
    };
    for a in &t.sjablonen {
        let (t2, s, p, w) = (sjablonen::pas_toe(&u.tekst, a), sjablonen::naam_van(&a.sjabloon), a.param.trim(), a.waarde.trim());
        let wat = match a.actie.as_str() {
            "hernoem" => format!("sjabloon {s} → {w}"),
            "verwijder" => format!("sjabloon {s} verwijderd"),
            "param_hernoem" => format!("{s}: {p} → {w}"),
            "param_weg" => format!("{s}: {p} verwijderd"),
            _ => format!("{s}: {p} ingevuld"),
        };
        stap(&mut u, t2, wat, "Sjabloonacties");
    }
    for b in t.bestanden.iter().filter(|b| !b.trim().is_empty()) {
        let Some((oud, nieuw)) = b.split_once('>') else {
            u.meldingen.push(format!("Bestandsregel zonder >: {b}"));
            continue;
        };
        let (oud, nieuw) = (oud.trim(), nieuw.trim());
        let t2 = sjablonen::bestand(&u.tekst, oud, nieuw);
        stap(&mut u, t2, if nieuw.is_empty() { format!("bestand {oud} verwijderd") } else { format!("bestand {oud} → {nieuw}") }, "Bestanden");
    }
    for r in &t.cat_vervang {
        let Some((oud, nieuw)) = r.split_once('>') else { continue };
        let (oud, nieuw) = (cat_naam(oud), cat_naam(nieuw));
        let nu = categorieen(&u.tekst);
        if !nu.contains(&oud) || nieuw.is_empty() {
            continue;
        }
        let t2 = if nu.contains(&nieuw) {
            cat_weg(&u.tekst, &oud)
        } else {
            vervang(&u.tekst, &cat_re(), false, |c| (eerste_hoofd(&c[1]) == oud).then(|| cat_link(&format!("{nieuw}{}", c.get(2).map_or("", |m| m.as_str())))))
        };
        stap(&mut u, t2, format!("categorie {oud} → {nieuw}"), "Categorieën");
    }
    for c in t.cat_weg.iter().map(|c| cat_naam(c)).filter(|c| !c.is_empty()) {
        let t2 = cat_weg(&u.tekst, &c);
        stap(&mut u, t2, format!("categorie {c} verwijderd"), "Categorieën");
    }
    for c in t.cat_erbij.iter().map(|c| cat_naam(c)).filter(|c| !c.is_empty()) {
        if !categorieen(&u.tekst).contains(&c) {
            let t2 = cat_erbij(&u.tekst, &c);
            stap(&mut u, t2, format!("categorie {c} toegevoegd"), "Categorieën");
        }
    }
    let voor = titel.invullen(t.vooraan.trim());
    if !voor.is_empty() && !u.tekst.contains(&voor) {
        let t2 = format!("{voor}\n{}", u.tekst);
        stap(&mut u, t2, "tekst vooraan toegevoegd".into(), "Vaste tekst");
    }
    let achter = titel.invullen(t.achteraan.trim());
    if !achter.is_empty() && !u.tekst.contains(&achter) {
        let t2 = format!("{}\n\n{achter}", u.tekst.trim_end());
        stap(&mut u, t2, "tekst achteraan toegevoegd".into(), "Vaste tekst");
    }
    u
}

/// Problemen die een bewerking kan veroorzaken; alleen wat nieuw is ten opzichte van de oude tekst.
pub fn meldingen(oud: &str, nieuw: &str) -> Vec<String> {
    let mut v = vec![];
    for (a, b, naam) in [("{{", "}}", "sjablonen"), ("[[", "]]", "links"), ("{|", "|}", "tabellen")] {
        let scheef = |t: &str| t.matches(a).count() as i64 - t.matches(b).count() as i64;
        if scheef(nieuw) != scheef(oud) && scheef(nieuw) != 0 {
            v.push(format!("Openende en sluitende haken van {naam} zijn niet meer in evenwicht."));
        }
    }
    let refs = |t: &str| (t.matches("<ref").count(), t.matches("</ref>").count());
    if refs(nieuw).0 < refs(oud).0 {
        v.push(format!("Er zijn {} voetnoten verdwenen.", refs(oud).0 - refs(nieuw).0));
    }
    if nieuw.len() * 10 < oud.len() * 8 {
        v.push("De pagina wordt meer dan 20% korter.".into());
    }
    if nieuw.trim().is_empty() {
        v.push("De pagina zou leeg worden.".into());
    }
    v
}

/// Wat de app zelf in een samenvatting zet, in het Engels voor andere wiki's. Eigen omschrijvingen blijven zoals ze zijn.
fn engels(a: &str) -> String {
    for (nl, en) in [("externe links hersteld", "fixed external links"), ("spatie voor voetnoot weg", "removed space before footnote"), ("dubbele categorie weg", "removed duplicate category"), ("dubbele voetnoten samengevoegd", "merged duplicate references"),
        ("regeleinden hersteld", "fixed line breaks"), ("links vereenvoudigd", "simplified links"), ("opmaak kopjes", "heading spacing"), ("witruimte", "whitespace"), ("tekst vooraan toegevoegd", "added text at the top"), ("tekst achteraan toegevoegd", "added text at the end"), ("AI-wijziging", "AI-assisted change")] {
        if a == nl { return en.into(); }
    }
    let kop = a.split(' ').next().unwrap_or(a);
    let rest = |r: &str| [(" verwijderd", " removed"), (" toegevoegd", " added")].iter().find_map(|(n, e)| r.strip_suffix(n).map(|x| format!("{x}{e}"))).unwrap_or_else(|| r.into());
    let r = a.strip_prefix(kop).unwrap_or("").trim_start();
    match kop {
        "sjabloon" => format!("template {}", rest(r)),
        "categorie" => format!("category {}", rest(r)),
        "bestand" => format!("file {}", rest(r)),
        "spelling:" => a.into(),
        _ => a.strip_suffix(" ingevuld").filter(|x| x.contains(": ")).map(|x| format!("{x} filled in")).unwrap_or_else(|| if a.contains(": ") { rest(a) } else { a.into() }),
    }
}

pub fn samenvatting(t: &Taak, titel: &str, acties: &[String], ander: bool) -> String {
    let lijst = if ander { acties.iter().map(|a| engels(a)).collect::<Vec<_>>().join("; ") } else { acties.join("; ") };
    let basis = if t.samenvatting.trim().is_empty() { "%%acties%%".to_string() } else { Titel(titel).invullen(&t.samenvatting) };
    let s = basis.replace("%%acties%%", &lijst);
    s.trim().chars().take(480).collect()
}

/// Leest zoek-en-vervangregels uit een AWB-instellingenbestand of een lijst met <Typo>-regels.
pub fn importeer(tekst: &str) -> Vec<Regel> {
    lazy!(REPL, r"(?s)<Replacement>(.*?)</Replacement>");
    lazy!(TYPO, r#"<Typo\s+([^>]*?)/?>"#);
    lazy!(ATTR, r#"(\w+)\s*=\s*"([^"]*)""#);
    let ont = |s: &str| html_escape::decode_html_entities(s).into_owned();
    let mut v = vec![];
    for r in REPL.captures_iter(tekst) {
        let veld = |n: &str| {
            let b = &r[1];
            let (a, z) = (format!("<{n}>"), format!("</{n}>"));
            b.find(&a).and_then(|i| b[i + a.len()..].find(&z).map(|j| ont(&b[i + a.len()..i + a.len() + j]))).unwrap_or_default()
        };
        let opties = veld("RegularExpressionOptions");
        let mut zoek = veld("Find");
        let regex = veld("IsRegex") == "true";
        // .NET-opties worden inline vlaggen.
        let vlag: String = [("Singleline", 's'), ("Multiline", 'm')].iter().filter(|(n, _)| opties.contains(n)).map(|x| x.1).collect();
        if regex && !vlag.is_empty() {
            zoek = format!("(?{vlag}){zoek}");
        }
        if !zoek.is_empty() {
            v.push(Regel { zoek, door: veld("Replace"), regex, hoofdletters: !opties.contains("IgnoreCase"), aan: veld("Enabled") != "false", klein: veld("Minor") == "true", notitie: veld("Comment"), ..Default::default() });
        }
    }
    for c in TYPO.captures_iter(tekst) {
        let a: std::collections::HashMap<String, String> = ATTR.captures_iter(&c[1]).map(|x| (x[1].to_lowercase(), ont(&x[2]))).collect();
        if let (Some(z), Some(d)) = (a.get("find"), a.get("replace")) {
            v.push(Regel { zoek: z.clone(), door: d.clone(), regex: true, hoofdletters: true, aan: true, klein: false, ..Default::default() });
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn andere_wiki() {
        let r = Some(Ruimten::nieuw(&["Catégorie".into(), "Category".into()], &["Fichier".into()]));
        let taak = Taak { ruimten: r, cat_erbij: vec!["Catégorie:Nouveau".into()], cat_weg: vec!["Vieux".into()], cat_vervang: vec!["a > b".into()], fixes: vec!["dubbele_cat".into()],
            regels: vec![Regel { zoek: "chat".into(), door: "chien".into(), aan: true, hoofdletters: true, ..Default::default() }], ..Default::default() };
        let u = pas_toe(&taak, "T", "Un chat. [[Fichier:chat.jpg|vignette|x]]\n\n[[Catégorie:A|tri]]\n[[catégorie:Vieux]]\n[[Category:A]]", &[]);
        assert_eq!(u.tekst, "Un chien. [[Fichier:chat.jpg|vignette|x]]\n\n[[Catégorie:B|tri]]\n[[Catégorie:Nouveau]]\n");
        assert_eq!(samenvatting(&taak, "T", &u.acties, true), "chat → chien; removed duplicate category; category A → B; category Vieux removed; category Nouveau added");
        // Daarna geldt weer de standaardwiki.
        assert_eq!(cat_erbij("x", "Y"), "x\n\n[[Categorie:Y]]");
    }
    fn r(zoek: &str, door: &str, regex: bool) -> Regel {
        Regel { zoek: zoek.into(), door: door.into(), regex, hoofdletters: true, aan: true, ..Default::default() }
    }
    fn t(regels: Vec<Regel>) -> Taak {
        Taak { regels, ..Default::default() }
    }

    #[test]
    fn beschermt_en_vervangt() {
        let tekst = "Een pagina's {{x|fout}} en fout.<ref>fout</ref> [[fout|tekst]] https://a.be/fout <nowiki>fout</nowiki> „fout” [[a|fout]]";
        let u = pas_toe(&t(vec![r("fout", "goed", false)]), "A", tekst, &[]);
        assert_eq!(u.tekst, "Een pagina's {{x|fout}} en goed.<ref>fout</ref> [[fout|tekst]] https://a.be/fout <nowiki>fout</nowiki> „fout” [[a|goed]]");
        assert_eq!(u.acties, ["fout → goed (2×)"]);
        let u = pas_toe(&Taak { beschermen: false, ..t(vec![r("fout", "goed", false)]) }, "A", "{{x|fout}} <nowiki>fout</nowiki>", &[]);
        assert_eq!(u.tekst, "{{x|goed}} <nowiki>fout</nowiki>");
    }
    #[test]
    fn dotnet_groepen_en_lookbehind() {
        assert_eq!(pas_toe(&t(vec![r(r"(\w+)-(\w+)", "$2s ${1} $$ $&", true)]), "A", "aa-bb", &[]).tekst, "bbs aa $ aa-bb");
        assert_eq!(pas_toe(&t(vec![r(r"(?<=nr )\d+", "%%title%%\\n", true)]), "Gent", "nr 12.", &[]).tekst, "nr Gent\n.");
        let u = pas_toe(&t(vec![r("(", "", true)]), "A", "x", &[]);
        assert!(u.meldingen[0].contains("geen geldige"));
        assert_eq!(u.tekst, "x");
        assert_eq!(pas_toe(&t(vec![r("(", "[", false)]), "A", "é(", &[]).tekst, "é[");
        assert_eq!(pas_toe(&t(vec![r("$", "kost $5", false)]), "A", "a $", &[]).tekst, "a kost $5");
    }
    #[test]
    fn veilige_correcties() {
        for (id, a, b) in [
            ("externe_link", "[[http://a.be tekst]] [[http://a.be]]", "[http://a.be tekst] [http://a.be]"),
            ("ref_spatie", "Zin. <ref>a</ref> En <ref>b</ref>", "Zin.<ref>a</ref> En <ref>b</ref>"),
            ("br", "a</br>b<br\\>c<br>d", "a<br />b<br />c<br>d"),
            ("links", "[[Gent|Gent]] [[Gent|gent]] [[Auto|auto's]] [[Boom|bomen]] [[Fiets|fietsen]] [[A|B]] <nowiki>[[A|A]]</nowiki>", "[[Gent]] [[gent]] [[Auto|auto's]] [[Boom|bomen]] [[fiets]]en [[A|B]] <nowiki>[[A|A]]</nowiki>"),
            ("naamruimte", "[[File:a.jpg]] [[category: B]] [[Image:c.png]]", "[[Bestand:a.jpg]] [[Categorie:B]] [[Bestand:c.png]]"),
            ("kopjes", "==Kop==\n===  Sub ===\n== a = b ==\n==x===", "== Kop ==\n=== Sub ===\n== a = b ==\n==x==="),
            ("witregels", "a  \n\n\n\n\nb", "a\n\nb"),
            ("dubbel_woord", "in de de stad, de van der Berg, dat dat", "in de stad, de van der Berg, dat dat"),
            ("dubbele_cat", "x\n[[Categorie:A]]\n[[categorie:a|z]]\n[[Categorie:B]]", "x\n[[Categorie:A]]\n[[Categorie:B]]"),
        ] {
            assert_eq!(pas_fix_toe(id, a), b, "{id}");
            assert_eq!(pas_fix_toe(id, b), b, "{id} is stabiel");
        }
    }
    #[test]
    fn categorieen_bewerken() {
        let taak = Taak { cat_erbij: vec!["Nieuw".into(), "B".into()], cat_weg: vec!["Categorie:Weg".into()], cat_vervang: vec!["a > Categorie:c".into()], ..Default::default() };
        let u = pas_toe(&taak, "T", "tekst\n\n[[Categorie:A|sort]]\n[[Categorie:Weg]]\n[[Categorie:B]]", &[]);
        assert_eq!(u.tekst, "tekst\n\n[[Categorie:C|sort]]\n[[Categorie:B]]\n[[Categorie:Nieuw]]");
        assert_eq!(pas_toe(&taak, "T", &u.tekst, &[]).acties.len(), 0);
        assert_eq!(pas_toe(&Taak { cat_erbij: vec!["X".into()], ..Default::default() }, "T", "a", &[]).tekst, "a\n\n[[Categorie:X]]");
    }
    #[test]
    fn voorwaarden_en_cosmetisch() {
        let taak = Taak { moet_bevatten: "Infobox".into(), ..Default::default() };
        assert!(overslaan(&taak, "niets").unwrap().is_some());
        assert!(overslaan(&taak, "{{infobox}}").unwrap().is_none());
        assert_eq!(overslaan(&Taak::default(), "#DOORVERWIJZING [[A]]").unwrap().unwrap(), "Doorverwijzing");
        assert!(!pas_toe(&Taak { fixes: vec!["kopjes".into()], ..Default::default() }, "A", "==K==", &[]).inhoudelijk);
        assert!(!meldingen("{{a}}", "{{a}").is_empty());
        assert!(meldingen("{{a", "{{a b").is_empty() || meldingen("{{a", "{{a b").len() == 0);
    }
    #[test]
    fn importeert_awb() {
        let v = importeer(r#"<Replacement><Find>a&lt;b</Find> <Replace>c</Replace><Comment /><IsRegex>true</IsRegex><Enabled>true</Enabled><Minor>true</Minor><RegularExpressionOptions>IgnoreCase Singleline</RegularExpressionOptions></Replacement>
            <Typo word="Definitief" find="\b([Dd])efinitif\b" replace="$1efinitief" />"#);
        assert_eq!((v[0].zoek.as_str(), v[0].hoofdletters, v[0].klein), ("(?s)a<b", false, true));
        assert_eq!(pas_toe(&t(v), "A", "Het is definitif.", &[]).tekst, "Het is definitief.");
    }
    #[test]
    fn geavanceerde_regels() {
        let basis = |z: &str, d: &str| Regel { zoek: z.into(), door: d.into(), hoofdletters: true, aan: true, ..Default::default() };
        let mut x = basis("a", "b");
        x.in_sjabloon = "infobox".into();
        assert_eq!(pas_toe(&t(vec![x.clone()]), "T", "a {{Infobox|k=a {{infobox|a}}}} {{x|a}}", &[]).tekst, "a {{Infobox|k=b {{infobox|b}}}} {{x|a}}");
        x.als_bevat = "k=".into();
        assert_eq!(pas_toe(&t(vec![x]), "T", "{{infobox|k=a}} {{infobox|a}}", &[]).tekst, "{{infobox|k=b}} {{infobox|a}}");
        let buiten = Regel { regex: true, sub: vec![basis("x", "y")], ..basis(r"\([^)]*\)", "") };
        assert_eq!(pas_toe(&t(vec![buiten]), "T", "x (x en x) x", &[]).tekst, "x (y en y) x");
        assert_eq!(pas_toe(&t(vec![Regel { herhaal: 10, ..basis("aa", "a") }]), "T", "aaaaa", &[]).tekst, "a");
        assert_eq!(pas_toe(&t(vec![Regel { als_niet_bevat: "stop".into(), ..basis("a", "b") }]), "T", "a stop", &[]).tekst, "a stop");
        assert_eq!(fouten(&Regel { sub: vec![Regel { regex: true, ..basis("(", "") }], ..basis("a", "") }, 0).len(), 1);
    }
    #[test]
    fn nieuwe_correcties() {
        for (id, a, b) in [
            ("dubbele_refs", "a<ref>Een lange bron, blz. 3</ref> b<ref name=x>Een lange bron, blz. 3</ref> c<ref>Een lange bron, blz. 3</ref> d<ref>Idem, blz. 3 van dat</ref><ref>Idem, blz. 3 van dat</ref>",
             "a<ref name=\"x\">Een lange bron, blz. 3</ref> b<ref name=\"x\" /> c<ref name=\"x\" /> d<ref>Idem, blz. 3 van dat</ref><ref>Idem, blz. 3 van dat</ref>"),
            ("dubbele_refs", "a<ref name=\"Bron1\">iets anders dat lang is</ref><ref>Een lange bron, blz. 3</ref><ref>Een lange bron, blz. 3</ref>",
             "a<ref name=\"Bron1\">iets anders dat lang is</ref><ref name=\"Bron2\">Een lange bron, blz. 3</ref><ref name=\"Bron2\" />"),
            ("datums", "Op 03 Mei 2009 en 1 Mei, „3 Mei 2009”.", "Op 3 mei 2009 en 1 Mei, „3 Mei 2009”."),
            ("citeerdatums", "{{Citeer web|url=u|datum=2009-05-03|bezochtdatum = May 4, 2010 |archiefdatum=2009-13-01}} {{X|datum=2009-05-03}}", "{{Citeer web|url=u|datum=2009-05-03|bezochtdatum = 2010-05-04 |archiefdatum=2009-13-01}} {{X|datum=2009-05-03}}"),
            ("sortering", "x\n[[Categorie:A|Jansen, Jan]]\n[[Categorie:B|Jansen, Jan]]", "x\n{{DEFAULTSORT:Jansen, Jan}}\n[[Categorie:A]]\n[[Categorie:B]]"),
            ("sortering", "[[Categorie:A|Jansen]]\n[[Categorie:B]]", "[[Categorie:A|Jansen]]\n[[Categorie:B]]"),
        ] {
            assert_eq!(pas_fix_toe(id, a), b, "{id}");
            assert_eq!(pas_fix_toe(id, b), b, "{id} is stabiel");
        }
    }
    #[test]
    fn spelling_en_overslaan() {
        let v = importeer(r#"<Typo word="x" find="\bdefinitif\b" replace="definitief" /><Typo word="y" find="\bgent\b" replace="Gent" />"#);
        let u = pas_toe(&Taak::default(), "gent", "gent is definitif", &v);
        assert_eq!((u.tekst.as_str(), u.acties[0].as_str()), ("gent is definitief", "spelling: definitif → definitief"));
        assert_eq!(overslaan(&Taak::default(), "{{wiu|x}} a").unwrap().unwrap(), "Bevat het sjabloon Wiu");
        assert!(overslaan(&Taak { min_tekens: 5, ..Default::default() }, "abc").unwrap().is_some());
    }
}
