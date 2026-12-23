//! Searches a database dump (pages-articles, .xml or .xml.bz2) without unpacking it.
use crate::scan::{self, Find};
use quick_xml::events::Event;
use serde::Deserialize;
use std::io::{BufRead, BufReader, Read};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::SeqCst};
use std::sync::{mpsc, Arc, Mutex};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Question {
    pub path: String,
    pub contains: String,
    pub not: String,
    pub title: String,
    pub regex: bool,
    pub casesensitive: bool,
    pub redirects: bool,
    pub spaces: Vec<i64>,
    pub max: usize,
}

#[derive(Default)]
struct Page {
    nr: usize,
    id: i64,
    space: i64,
    title: String,
    text: String,
}
pub struct Hit {
    pub nr: usize,
    pub id: i64,
    pub title: String,
    pub sentences: Vec<Find>,
}

struct Counter<R>(R, Arc<AtomicU64>);
impl<R: Read> Read for Counter<R> {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        let n = self.0.read(b)?;
        self.1.fetch_add(n as u64, SeqCst);
        Ok(n)
    }
}

fn pattern(p: &str, v: &Question) -> Result<Option<fancy_regex::Regex>, String> {
    if p.is_empty() {
        return Ok(None);
    }
    let source = if v.regex { p.to_string() } else { fancy_regex::escape(p).into_owned() };
    fancy_regex::RegexBuilder::new(&format!("{}{source}", if v.casesensitive { "" } else { "(?i)" })).backtrack_limit(200_000).build()
        .map(Some).map_err(|e| format!("Invalid pattern '{p}': {e}"))
}

