//! What the whole app shares while it runs: the database, the logged-in sessions and the stop switch.
use crate::db::{Db, Settings};
use crate::preferences::account;
use crate::wiki::Wiki;
use crate::Res;
use crate::{accounts, oauth};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::{AppHandle, Emitter, State};

pub struct AppState {
    pub(crate) db: Mutex<Db>,
    pub(crate) busy: AtomicBool,
    /// The task that the running work is about; 0 is none.
    pub(crate) working: AtomicI64,
    pub(crate) stop: AtomicBool,
    /// The running task waits before its next page, until you let it go on or stop it.
    pub(crate) paused: AtomicBool,
    pub(crate) saving: tokio::sync::Mutex<()>,
    pub(crate) workdir: std::path::PathBuf,
    /// Logged-in session, with the details it applies to. In memory only.
    pub(crate) session: tokio::sync::Mutex<Sessions>,
    /// Stops the attempt to log in that is waiting for the browser.
    pub(crate) login: Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
    /// Titles that still have to be filled in in IABot's window.
    pub(crate) iabot: Mutex<Vec<String>>,
    /// The address of IABot for the tab that is about to open.
    #[cfg_attr(mobile, allow(dead_code))]
    pub(crate) iabot_to: Mutex<Option<url::Url>>,
    /// Query that still has to be filled in in Quarry's window: the SQL and the database.
    pub(crate) quarry: Mutex<Option<(String, String)>>,
    pub(crate) last: Mutex<Option<std::time::Instant>>,
    pub(crate) stopswitch: Mutex<Option<Stopswitch>>,
}

#[derive(Default)]
pub(crate) struct Sessions {
    pub(crate) wikis: HashMap<String, Arc<Wiki>>,
    /// Access token per account that logged in through the browser; it works on every wiki.
    pub(crate) tokens: HashMap<String, oauth::Token>,
}

impl Sessions {
    pub(crate) fn clear(&mut self) {
        self.wikis.clear();
        self.tokens.clear();
    }
}

impl AppState {
    pub(crate) fn db(&self) -> MutexGuard<'_, Db> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub(crate) async fn logged_in(&self, settings: &Settings) -> Res<Arc<Wiki>> {
        if oauth::is(&settings.user) {
            return self.with_permission(settings).await;
        }
        let ww = accounts::password(settings);
        let key = format!(
            "{}\n{}\n{}\n{}\n{ww}",
            settings.api_url, settings.watch, settings.name_app, settings.user
        );
        let mut s = self.session.lock().await;
        if let Some(w) = s.wikis.get(&key) {
            return Ok(w.clone());
        }
        let w = Arc::new(
            Wiki::new(&settings.api_url, &settings.user)?
                .watching(&settings.watch)
                .naming(settings.name_app),
        );
        w.login(&settings.user, &ww).await?;
        s.wikis.insert(key, w.clone());
        Ok(w)
    }
    /// For an account that logged in through the browser. The lock on the sessions makes sure that only one renews.
    pub(crate) async fn with_permission(&self, settings: &Settings) -> Res<Arc<Wiki>> {
        let login = settings.user.trim();
        let key = format!(
            "{}\n{}\n{}\n{login}",
            settings.api_url, settings.watch, settings.name_app
        );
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
        if accounts::permission(login)?.base != oauth::base(&settings.api_url)? {
            return Err("This account belongs to another wiki. Log in again for this one.".into());
        }
        let w = Arc::new(
            Wiki::allowed(&settings.api_url, login, token.access)?
                .watching(&settings.watch)
                .naming(settings.name_app),
        );
        s.wikis.insert(key, w.clone());
        Ok(w)
    }
    /// How long until the pause between two edits is over.
    pub(crate) fn turn_in(&self, settings: &Settings) -> std::time::Duration {
        let last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        last.map_or(Default::default(), |t| {
            std::time::Duration::from_secs(settings.pause).saturating_sub(t.elapsed())
        })
    }
    /// Keeps the configured pause between two edits.
    pub(crate) async fn wait_turn(&self, settings: &Settings) {
        tokio::time::sleep(self.turn_in(settings)).await;
        *self.last.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::time::Instant::now());
    }
    /// Refuses to save while there is an unread message on the talk page.
    pub(crate) async fn verify_stopswitch(&self, settings: &Settings, w: &Wiki) -> Res<()> {
        if !settings.stopswitch {
            return Ok(());
        }
        let current = || {
            self.stopswitch
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone()
        };
        if let Some(n) = current() {
            return Err(n.text.into());
        }
        let account = account(settings);
        let key = format!("talk:{}:{account}", settings.api_url);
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
            settings
                .other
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
            wiki: settings.tab(),
            page: format!("User talk:{account}"),
        });
        Err(text.into())
    }
    pub(crate) fn start(&self) -> Res<Busy<'_>> {
        if self.busy.swap(true, SeqCst) {
            return Err("A task is already running.".into());
        }
        self.stop.store(false, SeqCst);
        self.paused.store(false, SeqCst);
        Ok(Busy(self))
    }
    /// The same, for work on one task: until it is over, that task cannot be removed and its edits cannot change.
    pub(crate) fn start_on(&self, task: i64) -> Res<Busy<'_>> {
        let busy = self.start()?;
        self.working.store(task, SeqCst);
        Ok(busy)
    }
    /// Refuses when there is work going on for this task. Other tasks do not have to wait.
    pub(crate) fn free(&self, task: i64) -> Res<()> {
        if self.working.load(SeqCst) == task {
            return Err("Wait until the running task is finished, or stop it first.".into());
        }
        Ok(())
    }
}

#[derive(Clone, Serialize)]
pub struct Stopswitch {
    pub(crate) key: String,
    pub(crate) revision: i64,
    pub(crate) text: String,
    /// Empty for the default wiki.
    pub(crate) wiki: String,
    /// The talk page.
    pub(crate) page: String,
}

pub struct Busy<'a>(&'a AppState);

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.working.store(0, SeqCst);
        self.0.busy.store(false, SeqCst);
    }
}

#[tauri::command]
pub(crate) fn stopswitch(state: State<AppState>) -> Option<Stopswitch> {
    state
        .stopswitch
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

#[tauri::command]
pub(crate) fn stopswitch_reset(state: State<AppState>) -> Res<()> {
    if let Some(n) = state
        .stopswitch
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
    {
        state.db().set_value(&n.key, &n.revision.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn stop(state: State<AppState>) {
    state.stop.store(true, SeqCst);
    crate::wiki::stop_waiting();
}
/// Lets the running task wait before its next page, or go on. Every window hears of it.
#[tauri::command]
pub(crate) fn pause(app: AppHandle, state: State<AppState>, on: bool) {
    let on = on && state.busy.load(SeqCst);
    state.paused.store(on, SeqCst);
    let _ = app.emit("paused", on);
}
