//! What you delete in the app stays in the trash for 30 days: tasks, drafts of articles, translations, schedules, sets of rules and conversations.
//! It stays where it was, with a line here that hides it, so that putting it back is complete. Only conversations have
//! a table of their own (`chat_trash`), because a page can have several there.
use crate::db::{db_error, Db};
use crate::workbench::{schedule, software, tasks};
use crate::{state::AppState, Res};
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
pub struct Deleted {
    /// task, article, translation, schedule, ruleset or chat.
    kind: String,
    id: i64,
    name: String,
    /// Name of the server; empty for the default wiki.
    wiki: String,
    time: String,
}
const OLD: &str = "deleted<datetime('now','-30 days')";

pub fn put(c: &Connection, kind: &str, id: i64) -> Res<()> {
    c.execute(
        "INSERT OR REPLACE INTO trash(kind,item) VALUES(?1,?2)",
        (kind, id),
    )
    .map(|_| ())
    .map_err(db_error)
}
pub fn take(c: &Connection, kind: &str, id: i64) -> Res<()> {
    c.execute("DELETE FROM trash WHERE kind=?1 AND item=?2", (kind, id))
        .map(|_| ())
        .map_err(db_error)
}

impl Db {
    /// The newest first. A schedule whose task is in the trash too comes along with that task.
    pub fn trash(&self) -> Res<Vec<Deleted>> {
        self.purge(false)?;
        let home = self.settings()?.host();
        let mut q = self.0.prepare(
            "SELECT kind,id,name,wiki,strftime('%Y-%m-%dT%H:%M:%SZ',deleted) FROM (
               SELECT x.kind,t.id,t.name,t.wiki,x.deleted FROM trash x JOIN task t ON x.kind='task' AND t.id=x.item
               UNION ALL SELECT x.kind,a.id,a.title,a.wiki,x.deleted FROM trash x JOIN article a ON x.kind='article' AND a.id=x.item
               UNION ALL SELECT x.kind,v.id,coalesce(nullif(v.title,''),v.source),v.wiki,x.deleted FROM trash x JOIN translation v ON x.kind='translation' AND v.id=x.item
               UNION ALL SELECT x.kind,s.id,t.name,t.wiki,x.deleted FROM trash x JOIN schedule s ON x.kind='schedule' AND s.id=x.item JOIN task t ON t.id=s.task_id AND t.single IN (0,4)
               UNION ALL SELECT x.kind,r.id,r.name,'',x.deleted FROM trash x JOIN ruleset r ON x.kind='ruleset' AND r.id=x.item
               UNION ALL SELECT 'chat',id,title,wiki,deleted FROM chat_trash
             ) ORDER BY deleted DESC,id DESC").map_err(db_error)?;
        let r = q
            .query_map([], |r| {
                Ok(Deleted {
                    kind: r.get(0)?,
                    id: r.get(1)?,
                    name: r.get(2)?,
                    wiki: Some(r.get::<_, String>(3)?)
                        .filter(|w| *w != home)
                        .unwrap_or_default(),
                    time: r.get(4)?,
                })
            })
            .map_err(db_error)?
            .collect::<Result<_, _>>()
            .map_err(db_error);
        r
    }
    /// Deletes for good what has been there for more than 30 days, or everything.
    pub fn purge(&self, everything: bool) -> Res<()> {
        let which = if everything { "1" } else { OLD };
        let t = self.0.unchecked_transaction().map_err(db_error)?;
        let gone: Vec<(String, i64)> = {
            let mut q = t
                .prepare(&format!("SELECT kind,item FROM trash WHERE {which}"))
                .map_err(db_error)?;
            let r = q
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .map_err(db_error)?
                .collect::<Result<_, _>>()
                .map_err(db_error)?;
            r
        };
        for (kind, id) in gone {
            erase(&t, &kind, id)?;
        }
        t.execute(&format!("DELETE FROM chat_trash WHERE {which}"), [])
            .map_err(db_error)?;
        t.commit().map_err(db_error)
    }
}

