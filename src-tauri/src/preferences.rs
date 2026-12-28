//! Settings, the keychain, the open tabs and the language of the interface.
use crate::db::Settings;
use crate::state::AppState;
use crate::wiki::Wiki;
use crate::Res;
use crate::{db, templates};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::State;
// The store of Android itself, encrypted with a key that never leaves the device. The functions have the same names.
#[cfg(target_os = "android")]
use keyring_core as keyring;

/// Account name without the part after the @ of a bot password.
pub fn account(settings: &Settings) -> String {
    templates::name_from(settings.user.split('@').next().unwrap_or(""))
}

/// Open tabs, as JSON from the window. Only places, no page texts.
#[tauri::command]
pub(crate) fn tabs(state: State<AppState>) -> Res<Option<String>> {
    state.db().value("tabs")
}

#[tauri::command]
pub(crate) fn tabs_save(state: State<AppState>, tabs: String) -> Res<()> {
    state.db().set_value("tabs", &tabs)
}

/// Tabs that you keep as favourites, as JSON from the window.
#[tauri::command]
pub(crate) fn favourites(state: State<AppState>) -> Res<Option<String>> {
    state.db().value("favourites")
}

#[tauri::command]
pub(crate) fn favourites_save(state: State<AppState>, favourites: String) -> Res<()> {
    state.db().set_value("favourites", &favourites)
}

// Secrets are in the keychain of the operating system, never in the database.
// Those of the Wikipedia accounts are in accounts.rs.
pub(crate) const SECRETS: [(&str, &str); 3] = [
    ("anthropic", "WIKIMANITAS_API_KEY"),
    ("openai", "WIKIMANITAS_OPENAI_KEY"),
    ("openrouter", "WIKIMANITAS_OPENROUTER_KEY"),
];

pub(crate) fn secret(name: &str) -> String {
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
pub(crate) fn secret_status() -> HashMap<&'static str, bool> {
    SECRETS
        .iter()
        .map(|g| (g.0, !secret(g.0).is_empty()))
        .collect()
}

#[tauri::command(async)]
pub(crate) fn secret_set(name: String, value: String) -> Res<()> {
    if !SECRETS.iter().any(|g| g.0 == name) {
        return Err("Unknown secret".into());
    }
    keychain_set(&name, &value)
}

/// Up to 0.17 you could enter keys of archive.org. Nothing uses them any more, so they do not stay behind.
pub(crate) fn forget_archive_keys() {
    for name in ["archive_access", "archive_secret"] {
        let _ = keychain_set(name, "");
    }
}

