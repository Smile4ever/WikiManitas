//! Pakt bzip2 uit op meer processorkernen. Elk blok staat op zichzelf, maar begint op een willekeurig bit;
//! we zoeken de blokgrenzen, maken van elk blok een kleine eigen stroom en leveren alles weer op volgorde.
use std::io::{self, Read};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::{Arc, Mutex};

const BLOK: u64 = 0x3141_5926_5359;
const EINDE: u64 = 0x1772_4538_5090;
const MASKER: u64 = (1 << 48) - 1;

type Uit = io::Result<Vec<u8>>;
struct Werk {
    /// Ruwe bytes met het blok erin, het eerste bit en het aantal bits.
    ruw: Vec<u8>,
    bit: usize,
    bits: usize,
    klaar: SyncSender<Uit>,
}

/// Zet één blok om naar een geldige bzip2-stroom die op een byte begint.
fn als_stroom(w: &Werk) -> Vec<u8> {
    let (byte, sh) = (w.bit / 8, w.bit % 8);
    let lees = |i: usize| -> u8 {
        let a = w.ruw.get(byte + i).copied().unwrap_or(0);
        if sh == 0 { a } else { a << sh | w.ruw.get(byte + i + 1).copied().unwrap_or(0) >> (8 - sh) }
    };
    let mut v = Vec::with_capacity(w.bits / 8 + 24);
    v.extend_from_slice(b"BZh9");
    v.extend((0..w.bits / 8).map(lees));
    // Bij één blok is de controlesom van de stroom gelijk aan die van het blok, net na het merk.
    let crc = u64::from(u32::from_be_bytes([v[10], v[11], v[12], v[13]]));
    let rest = w.bits % 8;
    let (mut buf, mut n) = (0u128, 0u32);
    if rest > 0 {
        buf = u128::from(lees(w.bits / 8) >> (8 - rest));
        n = rest as u32;
    }
    buf = buf << 48 | u128::from(EINDE);
    buf = buf << 32 | u128::from(crc);
    n += 80;
    let vul = (8 - n % 8) % 8;
    buf <<= vul;
    n += vul;
    v.extend((0..n / 8).rev().map(|i| (buf >> (8 * i)) as u8));
    v
}

pub struct Uitpakker {
    rij: Receiver<Receiver<Uit>>,
    nu: io::Cursor<Vec<u8>>,
}

