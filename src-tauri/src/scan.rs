//! Zoekt mogelijk verouderde zinnen in wikitekst. Geen netwerk, geen AI.
use regex::Regex;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq)]
pub struct Vondst {
    /// Exacte wikitekst van de zin, inclusief de voetnoten die er direct op volgen.
    pub zin: String,
    pub alinea: String,
    pub signaal: String,
    /// Woorden rond het signaal, om de zin in oude versies terug te vinden.
    pub anker: String,
    pub score: i64,
}

pub const STANDAARD_WOORDEN: &[&str] = &[
    "momenteel", "op dit moment", "op dit ogenblik", "onlangs", "recentelijk", "tegenwoordig",
    "binnenkort", "in de nabije toekomst", "vooralsnog", "tot op heden", "sinds kort",
];

fn re(s: &str) -> Regex {
    Regex::new(s).expect("geldige regex")
}

static BLOKKEN: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    let mut v = vec![re(r"(?s)<!--.*?-->"), re(r"(?i)<ref\b[^>]*/>")];
    for t in ["nowiki", "ref", "gallery", "math", "blockquote", "syntaxhighlight", "source", "timeline", "pre", "poem"] {
        v.push(re(&format!(r"(?is)<{t}\b[^>]*[^/>]>.*?</{t}\s*>|<{t}>.*?</{t}\s*>")));
    }
    v
});
static CITATEN: LazyLock<Regex> = LazyLock::new(|| re(r#""[^"\n]{1,400}"|“[^”\n]{1,400}”|„[^”“\n]{1,400}[”“]|«[^»\n]{1,400}»"#));
static TOEKOMST: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)\b(?:zal|zullen|gaat|gaan|moet|moeten|verwacht|gepland|voorzien)\b[^.\n]{0,90}?\b((?:19|20)\d\d)\b")
});
static STAND: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\b(?:anno|stand van|stand per|situatie in|cijfers van)\s+(?:\w+\s+)?((?:19|20)\d\d)\b"));
static JAAR: LazyLock<Regex> = LazyLock::new(|| re(r"\b(?:19|20)\d\d\b"));

static CODE: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    let mut v = vec![re(r"(?s)<!--.*?-->")];
    for t in ["nowiki", "math", "syntaxhighlight", "source", "timeline", "pre", "templatedata"] {
        v.push(re(&format!(r"(?is)<{t}(?:\s[^>]*[^/>])?>.*?</{t}\s*>")));
    }
    v
});
static URLS: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bhttps?://[^\s\]|<>}]+"));
static DOEL: LazyLock<Regex> = LazyLock::new(|| re(r"\[\[[^\[\]|\n]*(?:\||\]\])"));

/// Wat bewerkingsregels niet mogen raken. Code en commentaar altijd; `streng` ook sjablonen, voetnoten,
/// linkdoelen, bestanden, citaten en URL's. Kopjes en lopende tekst blijven bewerkbaar.
pub fn masker_voor_bewerken(t: &str, streng: bool) -> Vec<bool> {
    if streng {
        let mut m = masker(t);
        for r in [&*URLS, &*DOEL, &*CITATEN] {
            for x in r.find_iter(t) {
                m[x.range()].fill(true);
            }
        }
        return m;
    }
    let mut m = vec![false; t.len()];
    for x in CODE.iter().flat_map(|r| r.find_iter(t)) {
        m[x.range()].fill(true);
    }
    m
}

thread_local! { static MEDIA: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) }; }
/// Namen van naamruimten op een andere wiki waarvan de links met rust gelaten worden.
pub fn extra_media(namen: Vec<String>) {
    MEDIA.with(|m| *m.borrow_mut() = namen);
}

pub fn is_doorverwijzing(t: &str) -> bool {
    let l = t.trim_start().to_lowercase();
    l.starts_with("#doorverwijzing") || l.starts_with("#redirect")
}
pub fn geblokkeerd(t: &str) -> bool {
    let l = t.to_lowercase();
    ["{{nobots", "{{meebezig", "{{mee bezig", "{{in use}}", "{{inuse}}", "{{bots|deny=", "{{bots |deny="].iter().any(|p| l.contains(p))
}

