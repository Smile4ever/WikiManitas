//! Keeps the computer and the screen on while a task runs, and can put it to sleep or shut it down afterwards.
use crate::{state::AppState, Res};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::Ordering::SeqCst;
use std::time::Duration;
use tauri::{AppHandle, Manager};

#[cfg(windows)]
fn awake(on: bool, _: &mut Vec<Child>) {
    #[link(name = "kernel32")]
    extern "system" {
        fn SetThreadExecutionState(flags: u32) -> u32;
    }
    // ES_CONTINUOUS, with ES_SYSTEM_REQUIRED and ES_DISPLAY_REQUIRED as long as it runs. A laptop with modern standby
    // can sleep as soon as the screen goes off, so the screen stays on too. This belongs to the thread that asks it.
    unsafe { SetThreadExecutionState(if on { 0x8000_0003 } else { 0x8000_0000 }) };
}
#[cfg(not(windows))]
fn awake(on: bool, helpers: &mut Vec<Child>) {
    release(helpers);
    if on {
        // Not every system has them all, and one that is missing or refuses is no reason to stop a task.
        *helpers = keepers(std::env::consts::OS, std::process::id())
            .iter()
            .filter_map(|(p, args)| helper(p, args).ok())
            .collect();
    }
}

/// Programs of the system that keep the computer and the screen on for as long as they run.
/// They end by themselves when the app is gone, also after a crash: `caffeinate` watches its process, and on Linux `cat`
/// waits for the end of its input, which only the app holds open.
#[cfg_attr(windows, allow(dead_code))]
fn keepers(system: &str, app: u32) -> Vec<(&'static str, Vec<String>)> {
    let list = |x: &[&str]| x.iter().map(|x| x.to_string()).collect();
    match system {
        "macos" => vec![(
            "/usr/bin/caffeinate",
            list(&["-d", "-i", "-w", &app.to_string()]),
        )],
        // GNOME does not look at the first one for the screen, and other desktops do not have the second one.
        "linux" => vec![
            (
                "systemd-inhibit",
                list(&[
                    "--what=idle:sleep",
                    "--who=WikiManitas",
                    "--why=A task is running",
                    "--mode=block",
                    "cat",
                ]),
            ),
            (
                "gnome-session-inhibit",
                list(&[
                    "--app-id",
                    "WikiManitas",
                    "--reason",
                    "A task is running",
                    "--inhibit",
                    "idle:suspend",
                    "cat",
                ]),
            ),
        ],
        _ => vec![],
    }
}
#[cfg_attr(windows, allow(dead_code))]
fn helper(program: &str, args: &[String]) -> std::io::Result<Child> {
    Command::new(program)
        .args(args)
        // An AppImage can have libraries of its own here, that do not suit a program of the system.
        .env_remove("LD_LIBRARY_PATH")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}
#[cfg_attr(windows, allow(dead_code))]
fn release(helpers: &mut Vec<Child>) {
    for mut h in helpers.drain(..) {
        // Closing the input ends what the helper started itself.
        drop(h.stdin.take());
        let _ = h.kill();
        let _ = h.wait();
    }
}

pub fn watch(app: AppHandle) {
    std::thread::spawn(move || {
        let (mut before, mut helpers) = (false, vec![]);
        loop {
            let state = app.state::<AppState>();
            // A task that is paused does nothing, so then the computer may sleep.
            let now = state.busy.load(SeqCst)
                && !state.paused.load(SeqCst)
                && state.db().settings().map_or(true, |s| s.awake);
            if now != before {
                awake(now, &mut helpers);
            }
            before = now;
            std::thread::sleep(Duration::from_secs(5));
        }
    });
}

