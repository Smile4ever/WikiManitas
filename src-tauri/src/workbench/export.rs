//! Exporting a list or results to a file.
use crate::db::db_error;
use crate::{state::AppState, Res};
use serde_json::{json, Value};
use tauri::{AppHandle, Manager, State};

/// A leading ' keeps a spreadsheet from running a title as a formula.
pub(super) fn csv_field(v: &str) -> String {
    format!(
        "\"{}{}\"",
        if v.starts_with(['=', '+', '-', '@', '\t', '\r']) {
            "'"
        } else {
            ""
        },
        v.replace('"', "\"\"")
    )
}

/// What was done, as CSV.
fn log(state: &AppState, id: i64) -> Res<String> {
    let db = state.db();
    let mut q = db.0.prepare("SELECT title,status,reason,summary,new_revision,changed FROM page WHERE task_id=?1 AND status<>'waiting' ORDER BY changed").map_err(db_error)?;
    let rows: Vec<String> = q
        .query_map([id], |r| {
            let rev: Option<i64> = r.get(4)?;
            Ok([
                r.get::<_, String>(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                rev.map_or(String::new(), |x| x.to_string()),
                r.get(5)?,
            ]
            .iter()
            .map(|v| csv_field(v))
            .collect::<Vec<_>>()
            .join(";"))
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error)?;
    Ok(format!(
        "\u{feff}title;status;reason;summary;revision;time_utc\n{}\n",
        rows.join("\n")
    ))
}
/// Title, description of the problem and status of every page.
fn rows(state: &AppState, id: i64) -> Res<Vec<(String, String, String)>> {
    let db = state.db();
    let mut q = db
        .0
        .prepare("SELECT title,problem_note,status FROM page WHERE task_id=?1 ORDER BY sequence,id")
        .map_err(db_error)?;
    let rows = q
        .query_map([id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error);
    rows
}
fn table(rows: &[(String, String, String)]) -> String {
    rows.iter()
        .fold("\u{feff}title;description;status\n".to_string(), |a, r| {
            a + &format!(
                "{};{};{}\n",
                csv_field(&r.0),
                csv_field(&r.1),
                csv_field(&r.2)
            )
        })
}
/// A list for on a wiki page.
fn wikilist(state: &AppState, id: i64) -> Res<String> {
    let db = state.db();
    let mut q =
        db.0.prepare("SELECT title FROM page WHERE task_id=?1 ORDER BY sequence,id")
            .map_err(db_error)?;
    // The colon keeps a category or file from being included when somebody pastes the list on a wiki page.
    let r: Vec<String> = q
        .query_map([id], |r| r.get::<_, String>(0))
        .map_err(db_error)?
        .map(|t| t.map(|t| format!("* [[{}{t}]]", if t.contains(':') { ":" } else { "" })))
        .collect::<Result<_, _>>()
        .map_err(db_error)?;
    Ok(r.join("\n") + "\n")
}

/// Writes a task (JSON) or the log (CSV) to the Downloads folder and returns the path.
#[tauri::command(async)]
pub fn exportfile(app: AppHandle, state: State<AppState>, id: i64, what: String) -> Res<String> {
    let (name, config): (String, String) = state
        .db()
        .0
        .query_row("SELECT name,config FROM task WHERE id=?1", [id], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .map_err(db_error)?;
    let plain = plain(&name);
    let (ext, content) = match what.as_str() {
        "log" => ("csv", log(&state, id)?),
        "titles" => (
            "txt",
            rows(&state, id)?.into_iter().map(|r| r.0 + "\n").collect(),
        ),
        "csv" => ("csv", table(&rows(&state, id)?)),
        "list" => ("txt", wikilist(&state, id)?),
        _ => {
            let config = serde_json::from_str::<Value>(&config).unwrap_or_default();
            let task = json!({"name": name, "config": config});
            (
                "json",
                serde_json::to_string_pretty(&task).map_err(db_error)?,
            )
        }
    };
    save(&app, &plain, ext, &content)
}
/// A name that can be part of the name of a file.
pub(super) fn plain(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .take(60)
        .collect()
}
/// Puts a file in the Downloads folder, next to what is already there, and says where it is.
pub(super) fn save(app: &AppHandle, plain: &str, ext: &str, content: &str) -> Res<String> {
    let map = app
        .path()
        .download_dir()
        .or_else(|_| app.path().home_dir())
        .map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&map).map_err(|e| e.to_string())?;
    let path = (0..)
        .map(|n| {
            map.join(if n == 0 {
                format!("wikimanitas-{plain}.{ext}")
            } else {
                format!("wikimanitas-{plain}-{n}.{ext}")
            })
        })
        .find(|p| !p.exists())
        .unwrap();
    std::fs::write(&path, content).map_err(|e| format!("Saving failed: {e}"))?;
    Ok(format!("Saved as {}", path.display()))
}
