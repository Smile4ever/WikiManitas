//! Optional link with an unmodified Claude Code CLI installed by the user.
//! The app does not read, keep or change login data; logging in happens with `claude auth login`.
use crate::ai::{Failure, Usage};
use crate::{aitools::Toolbox, archive, claude_limit, family};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

pub struct ClaudeCode {
    pub path: PathBuf,
    /// Empty folder, so that no project files are visible.
    pub workdir: PathBuf,
    pub model: String,
    pub searches: u32,
}

#[derive(Serialize)]
pub struct Status {
    pub path: String,
    pub version: String,
    pub logged_in: bool,
    pub method: String,
    /// `claude -p` always uses this key, even if there is a subscription.
    pub key_in_environment: bool,
}

pub(crate) const NAME: &str = "Claude Code";
const NOT_LOGGEDIN: &str = "Claude Code is not logged in. Run 'claude auth login' in a terminal.";

pub fn locate(configured: &str) -> Result<PathBuf, String> {
    let names: &[&str] = if cfg!(windows) {
        &["claude.exe", "claude.cmd"]
    } else {
        &["claude"]
    };
    find_program(NAME, configured, names, vec![])
}
/// Finds a program. Apps with a window often get a shorter PATH than the terminal. `extra` are folders to look in as well.
pub(crate) fn find_program(
    name: &str,
    configured: &str,
    names: &[&str],
    extra: Vec<PathBuf>,
) -> Result<PathBuf, String> {
    if !configured.trim().is_empty() {
        let p = PathBuf::from(configured.trim());
        return if p.is_file() {
            Ok(p)
        } else {
            Err(format!("{name} is not at {}.", p.display()))
        };
    }
    let mut folders: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    if let Some(h) =
        std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
    {
        folders.extend([".local/bin", ".claude/local", ".npm-global/bin"].map(|m| h.join(m)));
    }
    if !cfg!(windows) {
        folders.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    }
    folders.extend(extra);
    names
        .iter()
        .flat_map(|n| folders.iter().map(move |m| m.join(n)))
        .find(|p| p.is_absolute() && p.is_file() && !stands_in(p))
        .ok_or(format!(
            "{name} was not found. Install it, or enter the path in Settings."
        ))
}

/// VS Code puts a script called `copilot` on the PATH, which only says that Copilot CLI is not there.
fn stands_in(path: &Path) -> bool {
    path.components().any(|part| {
        ["copilot-shim", "copilotCli"]
            .iter()
            .any(|s| part.as_os_str() == *s)
    })
}

pub(crate) fn instruction(path: &Path, map: &Path) -> Command {
    let mut c = Command::new(path);
    c.current_dir(map)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // no separate console window
    c
}

pub(crate) async fn turn(name: &str, mut c: Command, seconds: u64) -> Result<Output, String> {
    let failed = |e| format!("{name} does not start: {e}");
    let (child, family) = family::start(&mut c).map_err(failed)?;
    let out = tokio::time::timeout(Duration::from_secs(seconds), child.wait_with_output())
        .await
        .map_err(|_| format!("{name} does not answer"))?
        .map_err(failed)?;
    family.ready();
    Ok(out)
}

pub async fn status(path: &Path, map: &Path) -> Result<Status, String> {
    let mut v = instruction(path, map);
    v.arg("--version");
    let mut a = instruction(path, map);
    a.args(["auth", "status"]);
    let (v, a) = tokio::join!(turn(NAME, v, 30), turn(NAME, a, 30));
    let j: Value = serde_json::from_slice(&a?.stdout).unwrap_or_default();
    Ok(Status {
        path: path.display().to_string(),
        version: String::from_utf8_lossy(&v?.stdout).trim().into(),
        logged_in: j["loggedIn"] == true,
        method: j["authMethod"].as_str().unwrap_or("unknown").into(),
        key_in_environment: std::env::var_os("ANTHROPIC_API_KEY").is_some_and(|s| !s.is_empty()),
    })
}