fn program(what: &str, system: &str) -> Option<(&'static str, &'static [&'static str])> {
    Some(match (what, system) {
        ("sleep", "windows") => ("rundll32.exe", &["powrprof.dll,SetSuspendState", "0,1,0"]),
        ("shutdown", "windows") => ("shutdown.exe", &["/s", "/t", "5"]),
        ("sleep", "macos") => ("pmset", &["sleepnow"]),
        ("shutdown", "macos") => (
            "osascript",
            &["-e", "tell application \"System Events\" to shut down"],
        ),
        ("sleep", "linux") => ("systemctl", &["suspend"]),
        ("shutdown", "linux") => ("systemctl", &["poweroff"]),
        _ => return None,
    })
}
/// The screen counts down first, so that you can still cancel.
#[tauri::command(async)]
pub fn computer_off(what: String) -> Res<String> {
    let (p, args) =
        program(&what, std::env::consts::OS).ok_or("This does not work on this computer.")?;
    // A test must never switch off the computer it runs on.
    if cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some() {
        return Ok(format!("Test: {p}"));
    }
    // The one of Windows itself, and not a file with the same name somewhere else.
    let own = std::env::var_os("SystemRoot")
        .map(|r| std::path::Path::new(&r).join("System32").join(p))
        .filter(|x| cfg!(windows) && x.is_file());
    Command::new(own.unwrap_or_else(|| p.into()))
        .args(args)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(String::new())
}

/// "--task Name" opens that task, "--start" also calculates proposals. For a shortcut or a planned start.
fn asked(args: &[String]) -> Option<(String, bool)> {
    // Any website can start the app with an address of its own: then no other argument counts.
    if args.iter().any(|a| crate::opening::is_link(a)) {
        return None;
    }
    let n = args.iter().position(|a| a == "--task")?;
    Some((
        args.get(n + 1)?.trim().to_string(),
        args.iter().any(|a| a == "--start"),
    ))
}
#[tauri::command]
pub fn startup(s: tauri::State<AppState>) -> Res<Option<(i64, String, String, bool)>> {
    // The window can load again, for instance in another language.
    static DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if DONE.swap(true, SeqCst) {
        return Ok(None);
    }
    let Some((name, start)) = asked(&std::env::args().skip(1).collect::<Vec<_>>()) else {
        return Ok(None);
    };
    let db = s.db();
    let here = db.settings()?.host();
    let mut q = db.0.prepare("SELECT id,name,wiki FROM task WHERE single=0 AND lower(name)=lower(?1) ORDER BY id DESC").map_err(|e| e.to_string())?;
    let found = q
        .query_map([&name], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2)?))
        })
        .map_err(|e| e.to_string())?
        .next();
    match found {
        Some(Ok((id, name, wiki))) => Ok(Some((
            id,
            name,
            if wiki == here { String::new() } else { wiki },
            start,
        ))),
        _ => Err(format!("There is no task called {name}.").into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_awake_only_as_long_as_the_app_lives() {
        assert_eq!(keepers("macos", 42)[0].1, ["-d", "-i", "-w", "42"]);
        assert!(keepers("linux", 42)
            .iter()
            .all(|(_, args)| args.last().unwrap() == "cat"));
        assert!(keepers("windows", 42).is_empty() && keepers("android", 42).is_empty());
    }
    /// Reads its input until the end, as `cat` does.
    const READS: &str = if cfg!(windows) { "sort" } else { "cat" };
    #[test]
    fn a_helper_ends_with_its_input() {
        let mut h = helper(READS, &[]).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        assert!(h.try_wait().unwrap().is_none());
        // What the system does when the app crashes.
        drop(h.stdin.take());
        let ended = (0..100).any(|_| {
            std::thread::sleep(Duration::from_millis(100));
            h.try_wait().unwrap().is_some()
        });
        assert!(ended);
    }
    #[test]
    fn releasing_leaves_nothing_behind() {
        let mut all = vec![helper(READS, &[]).unwrap(), helper(READS, &[]).unwrap()];
        release(&mut all);
        assert!(all.is_empty());
        assert!(helper("wikimanitas-no-such-program", &[]).is_err());
    }
    #[test]
    fn arguments_and_programs() {
        let a = |x: &[&str]| asked(&x.iter().map(|x| x.to_string()).collect::<Vec<_>>());
        assert_eq!(
            a(&["--start", "--task", "Mijn taak"]),
            Some(("Mijn taak".into(), true))
        );
        assert_eq!((a(&["--task"]), a(&["x"])), (None, None));
        assert_eq!(a(&["wikimanitas://open", "--task", "x"]), None);
        for os in ["windows", "macos", "linux"] {
            assert!(
                program("sleep", os).is_some()
                    && program("shutdown", os).is_some()
                    && program("x", os).is_none()
            );
        }
    }
}
