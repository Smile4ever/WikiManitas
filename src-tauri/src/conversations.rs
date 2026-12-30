//! The conversations with the AI, kept until the user deletes them: asking again costs time and money.
//! What is deleted goes to the trash (`trash.rs`). A page can have several there, so each has a number of its own.
//! The screen decides what is in `turns` and `about`; here they are only text.
use crate::db::{db_error, Db};
use crate::{state::AppState, Res};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Serialize, Deserialize)]
pub struct Conversation {
    key: String,
    wiki: String,
    /// Title of the page, or the number of a conversation of its own.
    name: String,
    /// About one page, in the editor.
    page: bool,
    title: String,
    about: String,
    turns: String,
    /// How many proposals still wait for a decision.
    open: i64,
}

/// One line in the list of conversations.
#[derive(Serialize)]
pub struct Line {
    key: String,
    name: String,
    page: bool,
    title: String,
    about: String,
    open: i64,
    time: String,
}

const COLUMNS: &str = "key,wiki,name,page,title,about,turns,open,changed";

impl Db {
    fn keep_conversation(&self, c: &Conversation) -> Res<()> {
        self.0
            .execute(
                "INSERT OR REPLACE INTO chat(key,wiki,name,page,title,about,turns,open) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
                params![c.key, c.wiki, c.name, c.page, c.title, c.about, c.turns, c.open],
            )
            .map(|_| ())
            .map_err(db_error)
    }
    fn conversation(&self, key: &str) -> Res<Option<String>> {
        self.0
            .query_row("SELECT turns FROM chat WHERE key=?1", [key], |r| r.get(0))
            .optional()
            .map_err(db_error)
    }
    /// Those with something to decide first, then the newest.
    fn conversations(&self, wiki: &str) -> Res<Vec<Line>> {
        let mut q = self
            .0
            .prepare("SELECT key,name,page,title,about,open,strftime('%Y-%m-%dT%H:%M:%SZ',changed) FROM chat WHERE wiki=?1 ORDER BY open>0 DESC,changed DESC,rowid DESC")
            .map_err(db_error)?;
        let r = q
            .query_map([wiki], |r| {
                Ok(Line {
                    key: r.get(0)?,
                    name: r.get(1)?,
                    page: r.get(2)?,
                    title: r.get(3)?,
                    about: r.get(4)?,
                    open: r.get(5)?,
                    time: r.get(6)?,
                })
            })
            .map_err(db_error)?
            .collect::<Result<_, _>>()
            .map_err(db_error);
        r
    }
    fn forget_conversation(&self, key: &str, trash: bool) -> Res<()> {
        let t = self.0.unchecked_transaction().map_err(db_error)?;
        if trash {
            t.execute(
                &format!(
                    "INSERT INTO chat_trash({COLUMNS}) SELECT {COLUMNS} FROM chat WHERE key=?1"
                ),
                [key],
            )
            .map_err(db_error)?;
        }
        t.execute("DELETE FROM chat WHERE key=?1", [key])
            .map_err(db_error)?;
        t.commit().map_err(db_error)
    }
    /// Puts a conversation back and gives its key. A newer one about the same page takes its place in the trash.
    fn restore_conversation(&self, id: i64) -> Res<Option<String>> {
        let t = self.0.unchecked_transaction().map_err(db_error)?;
        let key: Option<String> = t
            .query_row("SELECT key FROM chat_trash WHERE id=?1", [id], |r| r.get(0))
            .optional()
            .map_err(db_error)?;
        let Some(key) = key else { return Ok(None) };
        t.execute(
            &format!("INSERT INTO chat_trash({COLUMNS}) SELECT {COLUMNS} FROM chat WHERE key=?1"),
            [&key],
        )
        .map_err(db_error)?;
        t.execute(
            &format!("INSERT OR REPLACE INTO chat({COLUMNS}) SELECT {COLUMNS} FROM chat_trash WHERE id=?1"),
            [id],
        )
        .map_err(db_error)?;
        t.execute("DELETE FROM chat_trash WHERE id=?1", [id])
            .map_err(db_error)?;
        t.commit().map_err(db_error)?;
        Ok(Some(key))
    }
}

