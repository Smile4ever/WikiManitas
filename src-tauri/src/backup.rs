//! A copy of the database every day, and putting one back. Tasks, drafts and the log are only in that one file.
use crate::error::{Error, Kind};
use crate::{carried::Carried, db::Db, state::AppState, Res};
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};

const NAME: &str = "wikimanitas-";
const DAYS: usize = 7;
/// Above this size only the last two copies are kept.
const LARGE: u64 = 300_000_000;

/// What went wrong with the database at the start. With `fatal` the app cannot go on.
#[derive(Clone, Serialize)]
pub struct Trouble {
    text: String,
    fatal: bool,
}
pub struct Place {
    pub folder: PathBuf,
    pub trouble: Mutex<Option<Trouble>>,
}
impl Place {
    fn db(&self) -> PathBuf {
        self.folder.join("wikimanitas.db")
    }
    fn copies(&self) -> PathBuf {
        self.folder.join("backups")
    }
}
#[derive(Serialize)]
pub struct Copy {
    name: String,
    time: String,
    size: u64,
}

fn f(e: impl std::fmt::Display) -> Error {
    e.to_string().into()
}

/// The copies, newest first.
fn list(folder: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension().is_some_and(|x| x == "db")
                && p.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with(NAME))
        })
        .collect();
    v.sort_by_key(|p| std::cmp::Reverse((p.metadata().and_then(|m| m.modified()).ok(), p.clone())));
    v
}
/// Writes a copy that is complete by itself. A half copy never gets the final name.
fn write(from: &Path, to: &Path) -> Res<()> {
    write_with(from, to, |_| Ok(()))
}
/// For another place: of the settings only the preferences that `carried.rs` names, and those of the window.
fn export(from: &Path, to: &Path, window: BTreeMap<String, String>) -> Res<()> {
    write_with(from, to, |copy| {
        let mut own = Carried::read(copy)?;
        own.window = crate::carried::of_window(window);
        own.only(copy)?;
        // What was taken out must not stay behind in an unused part of the file.
        copy.0.execute_batch("VACUUM").map_err(f)
    })
}
/// `change` gets the copy before it has its final name.
fn write_with(from: &Path, to: &Path, change: impl FnOnce(&Db) -> Res<()>) -> Res<()> {
    let part = to.with_extension("part");
    let _ = std::fs::remove_file(&part);
    let c = Connection::open_with_flags(from, OpenFlags::SQLITE_OPEN_READ_WRITE).map_err(f)?;
    c.busy_timeout(std::time::Duration::from_secs(10))
        .map_err(f)?;
    c.execute("VACUUM INTO ?1", [part.to_string_lossy()])
        .map_err(f)?;
    drop(c);
    let changed = Connection::open(&part)
        .map_err(f)
        .and_then(|c| change(&Db(c)));
    if let Err(e) = changed {
        // It can still have everything in it.
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    check(&part)?;
    std::fs::rename(&part, to).map_err(f)
}
fn no_backup() -> Error {
    let text = "This is not a backup of WikiManitas, or it is damaged.";
    Error::new(Kind::Damaged, text)
}
/// Is this a whole database of WikiManitas?
fn check(path: &Path) -> Res<()> {
    let c = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(f)?;
    let no = |_| no_backup();
    let good: String = c
        .query_row("PRAGMA quick_check(1)", [], |r| r.get(0))
        .map_err(no)?;
    let tables: i64 = c.query_row("SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('task','page','setting','item')", [], |r| r.get(0)).map_err(no)?;
    // The app has no triggers or views of its own; in a file of somebody else they could change what is stored later.
    let foreign: i64 = c
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type IN ('trigger','view')",
            [],
            |r| r.get(0),
        )
        .map_err(no)?;
    if good != "ok" || tables != 4 || foreign > 0 {
        return Err(no_backup());
    }
    Ok(())
}
fn daily(p: &Place, today: &str) -> Res<bool> {
    let (folder, db) = (p.copies(), p.db());
    let to = folder.join(format!("{NAME}{today}.db"));
    if to.exists() {
        return Ok(false);
    }
    std::fs::create_dir_all(&folder).map_err(f)?;
    write(&db, &to)?;
    // Only after a copy that worked, so that a damaged database never pushes out the good copies.
    let keep = if to.metadata().map_err(f)?.len() > LARGE {
        2
    } else {
        DAYS
    };
    for old in list(&folder).into_iter().filter(|p| dated(p)).skip(keep) {
        let _ = std::fs::remove_file(old);
    }
    Ok(true)
}
/// The copy of a day, and not one from before putting a backup back.
fn dated(p: &Path) -> bool {
    p.file_stem()
        .and_then(|n| crate::days::read(n.to_str()?.strip_prefix(NAME)?))
        .is_some()
}
/// Also for a window that stays open for days.
pub fn watch(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(20));
        loop {
            let p = app.state::<Place>();
            if let Err(e) = daily(&p, &crate::days::today().to_string()) {
                let mut t = p.trouble.lock().unwrap_or_else(|e| e.into_inner());
                // Told once, not every hour.
                if t.is_none() {
                    let new = Trouble {
                        text: format!("The daily backup failed: {e}"),
                        fatal: false,
                    };
                    let _ = app.emit("trouble", &new);
                    *t = Some(new);
                }
            }
            std::thread::sleep(std::time::Duration::from_secs(3600));
        }
    });
}
fn swap(new: &Path, db: &Path) -> Res<()> {
    let next = db.with_extension("next");
    std::fs::copy(new, &next).map_err(f)?;
    for x in ["db-wal", "db-shm"] {
        let _ = std::fs::remove_file(db.with_extension(x));
    }
    // On Windows a virus scanner or the search index can hold on to the file for a moment.
    let mut tries = 0;
    loop {
        match std::fs::rename(&next, db) {
            Err(_) if tries < 30 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            Err(_) => {
                let _ = std::fs::remove_file(&next);
                return Err("Another program is using the database, for example a second window of WikiManitas. Close it and try again.".into());
            }
            Ok(()) => return Ok(()),
        }
    }
}
/// The other two sentences are not ours, but of SQLite.
fn damaged(e: &Error) -> bool {
    let said = e.to_string();
    e.is(Kind::Damaged)
        || ["not a database", "malformed"]
            .iter()
            .any(|x| said.contains(x))
}