pub fn masker(t: &str) -> Vec<bool> {
    let mut m = vec![false; t.len()];
    for r in BLOKKEN.iter() {
        for x in r.find_iter(t) {
            if !m[x.start()] {
                m[x.range()].fill(true);
            }
        }
    }
    // Geneste sjablonen, tabellen en bestandslinks.
    let b = t.as_bytes();
    let mut stapel: Vec<(u8, usize)> = vec![];
    let mut i = 0;
    while i + 1 < b.len() {
        if m[i] {
            i += 1;
            continue;
        }
        match (b[i], b[i + 1]) {
            (b'{', b'{') => { stapel.push((b'{', i)); i += 2; }
            (b'{', b'|') => { stapel.push((b'|', i)); i += 2; }
            (b'[', b'[') => {
                let kop: String = t[i + 2..].chars().take(12).collect::<String>().to_lowercase();
                let media = ["bestand:", "file:", "afbeelding:", "image:", "categorie:", "category:"].iter().any(|p| kop.trim_start().starts_with(p)) || MEDIA.with(|m| m.borrow().iter().any(|p| kop.trim_start().starts_with(p.as_str())));
                stapel.push((if media { b'F' } else { b'[' }, i));
                i += 2;
            }
            (b'}', b'}') if matches!(stapel.last(), Some((b'{', _))) => {
                let (_, s) = stapel.pop().unwrap();
                m[s..i + 2].fill(true);
                i += 2;
            }
            (b'|', b'}') if matches!(stapel.last(), Some((b'|', _))) => {
                let (_, s) = stapel.pop().unwrap();
                m[s..i + 2].fill(true);
                i += 2;
            }
            (b']', b']') if matches!(stapel.last(), Some((b'[' | b'F', _))) => {
                let (k, s) = stapel.pop().unwrap();
                if k == b'F' {
                    m[s..i + 2].fill(true);
                }
                i += 2;
            }
            _ => i += 1,
        }
    }
    m
}

const AFKORTINGEN: &[&str] = &[
    "bijv", "bv", "ca", "dr", "drs", "ir", "ing", "mr", "prof", "enz", "etc", "nr", "blz", "st", "resp", "incl", "excl",
    "max", "min", "mln", "mld", "vgl", "zgn", "jl", "sr", "jr", "nl", "circa", "o.a", "m.b.t", "t.o.v", "d.w.z", "a.d", "i.p.v", "m.a.w", "t/m",
    "jan", "feb", "mrt", "apr", "aug", "sept", "okt", "nov", "dec",
];

fn is_afkorting(voor: &str) -> bool {
    let w = voor.rsplit(|c: char| c.is_whitespace() || "([|'".contains(c)).next().unwrap_or("").to_lowercase();
    w.chars().count() == 1 && w.chars().all(char::is_alphabetic) || AFKORTINGEN.contains(&w.as_str()) || (w.contains('.') && w.len() <= 7 && !w.chars().any(|c| c.is_ascii_digit()))
}

/// Grenzen van zinnen binnen één regel, in bytes van de volledige tekst.
fn zinnen(t: &str, m: &[bool], van: usize, tot: usize) -> Vec<(usize, usize)> {
    let mut uit = vec![];
    let mut begin = van;
    let cs: Vec<(usize, char)> = t[van..tot].char_indices().map(|(i, c)| (i + van, c)).collect();
    let mut k = 0;
    while k < cs.len() {
        let (i, c) = cs[k];
        k += 1;
        if m[i] || !matches!(c, '.' | '!' | '?') || (c == '.' && is_afkorting(&t[begin..i])) {
            continue;
        }
        let mut j = k;
        while j < cs.len() && m[cs[j].0] {
            j += 1;
        }
        let eind = cs.get(j).map_or(tot, |x| x.0);
        let ok = match cs.get(j) {
            None => true,
            Some((_, w)) if w.is_whitespace() => match cs[j..].iter().find(|x| !x.1.is_whitespace()) {
                None => true,
                Some((p, n)) => m[*p] || n.is_uppercase() || n.is_ascii_digit() || "['\"“„(".contains(*n),
            },
            _ => false,
        };
        if ok {
            uit.push((begin, eind));
            while j < cs.len() && cs[j].1.is_whitespace() {
                j += 1;
            }
            begin = cs.get(j).map_or(tot, |x| x.0);
            k = j;
        }
    }
    if begin < tot {
        uit.push((begin, tot));
    }
    uit
}

pub fn normaal(s: &str) -> String {
    let mut uit = String::with_capacity(s.len());
    let mut spatie = true;
    for c in s.chars() {
        if c.is_alphanumeric() {
            uit.extend(c.to_lowercase());
            spatie = false;
        } else if !spatie {
            uit.push(' ');
            spatie = true;
        }
    }
    uit.trim_end().to_string()
}

fn anker(zin: &str, a: usize, b: usize) -> String {
    let voor = normaal(&zin[..a]);
    let na = normaal(&zin[b..]);
    let v: Vec<&str> = voor.split(' ').filter(|x| !x.is_empty()).collect();
    let mut w: Vec<String> = v[v.len().saturating_sub(3)..].iter().map(|x| x.to_string()).collect();
    w.push(normaal(&zin[a..b]));
    w.extend(na.split(' ').filter(|x| !x.is_empty()).take(3).map(String::from));
    w.join(" ")
}

pub fn overslaan(tekst: &str) -> bool {
    geblokkeerd(tekst) || is_doorverwijzing(tekst)
}

