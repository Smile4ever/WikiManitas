//! The log of everything that was published.
use super::export::{csv_field, save};
use crate::db::db_error;
use crate::{state::AppState, Res};
use rusqlite::params;
use serde::Serialize;
use tauri::{AppHandle, State};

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
    /// Who published it; empty for what is older than version 0.22.
    #[serde(skip)]
    account: String,
}

/// Everything that went from the app to Wikipedia, newest first; `kind` limits it to one type. Edits by IABot are not in it.
#[tauri::command]
pub fn log(state: State<AppState>, find: String, kind: String) -> Res<Vec<Logline>> {
    let db = state.db();
    log_lines(&db.0, &db.settings()?.host(), &find, &kind)
}

/// All of it as a table in the downloads folder, and not only the lines on the screen.
#[tauri::command(async)]
pub fn log_export(
    app: AppHandle,
    state: State<AppState>,
    find: String,
    kind: String,
) -> Res<String> {
    // The rest of the app waits for the database, so writing the file comes after it.
    let (home, rows) = {
        let db = state.db();
        let home = db.settings()?.host();
        let rows = lines(&db.0, &home, &find, &kind, -1)?;
        (home, rows)
    };
    save(&app, "log", "csv", &log_table(&rows, &home))
}
pub(super) fn log_table(rows: &[Logline], home: &str) -> String {
    let mut out =
        "\u{feff}time_utc;wiki;title;type;summary;revision;account;reverted\n".to_string();
    for r in rows {
        let time = r.time.replace('T', " ");
        let wiki = match r.kind.as_str() {
            "wikidata" => "www.wikidata.org",
            _ if r.wiki.is_empty() => home,
            _ => &r.wiki,
        };
        let kind = match r.kind.as_str() {
            "page" => "edit",
            "sentence" => "outdated sentence",
            "translation" => "new article",
            other => other,
        };
        let line = [
            time.trim_end_matches('Z'),
            wiki,
            &r.title,
            kind,
            &r.summary,
            &r.rev.map_or(String::new(), |x| x.to_string()),
            &r.account,
            if r.reverted { "yes" } else { "no" },
        ]
        .map(csv_field)
        .join(";");
        out += &line;
        out.push('\n');
    }
    out
}

/// A page or item that you published last, for the start screen.
#[derive(Serialize, Debug, PartialEq)]
pub struct Recent {
    pub(super) title: String,
    summary: String,
    /// An item of Wikidata, not a page of the wiki.
    pub(super) item: bool,
}
/// What you published last by hand on this wiki, and on Wikidata: each page and item once, newest first.
/// At most four of each, so that many pages do not push out Wikidata. Tasks on many pages are not in it, for the same reason.
#[tauri::command]
pub fn published_last(state: State<AppState>, wiki: String) -> Res<Vec<Recent>> {
    let db = state.db();
    let home = db.settings()?.host();
    recent_lines(&db.0, &home, if wiki.is_empty() { &home } else { &wiki })
}
pub(super) fn recent_lines(c: &rusqlite::Connection, home: &str, wiki: &str) -> Res<Vec<Recent>> {
    // Without a wiki, a row belongs to the home wiki. Next to max(), SQLite takes the other columns from that same row.
    let mut q = c.prepare(
        "SELECT title,summary,item,last FROM (SELECT *,row_number() OVER (PARTITION BY item ORDER BY last DESC) AS n FROM (SELECT title,summary,item,max(time) AS last FROM (
         SELECT title,summary,0 AS item,changed AS time FROM page WHERE status='published' AND task_id IN (SELECT id FROM task WHERE single=1 AND wiki=?1)
         UNION ALL SELECT title,summary,0,changed FROM item WHERE status='published' AND revision IS NOT NULL AND wiki=?1
         UNION ALL SELECT title,summary,translation=-1,time FROM publication WHERE reverted=0 AND (translation=-1 OR wiki=?1 OR (wiki='' AND ?1=?2)))
         GROUP BY item,title)) WHERE n<=4 ORDER BY last DESC").map_err(db_error)?;
    let r = q
        .query_map([wiki, home], |r| {
            Ok(Recent {
                title: r.get(0)?,
                summary: r.get(1)?,
                item: r.get(2)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}

pub(super) fn log_lines(
    c: &rusqlite::Connection,
    here: &str,
    find: &str,
    kind: &str,
) -> Res<Vec<Logline>> {
    lines(c, here, find, kind, 500)
}
/// A `limit` of -1 gives everything.
pub(super) fn lines(
    c: &rusqlite::Connection,
    here: &str,
    find: &str,
    kind: &str,
    limit: i64,
) -> Res<Vec<Logline>> {
    let mut q = c.prepare(
        "SELECT * FROM (SELECT 'page' AS kind,id,title,summary,changed AS time,status='reverted',new_revision,(SELECT wiki FROM task WHERE task.id=task_id),account FROM page WHERE status IN ('published','reverted') AND task_id NOT IN (SELECT id FROM task WHERE single=4)
         UNION ALL SELECT 'sentence',id,title,summary,changed,status='reverted',revision,wiki,account FROM item WHERE status IN ('published','reverted') AND revision IS NOT NULL
         UNION ALL SELECT 'vandalism',rev,title,summary,time,decision='undone',updated,wiki,account FROM vandal WHERE decision IN ('reverted','undone')
         UNION ALL SELECT CASE WHEN translation=-1 THEN 'wikidata' ELSE 'translation' END,id,title,summary,time,reverted,rev,CASE WHEN translation=-1 THEN '' ELSE wiki END,account FROM publication)
         WHERE instr(lower(title||' '||summary),lower(?1))>0 AND ?2 IN ('',kind) ORDER BY time DESC LIMIT ?3").map_err(db_error)?;
    let r = q
        .query_map(params![find.trim(), kind, limit], |r| {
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
                account: r.get(8)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}
