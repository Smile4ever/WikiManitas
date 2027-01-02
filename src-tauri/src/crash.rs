//! Keeps internal errors of the app (a panic in Rust) in a file, because a released app has no console to show them on.
//! Nothing is sent: the user reads the last one in Settings, and decides whether it goes along with a report.
use crate::Res;
use std::cell::Cell;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const NAME: &str = "crash.log";
const OLDER: &str = "crash.old.log";
/// Then the file becomes the older one, and the one before that disappears.
const MOST: u64 = 1 << 20;
const BETWEEN: &str = "\n---\n";

static FOLDER: OnceLock<PathBuf> = OnceLock::new();
thread_local!(static EXPECTED: Cell<bool> = const { Cell::new(false) });

/// Where the file goes. The first call counts.
pub fn folder(path: &Path) {
    let _ = FOLDER.set(path.into());
}

/// From now on, every panic is also written down.
pub fn watch() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        before(p);
        if EXPECTED.get() {
            return;
        }
        let Some(folder) = FOLDER.get() else {
            return;
        };
        let said = p.payload();
        let message = said
            .downcast_ref::<&str>()
            .copied()
            .or(said.downcast_ref::<String>().map(String::as_str))
            .unwrap_or("unknown");
        let place = p.location().map(ToString::to_string).unwrap_or_default();
        let trace = std::backtrace::Backtrace::force_capture().to_string();
        let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME"));
        let text = entry(message, &place, &trace, home.ok().as_deref());
        let _ = write(folder, &text);
    }));
}

/// For a library that panics at files it cannot read: that is no error of the app.
pub fn expected<T>(f: impl FnOnce() -> T + std::panic::UnwindSafe) -> std::thread::Result<T> {
    EXPECTED.set(true);
    let r = std::panic::catch_unwind(f);
    EXPECTED.set(false);
    r
}

fn entry(message: &str, place: &str, trace: &str, home: Option<&str>) -> String {
    // On one line, so that nothing in it looks like the start of another entry.
    let message = message.split_whitespace().collect::<Vec<_>>().join(" ");
    let message: String = message.chars().take(500).collect();
    let mut t = format!(
        "Internal error in {place}: {message}\n{}, version {}, {}\n",
        jiff::ZonedDateTime::now().strftime("%Y-%m-%d %H:%M:%S"),
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
    );
    // Only our own functions: the rest is the same every time.
    let own = trace
        .lines()
        .filter(|l| l.contains("wikimanitas_lib::") && !l.contains("::crash::"));
    for l in own.take(8) {
        let name = l.split_once(": ").map_or(l, |x| x.1).trim();
        let _ = writeln!(t, "  {}", name.chars().take(100).collect::<String>());
    }
    // A path can have the name of the user in it.
    match home.filter(|h| h.len() > 3) {
        Some(h) => t.replace(h, "~"),
        None => t,
    }
}

fn write(folder: &Path, text: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let file = folder.join(NAME);
    if std::fs::metadata(&file).is_ok_and(|m| m.len() > MOST) {
        std::fs::rename(&file, folder.join(OLDER))?;
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)?;
    std::io::Write::write_all(&mut f, format!("{BETWEEN}{text}").as_bytes())
}

fn last(folder: &Path) -> Option<String> {
    let all = std::fs::read(folder.join(NAME)).ok()?;
    let all = String::from_utf8_lossy(&all);
    let t = all.rsplit(BETWEEN).next()?.trim();
    (!t.is_empty()).then(|| t.to_string())
}

fn forget(folder: &Path) -> std::io::Result<()> {
    for name in [NAME, OLDER] {
        match std::fs::remove_file(folder.join(name)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

/// The last internal error, if there is one.
#[tauri::command]
pub(crate) fn crash_last() -> Option<String> {
    last(FOLDER.get()?)
}

#[tauri::command]
pub(crate) fn crash_forget() -> Res<()> {
    FOLDER
        .get()
        .map_or(Ok(()), |f| forget(f))
        .map_err(|e| e.to_string().into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_is_short_and_has_no_path_of_the_user() {
        let trace = "   0: std::panicking::begin\n   1: wikimanitas_lib::crash::watch\n   2: wikimanitas_lib::scan::sentences\n             at /home/jan/scan.rs:3";
        let long = format!("not a boundary\n---\n{}", "x".repeat(900));
        let t = entry(&long, "/home/jan/src/scan.rs:3:1", trace, Some("/home/jan"));
        assert!(
            t.starts_with("Internal error in ~/src/scan.rs:3:1: not a boundary --- xxx"),
            "{t}"
        );
        assert!(t.ends_with("  wikimanitas_lib::scan::sentences\n"), "{t}");
        assert!(!t.contains("jan") && !t.contains(BETWEEN) && t.len() < 800);
    }
    #[test]
    fn keeps_the_last_one_and_does_not_grow_forever() {
        let f = crate::program::temporary().unwrap();
        assert_eq!(last(&f), None);
        write(&f, "one\n").unwrap();
        write(&f, "two\nmore\n").unwrap();
        assert_eq!(last(&f).as_deref(), Some("two\nmore"));
        std::fs::write(f.join(NAME), vec![b'x'; MOST as usize + 1]).unwrap();
        write(&f, "three\n").unwrap();
        assert_eq!(last(&f).as_deref(), Some("three"));
        assert!(std::fs::metadata(f.join(NAME)).unwrap().len() < 100);
        assert!(f.join(OLDER).is_file());
        forget(&f).unwrap();
        forget(&f).unwrap();
        assert_eq!(std::fs::read_dir(&f).unwrap().count(), 0);
        std::fs::remove_dir(&f).unwrap();
    }
    #[test]
    fn a_panic_is_written_down_unless_it_is_expected() {
        let f = crate::program::temporary().unwrap();
        folder(&f);
        watch();
        assert!(expected(|| panic!("a bad file")).is_err());
        assert_eq!(last(&f), None);
        assert!(std::panic::catch_unwind(|| panic!("this one counts")).is_err());
        let t = last(&f).unwrap();
        assert!(
            t.contains("crash.rs") && t.contains("this one counts"),
            "{t}"
        );
        let _ = std::panic::take_hook();
        std::fs::remove_dir_all(&f).unwrap();
    }
}
