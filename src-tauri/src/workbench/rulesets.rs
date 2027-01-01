//! Rules of find and replace under a name, to use them in another task. A task gets a copy.
//! Only rules: a set never has a program or a module in it.
use super::export;
use crate::db::db_error;
use crate::rules::Rule;
use crate::{state::AppState, trash, Res};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{AppHandle, State};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Set {
    rules: Vec<Rule>,
    /// What the task they come from left alone; the screen keeps that for the rules in another task.
    protecting: bool,
    archives: bool,
}
impl Default for Set {
    fn default() -> Self {
        Self {
            rules: vec![],
            protecting: true,
            archives: true,
        }
    }
}
#[derive(Serialize, Debug)]
pub struct Row {
    id: i64,
    name: String,
    count: i64,
}

const HERE: &str = "id NOT IN (SELECT item FROM trash WHERE kind='ruleset')";

fn rows(c: &Connection) -> Res<Vec<Row>> {
    let mut q = c
        .prepare(&format!("SELECT id,name,json_array_length(config,'$.rules') FROM ruleset WHERE {HERE} ORDER BY lower(name),id"))
        .map_err(db_error)?;
    let r = q
        .query_map([], |r| {
            Ok(Row {
                id: r.get(0)?,
                name: r.get(1)?,
                count: r.get(2)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}
/// A set, its name and its rules.
fn read(c: &Connection, id: i64) -> Res<(String, Set)> {
    let (name, config): (String, String) = c
        .query_row("SELECT name,config FROM ruleset WHERE id=?1", [id], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .optional()
        .map_err(db_error)?
        .ok_or("This set no longer exists.")?;
    Ok((name, serde_json::from_str(&config).map_err(db_error)?))
}
fn named(c: &Connection, name: &str) -> Res<Option<i64>> {
    c.query_row(
        &format!("SELECT id FROM ruleset WHERE lower(name)=lower(?1) AND {HERE}"),
        [name],
        |r| r.get(0),
    )
    .optional()
    .map_err(db_error)
}
fn tidy(name: &str) -> Res<String> {
    let name: String = name.trim().chars().take(200).collect();
    if name.is_empty() {
        return Err("Enter a name for the set first.".into());
    }
    Ok(name)
}
/// With `replace`, a set that has this name goes to the trash.
fn store(c: &Connection, name: &str, mut set: Set, replace: bool) -> Res<i64> {
    let name = tidy(name)?;
    set.rules
        .retain(|r| !r.find.is_empty() || !r.sub.is_empty());
    if set.rules.is_empty() {
        return Err("Add a rule first.".into());
    }
    let t = c.unchecked_transaction().map_err(db_error)?;
    if let Some(old) = named(&t, &name)? {
        if !replace {
            return Err("There is already a set with this name.".into());
        }
        trash::put(&t, "ruleset", old)?;
    }
    t.execute(
        "INSERT INTO ruleset(name,config) VALUES(?1,?2)",
        params![name, serde_json::to_string(&set).map_err(db_error)?],
    )
    .map_err(db_error)?;
    let id = t.last_insert_rowid();
    t.commit().map_err(db_error)?;
    Ok(id)
}
fn rename(c: &Connection, id: i64, name: &str) -> Res<()> {
    let name = tidy(name)?;
    if named(c, &name)?.is_some_and(|x| x != id) {
        return Err("There is already a set with this name.".into());
    }
    c.execute("UPDATE ruleset SET name=?2 WHERE id=?1", params![id, name])
        .map(|_| ())
        .map_err(db_error)
}
/// A set in a file, with its name.
pub(super) fn from_file(v: &Value) -> Option<(String, Set)> {
    let set: Set = serde_json::from_value(v.get("ruleset")?.clone()).ok()?;
    let name = v["name"].as_str().unwrap_or("").trim();
    Some((if name.is_empty() { "Unnamed" } else { name }.into(), set))
}
/// Keeps a set from a file, next to one that has the same name.
fn import(c: &Connection, text: &str) -> Res<String> {
    let (base, set) = serde_json::from_str(text)
        .ok()
        .and_then(|v| from_file(&v))
        .ok_or("This file is not a set of rules.")?;
    let base: String = base.chars().take(190).collect();
    let mut name = base.clone();
    for n in 2.. {
        if named(c, &name)?.is_none() {
            break;
        }
        name = format!("{base} ({n})");
    }
    store(c, &name, set, false)?;
    Ok(name)
}

#[tauri::command]
pub fn rulesets(state: State<AppState>) -> Res<Vec<Row>> {
    rows(&state.db().0)
}
#[tauri::command]
pub fn ruleset(state: State<AppState>, id: i64) -> Res<Set> {
    Ok(read(&state.db().0, id)?.1)
}
#[tauri::command]
pub fn ruleset_save(state: State<AppState>, name: String, set: Set, replace: bool) -> Res<i64> {
    store(&state.db().0, &name, set, replace)
}
#[tauri::command]
pub fn ruleset_rename(state: State<AppState>, id: i64, name: String) -> Res<()> {
    rename(&state.db().0, id, &name)
}
#[tauri::command]
pub fn ruleset_delete(state: State<AppState>, id: i64) -> Res<()> {
    trash::put(&state.db().0, "ruleset", id)
}
#[tauri::command]
pub fn ruleset_import(state: State<AppState>, text: String) -> Res<String> {
    import(&state.db().0, &text)
}
#[tauri::command(async)]
pub fn ruleset_export(app: AppHandle, state: State<AppState>, id: i64) -> Res<String> {
    let (name, set) = read(&state.db().0, id)?;
    let text = serde_json::to_string_pretty(&json!({"name": name, "ruleset": set}))
        .map_err(|e| e.to_string())?;
    export::save(&app, &export::plain(&name), "json", &text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;
    fn set(find: &str) -> Set {
        serde_json::from_value(json!({"protecting": false, "rules": [
            {"find": find, "door": "the", "on": true, "protect": "no", "asif_contains": "x", "examples": [{"text": "teh", "becomes": "the"}], "sub": [{"find": "b", "on": true}]},
            {"find": ""}
        ], "program": "bad.exe", "module": "x"}))
        .unwrap()
    }
    fn names(d: &Db) -> Vec<String> {
        rows(&d.0).unwrap().into_iter().map(|r| r.name).collect()
    }
    #[test]
    fn a_set_is_kept_renamed_and_put_back() {
        let d = Db::open(std::path::Path::new(":memory:")).unwrap();
        let id = store(&d.0, " Typos ", set("teh"), false).unwrap();
        let (name, s) = read(&d.0, id).unwrap();
        // The empty rule is gone, and everything that belongs to the other one is there.
        assert_eq!((name.as_str(), s.rules.len()), ("Typos", 1));
        let r = &s.rules[0];
        assert!(!s.protecting && s.archives && r.protect == "no" && r.asif_contains == "x");
        assert_eq!((r.sub.len(), r.examples.len()), (1, 1));
        assert!(!serde_json::to_string(&s).unwrap().contains("bad.exe"));
        // The same name only if you say so, and then the old one is in the trash.
        assert!(store(&d.0, "typos", set("a"), false).is_err());
        let new = store(&d.0, "typos", set("a"), true).unwrap();
        assert_eq!(names(&d), ["typos"]);
        assert_eq!(d.trash().unwrap().len(), 1);
        let other = store(&d.0, "École", set("b"), false).unwrap();
        assert!(rename(&d.0, other, "TYPOS").is_err() && rename(&d.0, new, "Typos").is_ok());
        assert!(store(&d.0, "école", set("b"), false).is_err());
        assert!(store(&d.0, "Empty", Set::default(), false).is_err());
        trash::take(&d.0, "ruleset", id).unwrap();
        assert_eq!(names(&d).len(), 3);
        trash::put(&d.0, "ruleset", id).unwrap();
        d.purge(true).unwrap();
        assert!(read(&d.0, id).is_err() && read(&d.0, new).is_ok());
    }
    #[test]
    fn a_set_goes_through_a_file() {
        let d = Db::open(std::path::Path::new(":memory:")).unwrap();
        let text = json!({"name": "Typos", "ruleset": set("teh")}).to_string();
        assert_eq!(import(&d.0, &text).unwrap(), "Typos");
        assert_eq!(import(&d.0, &text).unwrap(), "Typos (2)");
        for bad in ["", "{}", "[]", r#"{"name":"x","config":{"rules":[]}}"#] {
            assert!(import(&d.0, bad).is_err(), "{bad}");
        }
        // The same file also works where you import rules.
        let v = super::super::tasks::importfile(text).unwrap();
        assert_eq!(v["set"]["rules"][0]["find"], "teh");
    }
}
