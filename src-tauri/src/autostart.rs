//! Opening the app when you log in to your computer. The system keeps this, not the app, so what you change there counts here too.
#[cfg(desktop)]
use crate::Res;
#[cfg(desktop)]
use tauri::AppHandle;
#[cfg(desktop)]
use tauri_plugin_autostart::ManagerExt;

/// A build for development is in a folder that disappears, so only an installed app may be opened by the system.
#[cfg(desktop)]
fn installed() -> bool {
    !cfg!(debug_assertions) || std::env::var_os("WIKIMANITAS_TEST").is_some()
}

/// Whether the app opens when you log in. `None`: this copy of the app cannot do that.
#[cfg(desktop)]
#[tauri::command]
pub fn autostart(app: AppHandle) -> Option<bool> {
    installed().then(|| app.autolaunch().is_enabled().unwrap_or(false))
}
#[cfg(mobile)]
#[tauri::command]
pub fn autostart() -> Option<bool> {
    None
}

#[cfg(desktop)]
#[tauri::command]
pub fn autostart_set(app: AppHandle, on: bool) -> Res<()> {
    if !installed() {
        return Err("This only works in the installed app.".into());
    }
    let system = app.autolaunch();
    // Taking away what is not there is an error on some systems.
    if on == system.is_enabled().unwrap_or(!on) {
        return Ok(());
    }
    let r = if on {
        system.enable()
    } else {
        system.disable()
    };
    r.map_err(|e| format!("Your system refused this: {e}").into())
}
#[cfg(mobile)]
#[tauri::command]
pub fn autostart_set() -> crate::Res<()> {
    Err("This only works in the installed app.".into())
}
