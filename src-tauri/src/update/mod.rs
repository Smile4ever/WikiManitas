//! Looks on GitHub for a newer version. `install.rs` puts it in place.
#[cfg(desktop)]
pub mod install;

use crate::{state::AppState, Res};
use serde::Serialize;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
#[cfg(desktop)]
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;
#[cfg(desktop)]
use tauri::Emitter;
use tauri::{AppHandle, Manager};

const CURRENT: &str = env!("CARGO_PKG_VERSION");

pub const RELEASES: &str = "https://github.com/Smile4ever/WikiManitas/releases";

/// Is version `a` newer than `b`? Anything that is not a plain version number never is.
fn newer(a: &str, b: &str) -> bool {
    let p = |s: &str| -> Option<Vec<u64>> {
        s.trim_start_matches('v')
            .split('.')
            .map(|x| x.parse().ok())
            .collect::<Option<Vec<u64>>>()
            .filter(|v| v.len() == 3)
    };
    matches!((p(a), p(b)), (Some(a), Some(b)) if a > b)
}
async fn latest() -> Res<String> {
    let base = if cfg!(debug_assertions) {
        std::env::var("WIKIMANITAS_RELEASES").ok()
    } else {
        None
    };
    let url = base
        .unwrap_or("https://api.github.com/repos/Smile4ever/WikiManitas/releases/latest".into());
    let c = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent(concat!("WikiManitas/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| e.to_string())?;
    let r = c
        .get(url)
        .header("accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|_| "GitHub cannot be reached.")?;
    // There is no release yet.
    if r.status().as_u16() == 404 {
        return Ok(String::new());
    }
    if !r.status().is_success() {
        return Err(format!("GitHub returned HTTP {}", r.status().as_u16()));
    }
    let v: Value = r
        .json()
        .await
        .map_err(|_| "Unreadable answer from GitHub.")?;
    Ok(v["tag_name"]
        .as_str()
        .unwrap_or("")
        .chars()
        .take(20)
        .collect())
}

/// What is known about a new version while the app runs.
#[derive(Default)]
pub struct Updates {
    /// Downloaded and checked, and waiting to be installed.
    #[cfg(desktop)]
    ready: Mutex<Option<tauri_plugin_updater::Update>>,
    downloading: AtomicBool,
    /// This is the first time that this version runs, after an older one.
    fresh: AtomicBool,
}
#[cfg(desktop)]
impl Updates {
    fn ready(&self) -> MutexGuard<'_, Option<tauri_plugin_updater::Update>> {
        self.ready.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// What the interface shows about a new version.
#[derive(Clone, Serialize)]
pub struct Status {
    /// The newer version, or empty.
    version: String,
    /// `manual`: only by hand. `available`: at the push of a button. `downloading`. `ready`: when the app closes.
    step: &'static str,
    /// Installing this version was tried before, and did not work.
    tried: bool,
    current: &'static str,
    fresh: bool,
}

/// Remembers which version ran last. Belongs to the start of the app.
pub fn started(app: &AppHandle) {
    #[cfg(desktop)]
    install::clean(app);
    let state = app.state::<AppState>();
    let last = state.db().value("version").ok().flatten();
    let fresh = last.is_some_and(|v| newer(CURRENT, &v));
    app.state::<Updates>().fresh.store(fresh, SeqCst);
    let _ = state.db().set_value("version", CURRENT);
}

fn status(app: &AppHandle, version: String) -> Res<Status> {
    let updates = app.state::<Updates>();
    let tried = app.state::<AppState>().db().value("update_tried")?;
    #[cfg(desktop)]
    let step = if updates.ready().is_some() {
        "ready"
    } else if updates.downloading.load(SeqCst) {
        "downloading"
    } else if install::possible() {
        "available"
    } else {
        "manual"
    };
    #[cfg(mobile)]
    let step = "manual";
    Ok(Status {
        tried: !version.is_empty() && tried.as_ref() == Some(&version),
        fresh: updates.fresh.load(SeqCst),
        current: CURRENT,
        version,
        step,
    })
}

/// Is there a newer version? Without `now` it asks GitHub at most once a day, and only if the setting is on.
/// If you want new versions to be installed by themselves, the download starts here.
#[tauri::command]
pub async fn update_check(app: AppHandle, now: bool) -> Res<Status> {
    let state = app.state::<AppState>();
    let today = chrono::Local::now().date_naive().to_string();
    let settings = state.db().settings()?;
    if !now && !settings.updates {
        return status(&app, String::new());
    }
    let last = state.db().value("update_check")?.unwrap_or_default();
    let version = match last.split_once(' ') {
        Some((day, v)) if !now && day == today => v.to_string(),
        _ => {
            let v = latest().await?;
            state
                .db()
                .set_value("update_check", &format!("{today} {v}"))?;
            v
        }
    };
    if !newer(&version, CURRENT) {
        return status(&app, String::new());
    }
    let found = status(&app, version.clone())?;
    #[cfg(desktop)]
    if found.step == "available" && settings.auto_update && !found.tried {
        app.state::<Updates>().downloading.store(true, SeqCst);
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            // Nobody asked for it, so a failure is not reported. The next look at GitHub tries again.
            if let Err(e) = install::download(&app).await {
                eprintln!("{e}");
            }
            app.state::<Updates>().downloading.store(false, SeqCst);
            if let Ok(s) = status(&app, version) {
                let _ = app.emit("update", s);
            }
        });
        return Ok(Status {
            step: "downloading",
            ..found
        });
    }
    Ok(found)
}

/// Installs the new version now, and starts it.
#[tauri::command]
pub async fn update_install(app: AppHandle) -> Res<()> {
    #[cfg(desktop)]
    {
        if app.state::<Updates>().ready().is_none() {
            install::download(&app).await?;
        }
        install::now(&app)
    }
    #[cfg(mobile)]
    {
        let _ = app;
        Err("This does not work on this computer.".into())
    }
}

#[tauri::command]
pub fn app_version() -> &'static str {
    CURRENT
}

#[cfg(test)]
mod tests {
    use super::newer;
    #[test]
    fn compares_versions() {
        assert!(newer("0.10.0", "0.9.9") && newer("v1.0.0", "0.12.0") && newer("0.12.1", "0.12.0"));
        for a in ["0.12.0", "0.11.9", "", "latest", "1.0", "1.0.0-beta", "9"] {
            assert!(!newer(a, "0.12.0"), "{a}");
        }
    }
}