impl Uitpakker {
    pub fn nieuw(mut bron: impl Read + Send + 'static, werkers: usize) -> Self {
        let werkers = werkers.max(1);
        let (stuur_rij, rij) = sync_channel::<Receiver<Uit>>(werkers * 3);
        let (stuur, werk) = sync_channel::<Werk>(werkers * 2);
        let werk = Arc::new(Mutex::new(werk));
        for _ in 0..werkers {
            let werk = werk.clone();
            std::thread::spawn(move || loop {
                let Ok(w) = werk.lock().unwrap().recv() else { break };
                let s = als_stroom(&w);
                let mut v = Vec::with_capacity(1 << 20);
                let r = bzip2::read::BzDecoder::new(&s[..]).read_to_end(&mut v).map(|_| v);
                let _ = w.klaar.send(r);
            });
        }
        std::thread::spawn(move || {
            let fout = |e: io::Error| { let (t, r) = sync_channel(1); let _ = t.send(Err(e)); let _ = stuur_rij.send(r); };
            // Snelle voorselectie: 16 bits die bij elke verschuiving binnen het merk vallen.
            let mut kan = vec![false; 1 << 16];
            for m in [BLOK, EINDE] {
                for s in 0..8 { kan[((m << s >> 24) & 0xffff) as usize] = true }
            }
            let mut buf: Vec<u8> = vec![];
            let mut deel = vec![0u8; 1 << 20];
            // Bits tellen vanaf het begin van `buf`; `open` is het begin van het lopende blok.
            let (mut reg, mut plek, mut open, mut blokken): (u64, usize, Option<usize>, u64) = (0, 0, None, 0);
            loop {
                let n = match bron.read(&mut deel) {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return fout(e),
                };
                buf.extend_from_slice(&deel[..n]);
                while plek < buf.len() {
                    reg = reg << 8 | u64::from(buf[plek]);
                    plek += 1;
                    if !kan[(reg >> 24 & 0xffff) as usize] {
                        continue;
                    }
                    for s in 0..8usize {
                        let m = reg >> s & MASKER;
                        if (m != BLOK && m != EINDE) || plek * 8 < s + 48 {
                            continue;
                        }
                        let begin = plek * 8 - s - 48;
                        if let Some(o) = open.take() {
                            let (t, r) = sync_channel(1);
                            let ruw = buf[o / 8..(begin.div_ceil(8) + 1).min(buf.len())].to_vec();
                            if stuur_rij.send(r).is_err() || stuur.send(Werk { ruw, bit: o % 8, bits: begin - o, klaar: t }).is_err() {
                                return;
                            }
                        }
                        if m == BLOK {
                            open = Some(begin);
                            blokken += 1;
                        }
                        break;
                    }
                }
                // Verwerkte bytes weg, maar het lopende blok en een merk op de grens blijven.
                let houd = open.map_or(buf.len().saturating_sub(8), |o| o / 8);
                buf.drain(..houd);
                plek -= houd;
                open = open.map(|o| o - houd * 8);
            }
            if open.is_some() || blokken == 0 {
                fout(io::Error::new(io::ErrorKind::UnexpectedEof, "het bz2-bestand is onvolledig"));
            }
        });
        Self { rij, nu: Default::default() }
    }
}

impl Read for Uitpakker {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        loop {
            let n = self.nu.read(b)?;
            if n > 0 || b.is_empty() {
                return Ok(n);
            }
            let Ok(r) = self.rij.recv() else { return Ok(0) };
            self.nu = io::Cursor::new(r.recv().map_err(|_| io::Error::other("uitpakken is gestopt"))??);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    fn pak(d: &[u8], niveau: u32) -> Vec<u8> {
        let mut e = bzip2::write::BzEncoder::new(vec![], bzip2::Compression::new(niveau));
        e.write_all(d).unwrap();
        e.finish().unwrap()
    }
    #[test]
    fn zelfde_als_gewoon_uitpakken() {
        let mut x = 1u64;
        let mut ruis = |n: usize, m: u8| -> Vec<u8> { (0..n).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 32) as u8 % m }).collect() };
        // Veel blokken in één stroom, kleine blokken, lege stroom, herhaling en meer stromen na elkaar.
        let delen = [ruis(2_500_000, 60), ruis(350_000, 255), vec![], vec![7; 3_000_000], b"kort".to_vec()];
        let mut bz = vec![];
        for (d, n) in delen.iter().zip([9, 1, 9, 9, 5]) {
            bz.extend(pak(d, n));
        }
        let mut uit = vec![];
        Uitpakker::nieuw(io::Cursor::new(bz.clone()), 3).read_to_end(&mut uit).unwrap();
        assert!(uit == delen.concat());
        // Afgebroken en beschadigde bestanden geven een fout in plaats van stil minder tekst.
        assert!(Uitpakker::nieuw(io::Cursor::new(bz[..bz.len() / 2].to_vec()), 2).read_to_end(&mut vec![]).is_err());
        let mut stuk = bz.clone();
        stuk[100_000] ^= 0xff;
        assert!(Uitpakker::nieuw(io::Cursor::new(stuk), 2).read_to_end(&mut vec![]).is_err());
        assert!(Uitpakker::nieuw(io::Cursor::new(b"geen bz2".to_vec()), 2).read_to_end(&mut vec![]).is_err());
        // Vroeg stoppen mag niets laten hangen.
        let mut u = Uitpakker::nieuw(io::Cursor::new(bz), 2);
        u.read_exact(&mut [0; 10]).unwrap();
    }
}
