//! Extensions: small programs of others that add commands and checks to the editor.
//! They get the wikitext and give back a proposal or remarks. They cannot save, publish, log in or reach the internet.
//! What they can use is in `docs/writing-extensions.md`, and why it works like this in `docs/extensions-plan.md`.
pub mod capture;
pub mod catalog;
pub mod engine;
pub mod host;
pub mod manifest;
mod names;
pub mod package;
pub mod sites;
pub mod store;
pub mod userscript;
pub mod web;
pub mod wikiscripts;

use crate::preferences::UILANGUAGE;
use crate::state::AppState;
use crate::Res;
use engine::{Question, Reply};
use manifest::Manifest;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{AppHandle, State};

const COMMAND_LIMIT: u64 = 10_000;
const CHECK_LIMIT: u64 = 2_000;
/// The largest page that MediaWiki accepts.
const MOST_TEXT: usize = 2 << 20;
const MOST_REMARKS: usize = 200;

/// The package you chose and now see the permissions of. Installing takes this one, whatever happens to the file.
static CHOSEN: Mutex<Option<Vec<u8>>> = Mutex::new(None);
/// One at a time, so that two runs never overwrite what the other stored.
static RUNNING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Serialize)]
pub struct Shown {
    id: String,
    on: bool,
    log: String,
    /// Where you let it work: see `store.rs`.
    places: Vec<String>,
    /// Why it cannot run in this version of the app.
    problem: String,
    #[serde(flatten)]
    about: Option<Manifest>,
}
#[derive(Deserialize, Serialize)]
pub struct Page {
    wiki: String,
    title: String,
    text: String,
    /// `{ start, end, text }`, counted the way JavaScript does.
    selection: Value,
}
#[derive(Serialize, Default, Debug, PartialEq)]
pub struct Answer {
    text: Option<String>,
    /// In the place of what was selected.
    replace: Option<String>,
    summary: String,
    message: String,
}
#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Remark {
    message: String,
    start: usize,
    end: usize,
    #[serde(default)]
    fix: Option<String>,
}

