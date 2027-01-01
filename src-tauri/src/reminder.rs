//! Reminders with a page: "look at this again on that day". They only show while the app is open.
use crate::{
    days,
    db::{db_error, Db},
    state::AppState,
    Res,
};
use rusqlite::params;
use serde::Serialize;
use tauri::State;

const LONGEST: usize = 300;

#[derive(Serialize, Debug, PartialEq)]
pub struct Reminder {
    id: i64,
    /// As a tab names it: empty for the default wiki.
    wiki: String,
    title: String,
    note: String,
    /// A day such as 2027-01-08.
    due: String,
    /// That day has come.
    now: bool,
}

/// `today` is a day in the same form, so that the two can be compared as text.
fn list(db: &Db, home: &str, today: &str) -> Res<Vec<Reminder>> {
    // What is done stays for a while, for "Undo".
    db.0.execute(
        "DELETE FROM reminder WHERE done<datetime('now','-1 day')",
        [],
    )
    .map_err(db_error)?;
    let mut q = db
        .0
        .prepare("SELECT id,wiki,title,note,due FROM reminder WHERE done IS NULL ORDER BY due,id")
        .map_err(db_error)?;
    let r = q
        .query_map([], |r| {
            let (wiki, due): (String, String) = (r.get(1)?, r.get(4)?);
            Ok(Reminder {
                id: r.get(0)?,
                wiki: if wiki == home { String::new() } else { wiki },
                title: r.get(2)?,
                note: r.get(3)?,
                now: due.as_str() <= today,
                due,
            })
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}
fn save(
    db: &Db,
    id: Option<i64>,
    wiki: &str,
    title: &str,
    note: &str,
    due: &str,
    today: &str,
) -> Res<()> {
    let title = title.trim();
    if title.is_empty() {
        return Err("Enter the title or address of a page.".into());
    }
    if days::read(due).is_none() || due <= today {
        return Err("Choose a day after today.".into());
    }
    let note: String = note.trim().chars().take(LONGEST).collect();
    match id {
        Some(id) => db.0.execute(
            "UPDATE reminder SET note=?2,due=?3 WHERE id=?1",
            params![id, note, due],
        ),
        None => db.0.execute(
            "INSERT INTO reminder(wiki,title,note,due) VALUES(?1,?2,?3,?4)",
            params![wiki, title, note, due],
        ),
    }
    .map(|_| ())
    .map_err(db_error)
}

/// On every wiki, the first day first.
#[tauri::command]
pub fn reminders(state: State<AppState>) -> Res<Vec<Reminder>> {
    let db = state.db();
    list(&db, &db.settings()?.host(), &days::today().to_string())
}
/// A new one, or with a number another day and note for one that is there.
#[tauri::command]
pub fn reminder_save(
    state: State<AppState>,
    id: Option<i64>,
    wiki: String,
    title: String,
    note: String,
    due: String,
) -> Res<()> {
    let db = state.db();
    // One that is there can be on a wiki that is no longer in the list.
    let host = match id {
        Some(_) => wiki,
        None => db.settings()?.for_wiki(&wiki)?.host(),
    };
    let today = days::today().to_string();
    save(&db, id, &host, &title, &note, &due, &today)
}
/// With `done` false it comes back.
#[tauri::command]
pub fn reminder_done(state: State<AppState>, id: i64, done: bool) -> Res<()> {
    state
        .db()
        .0
        .execute(
            "UPDATE reminder SET done=CASE WHEN ?2 THEN CURRENT_TIMESTAMP END WHERE id=?1",
            params![id, done],
        )
        .map(|_| ())
        .map_err(db_error)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn due_postponed_and_done() {
        let d = Db::open(std::path::Path::new(":memory:")).unwrap();
        let today = "2027-01-01";
        let add = |title: &str, due: &str| {
            save(
                &d,
                None,
                "en.wikipedia.org",
                title,
                " Check it ",
                due,
                today,
            )
        };
        add("Tea", "2027-02-01").unwrap();
        add("Coffee", "2027-01-08").unwrap();
        for wrong in ["2027-01-01", "2026-12-31", "2027-02-30", "", "soon"] {
            assert!(add("Milk", wrong).is_err(), "{wrong}");
        }
        assert!(add(" ", "2027-01-08").is_err());
        let on = |day: &str| -> Vec<(String, bool)> {
            let all = list(&d, "en.wikipedia.org", day).unwrap();
            all.into_iter().map(|r| (r.title, r.now)).collect()
        };
        let of = |a: bool, b: bool| vec![("Coffee".to_string(), a), ("Tea".to_string(), b)];
        assert_eq!(on("2027-01-07"), of(false, false));
        assert_eq!(on("2027-01-08"), of(true, false));
        // The app was closed for a while.
        assert_eq!(on("2027-03-01"), of(true, true));
        let first = list(&d, "nl.wikipedia.org", today).unwrap().remove(0);
        assert_eq!(
            (first.wiki.as_str(), first.note.as_str()),
            ("en.wikipedia.org", "Check it")
        );
        save(&d, Some(first.id), "", "Coffee", "", "2027-03-01", today).unwrap();
        assert_eq!(on("2027-02-01")[0], ("Tea".to_string(), true));
        let set = |v: &str| {
            let sql = format!("UPDATE reminder SET done={v} WHERE title='Tea'");
            d.0.execute(&sql, []).unwrap()
        };
        set("CURRENT_TIMESTAMP");
        assert_eq!(on("2027-02-01").len(), 1);
        set("NULL");
        assert_eq!(on("2027-02-01").len(), 2);
        set("datetime('now','-2 days')");
        assert_eq!(on("2027-02-01").len(), 1);
        set("NULL");
        assert_eq!(on("2027-02-01").len(), 1);
    }
}