/// Reads the events of `claude -p`, one per line; the last one is the result. Note: `subtype` is "success" on errors too.
fn read(stdout: &[u8], stderr: &[u8]) -> Result<(Value, Usage), Failure> {
    let said = String::from_utf8_lossy(stdout);
    let mut result = None;
    for v in said
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        claude_limit::note(&v);
        if v.get("is_error").is_some() {
            result = Some(v);
        }
    }
    let Some(v) = result else {
        let e = String::from_utf8_lossy(stderr);
        // Without an error, a line that is no event may say what is wrong.
        let e = if e.trim().is_empty() { said } else { e };
        return Err(Failure::Different(format!(
            "Claude Code: {}",
            e.lines()
                .find(|l| !l.trim().is_empty() && !l.starts_with('{'))
                .unwrap_or("no answer")
                .chars()
                .take(300)
                .collect::<String>()
        )));
    };
    // Some failures have no `result`, only a list of errors or the kind of failure.
    let text = v["result"]
        .as_str()
        .or(v["errors"][0].as_str())
        .or(v["subtype"].as_str().filter(|s| *s != "success"))
        .unwrap_or("unknown error");
    if v["is_error"] != false {
        if v["api_error"] == "no_credential"
            || v["api_error_status"] == 401
            || text.starts_with("Not logged in")
        {
            return Err(Failure::Different(NOT_LOGGEDIN.into()));
        }
        let low = text.to_lowercase();
        if v["api_error_status"] == 429 || low.contains("hit your") || low.contains("usage limit") {
            return Err(Failure::Quota(format!(
                "The Claude Code limit has been reached. {text}"
            )));
        }
        return Err(Failure::Different(format!(
            "Claude Code: {}",
            text.chars().take(300).collect::<String>()
        )));
    }
    let o = v["structured_output"].clone();
    if !o.is_object() {
        return Err(Failure::Different(
            "Claude Code gave no usable answer".into(),
        ));
    }
    let mut u = Usage::out(&v["usage"]);
    u.cost = v["total_cost_usd"].as_f64().unwrap_or(0.0);
    Ok((o, u))
}

/// File for or from a program for the AI, outside its own folder. Disappears by itself.
pub(crate) struct Temporary(pub PathBuf);
impl Temporary {
    pub fn with(name: &str, text: &str) -> Result<Self, String> {
        let f = Self(crate::program::temporary()?);
        std::fs::write(&f.0, text).map_err(|e| format!("{name}: {e}"))?;
        Ok(f)
    }
}
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// How a program for the AI starts this app as an MCP server, with the tools in it.
pub(crate) struct OwnTools {
    pub app: PathBuf,
    pub args: Vec<String>,
    /// What the tools looked at, to show meanwhile.
    log: Temporary,
    _config: Option<Temporary>,
}
impl OwnTools {
    pub fn new(name: &str, own: &Toolbox) -> Result<Self, String> {
        let log = Temporary(crate::program::temporary()?);
        let app = std::env::current_exe().map_err(|e| format!("{name}: {e}"))?;
        let mut args = vec![archive::ARGUMENT.to_string(), log.0.display().to_string()];
        let config = own
            .config()
            .map(|t| Temporary::with(name, &t))
            .transpose()?;
        args.extend(config.iter().map(|f| f.0.display().to_string()));
        Ok(Self {
            app,
            args,
            log,
            _config: config,
        })
    }
}

/// Starts the program, gives it `text` and waits. Meanwhile it tells what the AI is looking at.
pub(crate) async fn run(
    name: &str,
    mut c: Command,
    text: &str,
    own: Option<(&Toolbox, &OwnTools)>,
) -> Result<Output, String> {
    // When the user stops or it takes too long, this ends the program and all it started.
    let (mut kind, family) =
        family::start(&mut c).map_err(|e| format!("{name} does not start: {e}"))?;
    if let Some(mut i) = kind.stdin.take() {
        // A failed write means the program already stopped; its output says why.
        let _ = i.write_all(text.as_bytes()).await;
    }
    // Reading and waiting for new captures takes time.
    let (minutes, late) = if own.is_some() {
        (15, "fifteen")
    } else {
        (5, "five")
    };
    let mut lines = 0;
    let mut look = || {
        if let Some((own, tools)) = own {
            let log = std::fs::read_to_string(&tools.log.0).unwrap_or_default();
            lines = own.take_over(&log, lines);
        }
    };
    let ready = tokio::time::timeout(Duration::from_secs(minutes * 60), kind.wait_with_output());
    tokio::pin!(ready);
    let out = loop {
        tokio::select! {
            out = &mut ready => break out,
            _ = tokio::time::sleep(Duration::from_millis(500)) => look(),
        }
    }
    .map_err(|_| format!("{name} took longer than {late} minutes"))?
    .map_err(|e| format!("{name}: {e}"))?;
    family.ready();
    look();
    Ok(out)
}