#[tauri::command]
pub fn chat_save(state: State<AppState>, conversation: Conversation) -> Res<()> {
    state.db().keep_conversation(&conversation)
}
#[tauri::command]
pub fn chat_load(state: State<AppState>, key: String) -> Res<Option<String>> {
    state.db().conversation(&key)
}
/// `wiki` is the name of the server.
#[tauri::command]
pub fn chats(state: State<AppState>, wiki: String) -> Res<Vec<Line>> {
    state.db().conversations(&wiki)
}
#[tauri::command]
pub fn chat_delete(state: State<AppState>, key: String, trash: bool) -> Res<()> {
    state.db().forget_conversation(&key, trash)
}
#[tauri::command]
pub fn chat_restore(state: State<AppState>, id: i64) -> Res<Option<String>> {
    state.db().restore_conversation(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_conversations_per_wiki() {
        let d = Db::open(std::path::Path::new(":memory:")).unwrap();
        let put = |wiki: &str, name: &str, turns: &str, open: i64| {
            d.keep_conversation(&Conversation {
                key: format!("{wiki}|{name}"),
                wiki: wiki.into(),
                name: name.into(),
                page: true,
                title: name.into(),
                about: String::new(),
                turns: turns.into(),
                open,
            })
            .unwrap()
        };
        put("en", "Coffee", "[1]", 2);
        put("en", "Tea", "[2]", 0);
        put("de", "Coffee", "[3]", 0);
        let names = || -> Vec<String> {
            let l = d.conversations("en").unwrap();
            l.into_iter().map(|x| x.name).collect()
        };
        assert_eq!(names(), ["Coffee", "Tea"]);
        // Saving again replaces it, and a decided one no longer comes first.
        put("en", "Coffee", "[4]", 0);
        put("en", "Tea", "[2]", 1);
        assert_eq!(names(), ["Tea", "Coffee"]);
        assert_eq!(d.conversation("en|Coffee").unwrap().unwrap(), "[4]");
        d.forget_conversation("en|Coffee", true).unwrap();
        assert_eq!(d.conversation("en|Coffee").unwrap(), None);
        assert_eq!(d.conversation("de|Coffee").unwrap().unwrap(), "[3]");
        // Nothing left to delete: nothing extra in the trash.
        d.forget_conversation("en|Coffee", true).unwrap();
        let trash = || -> Vec<i64> {
            let mut q = d.0.prepare("SELECT id FROM chat_trash").unwrap();
            let r = q.query_map([], |r| r.get(0)).unwrap();
            r.map(|x| x.unwrap()).collect()
        };
        assert_eq!(trash().len(), 1);
        // A new conversation about the same page changes places with the old one.
        put("en", "Coffee", "[5]", 0);
        let key = d.restore_conversation(trash()[0]).unwrap();
        assert_eq!(key.unwrap(), "en|Coffee");
        assert_eq!(d.conversation("en|Coffee").unwrap().unwrap(), "[4]");
        assert_eq!(trash().len(), 1);
        d.restore_conversation(trash()[0]).unwrap();
        assert_eq!(d.conversation("en|Coffee").unwrap().unwrap(), "[5]");
        assert_eq!(d.restore_conversation(999).unwrap(), None);
        // A page that was moved leaves nothing behind.
        d.forget_conversation("en|Tea", false).unwrap();
        assert_eq!(trash().len(), 1);
        // After 30 days it is gone.
        let age = |days: i64| {
            let sql = format!("UPDATE chat_trash SET deleted=datetime('now','-{days} days')");
            d.0.execute(&sql, []).unwrap()
        };
        age(29);
        d.purge(false).unwrap();
        assert_eq!(trash().len(), 1);
        age(31);
        d.purge(false).unwrap();
        assert!(trash().is_empty());
        d.forget_conversation("en|Coffee", true).unwrap();
        assert_eq!(d.trash().unwrap().len(), 1);
        d.purge(true).unwrap();
        assert!(trash().is_empty());
    }
}
