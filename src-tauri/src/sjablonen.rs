//! Sjablonen en bestanden lezen en aanpassen zonder reguliere expressies te laten raden naar haken.
use crate::scan;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    /// Vanaf net na de | tot de volgende | of }}.
    pub begin: usize,
    pub eind: usize,
    pub naam: String,
    /// Begin van de waarde; None bij een naamloze parameter.
    pub na_is: Option<usize>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Sjabloon {
    pub begin: usize,
    pub eind: usize,
    pub naam_eind: usize,
    pub naam: String,
    pub params: Vec<Param>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Actie {
    pub sjabloon: String,
    /// hernoem, verwijder, param_hernoem, param_zet, param_vul of param_weg
    pub actie: String,
    pub param: String,
    pub waarde: String,
}

pub fn naam_van(s: &str) -> String {
    let s = s.replace('_', " ");
    let s = s.trim();
    let laag = s.to_lowercase();
    let s = ["sjabloon:", "template:"].iter().find(|p| laag.starts_with(**p)).map_or(s, |p| s[p.len()..].trim());
    let mut c = s.chars();
    c.next().map_or(String::new(), |e| e.to_uppercase().chain(c).collect())
}

/// Alle sjablonen, ook geneste, op volgorde van begin.
pub fn alle(t: &str) -> Vec<Sjabloon> {
    let m = scan::masker_voor_bewerken(t, false);
    let b = t.as_bytes();
    let (mut stapel, mut uit, mut i) = (vec![], vec![], 0);
    while i + 1 < b.len() {
        if m[i] {
            i += 1;
        } else if &b[i..i + 2] == b"{{" {
            stapel.push(i);
            i += 2;
        } else if &b[i..i + 2] == b"}}" {
            if let Some(s) = stapel.pop() {
                uit.push(ontleed(t, s, i + 2));
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    uit.sort_by_key(|s: &Sjabloon| s.begin);
    uit
}

fn ontleed(t: &str, begin: usize, eind: usize) -> Sjabloon {
    let b = t.as_bytes();
    let (mut diep, mut i, slot) = (0i32, begin + 2, eind - 2);
    let mut strepen = vec![];
    while i < slot {
        match (b[i], b.get(i + 1)) {
            (b'{', Some(b'{')) | (b'[', Some(b'[')) => { diep += 1; i += 2 }
            (b'}', Some(b'}')) | (b']', Some(b']')) => { diep -= 1; i += 2 }
            (b'|', _) => { if diep <= 0 { strepen.push(i) } i += 1 }
            _ => i += 1,
        }
    }
    let naam_eind = strepen.first().copied().unwrap_or(slot);
    let mut nr = 0;
    let params = strepen.iter().enumerate().map(|(k, s)| {
        let (p, e) = (s + 1, strepen.get(k + 1).copied().unwrap_or(slot));
        let is = t[p..e].find('=').filter(|x| !t[p..p + x].contains(['{', '[', '<']));
        let naam = is.map_or_else(|| { nr += 1; nr.to_string() }, |x| t[p..p + x].trim().to_string());
        Param { begin: p, eind: e, naam, na_is: is.map(|x| p + x + 1) }
    }).collect();
    Sjabloon { begin, eind, naam_eind, naam: naam_van(&t[begin + 2..naam_eind]), params }
}

pub fn met_naam(t: &str, naam: &str) -> Vec<Sjabloon> {
    let n = naam_van(naam);
    alle(t).into_iter().filter(|s| s.naam == n).collect()
}

/// Nieuwe waarde met behoud van de witruimte eromheen.
fn waarde(ruw: &str, w: &str) -> String {
    let kop = if ruw.starts_with(' ') { " " } else { "" };
    let kaal = ruw.trim_end();
    let staart = if kaal.is_empty() { ruw.find('\n').map_or("", |i| &ruw[i..]) } else { &ruw[kaal.len()..] };
    format!("{kop}{w}{staart}")
}

pub fn pas_toe(t: &str, a: &Actie) -> String {
    let mut uit = t.to_string();
    let n = met_naam(t, &a.sjabloon).len();
    if a.sjabloon.trim().is_empty() {
        return uit;
    }
    for k in (0..n).rev() {
        // Opnieuw ontleden, want eerdere stappen verschoven de posities.
        let Some(s) = met_naam(&uit, &a.sjabloon).into_iter().nth(k) else { continue };
        let p = s.params.iter().find(|p| p.naam == a.param.trim());
        let w = a.waarde.trim();
        match a.actie.as_str() {
            "hernoem" if !w.is_empty() => {
                let ruw = &uit[s.begin + 2..s.naam_eind];
                let nieuw = format!("{w}{}", &ruw[ruw.trim_end().len()..]);
                uit.replace_range(s.begin + 2..s.naam_eind, &nieuw);
            }
            "verwijder" => {
                let alleen = (s.begin == 0 || uit[..s.begin].ends_with('\n')) && uit[s.eind..].starts_with('\n');
                uit.replace_range(s.begin..s.eind + alleen as usize, "");
            }
            "param_hernoem" if !w.is_empty() => {
                // Bestaat de nieuwe naam al, dan zou hernoemen gegevens verbergen.
                if let (Some(p), false) = (p.filter(|p| p.na_is.is_some()), s.params.iter().any(|p| p.naam == w)) {
                    let ruw = &uit[p.begin..p.na_is.unwrap() - 1];
                    let kop = ruw.len() - ruw.trim_start().len();
                    let (b, e) = (p.begin + kop, p.begin + ruw.trim_end().len());
                    uit.replace_range(b..e, w);
                }
            }
            "param_weg" => {
                if let Some(p) = p {
                    // Bij de laatste parameter blijft de regeleinde voor }} staan.
                    let laatste = p.eind == s.eind - 2;
                    let ruw = &uit[p.begin..p.eind];
                    let staart = if laatste && ruw.ends_with('\n') && !uit[..p.begin - 1].ends_with('\n') { "\n" } else { "" };
                    let r = p.begin - 1..p.eind;
                    uit.replace_range(r, staart);
                }
            }
            "param_zet" | "param_vul" if !a.param.trim().is_empty() => match p {
                Some(p) => {
                    let b = p.na_is.unwrap_or(p.begin);
                    let ruw = uit[b..p.eind].to_string();
                    if a.actie == "param_zet" || ruw.trim().is_empty() {
                        uit.replace_range(b..p.eind, &waarde(&ruw, w));
                    }
                }
                None => {
                    let slot = s.eind - 2;
                    let meer = uit[s.begin..slot].contains('\n');
                    let binnen = uit[s.begin..slot].trim_end().len() + s.begin;
                    let nieuw = if meer { format!("\n| {} = {w}\n", a.param.trim()) } else { format!(" |{}={w}", a.param.trim()) };
                    uit.replace_range(binnen..slot, &nieuw);
                }
            },
            _ => {}
        }
    }
    uit
}

fn zelfde_bestand(a: &str, b: &str) -> bool {
    let n = |s: &str| {
        let l = s.trim().to_lowercase();
        let s = ["bestand:", "file:", "afbeelding:", "image:"].iter().find(|p| l.starts_with(**p)).map_or(s.trim(), |p| s.trim()[p.len()..].trim());
        naam_van(&s.split_whitespace().collect::<Vec<_>>().join(" "))
    };
    n(a) == n(b)
}
fn kale_naam(s: &str) -> String {
    let s = s.trim();
    let l = s.to_lowercase();
    ["bestand:", "file:", "afbeelding:", "image:"].iter().find(|p| l.starts_with(**p)).map_or(s, |p| s[p.len()..].trim()).to_string()
}

/// Vervangt een bestand in afbeeldingen, galerijen en sjabloonparameters; een lege `nieuw` verwijdert het.
pub fn bestand(t: &str, oud: &str, nieuw: &str) -> String {
    let (oud, nieuw) = (kale_naam(oud), kale_naam(nieuw));
    if oud.is_empty() {
        return t.into();
    }
    let mut uit = t.to_string();
    // 1. [[Bestand:...]]
    let mut van = uit.len();
    while let Some(s) = uit[..van].rfind("[[") {
        van = s;
        if scan::masker_voor_bewerken(&uit, false)[s] {
            continue;
        }
        let rest = &uit[s + 2..];
        let Some(n) = rest.find(['|', ']', '\n']) else { continue };
        let kop = &rest[..n];
        if !kop.contains(':') || kale_naam(kop) == kop.trim() || !zelfde_bestand(kop, &oud) {
            continue;
        }
        if !nieuw.is_empty() {
            let r = kop.split_once(':').unwrap().0.to_string();
            uit.replace_range(s + 2..s + 2 + n, &format!("{r}:{nieuw}"));
            continue;
        }
        let (b, mut diep, mut i) = (uit.as_bytes(), 0, s);
        let eind = loop {
            if i + 1 >= b.len() { break None }
            match &b[i..i + 2] {
                b"[[" => { diep += 1; i += 2 }
                b"]]" => { diep -= 1; i += 2; if diep == 0 { break Some(i) } }
                _ => i += 1,
            }
        };
        if let Some(e) = eind {
            let alleen = (s == 0 || uit[..s].ends_with('\n')) && uit[e..].starts_with('\n');
            uit.replace_range(s..e + alleen as usize, "");
        }
    }
    // 2. Regels in <gallery>
    let laag = uit.to_ascii_lowercase();
    if laag.contains("<gallery") {
        let (mut r, mut in_g) = (String::new(), false);
        for regel in uit.split_inclusive('\n') {
            let l = regel.to_ascii_lowercase();
            if in_g && !l.contains("</gallery") {
                let naam = regel.trim_end_matches('\n').split('|').next().unwrap_or("");
                if zelfde_bestand(naam, &oud) {
                    if !nieuw.is_empty() {
                        let ruimte = naam.split_once(':').map_or(String::new(), |x| format!("{}:", x.0));
                        r.push_str(&format!("{ruimte}{nieuw}{}", &regel[naam.len()..]));
                    }
                    continue;
                }
            }
            if l.contains("<gallery") { in_g = true }
            if l.contains("</gallery") { in_g = false }
            r.push_str(regel);
        }
        uit = r;
    }
    // 3. Parameters die enkel uit de bestandsnaam bestaan
    let mut plekken: Vec<(usize, usize)> = alle(&uit).iter().flat_map(|s| s.params.iter()).map(|p| (p.na_is.unwrap_or(p.begin), p.eind))
        .filter(|(b, e)| zelfde_bestand(&uit[*b..*e], &oud)).collect();
    plekken.sort();
    for (b, e) in plekken.into_iter().rev() {
        let ruw = uit[b..e].to_string();
        let ruimte = ruw.trim().split_once(':').filter(|_| kale_naam(&ruw) != ruw.trim()).map_or(String::new(), |x| format!("{}:", x.0));
        uit.replace_range(b..e, &waarde(&ruw, &if nieuw.is_empty() { String::new() } else { format!("{ruimte}{nieuw}") }));
    }
    uit
}

#[cfg(test)]
mod tests {
    use super::*;
    fn a(actie: &str, param: &str, waarde: &str) -> Actie {
        Actie { sjabloon: "sjabloon:infobox_X".into(), actie: actie.into(), param: param.into(), waarde: waarde.into() }
    }
    const T: &str = "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| oud = 1\n}}\ntekst {{infobox X|1}} <nowiki>{{Infobox X}}</nowiki>";

    #[test]
    fn parameters() {
        let s = &met_naam(T, "infobox X");
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].params.iter().map(|p| p.naam.as_str()).collect::<Vec<_>>(), ["naam", "leeg", "oud"]);
        for (x, verwacht) in [
            (a("param_hernoem", "oud", "nieuw"), "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| nieuw = 1\n}}\ntekst {{infobox X|1}}"),
            (a("param_hernoem", "oud", "naam"), "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| oud = 1\n}}\ntekst {{infobox X|1}}"),
            (a("param_vul", "leeg", "w"), "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = w\n| oud = 1\n}}\ntekst {{infobox X|1 |leeg=w}}"),
            (a("param_vul", "oud", "w"), "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| oud = 1\n}}\ntekst {{infobox X|1 |oud=w}}"),
            (a("param_zet", "oud", "w"), "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| oud = w\n}}\ntekst {{infobox X|1 |oud=w}}"),
            (a("param_zet", "bij", "w"), "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| oud = 1\n| bij = w\n}}\ntekst {{infobox X|1 |bij=w}}"),
            (a("param_weg", "oud", ""), "{{Infobox X\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n}}\ntekst {{infobox X|1}}"),
            (a("param_weg", "naam", ""), "{{Infobox X\n| leeg = \n| oud = 1\n}}\ntekst {{infobox X|1}}"),
            (a("hernoem", "", "Infobox Y"), "{{Infobox Y\n| naam = A {{y|naam=z}} [[b|c]]\n| leeg = \n| oud = 1\n}}\ntekst {{Infobox Y|1}}"),
            (a("verwijder", "", ""), "tekst "),
        ] {
            assert_eq!(pas_toe(T, &x), format!("{verwacht} <nowiki>{{{{Infobox X}}}}</nowiki>"), "{x:?}");
        }
    }
    #[test]
    fn bestanden() {
        let t = "[[Bestand:oud_foto.jpg|mini|Een [[link]].]]\ntekst\n<gallery>\nBestand:Oud foto.jpg|x\nAnder.jpg|y\n</gallery>\n{{X|afbeelding=Oud foto.jpg|b=c}} [[Oud foto.jpg]]";
        assert_eq!(bestand(t, "Oud foto.jpg", "File:N.png"), "[[Bestand:N.png|mini|Een [[link]].]]\ntekst\n<gallery>\nBestand:N.png|x\nAnder.jpg|y\n</gallery>\n{{X|afbeelding=N.png|b=c}} [[Oud foto.jpg]]");
        assert_eq!(bestand(t, "Bestand:Oud foto.jpg", ""), "tekst\n<gallery>\nAnder.jpg|y\n</gallery>\n{{X|afbeelding=|b=c}} [[Oud foto.jpg]]");
        assert_eq!(bestand("é {{ [[ ]] }", "x", ""), "é {{ [[ ]] }");
    }
}