impl ClaudeCode {
    /// With `own` the AI also gets those tools of the app.
    pub async fn question(
        &self,
        system: &str,
        text: &str,
        schema: &Value,
        own: Option<&Toolbox>,
    ) -> Result<(Value, Usage), Failure> {
        let find = if self.searches > 0 { "WebSearch" } else { "" };
        let system = format!(
            "{system}\n\nUse WebSearch at most {} times. Leave fields that do not apply empty.",
            self.searches
        );
        // In a file: a script such as claude.cmd cannot take an argument of more than one line.
        let file = Temporary::with(NAME, &system)?;
        let mut c = instruction(&self.path, &self.workdir);
        c.args([
            "-p",
            "--output-format",
            "stream-json",
            "--verbose",
            "--json-schema",
            &schema.to_string(),
            "--model",
            &self.model,
            "--system-prompt-file",
        ])
        .arg(&file.0);
        // Web search, and the app's own tools if asked: no files, commands, own settings, hooks or MCP servers.
        c.args([
            "--restricted",
            "--strict-mcp-config",
            "--disable-slash-commands",
            "--no-session-persistence",
            "--permission-mode",
            "dontAsk",
            "--tools",
            find,
        ]);
        let mut allowed = vec![find.to_string()];
        let tools = own.map(|o| OwnTools::new(NAME, o)).transpose()?;
        if let (Some(own), Some(tools)) = (own, &tools) {
            let server = json!({"mcpServers": {"wikimanitas": {"type": "stdio", "command": tools.app, "args": tools.args, "alwaysLoad": true}}});
            c.args(["--mcp-config", &server.to_string()]).env(
                "MCP_TOOL_TIMEOUT",
                (archive::PATIENCE.as_millis() + 120_000).to_string(),
            );
            allowed.extend(
                own.definitions()
                    .iter()
                    .map(|d| format!("mcp__wikimanitas__{}", d.0)),
            );
        }
        allowed.retain(|x| !x.is_empty());
        if !allowed.is_empty() {
            c.args(["--allowedTools", &allowed.join(",")]);
        }
        c.stdin(Stdio::piped());
        let out = run(NAME, c, text, own.zip(tools.as_ref())).await?;
        read(&out.stdout, &out.stderr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn l(s: &str) -> Result<(Value, Usage), Failure> {
        read(s.as_bytes(), b"")
    }
    #[test]
    fn passes_by_the_script_of_vs_code() {
        assert!(stands_in(Path::new("/x/VS Code/bin/copilot-shim/copilot")));
        assert!(!stands_in(Path::new("/usr/local/bin/copilot")));
    }
    #[test]
    fn reads_answer_and_errors() {
        let (o, t) = l(r#"{"is_error":false,"structured_output":{"verdict":"timeless","reason":"r","kind":"none"},"usage":{"input_tokens":3,"output_tokens":2}}"#).unwrap();
        assert_eq!((o["verdict"].as_str(), t.tokens()), (Some("timeless"), 5));
        assert!(matches!(
            l(r#"{"is_error":true,"subtype":"success","api_error_status":429,"result":"x"}"#),
            Err(Failure::Quota(_))
        ));
        assert!(matches!(
            l(
                r#"{"is_error":true,"api_error_status":null,"result":"You've hit your session limit"}"#
            ),
            Err(Failure::Quota(_))
        ));
        assert!(
            matches!(l(r#"{"is_error":true,"api_error":"no_credential","result":"Not logged in"}"#), Err(Failure::Different(m)) if m == NOT_LOGGEDIN)
        );
        assert!(matches!(
            l(r#"{"is_error":false,"result":"tekst"}"#),
            Err(Failure::Different(_))
        ));
        let events = "{\"type\":\"system\"}\n{\"type\":\"rate_limit_event\",\"rate_limit_info\":{}}\n{\"type\":\"result\",\"is_error\":false,\"structured_output\":{\"a\":1}}\n";
        assert_eq!(l(events).unwrap().0["a"], 1);
        assert!(
            matches!(l("{\"type\":\"system\"}\n"), Err(Failure::Different(m)) if m == "Claude Code: no answer")
        );
        assert!(
            matches!(read(b"", b"error: unknown option"), Err(Failure::Different(m)) if m.contains("unknown option"))
        );
        assert!(
            matches!(l(r#"{"is_error":true,"subtype":"error_x","errors":["No valid answer"]}"#), Err(Failure::Different(m)) if m == "Claude Code: No valid answer")
        );
        assert!(
            matches!(l(r#"{"is_error":true,"subtype":"error_x"}"#), Err(Failure::Different(m)) if m == "Claude Code: error_x")
        );
    }
}
