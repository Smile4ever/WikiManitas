//! What is installed: the package itself, whether it is switched on, what it stored and its last log.
use crate::db::{db_error as f, Db};
use crate::Res;
use rusqlite::OptionalExtension;
use serde_json::Value;
use sha2::{Digest, Sha256};

/// In a row; then the extension is switched off.
pub const MOST_FAILURES: i64 = 3;
/// Bytes of JSON.
pub const MOST_STORED: usize = 1 << 20;

/// The number of an extension, which is in its address: from its id, so that what a page of it keeps in the webview stays
/// with it and never goes to another one. JavaScript can count this far.
pub fn slot(id: &str) -> i64 {
    let hash = Sha256::digest(id);
    hash[..6].iter().fold(0, |n, b| (n << 8) | i64::from(*b))
}

/// Where an extension for pages can work: previews, a change on the watchlist, the other screens of the app, and fields with text.
/// It always works where it sees a page of the wiki, and in the menu of a field, where it gets what you selected when you choose something of it.
const ALWAYS: [&str; 3] = ["previews", "changes", "fields"];
/// Only if you allow it: there it notices what you click and press.
const SCREENS: &str = "screens";

pub struct Installed {
    pub id: String,
    pub slot: i64,
    pub package: Vec<u8>,
    pub on: bool,
    pub log: String,
    pub places: Vec<String>,
}
pub fn all(db: &Db) -> Res<Vec<Installed>> {
    let mut q =
        db.0.prepare("SELECT id,package,enabled,log,places FROM extension ORDER BY id")
            .map_err(f)?;
    let r = q
        .query_map([], |r| {
            let id: String = r.get(0)?;
            let places: Option<String> = r.get(4)?;
            Ok(Installed {
                slot: slot(&id),
                id,
                package: r.get(1)?,
                on: r.get(2)?,
                log: r.get(3)?,
                places: everywhere(places.as_deref().unwrap_or("[]")),
            })
        })
        .map_err(f)?;
    r.collect::<Result<_, _>>().map_err(f)
}
/// The places, with what you chose. Older versions also kept the other places there.
fn everywhere(chosen: &str) -> Vec<String> {
    let chosen: Vec<String> = serde_json::from_str(chosen).unwrap_or_default();
    let screens = chosen.iter().any(|p| p == SCREENS).then_some(SCREENS);
    ALWAYS
        .into_iter()
        .chain(screens)
        .map(String::from)
        .collect()
}
/// The package of an extension that is switched on, and what it stored.
pub fn fetch(db: &Db, id: &str) -> Res<(Vec<u8>, Value)> {
    let r: Option<(Vec<u8>, String)> =
        db.0.query_row(
            "SELECT package,data FROM extension WHERE id=?1 AND enabled=1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(f)?;
    let (package, data) = r.ok_or("This extension is not switched on.")?;
    Ok((
        package,
        serde_json::from_str(&data).unwrap_or_else(|_| serde_json::json!({})),
    ))
}
/// The numbers of the extensions that are switched on.
pub fn slots(db: &Db) -> Res<Vec<i64>> {
    Ok(ids(db)?.iter().map(|id| slot(id)).collect())
}
fn ids(db: &Db) -> Res<Vec<String>> {
    let mut q =
        db.0.prepare("SELECT id FROM extension WHERE enabled=1")
            .map_err(f)?;
    let r = q.query_map([], |r| r.get(0)).map_err(f)?;
    r.collect::<Result<_, _>>().map_err(f)
}
/// The package of the extension with this number and what it stored, if it is switched on.
pub fn by_slot(db: &Db, number: i64) -> Res<Option<(Vec<u8>, String)>> {
    let id = ids(db)?.into_iter().find(|id| slot(id) == number);
    db.0.query_row(
        "SELECT package,data FROM extension WHERE id=?1 AND enabled=1",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
    .map_err(f)
}
/// Keeps what an extension for pages stores.
pub fn keep(db: &Db, id: &str, data: &Value) -> Res<()> {
    db.0.execute(
        "UPDATE extension SET data=?2 WHERE id=?1 AND enabled=1",
        (id, data.to_string()),
    )
    .map_err(f)?;
    Ok(())
}
/// A newer version keeps what the old one stored.
pub fn install(db: &Db, id: &str, package: &[u8]) -> Res<()> {
    db.0.execute("INSERT INTO extension(id,package) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET package=?2,enabled=1,failures=0,log=''", (id, package))
        .map_err(f)?;
    Ok(())
}
/// Puts a newer version in the place of `old`, and leaves the rest as it was: an extension that is switched off stays off.
/// False when it is gone or was replaced in the meantime.
pub fn renew(db: &Db, id: &str, old: &[u8], package: &[u8]) -> Res<bool> {
    let n =
        db.0.execute(
            "UPDATE extension SET package=?3,failures=0,log='' WHERE id=?1 AND package=?2",
            (id, old, package),
        )
        .map_err(f)?;
    Ok(n > 0)
}
pub fn switch(db: &Db, id: &str, on: bool) -> Res<()> {
    db.0.execute(
        "UPDATE extension SET enabled=?2,failures=0 WHERE id=?1",
        (id, on),
    )
    .map_err(f)?;
    Ok(())
}
/// Keeps whether an extension may also work on the screens of the app.
pub fn place(db: &Db, id: &str, screens: bool) -> Res<()> {
    let known: Vec<&str> = screens.then_some(SCREENS).into_iter().collect();
    db.0.execute(
        "UPDATE extension SET places=?2 WHERE id=?1",
        (id, serde_json::json!(known).to_string()),
    )
    .map_err(f)?;
    Ok(())
}
pub fn remove(db: &Db, id: &str) -> Res<()> {
    db.0.execute("DELETE FROM extension WHERE id=?1", [id])
        .map_err(f)?;
    Ok(())
}
/// Keeps what a run left behind. Gives true when the extension was switched off because it keeps failing.
pub fn ran(db: &Db, id: &str, good: bool, log: &str, data: Option<&Value>) -> Res<bool> {
    db.0.execute("UPDATE extension SET failures=CASE WHEN ?2 THEN 0 ELSE failures+1 END, log=CASE WHEN ?3='' THEN log ELSE ?3 END, data=COALESCE(?4,data) WHERE id=?1", (id, good, log, data.map(Value::to_string)))
        .map_err(f)?;
    let off =
        db.0.execute(
            "UPDATE extension SET enabled=0 WHERE id=?1 AND enabled=1 AND failures>=?2",
            (id, MOST_FAILURES),
        )
        .map_err(f)?;
    Ok(off > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn three_failures_switch_it_off() {
        let db = Db::open(std::path::Path::new(":memory:")).unwrap();
        install(&db, "a@b", b"zip").unwrap();
        assert!(!ran(&db, "a@b", true, "log", Some(&json!({"n": 1}))).unwrap());
        assert_eq!(fetch(&db, "a@b").unwrap().1, json!({"n": 1}));
        let bad = || ran(&db, "a@b", false, "", None).unwrap();
        assert!(!bad() && !bad());
        ran(&db, "a@b", true, "", None).unwrap();
        assert!(!bad() && !bad() && bad());
        assert!(fetch(&db, "a@b").is_err() && !all(&db).unwrap()[0].on);
        let slot = all(&db).unwrap()[0].slot;
        assert_eq!(by_slot(&db, slot).unwrap(), None);
        assert!(slots(&db).unwrap().is_empty());
        keep(&db, "a@b", &json!({"n": 2})).unwrap();
        // The new version starts again, and still has what was stored.
        install(&db, "a@b", b"new").unwrap();
        assert_eq!(
            fetch(&db, "a@b").unwrap(),
            (b"new".to_vec(), json!({"n": 1}))
        );
        assert_eq!(by_slot(&db, slot).unwrap().unwrap().0, b"new".to_vec());
        assert_eq!(slots(&db).unwrap(), [slot]);
        remove(&db, "a@b").unwrap();
        assert!(all(&db).unwrap().is_empty());
    }
    #[test]
    fn renewing_changes_nothing_else() {
        let db = Db::open(std::path::Path::new(":memory:")).unwrap();
        install(&db, "a@b", b"old").unwrap();
        keep(&db, "a@b", &json!({"n": 1})).unwrap();
        place(&db, "a@b", true).unwrap();
        switch(&db, "a@b", false).unwrap();
        assert!(renew(&db, "a@b", b"old", b"new").unwrap());
        let x = all(&db).unwrap().remove(0);
        assert_eq!((x.package.as_slice(), x.on), (&b"new"[..], false));
        assert!(x.places.contains(&"screens".to_string()));
        switch(&db, "a@b", true).unwrap();
        assert_eq!(fetch(&db, "a@b").unwrap().1, json!({"n": 1}));
        // Another file was installed meanwhile, or it was removed.
        assert!(!renew(&db, "a@b", b"old", b"other").unwrap());
        assert!(!renew(&db, "c@d", b"old", b"new").unwrap());
        assert_eq!(all(&db).unwrap()[0].package, b"new");
    }
    #[test]
    fn it_works_where_you_chose() {
        let db = Db::open(std::path::Path::new(":memory:")).unwrap();
        install(&db, "a@b", b"zip").unwrap();
        let places = || all(&db).unwrap().remove(0).places;
        assert_eq!(places(), ALWAYS);
        place(&db, "a@b", true).unwrap();
        // A newer version stays where the old one was.
        install(&db, "a@b", b"new").unwrap();
        assert_eq!(places(), ["previews", "changes", "fields", "screens"]);
        place(&db, "a@b", false).unwrap();
        assert_eq!(places(), ALWAYS);
        // From before there was only one choice.
        assert_eq!(everywhere(r#"["screens"]"#).len(), 4);
        assert_eq!(everywhere(r#"["previews"]"#), ALWAYS);
        // After removing it, the choice is gone too.
        remove(&db, "a@b").unwrap();
        install(&db, "a@b", b"zip").unwrap();
        assert_eq!(places(), ALWAYS);
    }
}
