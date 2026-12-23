//! Doorzoekt een databasedump (pages-articles, .xml of .xml.bz2) zonder die uit te pakken.
use crate::scan::{self, Vondst};
use quick_xml::events::Event;
use serde::Deserialize;
use std::io::{BufRead, BufReader, Read};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::SeqCst};
use std::sync::{mpsc, Arc, Mutex};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Vraag {
    pub pad: String,
    pub bevat: String,
    pub niet: String,
    pub titel: String,
    pub regex: bool,
    pub hoofdletters: bool,
    pub doorverwijzingen: bool,
    pub ruimten: Vec<i64>,
    pub max: usize,
}

#[derive(Default)]
struct Pagina {
    nr: usize,
    id: i64,
    ruimte: i64,
    titel: String,
    tekst: String,
}
pub struct Treffer {
    pub nr: usize,
    pub id: i64,
    pub titel: String,
    pub zinnen: Vec<Vondst>,
}

struct Teller<R>(R, Arc<AtomicU64>);
impl<R: Read> Read for Teller<R> {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        let n = self.0.read(b)?;
        self.1.fetch_add(n as u64, SeqCst);
        Ok(n)
    }
}

fn patroon(p: &str, v: &Vraag) -> Result<Option<fancy_regex::Regex>, String> {
    if p.is_empty() {
        return Ok(None);
    }
    let bron = if v.regex { p.to_string() } else { fancy_regex::escape(p).into_owned() };
    fancy_regex::RegexBuilder::new(&format!("{}{bron}", if v.hoofdletters { "" } else { "(?i)" })).backtrack_limit(200_000).build()
        .map(Some).map_err(|e| format!("Ongeldig patroon '{p}': {e}"))
}

