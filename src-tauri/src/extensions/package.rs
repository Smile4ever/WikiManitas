//! The file of an extension, a .zip or .xpi, or a user script. It is only read in memory and never unpacked on the disk, so no name in it can end up elsewhere.
use crate::Res;
use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};

pub type Files = BTreeMap<String, Vec<u8>>;
pub const MOST_ZIPPED: u64 = 5 << 20;
const MOST: u64 = 20 << 20;
const MOST_FILES: usize = 500;

pub fn read(bytes: &[u8]) -> Res<Files> {
    let bad = |_| "This file is not a readable .zip or .xpi.".to_string();
    let big = || "This extension is too large.".to_string();
    if bytes.len() as u64 > MOST_ZIPPED {
        return Err(big().into());
    }
    if let Some(files) = super::userscript::files(bytes) {
        return files;
    }
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).map_err(bad)?;
    if z.len() > MOST_FILES {
        return Err(big().into());
    }
    let (mut all, mut size) = (Files::new(), 0);
    for n in 0..z.len() {
        let f = z.by_index(n).map_err(bad)?;
        if f.is_dir() {
            continue;
        }
        let name = f.name().map_err(bad)?.replace('\\', "/");
        // Counted while unpacking: the size that the file itself mentions can be wrong.
        let mut b = vec![];
        f.take(MOST - size + 1)
            .read_to_end(&mut b)
            .map_err(|_| "This file is not a readable .zip or .xpi.".to_string())?;
        size += b.len() as u64;
        if size > MOST {
            return Err(big().into());
        }
        all.insert(name, b);
    }
    // Zipped as a folder: everything is one level deeper.
    if !all.contains_key("manifest.json") {
        let top = all.keys().find_map(|k| {
            k.strip_suffix("/manifest.json")
                .filter(|t| !t.contains('/'))
                .map(|t| format!("{t}/"))
        });
        if let Some(t) = top {
            all = all
                .into_iter()
                .filter_map(|(k, v)| Some((k.strip_prefix(&t)?.to_string(), v)))
                .collect();
        }
    }
    Ok(all)
}

/// A package of these files, for a user script that needs more than its own file.
pub fn write(files: &Files) -> Res<Vec<u8>> {
    let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
    for (name, bytes) in files {
        z.start_file(name.as_str(), zip::write::SimpleFileOptions::default())
            .map_err(|e| e.to_string())?;
        z.write_all(bytes).map_err(|e| e.to_string())?;
    }
    Ok(z.finish().map_err(|e| e.to_string())?.into_inner())
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
        for (n, b) in files {
            z.start_file(*n, zip::write::SimpleFileOptions::default())
                .unwrap();
            z.write_all(b).unwrap();
        }
        z.finish().unwrap().into_inner()
    }
    #[test]
    fn reads_a_package() {
        let f = read(&zipped(&[
            ("a/manifest.json", b"{}"),
            ("a/x/b.js", b"1"),
            ("other", b"2"),
        ]))
        .unwrap();
        assert_eq!(f.keys().collect::<Vec<_>>(), ["manifest.json", "x/b.js"]);
        assert!(read(b"not a zip").is_err());
        // Small when zipped, far too large when unpacked.
        let zeros = vec![0; 21 << 20];
        let bomb = zipped(&[("manifest.json", b"{}"), ("b", &zeros)]);
        assert!(bomb.len() < 100_000 && read(&bomb).unwrap_err().contains("too large"));
    }
}