/// Deletes one thing in the trash for good. What is not in the trash stays.
fn erase(c: &Connection, kind: &str, id: i64) -> Res<()> {
    if kind == "chat" {
        return c
            .execute("DELETE FROM chat_trash WHERE id=?1", [id])
            .map(|_| ())
            .map_err(db_error);
    }
    let there: bool = c
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM trash WHERE kind=?1 AND item=?2)",
            (kind, id),
            |r| r.get(0),
        )
        .map_err(db_error)?;
    if !there {
        return Ok(());
    }
    // The numbers of what is gone are used again, so nothing that belongs to them may stay behind.
    let all: &[&str] = match kind {
        "article" => &[
            "DELETE FROM setting WHERE key IN (SELECT 'import '||id FROM translation WHERE article=?1)",
            "DELETE FROM section WHERE translation IN (SELECT id FROM translation WHERE article=?1)",
            "DELETE FROM translation WHERE article=?1",
            "DELETE FROM message WHERE article=?1",
            "DELETE FROM article WHERE id=?1",
        ],
        "translation" => &[
            "DELETE FROM setting WHERE key='import '||?1",
            "DELETE FROM section WHERE translation=?1",
            "DELETE FROM translation WHERE id=?1",
        ],
        "ruleset" => &["DELETE FROM ruleset WHERE id=?1"],
        _ => &[],
    };
    for q in all {
        c.execute(q, [id]).map_err(db_error)?;
    }
    if kind == "task" {
        schedule::forget(c, id)?;
        tasks::remove_task(c, id).map_err(db_error)?;
        // A new task can get the same number.
        c.execute_batch("DROP TABLE IF EXISTS temp.removed")
            .map_err(db_error)?;
    }
    if kind == "schedule" {
        let task: Option<i64> = c
            .query_row("SELECT task_id FROM schedule WHERE id=?1", [id], |r| {
                r.get(0)
            })
            .optional()
            .map_err(db_error)?;
        if let Some(task) = task {
            schedule::forget(c, task)?;
            software::forget(c, task)?;
        }
    }
    take(c, kind, id)
}

