//! The log of everything that was published.
use crate::db::db_error;
use crate::{state::AppState, Res};
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
pub struct Logline {
    /// "page", "sentence" or "vandalism"
    kind: String,
    id: i64,
    pub(super) title: String,
    summary: String,
    time: String,
    pub(super) reverted: bool,
    rev: Option<i64>,
    /// Empty on the home wiki.
    pub(super) wiki: String,
}

/// Everything that went from the app to Wikipedia, newest first; `kind` limits it to one type. Edits by IABot are not in it.
#[tauri::command]
pub fn log(state: State<AppState>, find: String, kind: String) -> Res<Vec<Logline>> {
    let db = state.db();
    log_lines(&db.0, &db.settings()?.host(), &find, &kind)
}

pub(super) fn log_lines(
    c: &rusqlite::Connection,
    here: &str,
    find: &str,
    kind: &str,
) -> Res<Vec<Logline>> {
    let mut q = c.prepare(
        "SELECT * FROM (SELECT 'page' AS kind,id,title,summary,changed AS time,status='reverted',new_revision,(SELECT wiki FROM task WHERE task.id=task_id) FROM page WHERE status IN ('published','reverted')
         UNION ALL SELECT 'sentence',id,title,summary,changed,status='reverted',revision,wiki FROM item WHERE status IN ('published','reverted')
         UNION ALL SELECT 'vandalism',rev,title,summary,time,decision='undone',updated,wiki FROM vandal WHERE decision IN ('reverted','undone')
         UNION ALL SELECT CASE WHEN translation=-1 THEN 'wikidata' ELSE 'translation' END,id,title,summary,time,reverted,rev,CASE WHEN translation=-1 THEN '' ELSE wiki END FROM publication)
         WHERE instr(lower(title||' '||summary),lower(?1))>0 AND ?2 IN ('',kind) ORDER BY time DESC LIMIT 500").map_err(db_error)?;
    let r = q
        .query_map([find.trim(), kind], |r| {
            Ok(Logline {
                kind: r.get(0)?,
                id: r.get(1)?,
                title: r.get(2)?,
                summary: r.get(3)?,
                time: r.get::<_, String>(4)?.replace(' ', "T") + "Z",
                reverted: r.get(5)?,
                rev: r.get(6)?,
                wiki: r
                    .get::<_, Option<String>>(7)?
                    .filter(|w| w != here)
                    .unwrap_or_default(),
            })
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}