/// Met `woorden` zoekt de functie verouderde zinnen in plaats van pagina's.
/// `voortgang` krijgt gelezen bytes, totale bytes, pagina's en treffers, en geeft false terug om te stoppen.
pub fn doorzoek(v: &Vraag, woorden: Option<&[String]>, jaar: i32, voortgang: impl Fn(u64, u64, usize, usize) -> bool) -> Result<(Vec<Treffer>, usize, bool), String> {
    let (bevat, niet, titel) = (patroon(&v.bevat, v)?, patroon(&v.niet, v)?, patroon(&v.titel, v)?);
    if woorden.is_none() && bevat.is_none() && niet.is_none() && titel.is_none() {
        return Err("Vul minstens één zoekvoorwaarde in.".into());
    }
    let f = std::fs::File::open(v.pad.trim()).map_err(|e| format!("Dump kan niet geopend worden: {e}"))?;
    let totaal = f.metadata().map_or(0, |m| m.len());
    let gelezen = Arc::new(AtomicU64::new(0));
    let ruw = Teller(f, gelezen.clone());
    let kernen = std::thread::available_parallelism().map_or(2, |n| n.get());
    let bron: Box<dyn BufRead> = if v.pad.trim().to_lowercase().ends_with(".bz2") {
        Box::new(BufReader::with_capacity(1 << 20, crate::bz2::Uitpakker::nieuw(ruw, kernen)))
    } else {
        Box::new(BufReader::with_capacity(1 << 20, ruw))
    };
    let mut xml = quick_xml::Reader::from_reader(bron);
    let max = v.max.max(1);
    let gevonden = AtomicUsize::new(0);
    let treffers = Mutex::new(vec![]);
    let (stuur, ontvang) = mpsc::sync_channel::<Vec<Pagina>>(16);
    let ontvang = Mutex::new(ontvang);
    let mut paginas = 0;
    let mut gestopt = false;
    let werkers = kernen.saturating_sub(1).clamp(1, 8);

    let lezen = std::thread::scope(|sc| {
        for _ in 0..werkers {
            sc.spawn(|| loop {
                let Ok(partij) = ontvang.lock().unwrap().recv() else { break };
                for p in partij {
                    if gevonden.load(SeqCst) >= max || (!v.doorverwijzingen && scan::is_doorverwijzing(&p.tekst)) {
                        continue;
                    }
                    let past = |r: &Option<fancy_regex::Regex>, t: &str, leeg: bool| r.as_ref().map_or(leeg, |r| r.is_match(t).unwrap_or(false));
                    if !past(&titel, &p.titel, true) || !past(&bevat, &p.tekst, true) || past(&niet, &p.tekst, false) {
                        continue;
                    }
                    let zinnen = woorden.map_or(vec![], |w| scan::zoek(&p.tekst, w, jaar));
                    if woorden.is_some() && zinnen.is_empty() {
                        continue;
                    }
                    gevonden.fetch_add(1, SeqCst);
                    treffers.lock().unwrap().push(Treffer { nr: p.nr, id: p.id, titel: p.titel, zinnen });
                }
            });
        }
        let mut lees = || -> Result<(), String> {
            let (mut buf, mut p, mut veld, mut in_rev, mut partij) = (vec![], Pagina::default(), 0u8, false, vec![]);
            loop {
                match xml.read_event_into(&mut buf).map_err(|e| format!("De dump is beschadigd of onvolledig: {e}"))? {
                    Event::Start(e) => {
                        veld = match e.local_name().as_ref() {
                            b"page" => { p = Pagina::default(); in_rev = false; 0 }
                            b"revision" => { in_rev = true; 0 }
                            b"title" => 1,
                            b"ns" if !in_rev => 2,
                            b"id" if !in_rev => 3,
                            b"text" => 4,
                            _ => 0,
                        }
                    }
                    Event::Text(e) if veld > 0 => {
                        let t = e.unescape().map_err(|e| format!("De dump is beschadigd: {e}"))?;
                        match veld {
                            1 => p.titel.push_str(&t),
                            2 => p.ruimte = t.trim().parse().unwrap_or(-1),
                            3 => p.id = t.trim().parse().unwrap_or(0),
                            _ => p.tekst.push_str(&t),
                        }
                    }
                    Event::End(e) => {
                        veld = 0;
                        if e.local_name().as_ref() == b"page" {
                            paginas += 1;
                            if v.ruimten.is_empty() || v.ruimten.contains(&p.ruimte) {
                                p.nr = paginas;
                                partij.push(std::mem::take(&mut p));
                            }
                            if partij.len() >= 100 && stuur.send(std::mem::take(&mut partij)).is_err() {
                                return Err("Doorzoeken is onverwacht gestopt".into());
                            }
                            if paginas % 500 == 0 {
                                let n = gevonden.load(SeqCst);
                                if n >= max {
                                    return Ok(());
                                }
                                if !voortgang(gelezen.load(SeqCst), totaal, paginas, n) {
                                    gestopt = true;
                                    return Ok(());
                                }
                            }
                        }
                    }
                    Event::Eof => {
                        if !partij.is_empty() {
                            let _ = stuur.send(partij);
                        }
                        return Ok(());
                    }
                    _ => {}
                }
                buf.clear();
            }
        };
        let r = lees();
        drop(stuur);
        r
    });
    lezen?;
    if paginas == 0 && !gestopt {
        return Err("Geen pagina's gevonden. Gebruik een bestand 'pages-articles' (.xml of .xml.bz2).".into());
    }
    let mut t = treffers.into_inner().unwrap();
    t.sort_by_key(|x| x.nr);
    t.truncate(max);
    Ok((t, paginas, gestopt))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    #[test]
    fn leest_xml_en_bz2_met_meer_stromen() {
        let p = |t: &str, ns: i32, id: i32, x: &str| format!("<page><title>{t}</title><ns>{ns}</ns><id>{id}</id><revision><id>9{id}</id><contributor><username>u</username><id>5</id></contributor><text bytes=\"1\" xml:space=\"preserve\">{x}</text></revision></page>\n");
        let een = format!("<mediawiki><siteinfo><sitename>W</sitename></siteinfo>{}", p("Q&amp;A", 0, 1, "Het telt momenteel &lt;b&gt;40&lt;/b&gt; hele mooie winkels."));
        let twee = format!("{}{}{}</mediawiki>", p("Overleg:X", 1, 2, "momenteel"), p("Om", 0, 3, "#REDIRECT [[momenteel]]"), p("Leeg", 0, 4, "niets"));
        let map = std::env::temp_dir().join(format!("tc-dump-{}", std::process::id()));
        std::fs::create_dir_all(&map).unwrap();
        let (x, b) = (map.join("a.xml"), map.join("a.xml.bz2"));
        std::fs::write(&x, format!("{een}{twee}")).unwrap();
        let mut f = std::fs::File::create(&b).unwrap();
        for deel in [&een, &twee] {
            let mut e = bzip2::write::BzEncoder::new(vec![], bzip2::Compression::best());
            e.write_all(deel.as_bytes()).unwrap();
            f.write_all(&e.finish().unwrap()).unwrap();
        }
        drop(f);
        for pad in [x, b] {
            let v = Vraag { pad: pad.display().to_string(), bevat: "MOMENTEEL".into(), ruimten: vec![0], max: 10, ..Default::default() };
            let (t, n, _) = doorzoek(&v, None, 2026, |_, _, _, _| true).unwrap();
            assert_eq!((t.len(), n, t[0].titel.as_str(), t[0].id), (1, 4, "Q&A", 1));
            let v2 = Vraag { bevat: String::new(), ..v };
            let (t, _, _) = doorzoek(&v2, Some(&["momenteel".to_string()]), 2026, |_, _, _, _| true).unwrap();
            assert_eq!(t[0].zinnen[0].zin, "Het telt momenteel <b>40</b> hele mooie winkels.");
            assert!(doorzoek(&v2, None, 2026, |_, _, _, _| true).is_err());
        }
        std::fs::remove_dir_all(map).unwrap();
    }
}
