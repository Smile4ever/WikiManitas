//! Unpacks bzip2 on several cores. Each block stands on its own but starts at an arbitrary bit;
//! we look for the block boundaries, turn each block into a small stream and deliver everything in order.
use std::io::{self, Read};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::{Arc, Mutex};

const BLOCK: u64 = 0x3141_5926_5359;
const END: u64 = 0x1772_4538_5090;
const MASK: u64 = (1 << 48) - 1;

type Out = io::Result<Vec<u8>>;
struct Work {
    /// Raw bytes containing the block, the first bit and the number of bits.
    raw: Vec<u8>,
    bit: usize,
    bits: usize,
    ready: SyncSender<Out>,
}

/// Turns one block into a valid bzip2 stream that starts on a byte.
fn as_stream(w: &Work) -> Vec<u8> {
    let (byte, sh) = (w.bit / 8, w.bit % 8);
    let read = |i: usize| -> u8 {
        let a = w.raw.get(byte + i).copied().unwrap_or(0);
        if sh == 0 {
            a
        } else {
            a << sh | w.raw.get(byte + i + 1).copied().unwrap_or(0) >> (8 - sh)
        }
    };
    let mut v = Vec::with_capacity(w.bits / 8 + 24);
    v.extend_from_slice(b"BZh9");
    v.extend((0..w.bits / 8).map(read));
    // With one block, the checksum of the stream equals that of the block, right after the marker.
    let crc = u64::from(u32::from_be_bytes([v[10], v[11], v[12], v[13]]));
    let rest = w.bits % 8;
    let (mut buf, mut n) = (0u128, 0u32);
    if rest > 0 {
        buf = u128::from(read(w.bits / 8) >> (8 - rest));
        n = rest as u32;
    }
    buf = buf << 48 | u128::from(END);
    buf = buf << 32 | u128::from(crc);
    n += 80;
    let fill = (8 - n % 8) % 8;
    buf <<= fill;
    n += fill;
    v.extend((0..n / 8).rev().map(|i| (buf >> (8 * i)) as u8));
    v
}

pub struct Unpacker {
    row: Receiver<Receiver<Out>>,
    now: io::Cursor<Vec<u8>>,
}

impl Unpacker {
    pub fn new(mut source: impl Read + Send + 'static, workers: usize) -> Self {
        let workers = workers.max(1);
        let (send_row, row) = sync_channel::<Receiver<Out>>(workers * 3);
        let (send, work) = sync_channel::<Work>(workers * 2);
        let work = Arc::new(Mutex::new(work));
        for _ in 0..workers {
            let work = work.clone();
            std::thread::spawn(move || loop {
                let Ok(w) = work.lock().unwrap().recv() else {
                    break;
                };
                let s = as_stream(&w);
                let mut v = Vec::with_capacity(1 << 20);
                let r = bzip2::read::BzDecoder::new(&s[..])
                    .read_to_end(&mut v)
                    .map(|_| v);
                let _ = w.ready.send(r);
            });
        }
        std::thread::spawn(move || {
            let error = |e: io::Error| {
                let (t, r) = sync_channel(1);
                let _ = t.send(Err(e));
                let _ = send_row.send(r);
            };
            // Quick preselection: 16 bits that fall inside the marker at every shift.
            let mut can = vec![false; 1 << 16];
            for m in [BLOCK, END] {
                for s in 0..8 {
                    can[((m << s >> 24) & 0xffff) as usize] = true
                }
            }
            let mut buf: Vec<u8> = vec![];
            let mut part = vec![0u8; 1 << 20];
            // Bits count from the start of `buf`; `open` is the start of the current block.
            let (mut reg, mut spot, mut open, mut blocks): (u64, usize, Option<usize>, u64) =
                (0, 0, None, 0);
            loop {
                let n = match source.read(&mut part) {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return error(e),
                };
                buf.extend_from_slice(&part[..n]);
                while spot < buf.len() {
                    reg = reg << 8 | u64::from(buf[spot]);
                    spot += 1;
                    if !can[(reg >> 24 & 0xffff) as usize] {
                        continue;
                    }
                    for s in 0..8usize {
                        let m = reg >> s & MASK;
                        if (m != BLOCK && m != END) || spot * 8 < s + 48 {
                            continue;
                        }
                        let begin = spot * 8 - s - 48;
                        if let Some(o) = open.take() {
                            let (t, r) = sync_channel(1);
                            let raw = buf[o / 8..(begin.div_ceil(8) + 1).min(buf.len())].to_vec();
                            if send_row.send(r).is_err()
                                || send
                                    .send(Work {
                                        raw,
                                        bit: o % 8,
                                        bits: begin - o,
                                        ready: t,
                                    })
                                    .is_err()
                            {
                                return;
                            }
                        }
                        if m == BLOCK {
                            open = Some(begin);
                            blocks += 1;
                        }
                        break;
                    }
                }
                // Drop processed bytes, but keep the current block and a marker on the boundary.
                let keep = open.map_or(buf.len().saturating_sub(8), |o| o / 8);
                buf.drain(..keep);
                spot -= keep;
                open = open.map(|o| o - keep * 8);
            }
            if open.is_some() || blocks == 0 {
                error(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "the bz2 file is incomplete",
                ));
            }
        });
        Self {
            row,
            now: Default::default(),
        }
    }
}

impl Read for Unpacker {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        loop {
            let n = self.now.read(b)?;
            if n > 0 || b.is_empty() {
                return Ok(n);
            }
            let Ok(r) = self.row.recv() else { return Ok(0) };
            self.now = io::Cursor::new(
                r.recv()
                    .map_err(|_| io::Error::other("unpacking was stopped"))??,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    fn grab(d: &[u8], level: u32) -> Vec<u8> {
        let mut e = bzip2::write::BzEncoder::new(vec![], bzip2::Compression::new(level));
        e.write_all(d).unwrap();
        e.finish().unwrap()
    }
    #[test]
    fn same_as_ordinary_unpacking() {
        let mut x = 1u64;
        let mut noise = |n: usize, m: u8| -> Vec<u8> {
            (0..n)
                .map(|_| {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    (x >> 32) as u8 % m
                })
                .collect()
        };
        // Many blocks in one stream, small blocks, an empty stream, repetition and several streams in a row.
        let parts = [
            noise(2_500_000, 60),
            noise(350_000, 255),
            vec![],
            vec![7; 3_000_000],
            b"short".to_vec(),
        ];
        let mut bz = vec![];
        for (d, n) in parts.iter().zip([9, 1, 9, 9, 5]) {
            bz.extend(grab(d, n));
        }
        let mut out = vec![];
        Unpacker::new(io::Cursor::new(bz.clone()), 3)
            .read_to_end(&mut out)
            .unwrap();
        assert!(out == parts.concat());
        // Truncated and damaged files give an error instead of silently less text.
        assert!(
            Unpacker::new(io::Cursor::new(bz[..bz.len() / 2].to_vec()), 2)
                .read_to_end(&mut vec![])
                .is_err()
        );
        let mut piece = bz.clone();
        piece[100_000] ^= 0xff;
        assert!(Unpacker::new(io::Cursor::new(piece), 2)
            .read_to_end(&mut vec![])
            .is_err());
        assert!(Unpacker::new(io::Cursor::new(b"not bz2".to_vec()), 2)
            .read_to_end(&mut vec![])
            .is_err());
        // Stopping early must not leave anything hanging.
        let mut u = Unpacker::new(io::Cursor::new(bz), 2);
        u.read_exact(&mut [0; 10]).unwrap();
    }
}