/// With `words` this looks for outdated sentences instead of pages.
/// `progress` gets bytes read, total bytes, pages and hits, and returns false to stop.
pub fn search_dump(v: &Question, words: Option<&[String]>, year: i32, progress: impl Fn(u64, u64, usize, usize) -> bool) -> Result<(Vec<Hit>, usize, bool), String> {
    let (contains, not, title) = (pattern(&v.contains, v)?, pattern(&v.not, v)?, pattern(&v.title, v)?);
    if words.is_none() && contains.is_none() && not.is_none() && title.is_none() {
        return Err("Enter at least one search condition.".into());
    }
    let f = std::fs::File::open(v.path.trim()).map_err(|e| format!("The dump cannot be opened: {e}"))?;
    let total = f.metadata().map_or(0, |m| m.len());
    let done = Arc::new(AtomicU64::new(0));
    let raw = Counter(f, done.clone());
    let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
    let source: Box<dyn BufRead> = if v.path.trim().to_lowercase().ends_with(".bz2") {
        Box::new(BufReader::with_capacity(1 << 20, crate::bz2::Unpacker::new(raw, cores)))
    } else {
        Box::new(BufReader::with_capacity(1 << 20, raw))
    };
    let mut xml = quick_xml::Reader::from_reader(source);
    let max = v.max.max(1);
    let found = AtomicUsize::new(0);
    let hits = Mutex::new(vec![]);
    let (send, receive) = mpsc::sync_channel::<Vec<Page>>(16);
    let receive = Mutex::new(receive);
    let mut pages = 0;
    let mut stopped = false;
    let workers = cores.saturating_sub(1).clamp(1, 8);

    let reading = std::thread::scope(|sc| {
        for _ in 0..workers {
            sc.spawn(|| loop {
                let Ok(batch) = receive.lock().unwrap().recv() else { break };
                for p in batch {
                    if found.load(SeqCst) >= max || (!v.redirects && scan::is_redirect(&p.text)) {
                        continue;
                    }
                    let past = |r: &Option<fancy_regex::Regex>, t: &str, empty: bool| r.as_ref().map_or(empty, |r| r.is_match(t).unwrap_or(false));
                    if !past(&title, &p.title, true) || !past(&contains, &p.text, true) || past(&not, &p.text, false) {
                        continue;
                    }
                    let sentences = words.map_or(vec![], |w| scan::find(&p.text, w, year));
                    if words.is_some() && sentences.is_empty() {
                        continue;
                    }
                    found.fetch_add(1, SeqCst);
                    hits.lock().unwrap().push(Hit { nr: p.nr, id: p.id, title: p.title, sentences });
                }
            });
        }
        let mut read = || -> Result<(), String> {
            let (mut buf, mut p, mut field, mut in_rev, mut batch) = (vec![], Page::default(), 0u8, false, vec![]);
            loop {
                match xml.read_event_into(&mut buf).map_err(|e| format!("The dump is damaged or incomplete: {e}"))? {
                    Event::Start(e) => {
                        field = match e.local_name().as_ref() {
                            b"page" => { p = Page::default(); in_rev = false; 0 }
                            b"revision" => { in_rev = true; 0 }
                            b"title" => 1,
                            b"ns" if !in_rev => 2,
                            b"id" if !in_rev => 3,
                            b"text" => 4,
                            _ => 0,
                        }
                    }
                    Event::Text(e) if field > 0 => {
                        let t = e.unescape().map_err(|e| format!("The dump is damaged: {e}"))?;
                        match field {
                            1 => p.title.push_str(&t),
                            2 => p.space = t.trim().parse().unwrap_or(-1),
                            3 => p.id = t.trim().parse().unwrap_or(0),
                            _ => p.text.push_str(&t),
                        }
                    }
                    Event::End(e) => {
                        field = 0;
                        if e.local_name().as_ref() == b"page" {
                            pages += 1;
                            if v.spaces.is_empty() || v.spaces.contains(&p.space) {
                                p.nr = pages;
                                batch.push(std::mem::take(&mut p));
                            }
                            if batch.len() >= 100 && send.send(std::mem::take(&mut batch)).is_err() {
                                return Err("Searching stopped unexpectedly".into());
                            }
                            if pages % 500 == 0 {
                                let n = found.load(SeqCst);
                                if n >= max {
                                    return Ok(());
                                }
                                if !progress(done.load(SeqCst), total, pages, n) {
                                    stopped = true;
                                    return Ok(());
                                }
                            }
                        }
                    }
                    Event::Eof => {
                        if !batch.is_empty() {
                            let _ = send.send(batch);
                        }
                        return Ok(());
                    }
                    _ => {}
                }
                buf.clear();
            }
        };
        let r = read();
        drop(send);
        r
    });
    reading?;
    if pages == 0 && !stopped {
        return Err("No pages found. Use a 'pages-articles' file (.xml or .xml.bz2).".into());
    }
    let mut t = hits.into_inner().unwrap();
    t.sort_by_key(|x| x.nr);
    t.truncate(max);
    Ok((t, pages, stopped))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    #[test]
    fn reads_xml_and_bz2_with_several_streams() {
        let p = |t: &str, ns: i32, id: i32, x: &str| format!("<page><title>{t}</title><ns>{ns}</ns><id>{id}</id><revision><id>9{id}</id><contributor><username>u</username><id>5</id></contributor><text bytes=\"1\" xml:space=\"preserve\">{x}</text></revision></page>\n");
        let one = format!("<mediawiki><siteinfo><sitename>W</sitename></siteinfo>{}", p("Q&amp;A", 0, 1, "Het telt momenteel &lt;b&gt;40&lt;/b&gt; hele mooie winkels."));
        let two = format!("{}{}{}</mediawiki>", p("Overleg:X", 1, 2, "momenteel"), p("Om", 0, 3, "#REDIRECT [[momenteel]]"), p("Leeg", 0, 4, "nothing"));
        let map = std::env::temp_dir().join(format!("tc-dump-{}", std::process::id()));
        std::fs::create_dir_all(&map).unwrap();
        let (x, b) = (map.join("a.xml"), map.join("a.xml.bz2"));
        std::fs::write(&x, format!("{one}{two}")).unwrap();
        let mut f = std::fs::File::create(&b).unwrap();
        for part in [&one, &two] {
            let mut e = bzip2::write::BzEncoder::new(vec![], bzip2::Compression::best());
            e.write_all(part.as_bytes()).unwrap();
            f.write_all(&e.finish().unwrap()).unwrap();
        }
        drop(f);
        for path in [x, b] {
            let v = Question { path: path.display().to_string(), contains: "MOMENTEEL".into(), spaces: vec![0], max: 10, ..Default::default() };
            let (t, n, _) = search_dump(&v, None, 2026, |_, _, _, _| true).unwrap();
            assert_eq!((t.len(), n, t[0].title.as_str(), t[0].id), (1, 4, "Q&A", 1));
            let v2 = Question { contains: String::new(), ..v };
            let (t, _, _) = search_dump(&v2, Some(&["momenteel".to_string()]), 2026, |_, _, _, _| true).unwrap();
            assert_eq!(t[0].sentences[0].sentence, "Het telt momenteel <b>40</b> hele mooie winkels.");
            assert!(search_dump(&v2, None, 2026, |_, _, _, _| true).is_err());
        }
        std::fs::remove_dir_all(map).unwrap();
    }
}