/// Opens the database. A damaged one is put aside and replaced by the newest good copy.
pub fn open(folder: &Path) -> (Db, Place) {
    let place = |t: Option<Trouble>| Place {
        folder: folder.into(),
        trouble: Mutex::new(t),
    };
    let empty = || Db::open(Path::new(":memory:")).expect("SQLite does not work");
    let p = place(None);
    let db = p.db();
    let first = match Db::open(&db) {
        Ok(d) => return (d, p),
        Err(e) => e,
    };
    if !damaged(&first) {
        return (
            empty(),
            place(Some(Trouble {
                text: first.to_string(),
                fatal: true,
            })),
        );
    }
    let aside = folder.join(format!(
        "damaged-{}.db",
        jiff::ZonedDateTime::now().strftime("%Y-%m-%d-%H%M%S")
    ));
    if let Err(e) = std::fs::rename(&db, &aside) {
        return (
            empty(),
            place(Some(Trouble {
                text: format!("{first}: {e}"),
                fatal: true,
            })),
        );
    }
    for x in ["db-wal", "db-shm"] {
        let _ = std::fs::rename(db.with_extension(x), aside.with_extension(x));
    }
    let good = list(&p.copies()).into_iter().find(|c| check(c).is_ok());
    let back = good.as_ref().filter(|c| swap(c, &db).is_ok());
    let text = match back {
        Some(c) => format!("The file with your tasks and drafts was damaged. WikiManitas put back the backup of {}. The damaged file is kept: {}", when(c), aside.display()),
        None => format!("The file with your tasks and drafts was damaged, and there is no backup. WikiManitas starts empty. The damaged file is kept: {}", aside.display()),
    };
    match Db::open(&db) {
        Ok(d) => (d, place(Some(Trouble { text, fatal: false }))),
        Err(e) => (
            empty(),
            place(Some(Trouble {
                text: e.to_string(),
                fatal: true,
            })),
        ),
    }
}
fn when(p: &Path) -> String {
    p.metadata()
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| jiff::ZonedDateTime::try_from(t).ok())
        .map(|t| t.strftime("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_default()
}

#[tauri::command]
pub fn trouble(p: State<Place>) -> Option<Trouble> {
    p.trouble.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
#[tauri::command]
pub fn backups(p: State<Place>) -> Vec<Copy> {
    list(&p.copies())
        .iter()
        .map(|c| Copy {
            name: c.file_name().unwrap_or_default().to_string_lossy().into(),
            time: when(c),
            size: c.metadata().map_or(0, |m| m.len()),
        })
        .collect()
}
/// A copy at a place you choose, for example on another disk. `window` has the preferences that the window keeps itself.
#[tauri::command]
pub async fn backup_save(app: AppHandle, window: BTreeMap<String, String>) -> Res<String> {
    use tauri_plugin_dialog::DialogExt;
    let (send, receive) = tokio::sync::oneshot::channel();
    let name = format!(
        "{NAME}{}.db",
        jiff::ZonedDateTime::now().strftime("%Y-%m-%d-%H%M")
    );
    app.dialog()
        .file()
        .add_filter("WikiManitas", &["db"])
        .set_file_name(name)
        .save_file(move |p| {
            let _ = send.send(p);
        });
    let Some(to) = receive
        .await
        .ok()
        .flatten()
        .and_then(|p| p.into_path().ok())
    else {
        return Ok(String::new());
    };
    let from = app.state::<Place>().db();
    if to == from {
        return Err("Choose another place: this is the file that the app works with.".into());
    }
    let shown = to.display().to_string();
    tokio::task::spawn_blocking(move || export(&from, &to, window))
        .await
        .map_err(f)??;
    Ok(format!("Backup saved: {shown}"))
}
/// A file you chose, and the preferences in it.
#[derive(Serialize)]
pub struct Chosen {
    path: String,
    preferences: Vec<&'static str>,
    window: BTreeMap<String, String>,
}
/// The preferences in a file, of which nothing is changed.
fn preferences(file: &Path) -> Res<Carried> {
    let c = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(f)?;
    Carried::read(&Db(c))
}
#[tauri::command]
pub async fn backup_choose(app: AppHandle) -> Res<Option<Chosen>> {
    use tauri_plugin_dialog::DialogExt;
    let (send, receive) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .add_filter("WikiManitas", &["db"])
        .pick_file(move |p| {
            let _ = send.send(p);
        });
    let Some(p) = receive
        .await
        .ok()
        .flatten()
        .and_then(|p| p.into_path().ok())
    else {
        return Ok(None);
    };
    check(&p)?;
    let own = preferences(&p)?;
    Ok(Some(Chosen {
        path: p.display().to_string(),
        preferences: own.parts(),
        window: own.window,
    }))
}
/// Puts a copy back. First the present state is kept as a copy, so that this can be undone too.
/// From a file of your own choice (`file`) only the preferences in `carried.rs` are taken over, if you want that
/// (`preferences`), and nothing in it may start a program: it can come from somebody else, and the other settings say
/// where passwords are sent.
#[tauri::command]
pub async fn backup_restore(
    app: AppHandle,
    name: String,
    file: bool,
    preferences: bool,
) -> Res<String> {
    // Another window would go on with drafts from before.
    if crate::window::several() {
        return Err("WikiManitas is open more than once. Close the other windows first.".into());
    }
    let s = app.state::<AppState>();
    let _busy = s.start()?;
    let _saving = s.saving.lock().await;
    let p = app.state::<Place>();
    let from = if file {
        PathBuf::from(&name)
    } else {
        p.copies()
            .join(Path::new(&name).file_name().ok_or("Unknown file")?)
    };
    let aside = {
        let mut db = s.db();
        let before = crate::update::before(&db);
        let way = match (file, preferences) {
            (false, _) => Way::Whole,
            (true, false) => Way::Work,
            (true, true) => Way::WorkAndPreferences,
        };
        let aside = restore(&p, &mut db, &from, way)?;
        crate::update::put_back(&db, before);
        let _ = crate::wording::load(&db);
        aside
    };
    s.session.lock().await.clear();
    if let Some(a) = aside {
        return Ok(format!(
            "The backup of {} is back. The damaged file is kept: {}",
            when(&from),
            a.display()
        ));
    }
    if file && preferences {
        return Ok(format!(
            "The backup of {} is back, with the preferences. What you had before is in the list of backups.",
            when(&from)
        ));
    }
    Ok(format!(
        "The backup of {} is back. What you had before is in the list of backups.",
        when(&from)
    ))
}
/// What to take from a backup.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// Everything: a copy that the app made here itself.
    Whole,
    /// Tasks, drafts and the log, and the settings stay.
    Work,
    WorkAndPreferences,
}
/// If the present database is damaged, no copy can be made of it: then the file itself is kept, and this gives its place.
fn restore(p: &Place, db: &mut Db, from: &Path, way: Way) -> Res<Option<PathBuf>> {
    check(from)?;
    let own = match way {
        Way::WorkAndPreferences => Some(preferences(from)?),
        _ => None,
    };
    std::fs::create_dir_all(p.copies()).map_err(f)?;
    // Converted and cleaned next to the database, so that a mistake never touches the present one.
    let ready = p.folder.join("restore.db");
    let clear = || {
        for x in ["db", "db-wal", "db-shm"] {
            let _ = std::fs::remove_file(ready.with_extension(x));
        }
    };
    clear();
    std::fs::copy(from, &ready).map_err(f)?;
    let made = (|| {
        let new = Db::open(&ready)?;
        if way != Way::Whole {
            new.0.execute("DELETE FROM setting", []).map_err(f)?;
            let settings = (|| {
                new.0
                    .execute("ATTACH ?1 AS here", [p.db().to_string_lossy()])
                    .map_err(f)?;
                new.0
                    .execute("INSERT INTO setting SELECT * FROM here.setting", [])
                    .map_err(f)
            })();
            let _ = new.0.execute_batch("DETACH here");
            // Of a damaged database the settings cannot be read; then they start again, and never come from the file.
            if let Err(e) = settings {
                if check(&p.db()).is_ok() {
                    return Err(e);
                }
            }
            new.0.execute_batch("UPDATE task SET config=json_set(config,'$.program','','$.module_on',json('false')) WHERE json_valid(config); UPDATE extension SET enabled=0; UPDATE schedule SET enabled=0,next=NULL;").map_err(f)?;
            if let Some(own) = &own {
                own.put(&new)?;
            }
        }
        new.0
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode=DELETE;")
            .map_err(f)
    })();
    if let Err(e) = made {
        clear();
        return Err(e);
    }
    let time = jiff::ZonedDateTime::now().strftime("%Y-%m-%d-%H%M%S");
    let mut aside = None;
    if let Err(e) = write(&p.db(), &p.copies().join(format!("{NAME}{time}.db"))) {
        let to = p.folder.join(format!("damaged-{time}.db"));
        if !damaged(&e) && check(&p.db()).is_ok() {
            clear();
            return Err(e);
        }
        if let Err(e) = std::fs::copy(p.db(), &to) {
            clear();
            return Err(f(e));
        }
        let _ = std::fs::copy(p.db().with_extension("db-wal"), to.with_extension("db-wal"));
        aside = Some(to);
    }
    for old in list(&p.copies()).into_iter().filter(|c| !dated(c)).skip(3) {
        let _ = std::fs::remove_file(old);
    }
    // Windows only replaces a file that nobody has open.
    *db = Db::open(Path::new(":memory:"))?;
    let done = swap(&ready, &p.db());
    clear();
    *db = Db::open(&p.db())?;
    done.map(|_| aside)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn place(n: &str) -> Place {
        let d = std::env::temp_dir().join(format!("wm-backup-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Place {
            folder: d,
            trouble: Mutex::new(None),
        }
    }
    #[test]
    fn only_a_damaged_file_is_replaced() {
        for said in ["file is not a database", "database disk image is malformed"] {
            assert!(damaged(&crate::db::db_error(said)), "{said}");
        }
        assert!(damaged(&no_backup()));
        assert!(!damaged(&"Database: database is locked".into()));
    }
    fn names(d: &Db) -> Vec<String> {
        let mut q = d.0.prepare("SELECT name FROM task ORDER BY id").unwrap();
        let r = q
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(|x| x.unwrap())
            .collect();
        r
    }
    fn add(d: &Db, n: &str) {
        d.0.execute("INSERT INTO task(name,config) VALUES(?1,'{\"program\":\"kwaad.exe\",\"module_on\":true}')", [n]).unwrap();
    }
    fn extension_on(d: &Db) -> bool {
        d.0.query_row("SELECT enabled FROM extension", [], |r| r.get(0))
            .unwrap()
    }
    #[test]
    fn keeps_a_week_and_puts_back() {
        let p = place("a");
        let (mut d, _) = open(&p.folder);
        add(&d, "een");
        crate::extensions::store::install(&d, "a@b", b"zip").unwrap();
        for n in 1..=9 {
            assert!(daily(&p, &format!("2026-12-0{n}")).unwrap());
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        assert!(!daily(&p, "2026-12-09").unwrap());
        assert_eq!(list(&p.copies()).len(), DAYS);
        add(&d, "twee");
        d.set_value("x", "hier").unwrap();
        // One of its own copies: everything as it was.
        restore(
            &p,
            &mut d,
            &p.copies().join("wikimanitas-2026-12-09.db"),
            Way::Whole,
        )
        .unwrap();
        assert_eq!(
            (names(&d), d.value("x").unwrap()),
            (vec!["een".to_string()], None)
        );
        assert!(extension_on(&d));
        // What was there before is a copy as well, that the daily cleaning leaves alone. As a file, its settings stay out.
        let before = list(&p.copies()).into_iter().find(|c| !dated(c)).unwrap();
        d.set_value("x", "nu").unwrap();
        restore(&p, &mut d, &before, Way::Work).unwrap();
        assert!(!extension_on(&d));
        assert_eq!(
            (names(&d), d.value("x").unwrap().unwrap()),
            (vec!["een".to_string(), "twee".into()], "nu".to_string())
        );
        assert_eq!(
            d.0.query_row("SELECT group_concat(config) FROM task", [], |r| r
                .get::<_, String>(0))
                .unwrap()
                .matches(r#"{"program":"","module_on":false}"#)
                .count(),
            2
        );
        std::fs::write(p.folder.join("x.db"), "geen database").unwrap();
        assert!(
            restore(&p, &mut d, &p.folder.join("x.db"), Way::Work).is_err() && names(&d).len() == 2
        );
        // A file that would change what is stored later is refused.
        let bad = p.folder.join("bad.db");
        std::fs::copy(p.copies().join("wikimanitas-2026-12-09.db"), &bad).unwrap();
        Connection::open(&bad)
            .unwrap()
            .execute_batch("CREATE TRIGGER x AFTER INSERT ON setting BEGIN DELETE FROM task; END")
            .unwrap();
        assert!(restore(&p, &mut d, &bad, Way::Work).is_err() && names(&d).len() == 2);
        // The present file is damaged halfway: putting back still works, and the damaged file stays.
        d.0.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
            .unwrap();
        let mut raw = std::fs::read(p.db()).unwrap();
        for b in raw[4096..].iter_mut() {
            *b = 0x55;
        }
        d = Db::open(Path::new(":memory:")).unwrap();
        std::fs::write(p.db(), raw).unwrap();
        let aside = restore(
            &p,
            &mut d,
            &p.copies().join("wikimanitas-2026-12-09.db"),
            Way::Work,
        )
        .unwrap();
        assert!(aside.is_some_and(|a| a.exists()) && names(&d) == ["een"]);
        drop(d);
        std::fs::remove_dir_all(&p.folder).unwrap();
    }
    #[test]
    fn preferences_go_to_another_computer() {
        let (p, q) = (place("c"), place("d"));
        let (d, _) = open(&p.folder);
        add(&d, "een");
        d.set_value("future", "geheim-token").unwrap();
        let mut s = d.settings().unwrap();
        (s.colours, s.testmode, s.user) = (false, false, "geheim@bot".into());
        d.save_settings(&s).unwrap();
        let to = p.folder.join("elsewhere.db");
        let window = [("sound".to_string(), "1".to_string())];
        export(&p.db(), &to, window.clone().into()).unwrap();
        // Also not in a part of the file that is no longer used, and the app itself keeps everything.
        let raw = std::fs::read(&to).unwrap();
        assert!(!raw.windows(6).any(|w| w == b"geheim"));
        assert!(d.value("future").unwrap().is_some());
        assert_eq!(preferences(&to).unwrap().window, window.into());

        let (mut e, _) = open(&q.folder);
        restore(&q, &mut e, &to, Way::Work).unwrap();
        assert!(e.settings().unwrap().colours && names(&e) == ["een"]);
        restore(&q, &mut e, &to, Way::WorkAndPreferences).unwrap();
        let s = e.settings().unwrap();
        assert!(!s.colours && s.testmode && s.user.is_empty() && names(&e) == ["een"]);
        // A daily copy has every setting, and gives no more than the preferences either.
        daily(&p, "2026-12-01").unwrap();
        let whole = p.copies().join("wikimanitas-2026-12-01.db");
        restore(&q, &mut e, &whole, Way::WorkAndPreferences).unwrap();
        let s = e.settings().unwrap();
        assert!(!s.colours && s.testmode && s.user.is_empty());
        assert_eq!(e.value("future").unwrap(), None);
        drop((d, e));
        for p in [p, q] {
            std::fs::remove_dir_all(&p.folder).unwrap();
        }
    }
    #[test]
    fn replaces_a_damaged_database() {
        let p = place("b");
        let (d, q) = open(&p.folder);
        assert!(q.trouble.lock().unwrap().is_none());
        add(&d, "een");
        daily(&p, "2026-12-01").unwrap();
        drop(d);
        std::fs::write(p.db(), "x".repeat(5000)).unwrap();
        let (d, q) = open(&p.folder);
        let t = q.trouble.lock().unwrap().clone().unwrap();
        assert!(
            !t.fatal && t.text.contains("put back the backup") && names(&d) == ["een"],
            "{}",
            t.text
        );
        assert!(std::fs::read_dir(&p.folder)
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("damaged-")));
        // Made by a newer version: nothing is touched.
        d.0.pragma_update(None, "user_version", 99).unwrap();
        drop(d);
        let (d, q) = open(&p.folder);
        assert!(
            q.trouble.lock().unwrap().clone().unwrap().fatal
                && names(&d).is_empty()
                && p.db().exists()
        );
        std::fs::remove_dir_all(&p.folder).unwrap();
    }
}
