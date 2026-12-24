pub mod accounts;
pub mod ai;
pub mod archive;
pub mod article;
pub mod assessment;
pub mod awb;
pub mod backup;
pub mod bz2;
pub mod check;
pub mod cite;
pub mod claude_code;
pub mod db;
pub mod disambig;
pub mod dump;
pub mod history;
pub mod iabot;
pub mod ideas;
pub mod images;
pub mod links;
pub mod listtools;
pub mod merge;
pub mod oauth;
pub mod pageaction;
pub mod power;
pub mod problemlist;
pub mod program;
pub mod proposal;
pub mod quarry;
pub mod risk;
pub mod rules;
pub mod scan;
pub mod source;
pub mod templatehelp;
pub mod templates;
pub mod tidy;
pub mod translate;
pub mod update;
pub mod vandal;
pub mod wiki;
pub mod workbench;
// The store of Android itself, encrypted with a key that never leaves the device. The functions have the same names.
#[cfg(target_os = "android")]
use keyring_core as keyring;
pub mod wdwrite;
pub mod wikidata;

use db::{Db, Item, Settings};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::{AppHandle, Emitter, Manager, State};
use wiki::{Storage, Wiki};

type Res<T> = Result<T, String>;

pub struct AppState {
    db: Mutex<Db>,
    busy: AtomicBool,
    stop: AtomicBool,
    saving: tokio::sync::Mutex<()>,
    workdir: std::path::PathBuf,
    /// Logged-in session, with the details it applies to. In memory only.
    session: tokio::sync::Mutex<Sessions>,
    /// Stops the attempt to log in that is waiting for the browser.
    login: Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
    /// Titles that still have to be filled in in IABot's window.
    iabot: Mutex<Vec<String>>,
    /// Query that still has to be filled in in Quarry's window: the SQL and the database.
    quarry: Mutex<Option<(String, String)>>,
    last: Mutex<Option<std::time::Instant>>,
    stopswitch: Mutex<Option<Stopswitch>>,
}
#[derive(Default)]
struct Sessions {
    wikis: HashMap<String, Arc<Wiki>>,
    /// Access token per account that logged in through the browser; it works on every wiki.
    tokens: HashMap<String, oauth::Token>,
}
impl Sessions {
    fn clear(&mut self) {
        self.wikis.clear();
        self.tokens.clear();
    }
}
impl AppState {
    fn db(&self) -> MutexGuard<'_, Db> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }
    async fn logged_in(&self, i: &Settings) -> Res<Arc<Wiki>> {
        if oauth::is(&i.user) {
            return self.with_permission(i).await;
        }
        let ww = accounts::password(i);
        let key = format!("{}\n{}\n{}\n{ww}", i.api_url, i.watch, i.user);
        let mut s = self.session.lock().await;
        if let Some(w) = s.wikis.get(&key) {
            return Ok(w.clone());
        }
        let w = Arc::new(Wiki::new(&i.api_url, &i.user)?.watching(&i.watch));
        w.login(&i.user, &ww).await?;
        s.wikis.insert(key, w.clone());
        Ok(w)
    }
    /// For an account that logged in through the browser. The lock on the sessions makes sure that only one renews.
    async fn with_permission(&self, i: &Settings) -> Res<Arc<Wiki>> {
        let login = i.user.trim();
        let key = format!("{}\n{}\n{login}", i.api_url, i.watch);
        let mut s = self.session.lock().await;
        let token = match s.tokens.get(login).filter(|t| t.valid()) {
            Some(t) => {
                if let Some(w) = s.wikis.get(&key) {
                    return Ok(w.clone());
                }
                t.clone()
            }
            None => {
                let suffix = format!("\n{login}");
                s.wikis.retain(|k, _| !k.ends_with(&suffix));
                let t = accounts::renew(login).await?;
                s.tokens.insert(login.into(), t.clone());
                t
            }
        };
        // The token never goes to a wiki that did not give it.
        if accounts::permission(login)?.base != oauth::base(&i.api_url)? {
            return Err("This account belongs to another wiki. Log in again for this one.".into());
        }
        let w = Arc::new(Wiki::allowed(&i.api_url, login, token.access)?.watching(&i.watch));
        s.wikis.insert(key, w.clone());
        Ok(w)
    }
    /// How long until the pause between two edits is over.
    fn turn_in(&self, i: &Settings) -> std::time::Duration {
        let last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        last.map_or(Default::default(), |t| {
            std::time::Duration::from_secs(i.pause).saturating_sub(t.elapsed())
        })
    }
    /// Keeps the configured pause between two edits.
    async fn wait_turn(&self, i: &Settings) {
        tokio::time::sleep(self.turn_in(i)).await;
        *self.last.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::time::Instant::now());
    }
    /// Refuses to save while there is an unread message on the talk page.
    async fn verify_stopswitch(&self, i: &Settings, w: &Wiki) -> Res<()> {
        if !i.stopswitch {
            return Ok(());
        }
        let current = || {
            self.stopswitch
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone()
        };
        if let Some(n) = current() {
            return Err(n.text);
        }
        let account = account(i);
        let key = format!("talk:{}:{account}", i.api_url);
        let (rev, who, what) = w.last_revision(&format!("User talk:{account}")).await?;
        let seen = self.db().value(&key)?.and_then(|s| s.parse::<i64>().ok());
        // The first time, the current state is the starting point.
        if seen.is_none() || who == account {
            return self.db().set_value(&key, &rev.to_string());
        }
        if seen == Some(rev) {
            return Ok(());
        }
        let text = format!(
            "Stopped: {} wrote on your talk page{}{}.",
            if who.is_empty() { "?" } else { &who },
            i.other
                .as_ref()
                .map_or(String::new(), |a| format!(" ({})", a.host)),
            if what.is_empty() {
                String::new()
            } else {
                format!(" ({what})")
            }
        );
        *self.stopswitch.lock().unwrap_or_else(|e| e.into_inner()) = Some(Stopswitch {
            key,
            revision: rev,
            text: text.clone(),
            wiki: i.host(),
        });
        Err(text)
    }
    fn start(&self) -> Res<Busy<'_>> {
        if self.busy.swap(true, SeqCst) {
            return Err("A task is already running.".into());
        }
        self.stop.store(false, SeqCst);
        Ok(Busy(self))
    }
}
#[derive(Clone, Serialize)]
pub struct Stopswitch {
    key: String,
    revision: i64,
    text: String,
    wiki: String,
}
pub struct Busy<'a>(&'a AppState);
impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.busy.store(false, SeqCst);
    }
}

