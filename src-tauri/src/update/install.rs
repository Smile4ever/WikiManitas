//! Downloads a new version and puts it in place of this one, on a computer.
//!
//! A package is only installed when it is signed with the key of the project: its public half is in
//! `tauri.conf.json`, and `tauri-plugin-updater` checks it. The version is part of what is signed.
use super::Updates;
use crate::{state::AppState, Res};
use std::path::PathBuf;
use std::sync::atomic::Ordering::SeqCst;
use tauri::utils::{config::BundleType, platform::bundle_type};
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Result, UpdaterExt};

/// The screen tests have a server and a key of their own.
fn test_key() -> Option<String> {
    std::env::var("WIKIMANITAS_UPDATE_KEY")
        .ok()
        .filter(|_| cfg!(debug_assertions))
}

/// Can this copy of the app replace itself? A package of a Linux distribution needs the administrator, and a copy
/// that you built yourself was never installed.
pub fn possible() -> bool {
    use BundleType::{App, AppImage, Nsis};
    test_key().is_some() || matches!(bundle_type(), Some(Nsis | App | AppImage))
}

fn file(app: &AppHandle) -> PathBuf {
    app.state::<AppState>()
        .workdir
        .with_file_name("new-version.bin")
}

/// Removes a package that an earlier session left behind.
pub fn clean(app: &AppHandle) {
    let _ = std::fs::remove_file(file(app));
}

/// Downloads the newest version and checks its signature. It is installed later.
pub async fn download(app: &AppHandle) -> Res<()> {
    let fetch = async {
        let mut updater = app.updater_builder();
        if let Some(key) = test_key() {
            let address =
                std::env::var("WIKIMANITAS_RELEASES").unwrap_or_default() + "/latest.json";
            updater = updater
                .pubkey(key)
                .endpoints(address.parse().into_iter().collect())?
                .target("test");
        }
        let Some(update) = updater.build()?.check().await? else {
            return Ok(None);
        };
        let package = update.download(|_, _| (), || ()).await?;
        std::fs::write(file(app), package)?;
        Result::Ok(Some(update))
    };
    let update = fetch
        .await
        .map_err(|e| format!("The new version could not be downloaded: {e}"))?;
    *app.state::<Updates>().ready() = update;
    Ok(())
}

/// Installs the version that was downloaded. On Windows this ends the app when it succeeds.
fn install(app: &AppHandle, restart: bool) -> Res<()> {
    let Some(update) = app.state::<Updates>().ready().take() else {
        return Ok(());
    };
    // If this version runs again afterwards, installing did not work: then the app does not keep trying by itself.
    app.state::<AppState>()
        .db()
        .set_value("update_tried", &update.version)?;
    let package = std::fs::read(file(app)).map_err(|e| e.to_string())?;
    if test_key().is_some() {
        return update.verify(&package).map_err(|e| e.to_string().into());
    }
    update
        .restart_after_install(restart)
        .install(package)
        .map_err(|e| format!("The new version could not be installed: {e}").into())
}

/// Installs right away and starts the new version.
pub fn now(app: &AppHandle) -> Res<()> {
    if app.state::<AppState>().busy.load(SeqCst) {
        return Err("A task is already running.".into());
    }
    if another() {
        return Err("WikiManitas is open more than once. Close the other windows first.".into());
    }
    install(app, true)?;
    if test_key().is_none() {
        app.restart();
    }
    Ok(())
}

/// Installs when you close the app.
pub fn at_exit(app: &AppHandle) {
    let on = app
        .state::<AppState>()
        .db()
        .settings()
        .is_ok_and(|s| s.auto_update);
    if !on || app.state::<Updates>().ready().is_none() || shutting_down() || another() {
        return;
    }
    if let Err(e) = install(app, false) {
        eprintln!("{e}");
    }
}

/// The installer for Windows closes every window of the app, also one in which a task is running.
#[cfg(windows)]
fn another() -> bool {
    use std::os::windows::process::CommandExt;
    if test_key().is_some() {
        return false;
    }
    let Some(name) = std::env::current_exe()
        .ok()
        .and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned()))
    else {
        return true;
    };
    let system = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    std::process::Command::new(PathBuf::from(system).join("System32\\tasklist.exe"))
        .args(["/NH", "/FO", "CSV", "/FI", &format!("IMAGENAME eq {name}")])
        .creation_flags(0x0800_0000) // no console window
        .output()
        // Not knowing it is a reason not to install.
        .map_or(true, |o| {
            String::from_utf8_lossy(&o.stdout).matches(&name).count() != 1
        })
}
#[cfg(not(windows))]
fn another() -> bool {
    false
}

/// Windows stops an installer halfway when the computer shuts down.
#[cfg(windows)]
fn shutting_down() -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(index: i32) -> i32;
    }
    const SM_SHUTTINGDOWN: i32 = 0x2000;
    unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) != 0 }
}
#[cfg(not(windows))]
fn shutting_down() -> bool {
    false
}
