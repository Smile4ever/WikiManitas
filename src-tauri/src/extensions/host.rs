//! Asks an extension something, in a process of its own that is ended when it takes too long.
use super::engine::{Question, Reply};
use crate::Res;
use std::time::Duration;

/// The engine stops most scripts itself. For the others the process is ended, a little later.
const EXTRA: Duration = Duration::from_millis(1500);
const MOST: u64 = 12 << 20;

/// `None`: it took too long, or the engine fell over.
#[cfg(desktop)]
pub async fn ask(q: &Question) -> Res<Option<Reply>> {
    use std::process::Stdio;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let failed = |e: std::io::Error| format!("The engine for extensions cannot be started: {e}");
    let app = match std::env::var_os("WIKIMANITAS_ENGINE") {
        Some(p) if cfg!(debug_assertions) => p.into(),
        _ => std::env::current_exe().map_err(failed)?,
    };
    let mut c = tokio::process::Command::new(app);
    c.arg(super::engine::ARGUMENT)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // no console window
    let text = serde_json::to_vec(q).map_err(|e| e.to_string())?;
    let mut p = c.spawn().map_err(failed)?;
    let (Some(mut i), Some(o)) = (p.stdin.take(), p.stdout.take()) else {
        return Ok(None);
    };
    let work = async {
        let give = async {
            let _ = i.write_all(&text).await;
            drop(i);
        };
        let mut said = vec![];
        let mut o = o.take(MOST);
        let (_, r) = tokio::join!(give, o.read_to_end(&mut said));
        r.ok().map(|_| said)
    };
    // The process ends here in any case, also when it is still busy.
    let said = tokio::time::timeout(Duration::from_millis(q.limit) + EXTRA, work).await;
    let _ = p.kill().await;
    Ok(said
        .ok()
        .flatten()
        .and_then(|b| serde_json::from_slice(&b).ok()))
}
#[cfg(mobile)]
pub async fn ask(_: &Question) -> Res<Option<Reply>> {
    let _ = (EXTRA, MOST);
    Err("Extensions only work on a computer.".into())
}