pub fn zoek(tekst: &str, woorden: &[String], jaar_nu: i32) -> Vec<Vondst> {
    if overslaan(tekst) {
        return vec![];
    }
    let mut m = masker(tekst);
    let alt: Vec<String> = woorden.iter().map(|w| w.trim()).filter(|w| !w.is_empty()).map(regex::escape).collect();
    let woord = (!alt.is_empty()).then(|| re(&format!(r"(?i)\b(?:{})\b", alt.join("|"))));
    for x in CITATEN.find_iter(tekst) {
        // Alleen letterlijke citaten; HTML-attributen zitten al in een blok.
        m[x.range()].fill(true);
    }
    let mut uit = vec![];
    let mut pos = 0;
    for regel in tekst.split_inclusive('\n') {
        let start = pos;
        pos += regel.len();
        let r = regel.trim_end();
        let kaal = r.trim_start_matches(['*', '#', ':', ';', ' ']);
        if kaal.len() < 25 || r.starts_with(['=', '|', '!']) || r.starts_with("{|") {
            continue;
        }
        let van = start + (r.len() - kaal.len());
        for (a, b) in zinnen(tekst, &m, van, start + r.len()) {
            let zin = tekst[a..b].trim_end();
            if zin.len() < 25 || zin.len() > 1500 {
                continue;
            }
            let vrij = |i: usize| !m[a + i];
            let mut best: Option<(i64, usize, usize)> = None;
            let mut neem = |s: i64, x: usize, y: usize| {
                if best.is_none_or(|(o, _, _)| s > o) {
                    best = Some((s, x, y));
                }
            };
            for c in TOEKOMST.captures_iter(zin) {
                let (g, j) = (c.get(0).unwrap(), c.get(1).unwrap());
                let j_: i32 = j.as_str().parse().unwrap_or(9999);
                if vrij(g.start()) && vrij(j.start()) && j_ < jaar_nu {
                    neem(90, g.start(), g.end());
                }
            }
            for c in STAND.captures_iter(zin) {
                let g = c.get(0).unwrap();
                let j: i32 = c[1].parse().unwrap_or(9999);
                if vrij(g.start()) && j <= jaar_nu - 3 {
                    neem(75, g.start(), g.end());
                }
            }
            if let Some(w) = &woord {
                for g in w.find_iter(zin) {
                    if vrij(g.start()) {
                        let oud = JAAR.find_iter(zin).any(|x| vrij(x.start()) && x.as_str().parse::<i32>().unwrap_or(9999) <= jaar_nu - 5);
                        neem(if oud { 65 } else { 50 }, g.start(), g.end());
                    }
                }
            }
            if let Some((score, x, y)) = best {
                uit.push(Vondst { zin: zin.into(), alinea: r.into(), signaal: zin[x..y].into(), anker: anker(zin, x, y), score });
            }
        }
    }
    uit
}

#[cfg(test)]
mod tests {
    use super::*;
    fn z(t: &str) -> Vec<Vondst> {
        zoek(t, &STANDAARD_WOORDEN.iter().map(|s| s.to_string()).collect::<Vec<_>>(), 2026)
    }

    #[test]
    fn vindt_zin_met_voetnoot() {
        let v = z("Eerste zin hier. Het bedrijf telt momenteel 40 [[werknemer]]s.<ref name=\"a\">{{Citeer web|titel=X. Y}}</ref> Daarna nog een zin.");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].zin, "Het bedrijf telt momenteel 40 [[werknemer]]s.<ref name=\"a\">{{Citeer web|titel=X. Y}}</ref>");
        assert_eq!(v[0].anker, "het bedrijf telt momenteel 40 werknemer s");
    }
    #[test]
    fn toekomst_in_verleden() {
        assert_eq!(z("De tramlijn zal naar verwachting in 2009 geopend worden.")[0].score, 90);
        assert!(z("De tramlijn zal naar verwachting in 2031 geopend worden.").is_empty());
    }
    #[test]
    fn slaat_blokken_en_citaten_over() {
        for t in [
            "{{Infobox|tekst=Dit is {{x}} momenteel het grootste bedrijf van het land.}}",
            "Hij zei: \"We zijn momenteel de grootste\" en vertrok daarna naar huis.",
            "<!-- momenteel staat dit in commentaar en dus niet in het artikel -->",
            "{|\n| momenteel een cel in een tabel met genoeg tekst\n|}",
            "[[Bestand:x.jpg|miniatuur|Het gebouw dat momenteel in [[Gent]] staat.]]",
            "== Momenteel een kopje dat lang genoeg is ==",
            "{{meebezig}}\nHet bedrijf telt momenteel veertig werknemers.",
        ] {
            assert!(z(t).is_empty(), "{t}");
        }
    }
    #[test]
    fn afkortingen_breken_niet() {
        let v = z("Het telt momenteel ca. 40 winkels, o.a. in Gent. En verder niets.");
        assert_eq!(v[0].zin, "Het telt momenteel ca. 40 winkels, o.a. in Gent.");
    }
    #[test]
    fn kapotte_wikitekst_paniekt_niet() {
        for t in ["{{", "[[Bestand:é", "é.", "<ref>momenteel", "}} |} ]] momenteel iets met een ë en genoeg tekst…", ""] {
            z(t);
        }
    }
}
