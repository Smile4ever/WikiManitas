//! A small file that says whether the app is busy, for a program outside it: `restart.mjs` closes the app after a build
//! only when nothing is lost. It is `running/<process>.json` in the data folder, and goes away when the app ends.
//! It never has the name of a page, a task or an account.
use crate::{
    running::{self, Kind},
    state::AppState,
};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;
use tauri::{AppHandle, Manager};

#[derive(Serialize, PartialEq, Clone, Debug)]
struct Status {
    pid: u32,
    exe: String,
    version: String,
    /// Seconds since 1970. With this, the file is not mistaken for that of another program with the same number.
    started: i64,
    busy: bool,
    work: Vec<Kind>,
}
impl Status {
    fn with(&self, mut work: Vec<Kind>) -> Self {
        // `other` can be there twice: under two names in the app.
        work.dedup();
        Self {
            busy: !work.is_empty(),
            work,
            ..self.clone()
        }
    }
}

/// The file of this copy, as long as it may be written.
static FILE: Mutex<Option<PathBuf>> = Mutex::new(None);
fn file() -> MutexGuard<'static, Option<PathBuf>> {
    FILE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Under its real name only when it is complete.
fn write(to: &Path, status: &Status) -> std::io::Result<()> {
    let part = to.with_extension("part");
    fs::write(&part, serde_json::to_vec(status)?)?;
    fs::rename(part, to)
}

#[cfg(windows)]
fn alive(pid: u32) -> bool {
    use windows::Win32::{Foundation::CloseHandle, System::Threading as t};
    unsafe {
        let Ok(p) = t::OpenProcess(t::PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return false;
        };
        let _ = CloseHandle(p);
        true
    }
}
#[cfg(unix)]
fn alive(pid: u32) -> bool {
    let gone = || std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH);
    libc::pid_t::try_from(pid).is_ok_and(|p| unsafe { libc::kill(p, 0) } == 0 || !gone())
}
/// Removes what copies left that did not end in the usual way, such as when the computer was switched off.
fn clean(folder: &Path, alive: impl Fn(u32) -> bool) {
    for f in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = f.path();
        let pid = path.file_stem().and_then(|n| n.to_str()?.parse().ok());
        if pid.is_some_and(|p| !alive(p)) {
            let _ = fs::remove_file(path);
        }
    }
}

/// Keeps the file up to date from now on. A problem with it never bothers the user.
pub(crate) fn watch(app: AppHandle, data: &Path) {
    let folder = data.join("running");
    if fs::create_dir_all(&folder).is_err() {
        return;
    }
    clean(&folder, alive);
    let pid = std::process::id();
    *file() = Some(folder.join(format!("{pid}.json")));
    let idle = Status {
        pid,
        exe: std::env::current_exe().map_or(String::new(), |p| p.display().to_string()),
        version: app.package_info().version.to_string(),
        started: crate::days::seconds(),
        busy: false,
        work: vec![],
    };
    std::thread::spawn(move || {
        let mut before = None;
        loop {
            let all = running::now(&app.state::<AppState>());
            let status = idle.with(all.iter().map(|w| w.kind).collect());
            if before.as_ref() != Some(&status) {
                // Locked while it writes, so that nothing comes back after `end`.
                let to = file();
                let Some(path) = to.as_ref() else { return };
                if write(path, &status).is_ok() {
                    before = Some(status);
                }
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
}
/// The app ends.
pub(crate) fn end() {
    if let Some(path) = file().take() {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn says_what_runs_and_cleans_up() {
        let folder =
            std::env::temp_dir().join(format!("wikimanitas-status-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let idle = Status {
            pid: 5,
            exe: "x".into(),
            version: "1".into(),
            started: 9,
            busy: false,
            work: vec![],
        };
        let path = folder.join("5.json");
        write(&path, &idle.with(vec![Kind::Ai, Kind::Ai, Kind::Kept])).unwrap();
        // This is what restart.mjs reads.
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            r#"{"pid":5,"exe":"x","version":"1","started":9,"busy":true,"work":["ai","other"]}"#
        );
        assert!(!idle.with(vec![]).busy);
        fs::write(folder.join("6.json"), "").unwrap();
        fs::write(folder.join("notes.txt"), "").unwrap();
        clean(&folder, |p| p == 5);
        let left = fs::read_dir(&folder).unwrap().count();
        assert!(path.exists() && left == 2);
        assert!(alive(std::process::id()));
        fs::remove_dir_all(folder).unwrap();
    }
}