fn language() -> String {
    UILANGUAGE.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
/// One line of plain text, without signs that turn the direction of the text around.
fn line(s: &str, most: usize) -> String {
    let hidden = |c: &char| !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let s: String = s.chars().filter(hidden).collect();
    crate::rules::summary::short(&s.split_whitespace().collect::<Vec<_>>().join(" "), most)
}

#[tauri::command]
pub(crate) fn extensions(state: State<AppState>) -> Res<Vec<Shown>> {
    let l = language();
    let shown = store::all(&state.db())?.into_iter().map(|i| {
        let mut about = package::read(&i.package).and_then(|files| manifest::read(&files, &l));
        if let Ok(Some(p)) = about.as_mut().map(|m| m.page.as_mut()) {
            p.slot = i.slot;
        }
        Shown {
            problem: about
                .as_ref()
                .err()
                .map_or(String::new(), |e| e.to_string()),
            id: i.id,
            on: i.on,
            log: i.log,
            places: i.places,
            about: about.ok(),
        }
    });
    Ok(shown.collect())
}
/// Shows what is in a file. Nothing is installed yet.
#[tauri::command]
pub(crate) async fn extension_choose(app: AppHandle) -> Res<Option<Manifest>> {
    use std::io::Read;
    use tauri_plugin_dialog::DialogExt;
    let path = match std::env::var_os("WIKIMANITAS_EXTENSION") {
        Some(p) if cfg!(debug_assertions) => Some(p.into()),
        _ => {
            let (send, receive) = tokio::sync::oneshot::channel();
            let files = app.dialog().file();
            files
                .add_filter("Extension", &["zip", "xpi", "js"])
                .pick_file(move |p| {
                    let _ = send.send(p);
                });
            receive
                .await
                .ok()
                .flatten()
                .and_then(|p| p.into_path().ok())
        }
    };
    let Some(path) = path else { return Ok(None) };
    let mut bytes = vec![];
    std::fs::File::open(path)
        .and_then(|f| f.take(package::MOST_ZIPPED + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("Cannot read the file: {e}"))?;
    let bytes = userscript::complete(bytes).await?;
    let m = manifest::read(&package::read(&bytes)?, &language())?;
    *CHOSEN.lock().unwrap_or_else(|e| e.into_inner()) = Some(bytes);
    Ok(Some(m))
}
/// Installs the package that `extension_choose` showed. Its scripts have to start without a mistake.
#[tauri::command]
pub(crate) async fn extension_install(state: State<'_, AppState>, id: String) -> Res<()> {
    let chosen = CHOSEN.lock().unwrap_or_else(|e| e.into_inner()).take();
    let bytes = chosen.ok_or("Choose the file again.")?;
    let (m, q) = question(&bytes, &json!({}), "", json!({}), CHECK_LIMIT)?;
    if m.id != id {
        return Err("Choose the file again.".into());
    }
    // An extension for pages needs a page: it cannot start in the engine.
    if m.page.is_none() {
        understood(&m.name, host::ask(&q).await?)?;
    }
    let _one = RUNNING.lock().await;
    store::install(&state.db(), &id, &bytes)
}
#[tauri::command]
pub(crate) fn extension_on(state: State<AppState>, id: String, on: bool) -> Res<()> {
    store::switch(&state.db(), &id, on)
}
#[tauri::command]
pub(crate) fn extension_places(state: State<AppState>, id: String, screens: bool) -> Res<()> {
    store::place(&state.db(), &id, screens)
}
#[tauri::command]
pub(crate) async fn extension_remove(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Res<()> {
    let _one = RUNNING.lock().await;
    store::remove(&state.db(), &id)?;
    sites::forget(&app, &id).await;
    Ok(())
}

fn question(
    package: &[u8],
    stored: &Value,
    event: &str,
    data: Value,
    limit: u64,
) -> Res<(Manifest, Question)> {
    let files = package::read(package)?;
    let m = manifest::read(&files, &language())?;
    let code = |s: &String| {
        (
            s.clone(),
            String::from_utf8_lossy(manifest::plain(&files[s])).into_owned(),
        )
    };
    let own: Value =
        serde_json::from_slice(manifest::plain(&files["manifest.json"])).unwrap_or_default();
    let storage = if allowed(&m, "storage") {
        stored
    } else {
        &Value::Null
    };
    let q = Question {
        scripts: m.scripts.iter().map(code).collect(),
        given: json!({"id": m.id, "manifest": own, "messages": m.messages, "language": language(), "storage": storage, "app": env!("CARGO_PKG_VERSION")}),
        event: event.into(),
        data,
        limit,
    };
    Ok((m, q))
}
fn allowed(m: &Manifest, permission: &str) -> bool {
    m.permissions.iter().any(|p| p == permission)
}
/// What the extension said, or why there is nothing.
fn understood(name: &str, r: Option<Reply>) -> Res<Reply> {
    let r = r.ok_or_else(|| format!("{name} took too long and was stopped."))?;
    match &r.error {
        Some(e) if e == "interrupted" || e.contains("Error: interrupted") => {
            Err(format!("{name} took too long and was stopped.").into())
        }
        Some(e) => Err(format!("{name} failed: {}", line(e, 300)).into()),
        None => Ok(r),
    }
}
fn wrong(name: &str) -> String {
    format!("{name} gave an answer that WikiManitas does not understand.")
}
/// The proposal or message of a command.
fn answer(m: &Manifest, v: &Value) -> Res<Answer> {
    let text = |k: &str| match &v[k] {
        Value::Null => Ok(None),
        Value::String(s) if s.len() <= MOST_TEXT => Ok(Some(s.replace("\r\n", "\n"))),
        _ => Err(wrong(&m.name)),
    };
    if !v.is_null() && !v.is_object() {
        return Err(wrong(&m.name).into());
    }
    let a = Answer {
        text: text("text")?,
        replace: text("replace")?,
        summary: line(&text("summary")?.unwrap_or_default(), 200),
        message: line(&text("message")?.unwrap_or_default(), 1000),
    };
    let proposes = a.text.is_some() || a.replace.is_some();
    if (a.text.is_some() && a.replace.is_some()) || (proposes && !allowed(m, "page.propose")) {
        return Err(wrong(&m.name).into());
    }
    Ok(a)
}
/// The remarks of a check about a text of `long` UTF-16 units.
fn remarks(m: &Manifest, v: &Value, long: usize) -> Res<Vec<Remark>> {
    if v.is_null() {
        return Ok(vec![]);
    }
    let mut all: Vec<Remark> = serde_json::from_value(v.clone()).map_err(|_| wrong(&m.name))?;
    all.truncate(MOST_REMARKS);
    for r in &mut all {
        let large = r.fix.as_ref().is_some_and(|x| x.len() > MOST_TEXT);
        if r.start > r.end || r.end > long || large {
            return Err(wrong(&m.name).into());
        }
        r.message = line(&r.message, 300);
        r.fix = r.fix.take().filter(|_| allowed(m, "page.propose"));
    }
    Ok(all)
}
/// Without the permission to read the page, an extension only gets what you selected.
fn seen(m: &Manifest, p: &Page) -> Value {
    if allowed(m, "page.read") {
        json!(p)
    } else {
        json!({"selection": p.selection})
    }
}

async fn run<T>(
    state: &AppState,
    id: &str,
    (event, what, limit): (&str, Value, u64),
    mut page: Page,
    read: impl Fn(&Manifest, &Value) -> Res<T>,
) -> Res<T> {
    let _one = RUNNING.lock().await;
    let (package, stored) = {
        let db = state.db();
        if page.wiki.is_empty() {
            page.wiki = db.settings()?.host();
        }
        store::fetch(&db, id)?
    };
    let (m, mut q) = question(&package, &stored, event, what, limit)?;
    q.data["page"] = seen(&m, &page);
    let mut r = host::ask(&q).await?;
    let log = r.as_ref().map(|r| r.log.join("\n")).unwrap_or_default();
    let data = r.as_mut().and_then(|r| r.storage.take());
    let result = understood(&m.name, r).and_then(|r| {
        let large = data
            .as_ref()
            .is_some_and(|d| d.to_string().len() > store::MOST_STORED);
        match (r.heard, large) {
            (false, _) => Err(wrong(&m.name).into()),
            (_, true) => Err(format!("{} wants to remember more than 1 MB.", m.name).into()),
            _ => read(&m, &r.result),
        }
    });
    let keep = data.filter(|_| result.is_ok() && allowed(&m, "storage"));
    let off = store::ran(&state.db(), id, result.is_ok(), &log, keep.as_ref())?;
    match result {
        Err(_) if off => Err(format!("{} failed three times in a row and is switched off. You can switch it on again in Settings.", m.name).into()),
        r => r,
    }
}
#[tauri::command]
pub(crate) async fn extension_run(
    state: State<'_, AppState>,
    id: String,
    command: String,
    page: Page,
) -> Res<Answer> {
    let what = ("commands.onRun", json!({"command": command}), COMMAND_LIMIT);
    run(&state, &id, what, page, answer).await
}
#[tauri::command]
pub(crate) async fn extension_check(
    state: State<'_, AppState>,
    id: String,
    check: String,
    page: Page,
) -> Res<Vec<Remark>> {
    let long = page.text.encode_utf16().count();
    let what = ("checks.onRun", json!({"check": check}), CHECK_LIMIT);
    run(&state, &id, what, page, |m, v| remarks(m, v, long)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(permissions: &[&str]) -> Manifest {
        Manifest {
            name: "Units".into(),
            permissions: permissions.iter().map(|p| p.to_string()).collect(),
            ..Default::default()
        }
    }
    #[test]
    fn only_answers_that_fit() {
        let m = with(&["page.propose"]);
        let a = answer(&m, &json!({"text": "a\r\nb", "summary": " x\n\u{202e}y "})).unwrap();
        assert_eq!(
            (a.text.as_deref(), a.summary.as_str()),
            (Some("a\nb"), "x y")
        );
        assert_eq!(answer(&m, &Value::Null).unwrap(), Answer::default());
        for v in [
            json!("x"),
            json!([]),
            json!({"text": 1}),
            json!({"text": "a", "replace": "b"}),
            json!({"text": "x".repeat(MOST_TEXT + 1)}),
        ] {
            assert!(answer(&m, &v).is_err());
        }
        assert!(answer(&with(&[]), &json!({"text": "a"})).is_err());
        assert!(answer(&with(&[]), &json!({"message": "a"})).is_ok());
    }
    #[test]
    fn remarks_stay_in_the_text() {
        let m = with(&["page.read"]);
        let one = |start: i64, end: i64| {
            remarks(
                &m,
                &json!([{"message": "a", "start": start, "end": end, "fix": "b"}]),
                5,
            )
        };
        assert_eq!(one(0, 5).unwrap()[0].fix, None);
        assert!(one(3, 2).is_err() && one(0, 6).is_err() && one(-1, 2).is_err());
        let many: Vec<Value> = (0..500)
            .map(|_| json!({"message": "a", "start": 0, "end": 0}))
            .collect();
        assert_eq!(remarks(&m, &json!(many), 5).unwrap().len(), MOST_REMARKS);
    }
    #[test]
    fn sees_only_what_is_allowed() {
        let p = Page {
            wiki: "w".into(),
            title: "t".into(),
            text: "secret".into(),
            selection: json!({"text": "s"}),
        };
        assert_eq!(seen(&with(&[]), &p), json!({"selection": {"text": "s"}}));
        assert_eq!(seen(&with(&["page.read"]), &p)["text"], "secret");
        let bytes = |m: &Value| {
            let f = manifest::tests::files(m);
            package::tests::zipped(
                &f.iter()
                    .map(|(k, v)| (k.as_str(), v.as_slice()))
                    .collect::<Vec<_>>(),
            )
        };
        let mut m = manifest::tests::example();
        let given = |m: &Value| {
            question(&bytes(m), &json!({"n": 1}), "x", json!({}), 1)
                .unwrap()
                .1
                .given
        };
        assert_eq!(given(&m)["storage"], json!({"n": 1}));
        m["permissions"] = json!([]);
        assert_eq!(given(&m)["storage"], Value::Null);
    }
}