#[derive(Clone, Serialize)]
struct Progress {
    text: String,
    ready: usize,
    total: usize,
}
/// Something that took a while is finished: the button in the taskbar asks for attention if you are in another program.
fn finished(app: &AppHandle) {
    #[cfg(mobile)]
    let _ = app;
    #[cfg(desktop)]
    if let Some(w) = app
        .get_webview_window("main")
        .filter(|w| !w.is_focused().unwrap_or(true))
    {
        let _ = w.request_user_attention(Some(tauri::UserAttentionType::Informational));
    }
}
fn report(app: &AppHandle, text: String, ready: usize, total: usize) {
    let _ = app.emit("progress", Progress { text, ready, total });
}

/// Account name without the part after the @ of a bot password.
pub fn account(i: &Settings) -> String {
    templates::name_from(i.user.split('@').next().unwrap_or(""))
}

/// Open tabs, as JSON from the window. Only places, no page texts.
#[tauri::command]
fn tabs(s: State<AppState>) -> Res<Option<String>> {
    s.db().value("tabs")
}
#[tauri::command]
fn tabs_save(s: State<AppState>, tabs: String) -> Res<()> {
    s.db().set_value("tabs", &tabs)
}
#[tauri::command]
fn stopswitch(s: State<AppState>) -> Option<Stopswitch> {
    s.stopswitch
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}
#[tauri::command]
fn stopswitch_reset(s: State<AppState>) -> Res<()> {
    if let Some(n) = s
        .stopswitch
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
    {
        s.db().set_value(&n.key, &n.revision.to_string())?;
    }
    Ok(())
}
#[derive(Serialize)]
struct Message {
    title: String,
    who: String,
    what: String,
}
/// A new message on the talk page of the account for edits by hand, on the home wiki.
#[tauri::command]
async fn message(s: State<'_, AppState>) -> Res<Option<Message>> {
    let i = s.db().settings()?.as_main_account();
    if i.user.trim().is_empty() {
        return Ok(None);
    }
    let w = s.logged_in(&i).await?;
    if !w.has_message().await? {
        return Ok(None);
    }
    let title = format!("User talk:{}", account(&i));
    let (_, who, what) = w.last_revision(&title).await?;
    Ok(Some(Message { title, who, what }))
}
#[tauri::command]
async fn message_read(s: State<'_, AppState>) -> Res<()> {
    let i = s.db().settings()?.as_main_account();
    s.logged_in(&i).await?.message_read().await
}
pub const QUARRY: &str = "https://quarry.wmcloud.org";