/// Stores a value in the keychain; an empty value deletes it.
pub(crate) fn keychain_set(name: &str, value: &str) -> Res<()> {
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
pub(crate) fn settings(state: State<AppState>) -> Res<Settings> {
    state.db().settings()
}

/// With another default wiki: what the app must know about it, and the old one, so that its tabs and tasks stay within reach.
async fn new_home(old: &Settings, new: &Settings) -> Res<Vec<db::WikiChoice>> {
    // `changed` keeps nothing of the wiki in memory, so both names come from the address.
    let (was, host) = (old.host(), new.host());
    let mut found = vec![];
    if was == host || db::wikihost(&host).as_ref() != Some(&host) {
        return Ok(found);
    }
    for (h, bot) in [(host, true), (was, old.botflag)] {
        if db::wikihost(&h).as_ref() != Some(&h) || new.wikis.iter().any(|w| w.host == h) {
            continue;
        }
        let info = Wiki::new(&new.api_from(&h), &new.user)?
            .wikifacts()
            .await
            .map_err(|e| format!("{h} cannot be reached. {e}"))?;
        found.push(db::WikiChoice {
            host: h,
            bot,
            ..info
        });
    }
    Ok(found)
}

#[tauri::command]
pub(crate) async fn save_settings(
    state: State<'_, AppState>,
    updated: serde_json::Map<String, serde_json::Value>,
) -> Res<()> {
    let old = state.db().settings()?;
    let home = old.changed(updated.clone())?;
    let facts = new_home(&old, &home).await?;
    // Only what the screen sends changes: another screen may have changed the rest in the meantime.
    let db = state.db();
    let mut updated = db.settings()?.changed(updated)?;
    for w in facts {
        if !updated.wikis.iter().any(|x| x.host == w.host) {
            updated.wikis.push(w);
        }
    }
    updated.move_sentences(&db.settings()?);
    let u = url::Url::parse(&updated.api_url).map_err(|_| "Invalid API address")?;
    if u.scheme() != "https" && !cfg!(debug_assertions) {
        return Err("The API address must start with https.".into());
    }
    updated.categories.retain(|c| !c.trim().is_empty());
    updated.words.retain(|c| !c.trim().is_empty());
    // Claude Code, Codex, GitHub Copilot and Ollama do not exist for Android.
    let fallback_route = if cfg!(mobile) { "api" } else { "claude_code" };
    let here = ["codex", "copilot", "ollama"].contains(&updated.ai_route.as_str()) && !cfg!(mobile);
    if !here && !["api", "openai", "openrouter", "none"].contains(&updated.ai_route.as_str()) {
        updated.ai_route = fallback_route.into();
    }
    updated
        .wikis
        .retain(|w| db::wikihost(&w.host).as_ref() == Some(&w.host));
    updated.agreements.retain(|_, a| !a.trim().is_empty());
    for a in updated.agreements.values_mut() {
        *a = a.chars().take(4000).collect();
    }
    updated.toolbar.truncate(200);
    updated.toolbar_off.truncate(200);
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

/// The categories and signal words for outdated sentences on a wiki.
#[tauri::command]
pub(crate) fn sentence_choice(state: State<AppState>, wiki: String) -> Res<db::SentenceChoice> {
    Ok(state.db().settings()?.for_wiki(&wiki)?.sentence_choice())
}

#[tauri::command]
pub(crate) fn sentence_choice_save(
    state: State<AppState>,
    wiki: String,
    choice: db::SentenceChoice,
) -> Res<()> {
    let db = state.db();
    let mut settings = db.settings()?;
    // An unknown wiki is an error.
    settings.for_wiki(&wiki)?;
    settings.set_sentence_choice(&wiki, choice);
    db.save_settings(&settings)
}

/// The language of the screens. The AI writes its explanation for the editor in it; everything for Wikipedia stays Dutch.
pub(crate) static UILANGUAGE: Mutex<String> = Mutex::new(String::new());

/// Adds a Wikimedia wiki after checking that it exists. Returns its name.
#[tauri::command]
pub(crate) async fn wiki_add(state: State<'_, AppState>, wiki: String) -> Res<String> {
    add_wiki(&state, &wiki).await
}
pub(crate) async fn add_wiki(state: &AppState, wiki: &str) -> Res<String> {
    let mut i = state.db().settings()?;
    let host = db::wikihost(wiki).ok_or("This is not a Wikimedia wiki. Give a language code such as en, or an address such as commons.wikimedia.org.")?;
    if host == i.host() || i.wikis.iter().any(|w| w.host == host) {
        return Ok(host);
    }
    let info = Wiki::new(&i.api_from(&host), &i.user)?
        .wikifacts()
        .await
        .map_err(|e| format!("{host} cannot be reached. {e}"))?;
    // The answer took a while: something else may have been saved in the meantime.
    let db = state.db();
    i = db.settings()?;
    if !i.wikis.iter().any(|w| w.host == host) {
        i.wikis.push(db::WikiChoice {
            host: host.clone(),
            ..info
        });
        db.save_settings(&i)?;
    }
    Ok(host)
}

#[tauri::command]
pub(crate) fn uilanguage(language: String) {
    *UILANGUAGE.lock().unwrap_or_else(|e| e.into_inner()) = language;
}