#[tauri::command]
pub fn trash(state: State<AppState>) -> Res<Vec<Deleted>> {
    state.db().trash()
}
/// Conversations go back with `chat_restore`, because the screen has them in memory too.
#[tauri::command]
pub fn trash_restore(state: State<AppState>, kind: String, id: i64) -> Res<()> {
    restore(&state.db().0, &kind, id)
}
fn restore(c: &Connection, kind: &str, id: i64) -> Res<()> {
    if kind == "task" {
        c.execute("UPDATE task SET single=0 WHERE id=?1 AND single=3", [id])
            .map_err(db_error)?;
    }
    take(c, kind, id)
}
#[tauri::command]
pub fn trash_delete(state: State<AppState>, kind: String, id: i64) -> Res<()> {
    let db = state.db();
    let t = db.0.unchecked_transaction().map_err(db_error)?;
    erase(&t, &kind, id)?;
    t.commit().map_err(db_error)
}
#[tauri::command(async)]
pub fn trash_empty(state: State<AppState>) -> Res<()> {
    state.db().purge(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn number(d: &Db, q: &str) -> i64 {
        d.0.query_row(q, [], |r| r.get(0)).unwrap()
    }
    fn filled() -> Db {
        let d = Db::open(std::path::Path::new(":memory:")).unwrap();
        d.0.execute_batch("INSERT INTO task(id,name,config,wiki) VALUES(1,'Links','{}','fr.wikipedia.org'),(2,'Empty','{}','');
            INSERT INTO page(task_id,title,status) VALUES(1,'A','published'),(1,'B','ready');
            INSERT INTO schedule(id,task_id,plan,next) VALUES(7,1,'{}',1),(8,2,'{}',1);
            INSERT INTO run(schedule_id) VALUES(7),(8);
            INSERT INTO article(id,title) VALUES(3,'Coffee'); INSERT INTO message(article,role,text) VALUES(3,'user','x');
            INSERT INTO translation(id,language,source,rev,title,article) VALUES(4,'en','Tea',1,'',NULL),(5,'en','Coffee',1,'Coffee',3);
            INSERT INTO section(translation,nr,heading,source) VALUES(4,1,'',''),(5,1,'','');
            INSERT INTO setting VALUES('import 4','x'),('import 5','x'),('import 45','x');").unwrap();
        d
    }
    fn kinds(d: &Db) -> Vec<String> {
        let mut r: Vec<_> = d
            .trash()
            .unwrap()
            .into_iter()
            .map(|x| format!("{} {}", x.kind, x.name))
            .collect();
        r.sort();
        r
    }
    fn all(d: &Db) {
        tasks::to_trash(&d.0, 1).unwrap();
        schedule::to_trash(&d.0, 8).unwrap();
        put(&d.0, "article", 3).unwrap();
        put(&d.0, "translation", 4).unwrap();
    }
    #[test]
    fn what_is_deleted_comes_back() {
        let d = filled();
        all(&d);
        assert_eq!(
            kinds(&d),
            [
                "article Coffee",
                "schedule Empty",
                "task Links",
                "translation Tea"
            ]
        );
        assert_eq!(number(&d, "SELECT count(*) FROM task WHERE single=0"), 1);
        // Nothing starts by itself from the trash, nor right after it comes back.
        assert_eq!(number(&d, "SELECT count(*) FROM schedule WHERE enabled"), 0);
        for (kind, id) in [
            ("task", 1),
            ("schedule", 8),
            ("article", 3),
            ("translation", 4),
        ] {
            restore(&d.0, kind, id).unwrap();
        }
        assert!(kinds(&d).is_empty());
        assert_eq!(number(&d, "SELECT count(*) FROM task WHERE single=0"), 2);
        assert_eq!(number(&d, "SELECT count(*) FROM page"), 2);
        assert_eq!(number(&d, "SELECT count(*) FROM run"), 2);
        assert_eq!(number(&d, "SELECT count(*) FROM schedule WHERE enabled"), 0);
        // Only what is in the trash can be deleted for good.
        erase(&d.0, "article", 3).unwrap();
        assert_eq!(number(&d, "SELECT count(*) FROM article"), 1);
    }
    #[test]
    fn after_thirty_days_it_is_gone() {
        let d = filled();
        all(&d);
        let age = |days: i64| {
            let sql = format!("UPDATE trash SET deleted=datetime('now','-{days} days')");
            d.0.execute(&sql, []).unwrap()
        };
        age(29);
        assert_eq!(kinds(&d).len(), 4);
        age(31);
        assert!(kinds(&d).is_empty());
        assert_eq!(number(&d, "SELECT count(*) FROM trash"), 0);
        // What was published stays in the log, with its task behind it.
        assert_eq!(number(&d, "SELECT count(*) FROM page"), 1);
        assert_eq!(number(&d, "SELECT single FROM task WHERE id=1"), 2);
        for table in [
            "schedule",
            "run",
            "article",
            "message",
            "translation",
            "section",
        ] {
            assert_eq!(number(&d, &format!("SELECT count(*) FROM {table}")), 0);
        }
        assert_eq!(
            number(&d, "SELECT count(*) FROM setting WHERE key LIKE 'import %'"),
            1
        );
    }
    #[test]
    fn a_schedule_goes_with_its_task() {
        let d = filled();
        schedule::to_trash(&d.0, 7).unwrap();
        tasks::to_trash(&d.0, 1).unwrap();
        assert_eq!(kinds(&d), ["task Links"]);
        d.purge(true).unwrap();
        assert_eq!(number(&d, "SELECT count(*) FROM trash"), 0);
        assert_eq!(number(&d, "SELECT count(*) FROM schedule WHERE id=7"), 0);
    }
}