#[tauri::command]
fn open_address(
    app: AppHandle,
    s: State<AppState>,
    what: String,
    wiki: Option<String>,
    source: Option<String>,
) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let from = s
        .stopswitch
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|n| n.wiki.clone())
        .filter(|_| what == "talk")
        .unwrap_or_default();
    let i = s.db().settings()?.for_wiki(if what == "dumps" {
        wiki.as_deref().unwrap_or("")
    } else {
        &from
    })?;
    let mut u = url::Url::parse(&i.api_url.replace("api.php", "index.php"))
        .map_err(|_| "Invalid API address")?;
    match what.as_str() {
        "talk" => {
            u.query_pairs_mut()
                .append_pair("title", &format!("User talk:{}", account(&i)));
        }
        "botpasswords" => {
            u.query_pairs_mut()
                .append_pair("title", "Special:BotPasswords");
        }
        "oauth" => u = oauth::register(&i.api_url)?,
        "dumps" => {
            u = url::Url::parse(&format!("https://dumps.wikimedia.org/{}/", i.site()))
                .map_err(|_| "Unknown address")?
        }
        "release" => {
            u = url::Url::parse(&format!("{}/latest", update::RELEASES))
                .map_err(|_| "Unknown address")?
        }
        "quarry" => {
            u = url::Url::parse(
                &quarry::Source::parse(source.as_deref().unwrap_or(""))
                    .map_or(format!("{QUARRY}/query/new"), |b| b.address()),
            )
            .map_err(|_| "Unknown address")?
        }
        _ => return Err("Unknown address".into()),
    }
    app.opener()
        .open_url(u.as_str(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Opens a page (view), history or diff of Wikipedia in the browser.
#[tauri::command]
fn open_wiki(
    app: AppHandle,
    s: State<AppState>,
    wiki: Option<String>,
    title: String,
    diff: Option<i64>,
    old: Option<i64>,
    view: Option<bool>,
) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let mut u = url::Url::parse(
        &s.db()
            .settings()?
            .for_wiki(wiki.as_deref().unwrap_or(""))?
            .api_url
            .replace("api.php", "index.php"),
    )
    .map_err(|_| "Invalid API address")?;
    {
        let mut q = u.query_pairs_mut();
        match (diff, old) {
            (Some(d), Some(o)) => {
                q.append_pair("diff", &d.to_string())
                    .append_pair("oldid", &o.to_string());
            }
            (Some(d), None) => {
                q.append_pair("diff", &d.to_string());
            }
            _ if view == Some(true) => {
                q.append_pair("title", &title);
            }
            _ => {
                q.append_pair("title", &title)
                    .append_pair("action", "history");
            }
        }
    }
    app.opener()
        .open_url(u.as_str(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Opens the translated source revision or the Wikidata item in the browser.
#[tauri::command]
fn open_source(app: AppHandle, language: String, rev: i64, wikidata: String) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let ok = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let u = if ok(&wikidata) {
        format!("https://www.wikidata.org/wiki/{wikidata}")
    } else if ok(&language) {
        format!("https://{language}.wikipedia.org/w/index.php?oldid={rev}")
    } else {
        return Err("Invalid link".into());
    };
    app.opener()
        .open_url(u, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn choose_dump(app: AppHandle, s: State<'_, AppState>) -> Res<Option<String>> {
    use tauri_plugin_dialog::DialogExt;
    let (send, receive) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .add_filter("Database dump", &["bz2", "xml"])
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
    let p = p.display().to_string();
    let db = s.db();
    let mut i = db.settings()?;
    i.dump_path = p.clone();
    db.save_settings(&i)?;
    Ok(Some(p))
}

/// Searches a dump. With `task` the titles go into that task, otherwise they become candidate sentences.
#[tauri::command]
async fn dump_search(
    app: AppHandle,
    s: State<'_, AppState>,
    task: Option<i64>,
    question: dump::Question,
) -> Res<String> {
    let _busy = s.start()?;
    let mut i = s.db().settings()?;
    if i.dump_path != question.path {
        i.dump_path = question.path.clone();
        s.db().save_settings(&i)?;
    }
    report(&app, "Opening dump".into(), 0, 0);
    let year = chrono::Datelike::year(&chrono::Local::now());
    // The task as it is saved now, to find only pages that it would change.
    let trial = match task.filter(|_| question.changed) {
        Some(id) => Some(workbench::dry(&s, id)?),
        None => None,
    };
    let (words, app2) = (i.words.clone(), app.clone());
    let (hits, n, stopped) = tauri::async_runtime::spawn_blocking(move || {
        let s = app2.state::<AppState>();
        let last = std::cell::Cell::new(std::time::Instant::now());
        dump::search_dump(
            &question,
            task.is_none().then_some(&words[..]),
            year,
            trial.as_ref(),
            |done, total, n, t| {
                if last.get().elapsed().as_millis() > 300 {
                    last.set(std::time::Instant::now());
                    report(
                        &app2,
                        format!(
                            "{n} pagina's gelezen, {t} gevonden, {}%",
                            done * 100 / total.max(1)
                        ),
                        (done * 100 / total.max(1)) as usize,
                        100,
                    );
                }
                !s.stop.load(SeqCst)
            },
        )
    })
    .await
    .map_err(|e| e.to_string())??;
    let before = if stopped { "Stopped. " } else { "" };
    if let Some(id) = task {
        let titles: Vec<String> = hits.into_iter().map(|t| t.title).collect();
        let k = workbench::add_titles_to(&s, id, &titles)?;
        return Ok(format!(
            "{before}{n} pages read, {} found, {k} new in the list.",
            titles.len()
        ));
    }
    let mut k = 0;
    for t in &hits {
        for v in &t.sentences {
            k += s.db().add_to(t.id, &t.title, "Database dump", v)? as usize;
        }
    }
    Ok(format!("{before}{n} pages read, {k} new candidates."))
}

// Secrets are in the keychain of the operating system, never in the database.
// Those of the Wikipedia accounts are in accounts.rs.
const SECRETS: [(&str, &str); 3] = [
    ("anthropic", "WIKIMANITAS_API_KEY"),
    ("archive_access", "WIKIMANITAS_ARCHIVE_ACCESS"),
    ("archive_secret", "WIKIMANITAS_ARCHIVE_SECRET"),
];
fn secret(name: &str) -> String {
    let env = SECRETS
        .iter()
        .find(|g| g.0 == name)
        .and_then(|g| std::env::var(g.1).ok());
    env.or_else(|| {
        keyring::Entry::new("wikimanitas", name)
            .ok()?
            .get_password()
            .ok()
    })
    .unwrap_or_default()
}

#[tauri::command(async)]
fn secret_status() -> HashMap<&'static str, bool> {
    SECRETS
        .iter()
        .map(|g| (g.0, !secret(g.0).is_empty()))
        .collect()
}
#[tauri::command(async)]
fn secret_set(name: String, value: String) -> Res<()> {
    if !SECRETS.iter().any(|g| g.0 == name) {
        return Err("Unknown secret".into());
    }
    keychain_set(&name, &value)
}
/// Stores a value in the keychain; an empty value deletes it.
fn keychain_set(name: &str, value: &str) -> Res<()> {
    let e = keyring::Entry::new("wikimanitas", name).map_err(|e| format!("Keychain: {e}"))?;
    let value = value.trim();
    if value.is_empty() {
        return match e.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(format!("Keychain: {e}")),
        };
    }
    e.set_password(value).map_err(|e| format!("Keychain: {e}"))
}

#[tauri::command]
fn settings(s: State<AppState>) -> Res<Settings> {
    s.db().settings()
}
#[tauri::command]
fn save_settings(
    s: State<AppState>,
    updated: serde_json::Map<String, serde_json::Value>,
) -> Res<()> {
    // Only what the screen sends changes: another screen may have changed the rest in the meantime.
    let db = s.db();
    let mut updated = db.settings()?.changed(updated)?;
    let u = url::Url::parse(&updated.api_url).map_err(|_| "Invalid API address")?;
    if u.scheme() != "https" && !cfg!(debug_assertions) {
        return Err("The API address must start with https.".into());
    }
    updated.categories.retain(|c| !c.trim().is_empty());
    updated.words.retain(|c| !c.trim().is_empty());
    // Claude Code does not exist for Android.
    if cfg!(mobile) {
        updated.ai_route = "api".into();
    } else if updated.ai_route != "api" {
        updated.ai_route = "claude_code".into();
    }
    let fallback = updated.host();
    updated
        .wikis
        .retain(|w| w.host != fallback && db::wikihost(&w.host).as_ref() == Some(&w.host));
    updated.depth = updated.depth.min(5);
    updated.per_round = updated.per_round.clamp(1, 100);
    updated.searches = updated.searches.min(10);
    updated.pause = updated.pause.min(300);
    for g in [
        &mut updated.price_in,
        &mut updated.price_out,
        &mut updated.max_cost,
    ] {
        *g = if g.is_finite() {
            g.clamp(0.0, 10_000.0)
        } else {
            0.0
        };
    }
    updated.max_articles = updated.max_articles.clamp(1, 50_000);
    db.save_settings(&updated)
}
#[tauri::command]
fn list(s: State<AppState>, status: String) -> Res<Vec<Item>> {
    s.db().list(&status, 500)
}
#[tauri::command]
fn counts(s: State<AppState>) -> Res<HashMap<String, i64>> {
    s.db().counts()
}
#[tauri::command]
fn stop(s: State<AppState>) {
    s.stop.store(true, SeqCst);
}

#[tauri::command]
async fn find(app: AppHandle, s: State<'_, AppState>) -> Res<String> {
    let _busy = s.start()?;
    let i = s.db().settings()?;
    let w = Wiki::new(&i.api_url, &i.user)?;
    let year = chrono::Datelike::year(&chrono::Local::now());
    let (mut seen, mut updated, mut errors) = (HashSet::new(), 0, vec![]);
    let n = i.categories.len().max(1);
    // Each start category gets its own share, so that the first does not use up everything.
    for (k, start) in i.categories.iter().enumerate() {
        let limit = i.max_articles * (k + 1) / n;
        report(
            &app,
            format!("Fetching subcategories of {start}"),
            seen.len(),
            i.max_articles,
        );
        let cats = match w.categories(start, i.depth, 1000).await {
            Ok(c) => c,
            Err(e) => {
                errors.push(e);
                continue;
            }
        };
        'cats: for cat in cats {
            let mut further = vec![];
            loop {
                if s.stop.load(SeqCst) {
                    return Ok(format!(
                        "Stopped. {updated} new candidates in {} articles.",
                        seen.len()
                    ));
                }
                if seen.len() >= limit {
                    break 'cats;
                }
                let ps = w.articles(&cat, &mut further).await?;
                for p in ps {
                    if seen.len() < limit && seen.insert(p.id) {
                        for v in scan::find(&p.text, &i.words, year) {
                            updated += s.db().add_to(p.id, &p.title, start, &v)? as usize;
                        }
                    }
                }
                report(
                    &app,
                    format!("{cat}: {updated} new candidates"),
                    seen.len(),
                    i.max_articles,
                );
                if further.is_empty() {
                    break;
                }
            }
        }
    }
    let base = format!("{updated} new candidates in {} articles.", seen.len());
    match (errors.is_empty(), seen.is_empty()) {
        (true, _) => Ok(base),
        (_, true) => Err(errors.join(" ")),
        _ => Ok(format!("{base} {}", errors.join(" "))),
    }
}

#[tauri::command]
async fn claude_status(s: State<'_, AppState>, path: String) -> Res<claude_code::Status> {
    claude_code::status(&claude_code::locate(&path)?, &s.workdir).await
}

/// The language of the screens. The AI writes its explanation for the editor in it; everything for Wikipedia stays Dutch.
static UILANGUAGE: Mutex<String> = Mutex::new(String::new());

/// Adds a Wikimedia wiki after checking that it exists. Returns its name.
#[tauri::command]
async fn wiki_add(s: State<'_, AppState>, wiki: String) -> Res<String> {
    let mut i = s.db().settings()?;
    let host = db::wikihost(&wiki).ok_or("This is not a Wikimedia wiki. Give a language code such as en, or an address such as commons.wikimedia.org.")?;
    if host == i.host() || i.wikis.iter().any(|w| w.host == host) {
        return Ok(host);
    }
    let info = Wiki::new(&i.api_from(&host), &i.user)?
        .wikifacts()
        .await
        .map_err(|e| format!("{host} cannot be reached. {e}"))?;
    i.wikis.push(db::WikiChoice {
        host: host.clone(),
        ..info
    });
    s.db().save_settings(&i)?;
    Ok(host)
}

#[tauri::command]
fn uilanguage(language: String) {
    *UILANGUAGE.lock().unwrap_or_else(|e| e.into_inner()) = language;
}

fn langrule(language: &str, other: Option<&db::WikiChoice>) -> String {
    let name = match language {
        "en" => "English",
        "zh" => "Chinese (simplified)",
        "hi" => "Hindi",
        "es" => "Spanish",
        "ar" => "Arabic",
        "fr" => "French",
        "bn" => "Bengali",
        "pt" => "Portuguese",
        "id" => "Indonesian",
        "ur" => "Urdu",
        "de" => "German",
        "ru" => "Russian",
        "ja" => "Japanese",
        "it" => "Italian",
        _ => "Dutch",
    };
    if let Some(a) = other {
        return format!("\n\nThis instruction is about {}, not about the Dutch Wikipedia. Follow the layout and customs of that wiki. The editor reads {name}: write answer, explanation, comment, doubts and why in {name}. Write everything that can end up on the wiki, such as wikitext, new sentences, reason and message, in the language of that wiki (language code {}).", a.host, a.language);
    }
    if name == "Dutch" {
        return String::new();
    }
    format!("\n\nThe editor reads {name}. Write these fields in {name}: answer, explanation, comment, doubts and why. All other fields can end up on Wikipedia and stay Dutch, such as wikitext, translation, new sentences, reason, message and description.")
}

/// The chosen AI route, optionally with the API as a follow-up when Claude Code reaches its limit.
pub struct Assistant {
    claude: Option<claude_code::ClaudeCode>,
    api: Option<ai::Ai>,
    quota: AtomicBool,
    model: String,
    max_tokens: u64,
    max_cost: f64,
    round: Mutex<ai::Usage>,
    other: Option<db::WikiChoice>,
    /// Usage that still has to go into the database.
    open: Mutex<Vec<(&'static str, ai::Usage)>>,
}
impl Assistant {
    fn tally(&self, route: &'static str, v: ai::Usage) {
        self.round
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .added(&v);
        self.open
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((route, v));
    }
    fn usage_line(&self) -> String {
        self.round.lock().unwrap_or_else(|e| e.into_inner()).text()
    }
    /// Writes the usage away and says whether the run must stop.
    fn book(&self, s: &AppState) -> Option<String> {
        let rows = std::mem::take(&mut *self.open.lock().unwrap_or_else(|e| e.into_inner()));
        for (route, v) in rows.iter().filter(|r| r.1.tokens() > 0) {
            let _ = s.db().0.execute(
                "INSERT INTO usage(route,model,input,output,find,cost) VALUES(?1,?2,?3,?4,?5,?6)",
                rusqlite::params![
                    route,
                    self.model,
                    v.input as i64,
                    v.output as i64,
                    v.find as i64,
                    v.cost
                ],
            );
        }
        let r = *self.round.lock().unwrap_or_else(|e| e.into_inner());
        if (self.max_tokens > 0 && r.tokens() >= self.max_tokens)
            || (self.max_cost > 0.0 && r.cost >= self.max_cost)
        {
            return Some(format!(
                "Your limit per round has been reached ({}).",
                r.text()
            ));
        }
        None
    }
    fn new(i: &Settings, workdir: &std::path::Path) -> Res<Self> {
        let via_claude = i.ai_route != "api" && !cfg!(mobile);
        if i.max_cost > 0.0
            && (!via_claude || i.fallback_api)
            && (i.price_in <= 0.0 || i.price_out <= 0.0)
        {
            return Err("Enter the price per million tokens in Settings; without a price the cost limit cannot work.".into());
        }
        let claude = via_claude
            .then(|| claude_code::locate(&i.claude_path))
            .transpose()?
            .map(|path| claude_code::ClaudeCode {
                path,
                workdir: workdir.into(),
                model: i.model.clone(),
                searches: i.searches,
            });
        let api = (!via_claude || i.fallback_api).then(|| ai::Ai {
            base: std::env::var("ANTHROPIC_BASE_URL")
                .unwrap_or_else(|_| "https://api.anthropic.com".into()),
            key: secret("anthropic"),
            model: i.model.clone(),
            searches: i.searches,
            price_in: i.price_in,
            price_out: i.price_out,
        });
        Ok(Self {
            other: i.other.clone(),
            claude,
            api,
            quota: false.into(),
            model: i.model.clone(),
            max_tokens: i.max_tokens,
            max_cost: i.max_cost,
            round: Default::default(),
            open: Default::default(),
        })
    }
    async fn question(
        &self,
        system: &str,
        text: &str,
        schema: &serde_json::Value,
    ) -> Res<(serde_json::Value, &'static str)> {
        self.ask(system, text, schema, None).await
    }
    /// Like question, but the AI can also look up and make archive links. Those it was given are added to `archived`.
    async fn question_archive(
        &self,
        system: &str,
        text: &str,
        schema: &serde_json::Value,
        archived: &Mutex<Vec<String>>,
    ) -> Res<serde_json::Value> {
        Ok(self.ask(system, text, schema, Some(archived)).await?.0)
    }
    async fn ask(
        &self,
        system: &str,
        text: &str,
        schema: &serde_json::Value,
        archived: Option<&Mutex<Vec<String>>>,
    ) -> Res<(serde_json::Value, &'static str)> {
        let system = &format!(
            "{system}{}",
            langrule(
                &UILANGUAGE.lock().unwrap_or_else(|e| e.into_inner()),
                self.other.as_ref()
            )
        );
        if let (Some(c), false) = (&self.claude, self.quota.load(SeqCst)) {
            match c.question(system, text, schema, archived).await {
                Ok((o, t)) => {
                    self.tally("Claude Code", t);
                    return Ok((o, "Claude Code"));
                }
                Err(ai::Failure::Quota(_)) if self.api.is_some() => self.quota.store(true, SeqCst),
                Err(ai::Failure::Quota(m) | ai::Failure::Different(m)) => return Err(m),
            }
        }
        let mut t = ai::Usage::default();
        let o = self
            .api
            .as_ref()
            .ok_or("No AI route set up")?
            .question(system, text, schema, &mut t, archived)
            .await;
        self.tally("Anthropic API", t);
        Ok((o?, "Anthropic API"))
    }
}

async fn make_proposal(
    w: &Wiki,
    ai: &Assistant,
    mut it: Item,
    earlier: &[serde_json::Value],
) -> Res<Item> {
    let today = chrono::Local::now().date_naive();
    // The sentence may have disappeared by now, especially if it came from an older dump. That saves an AI question.
    let still = w
        .pages(std::slice::from_ref(&it.title))
        .await?
        .first()
        .is_some_and(|(_, p)| p.text.matches(&it.sentence).count() == 1);
    if !still {
        it.status = "conflict".into();
        it.note = "This sentence is no longer like this in the article.".into();
        return Ok(it);
    }
    if it.added.is_none() {
        it.added = w.redate(&it.title, &it.anchor).await.unwrap_or(None);
    }
    let question = ai::questiontext(
        &ai::Sentence {
            title: &it.title,
            paragraph: &it.paragraph,
            sentence: &it.sentence,
            signal: &it.signal,
            added: it.added.as_deref().and_then(|t| t.get(..10)),
            today: &today.to_string(),
        },
        earlier,
    );
    let (o, origin) = ai.question(ai::SYSTEM, &question, &ai::schema()).await?;
    let o: ai::Verdict =
        serde_json::from_value(o).map_err(|_| "The AI gave an unreadable answer")?;
    it.origin = origin.into();
    it.draft.clear();
    it.ai_new.clear();
    it.reject_reason.clear();
    it.reason = o.reason.clone();
    it.kind = o.kind.clone();
    it.note.clear();
    it.updated = o.new_sentence.trim().to_string();
    it.source_url = o.source_url.trim().into();
    it.source_title = o.source_title.clone();
    it.source_quote = o.source_quote.clone();
    it.source_error = None;
    it.summary = if o.kind == "date" {
        "Verouderde formulering tijdvast gemaakt"
    } else {
        "Verouderde informatie bijgewerkt"
    }
    .into();
    let usable = !it.updated.is_empty() && it.updated != it.sentence;
    it.status = match o.verdict.as_str() {
        "timeless" => "timeless",
        "outdated" if usable => "proposal",
        _ => "doubt",
    }
    .into();
    if it.status != "timeless" && usable && o.kind == "refresh" {
        let local = cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some();
        match source::verify(&it.source_url, &it.source_quote, local).await {
            Ok(()) => it.updated.push_str(&proposal::footnote(&o, today)),
            Err(e) => {
                it.source_error = Some(e);
                it.status = "doubt".into();
            }
        }
    }
    Ok(it)
}

#[tauri::command]
async fn make_proposals(app: AppHandle, s: State<'_, AppState>) -> Res<String> {
    let _busy = s.start()?;
    let i = s.db().settings()?;
    let ai = Assistant::new(&i, &s.workdir)?;
    let w = Wiki::new(&i.api_url, &i.user)?;
    let row = s.db().list("candidate", i.per_round)?;
    let (total, mut good) = (row.len(), 0);
    let earlier = if i.ai_learn {
        s.db().sentence_examples()?
    } else {
        vec![]
    };
    if total == 0 {
        return Err("There are no candidates. Search the categories first.".into());
    }
    for (k, it) in row.into_iter().enumerate() {
        if s.stop.load(SeqCst) {
            return Ok(format!(
                "Stopped after {k} sentences; {good} ready to review."
            ));
        }
        report(
            &app,
            format!("AI is judging {}, {}", it.title, ai.usage_line()),
            k,
            total,
        );
        let r = tokio::select! {
            r = make_proposal(&w, &ai, it, &earlier) => r,
            // Stopping also breaks off a running request or subprocess.
            _ = async { while !s.stop.load(SeqCst) { tokio::time::sleep(std::time::Duration::from_millis(150)).await } } => continue,
        };
        let full = ai.book(&s);
        let it = r.map_err(|e| format!("Stopped after {k} sentences. {e}"))?;
        good += (it.status == "proposal") as usize;
        s.db().save(&it)?;
        let _ = app.emit("refreshed", ());
        if let Some(m) = full.filter(|_| k + 1 < total) {
            return Ok(format!(
                "{} sentences assessed, {good} proposals ready. {m}",
                k + 1
            ));
        }
    }
    if s.stop.load(SeqCst) {
        return Ok(format!("Stopped; {good} proposals ready."));
    }
    let quota = if ai.quota.load(SeqCst) {
        " Claude Code's limit was reached; the rest went through the API."
    } else {
        ""
    };
    Ok(format!(
        "{total} sentences assessed, {good} proposals ready ({}).{quota}",
        ai.usage_line()
    ))
}

#[tauri::command]
fn verify(s: State<AppState>, id: i64, text: String) -> Res<Vec<String>> {
    let it = s.db().fetch(id)?;
    Ok(proposal::checks(
        &it.sentence,
        &text,
        &it.source_quote,
        it.added.as_deref(),
        it.kind == "refresh",
    ))
}

/// The only place where something is saved on Wikipedia: one item, after a click.
#[tauri::command]
async fn approve(s: State<'_, AppState>, id: i64, text: String, summary: String) -> Res<Item> {
    let _slot = s.saving.lock().await;
    let i = s.db().settings()?;
    let mut it = s.db().fetch(id)?;
    if !matches!(
        it.status.as_str(),
        "proposal" | "doubt" | "trial" | "conflict"
    ) {
        return Err("This proposal has already been handled.".into());
    }
    let text = text.trim();
    if text.is_empty() || text == it.sentence {
        return Err("The new sentence is empty or the same as the old one.".into());
    }
    if summary.trim().is_empty() {
        return Err("Fill in an edit summary.".into());
    }
    if it.ai_new.is_empty() && !it.updated.is_empty() && text != it.updated {
        it.ai_new = it.updated.clone();
    }
    it.draft.clear();
    it.updated = text.into();
    it.summary = summary.trim().into();
    it.note.clear();
    if i.testmode {
        it.status = "trial".into();
    } else {
        s.verify_stopswitch(&i, s.logged_in(&i).await?.as_ref())
            .await?;
        s.wait_turn(&i).await;
        let mut r = s
            .logged_in(&i)
            .await?
            .edit(
                it.page_id,
                &it.sentence,
                &it.updated,
                &it.summary,
                i.botflag,
            )
            .await;
        if matches!(&r, Err(e) if e == wiki::SESSION_EXPIRED) {
            s.session.lock().await.clear();
            r = s
                .logged_in(&i)
                .await?
                .edit(
                    it.page_id,
                    &it.sentence,
                    &it.updated,
                    &it.summary,
                    i.botflag,
                )
                .await;
        }
        match r? {
            Storage::Succeeded(r) => {
                it.status = "published".into();
                it.revision = Some(r);
            }
            Storage::Conflict(m) => {
                it.status = "conflict".into();
                it.note = m;
            }
        }
    }
    s.db().save(&it)?;
    Ok(it)
}

#[tauri::command]
fn reject_sentence(s: State<AppState>, id: i64, reason: String) -> Res<()> {
    let db = s.db();
    let mut it = db.fetch(id)?;
    if matches!(it.status.as_str(), "published" | "reverted") {
        return Err("This is already published; revert it on Wikipedia.".into());
    }
    it.status = "rejected".into();
    it.reject_reason = reason.trim().chars().take(300).collect();
    db.save(&it)
}
/// Puts a handled item back in the queue.
#[tauri::command]
fn requeue(s: State<AppState>, id: i64) -> Res<()> {
    let db = s.db();
    let mut it = db.fetch(id)?;
    if matches!(it.status.as_str(), "published" | "reverted") {
        return Err("This is already published.".into());
    }
    it.status = if it.updated.is_empty() {
        "candidate"
    } else if it.source_error.is_some() {
        "doubt"
    } else {
        "proposal"
    }
    .into();
    it.note.clear();
    db.save(&it)
}

/// Reverts one of your own edits, with one new attempt if the session expired.
async fn reverting(
    s: &AppState,
    mut i: Settings,
    page_id: i64,
    revision: i64,
    summary: &str,
    main: bool,
) -> Res<Storage> {
    if main {
        i = i.as_main_account();
    }
    if i.testmode {
        return Err("Turn off test mode first to revert an edit.".into());
    }
    let _slot = s.saving.lock().await;
    s.wait_turn(&i).await;
    // No stop switch here: after a complaint you want to be able to revert.
    let short: String = format!(
        "{}: {summary}",
        if i.other.is_some() {
            "Reverted own edit"
        } else {
            "Eigen bewerking teruggedraaid"
        }
    )
    .chars()
    .take(480)
    .collect();
    let r = s
        .logged_in(&i)
        .await?
        .revert_edit(page_id, revision, &short, i.botflag)
        .await;
    if matches!(&r, Err(e) if e == wiki::SESSION_EXPIRED) {
        s.session.lock().await.clear();
        return s
            .logged_in(&i)
            .await?
            .revert_edit(page_id, revision, &short, i.botflag)
            .await;
    }
    r
}

#[tauri::command]
async fn sentence_revert(s: State<'_, AppState>, id: i64) -> Res<String> {
    let mut it = s.db().fetch(id)?;
    let (Some(rev), true) = (it.revision.filter(|r| *r > 0), it.status == "published") else {
        return Err("Only a published edit can be reverted.".into());
    };
    let i = s.db().settings()?;
    match reverting(&s, i, it.page_id, rev, &it.summary, false).await? {
        Storage::Succeeded(r) => {
            it.status = "reverted".into();
            it.revision = Some(r);
            s.db().save(&it)?;
            Ok(format!("{}: reverted.", it.title))
        }
        Storage::Conflict(m) => Err(format!("{}: {m}", it.title)),
    }
}

#[tauri::command]
fn sentence_draft(s: State<AppState>, id: i64, draft: String) -> Res<()> {
    s.db().0.execute("UPDATE item SET draft=?2 WHERE id=?1 AND status IN ('proposal','doubt','trial','conflict')", rusqlite::params![id, draft]).map(|_| ()).map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct UsageRow {
    route: String,
    tokens: i64,
    find: i64,
    cost: f64,
}
/// Usage of this month per AI route.
#[tauri::command]
fn usage(s: State<AppState>) -> Res<Vec<UsageRow>> {
    let db = s.db();
    let mut q = db.0.prepare("SELECT route,sum(input+output),sum(find),sum(cost) FROM usage WHERE day>=date('now','localtime','start of month') GROUP BY route ORDER BY route").map_err(|e| e.to_string())?;
    let r = q
        .query_map([], |r| {
            Ok(UsageRow {
                route: r.get(0)?,
                tokens: r.get(1)?,
                find: r.get(2)?,
                cost: r.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string());
    r
}

#[tauri::command]
fn sentences_insight(s: State<AppState>) -> Res<workbench::Insight> {
    let db = s.db();
    let mut q = db.0.prepare("SELECT signal,status,ai_new<>'',title,reject_reason FROM item WHERE status IN ('trial','published','rejected','reverted') ORDER BY changed DESC").map_err(|e| e.to_string())?;
    let rows = q
        .query_map([], |r| {
            Ok((
                vec![r.get::<_, String>(0)?],
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
            ))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    // "zal in 2009" and "zal in 2011" belong to the same signal.
    let digits = regex::Regex::new(r"\b(?:19|20)\d\d\b").unwrap();
    Ok(workbench::Insight::out(rows.into_iter().map(
        |(v, a, b, c, d)| {
            (
                v.iter()
                    .map(|x| rules::short(&digits.replace_all(&x.to_lowercase(), "[jaar]"), 50))
                    .collect(),
                a,
                b,
                c,
                d,
            )
        },
    )))
}

/// Opens a link from an AI answer in the browser; only ordinary web addresses.
#[tauri::command]
fn open_web(app: AppHandle, url: String) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let u = url::Url::parse(&url).map_err(|_| "Invalid link")?;
    if !matches!(u.scheme(), "http" | "https") {
        return Err("Invalid link".into());
    }
    app.opener()
        .open_url(u.as_str(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn open_link(app: AppHandle, s: State<AppState>, id: i64, what: String) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let (it, i) = {
        let db = s.db();
        (db.fetch(id)?, db.settings()?)
    };
    let base = i.api_url.replace("api.php", "index.php");
    let u = match (what.as_str(), it.revision) {
        ("source", _) => it.source_url,
        ("edit", Some(r)) => format!("{base}?diff={r}"),
        ("history", _) => format!("{base}?curid={}&action=history", it.page_id),
        _ => format!("{base}?curid={}", it.page_id),
    };
    if !matches!(
        url::Url::parse(&u).map_err(|_| "Invalid link")?.scheme(),
        "http" | "https"
    ) {
        return Err("Invalid link".into());
    }
    app.opener()
        .open_url(u, None::<&str>)
        .map_err(|e| e.to_string())
}

fn stays(u: &url::Url) -> bool {
    match (u.scheme(), u.host_str()) {
        ("tauri", Some("localhost")) | ("http" | "https", Some("tauri.localhost")) => true,
        // The previews, that have no scripts.
        ("about", _) => matches!(u.path(), "blank" | "srcdoc"),
        ("http", Some("localhost")) => cfg!(debug_assertions),
        _ => false,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        // The main window only ever shows the app itself; a website opens in the browser. IABot and Quarry have a window of their own.
        .plugin(
            tauri::plugin::Builder::<_, ()>::new("stay")
                .on_navigation(|w, u| w.label() != "main" || stays(u))
                .build(),
        )
        .setup(|app| {
            let map = match std::env::var_os("WIKIMANITAS_DATA") {
                Some(p) => p.into(),
                None => app.path().app_data_dir()?,
            };
            std::fs::create_dir_all(&map)?;
            // Drafts and settings are for this user only.
            #[cfg(unix)]
            let _ =
                std::fs::set_permissions(&map, std::os::unix::fs::PermissionsExt::from_mode(0o700));
            let workdir = map.join("claude-workdir");
            std::fs::create_dir_all(&workdir)?;
            #[cfg(target_os = "android")]
            keyring::set_default_store(android_native_keyring_store::Store::new()?);
            let (db, place) = backup::open(&map);
            app.manage(place);
            accounts::take_over(&db);
            app.manage(AppState {
                db: Mutex::new(db),
                busy: false.into(),
                stop: false.into(),
                saving: Default::default(),
                workdir,
                session: Default::default(),
                login: Default::default(),
                last: Default::default(),
                stopswitch: Default::default(),
                iabot: Default::default(),
                quarry: Default::default(),
            });
            power::watch(app.handle().clone());
            backup::watch(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            secret_status,
            secret_set,
            claude_status,
            uilanguage,
            assessment::assess,
            assessment::assess_source,
            assessment::assess_ai,
            wiki_add,
            vandal::vandal_summary,
            settings,
            save_settings,
            list,
            counts,
            stop,
            find,
            make_proposals,
            verify,
            approve,
            reject_sentence,
            requeue,
            open_link,
            open_web,
            sentence_revert,
            sentence_draft,
            sentences_insight,
            usage,
            workbench::page_revert,
            workbench::page_draft,
            workbench::task_insight,
            backup::trouble,
            backup::backups,
            backup::backup_save,
            backup::backup_choose,
            backup::backup_restore,
            update::update_check,
            update::app_version,
            stopswitch,
            stopswitch_reset,
            message,
            message_read,
            open_address,
            choose_dump,
            dump_search,
            quarry::quarry_look,
            quarry::quarry_run,
            quarry::quarry_sql,
            workbench::problemlist_load,
            workbench::problemlist_finish,
            vandal::vandal_fetch,
            vandal::vandal_view,
            vandal::vandal_newer,
            vandal::vandal_preview,
            vandal::page_preview,
            vandal::vandal_contributions,
            vandal::vandal_user,
            wikidata::wd_item,
            wikidata::wd_find,
            wikidata::wd_check,
            wdwrite::wd_set,
            wdwrite::wd_new,
            wdwrite::wd_add,
            wdwrite::wd_revert,
            wdwrite::wd_candidates,
            wdwrite::wd_property,
            wdwrite::wd_compare,
            wikidata::wd_ai,
            templatehelp::template_find,
            templatehelp::template_info,
            templatehelp::template_spot,
            templatehelp::template_build,
            article::articles,
            article::article_new,
            article::article,
            article::article_save,
            article::article_delete,
            article::article_check,
            article::article_outline,
            article::article_source,
            article::article_source_set,
            article::article_source_delete,
            article::article_footnote,
            article::article_chat,
            article::article_proposal,
            article::article_translation,
            article::article_example,
            article::article_publish,
            translate::translate_new,
            translate::translations,
            translate::translation,
            translate::translate_save,
            translate::translate_title,
            translate::translate_delete,
            translate::translate_check,
            translate::translate_ai,
            translate::translate_example,
            translate::translate_publish,
            open_source,
            workbench::single_help,
            workbench::summaries,
            workbench::task_revert,
            workbench::storage,
            workbench::storage_cleanup,
            workbench::log,
            workbench::log_undone,
            vandal::vandal_ai,
            vandal::vandal_seen,
            vandal::vandal_revert,
            vandal::vandal_undo,
            vandal::vandal_thank,
            vandal::vandal_message,
            accounts::accounts,
            accounts::account_login,
            accounts::account_browser,
            templatehelp::title_find,
            check::check_text,
            check::check_titles,
            cite::cite,
            cite::cite_known,
            images::images_find,
            history::page_history,
            history::revision_text,
            ideas::idea_places,
            ideas::ideas_page,
            ideas::ideas_abroad,
            ideas::ideas_linked,
            workbench::list_remove,
            workbench::list_first,
            workbench::list_reverse,
            workbench::list_talk,
            listtools::list_choose,
            listtools::list_targets,
            listtools::list_last,
            listtools::list_purge,
            pageaction::page_action,
            power::computer_off,
            power::startup,
            workbench::page_rules,
            workbench::pages_again,
            workbench::page_text,
            workbench::rule_check,
            accounts::account_oauth,
            accounts::account_oauth_stop,
            accounts::account_check,
            accounts::account_use,
            accounts::account_remove,
            iabot::iabot_open,
            iabot::iabot_check,
            workbench::single_open,
            workbench::overview,
            open_wiki,
            tabs,
            tabs_save,
            workbench::typo_load,
            workbench::typo_info,
            workbench::list_combine,
            workbench::list_sort,
            workbench::list_split,
            workbench::tasks,
            workbench::task_new,
            workbench::task_save,
            workbench::task_delete,
            workbench::fixes,
            workbench::importfile,
            workbench::list_build,
            workbench::list_suggest,
            workbench::list_paste,
            workbench::list_filter,
            workbench::list_removed,
            workbench::list_restore,
            workbench::preparing,
            workbench::autosave,
            risk::rule_risk,
            workbench::trial,
            workbench::pages,
            workbench::page,
            workbench::page_notes,
            workbench::page_approve,
            workbench::page_status,
            workbench::example,
            workbench::open_page,
            workbench::exportfile
        ])
        .run(tauri::generate_context!())
        .expect("WikiManitas could not start");
}

#[cfg(test)]
mod language_tests {
    #[test]
    fn language_before_ai() {
        assert_eq!(super::langrule("nl", None), "");
        assert!(
            super::langrule("ur", None).contains("in Urdu")
                && super::langrule("ur", None).contains("stay Dutch")
        );
        let a = super::db::WikiChoice {
            host: "fr.wikipedia.org".into(),
            language: "fr".into(),
            ..Default::default()
        };
        let r = super::langrule("nl", Some(&a));
        assert!(
            r.contains("fr.wikipedia.org")
                && r.contains("in Dutch")
                && r.contains("language code fr")
        );
    }
}
