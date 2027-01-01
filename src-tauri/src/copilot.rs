//! Optional link with an unmodified GitHub Copilot CLI installed by the user, the counterpart of `codex.rs`.
//! The app does not read, keep or change login data; logging in happens with `copilot login`.
use crate::ai::{Failure, Usage};
use crate::aitools::Toolbox;
use crate::claude_code::{find_program, instruction, run, OwnTools};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::Duration;
use tokio::process::Command;

pub const NAME: &str = "GitHub Copilot";
const LOGIN: &str = "copilot login";
/// GitHub charges this many dollars for one AI credit.
const CREDIT: f64 = 0.01;
/// Copilot puts a longer answer of a tool in a file, which the AI may not read here.
const LONG_ANSWER: &str = "4000000";

pub struct Copilot {
    pub path: PathBuf,
    /// Empty folder, so that no project files are visible.
    pub workdir: PathBuf,
    /// "auto" lets Copilot choose.
    pub model: String,
    pub searches: u32,
    /// The model that gave the last answer, as far as Copilot said so.
    pub answered: Mutex<Option<String>>,
}

#[derive(Serialize)]
pub struct Status {
    pub path: String,
    pub version: String,
    pub logged_in: bool,
    pub method: String,
    /// The models of this subscription.
    pub models: Vec<Model>,
}
#[derive(Serialize, Debug, PartialEq)]
pub struct Model {
    pub id: String,
    pub name: String,
}

pub fn locate(configured: &str) -> Result<PathBuf, String> {
    let mut extra = vec![];
    if let Some(m) = std::env::var_os("LOCALAPPDATA").filter(|_| cfg!(windows)) {
        extra.push(PathBuf::from(m).join("Microsoft/WinGet/Links"));
    }
    if let Some(m) = std::env::var_os("APPDATA").filter(|_| cfg!(windows)) {
        extra.push(PathBuf::from(m).join("npm"));
    }
    // Last, so that one you installed yourself goes first.
    if let Some(m) = std::env::var_os("LOCALAPPDATA").filter(|_| cfg!(windows)) {
        extra.extend(from_desktop(&PathBuf::from(m).join("copilot-sdk/cli")));
    }
    let names: &[&str] = if cfg!(windows) {
        &["copilot.exe", "copilot.cmd"]
    } else {
        &["copilot"]
    };
    Ok(program_behind(find_program(
        NAME, configured, names, extra,
    )?))
}
/// The desktop app of GitHub Copilot unpacks the same program in a folder per version, such as `1.0.115-7`. Newest first.
fn from_desktop(folder: &Path) -> Vec<PathBuf> {
    let version = |p: &PathBuf| -> Vec<u64> {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        name.split(|c: char| !c.is_ascii_digit())
            .filter_map(|n| n.parse().ok())
            .collect()
    };
    let mut all: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|e| Some(e.ok()?.path()))
        .collect();
    all.sort_by_key(|p| std::cmp::Reverse(version(p)));
    all
}
/// npm installs a script for the command prompt. The program itself is next to it.
fn program_behind(path: PathBuf) -> PathBuf {
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("cmd"))
    {
        return path;
    }
    let modules = path.with_file_name("node_modules").join("@github");
    ["copilot-win32-x64", "copilot-win32-arm64"]
        .iter()
        .flat_map(|package| {
            let inside = format!("{package}/copilot.exe");
            [
                modules.join("copilot/node_modules/@github").join(&inside),
                modules.join(&inside),
            ]
        })
        .find(|p| p.is_file())
        .unwrap_or(path)
}

/// A folder of its own for one start of Copilot, instead of `~/.copilot`: without the user's own MCP servers,
/// plugins, hooks and instructions, and what Copilot writes down about the conversation disappears with it.
struct Home(PathBuf);
impl Home {
    fn new() -> Result<Self, String> {
        let path = crate::program::temporary()?.with_extension("copilot");
        #[cfg(not(unix))]
        let folder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        let mut folder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut folder, 0o700);
        folder.create(&path).map_err(|e| format!("{NAME}: {e}"))?;
        let home = Self(path);
        // Copilot can also keep conversations at GitHub.
        home.write(
            "settings.json",
            &json!({"remoteExport": false, "memory": false, "autoUpdate": false}).to_string(),
        )?;
        Ok(home)
    }
    fn write(&self, name: &str, text: &str) -> Result<PathBuf, String> {
        let file = self.0.join(name);
        std::fs::create_dir_all(file.parent().unwrap_or(&self.0))
            .and_then(|()| std::fs::write(&file, text))
            .map_err(|e| format!("{NAME}: {e}"))?;
        Ok(file)
    }
}
impl Drop for Home {
    fn drop(&mut self) {
        // Windows keeps a file for a moment after its program was ended.
        for _ in 0..10 {
            if std::fs::remove_dir_all(&self.0).is_ok() || !self.0.exists() {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

fn start(path: &Path, workdir: &Path, home: &Home) -> Command {
    let mut c = instruction(path, workdir);
    c.env("COPILOT_HOME", &home.0)
        .env("COPILOT_AUTO_UPDATE", "false")
        .env("COPILOT_LARGE_OUTPUT_THRESHOLD_BYTES", LONG_ANSWER);
    // This would allow every tool. The others send questions to another service, although you chose Copilot.
    for name in [
        "COPILOT_ALLOW_ALL",
        "COPILOT_MODEL",
        "COPILOT_PROVIDER_BASE_URL",
    ] {
        c.env_remove(name);
    }
    // The tests have a service of their own.
    if let Some(base) = std::env::var("WIKIMANITAS_COPILOT")
        .ok()
        .filter(|_| cfg!(debug_assertions))
    {
        c.env("COPILOT_PROVIDER_BASE_URL", base)
            .env("COPILOT_PROVIDER_API_KEY", "only-for-the-tests")
            .env("COPILOT_MODEL", "gpt-test")
            .env("COPILOT_OFFLINE", "true");
    }
    c.args(["--no-auto-update", "--no-custom-instructions"]);
    c.args(["--log-level", "none"]).stdin(Stdio::piped());
    c
}

/// Copilot has no command that tells whether you are logged in. As an assistant for an editor (`--acp`)
/// it opens a conversation only if you are, and then also names the models. No question goes to an AI.
pub async fn status(path: &Path, map: &Path) -> Result<Status, String> {
    let home = Home::new()?;
    let mut c = start(path, map, &home);
    c.args(["--acp", "--disable-builtin-mcps"]);
    let hello = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": 1, "clientCapabilities": {},
        "clientInfo": {"name": "wikimanitas", "version": env!("CARGO_PKG_VERSION")}}});
    let open = json!({"jsonrpc": "2.0", "id": 2, "method": "session/new",
        "params": {"cwd": map, "mcpServers": []}});
    let text = format!("{hello}\n{open}\n");
    let out = tokio::time::timeout(Duration::from_secs(45), run(NAME, c, &text, None))
        .await
        .map_err(|_| format!("{NAME} does not answer"))??;
    let mut s = introduced(&out.stdout, &out.stderr)?;
    s.path = path.display().to_string();
    Ok(s)
}
fn introduced(stdout: &[u8], stderr: &[u8]) -> Result<Status, String> {
    let (mut version, mut opened) = (None, None);
    for v in events(stdout) {
        match v["id"].as_u64() {
            Some(1) => {
                version = v["result"]["agentInfo"]["version"]
                    .as_str()
                    .map(String::from)
            }
            Some(2) => opened = Some(v),
            _ => {}
        }
    }
    let (Some(version), Some(opened)) = (version, opened) else {
        return Err(format!("{NAME}: {}", complaint(stderr)));
    };
    // -32000 is the only answer that means: log in first.
    if let Some(e) = opened.get("error").filter(|e| e["code"] != -32000) {
        let m = e["message"].as_str().unwrap_or("no answer");
        return Err(format!("{NAME}: {}", short(m)));
    }
    let models = opened["result"]["models"]["availableModels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| {
            m["_meta"]["copilotEnablement"]
                .as_str()
                .is_none_or(|e| e == "enabled")
        })
        .filter_map(|m| {
            let id = m["modelId"].as_str()?;
            Some(Model {
                id: id.into(),
                name: m["name"].as_str().unwrap_or(id).into(),
            })
        })
        .collect();
    Ok(Status {
        path: String::new(),
        version: format!("{NAME} {version}"),
        logged_in: opened["result"].is_object(),
        method: "GitHub".into(),
        models,
    })
}

fn events(stdout: &[u8]) -> Vec<Value> {
    String::from_utf8_lossy(stdout)
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}
fn short(m: &str) -> String {
    m.trim().chars().take(300).collect()
}
fn complaint(stderr: &[u8]) -> String {
    let said = String::from_utf8_lossy(stderr);
    short(
        said.lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("no answer"),
    )
}

/// The text of the answer. Copilot gives events, one per line; `usage` is the file it writes at the end.
fn read(stdout: &[u8], stderr: &[u8], usage: &Value) -> Result<(String, Usage), Failure> {
    let (mut answer, mut wrong) = (None, None);
    let (mut used, mut ready) = (Usage::default(), false);
    for v in events(stdout) {
        let d = &v["data"];
        match v["type"].as_str() {
            // The AI can also say something before it uses a tool, so the last one counts.
            Some("assistant.message") => {
                if let Some(t) = d["content"].as_str().filter(|t| !t.trim().is_empty()) {
                    answer = Some(t.to_string());
                }
            }
            Some("tool.execution_start") if d["mcpToolName"] == "web_search" => used.find += 1,
            Some("session.error") => wrong = Some(d.clone()),
            Some("result") => ready = v["exitCode"] == 0,
            _ => {}
        }
    }
    if !ready {
        let e = wrong.unwrap_or_default();
        let m = e["message"]
            .as_str()
            .map_or_else(|| complaint(stderr), short);
        let kind = e["errorType"].as_str().unwrap_or_default();
        if kind == "authentication" || m.contains("No authentication information") {
            return Err(Failure::Different(format!(
                "{NAME} is not logged in. Run '{LOGIN}' in a terminal."
            )));
        }
        let limit = ["quota", "rate_limit"].contains(&kind)
            || [402, 429].iter().any(|code| e["statusCode"] == *code);
        return Err(if limit {
            Failure::Quota(format!("The {NAME} limit has been reached. {m}"))
        } else {
            Failure::Different(format!("{NAME}: {m}"))
        });
    }
    for m in usage["modelMetrics"].as_object().into_iter().flatten() {
        let of = |k: &str| m.1["usage"][k].as_u64().unwrap_or(0);
        // The part from the cache is counted in the input already.
        used.input += of("inputTokens");
        used.output += of("outputTokens");
    }
    used.cost = usage["totalNanoAiu"].as_f64().unwrap_or(0.0) / 1e9 * CREDIT;
    answer
        .map(|t| (t, used))
        .ok_or_else(|| Failure::Different(unusable()))
}
/// The model that wrote the most, for when Copilot chose it itself.
fn main_model(usage: &Value) -> Option<String> {
    let all = usage["modelMetrics"].as_object()?.iter();
    all.max_by_key(|m| m.1["usage"]["outputTokens"].as_u64())
        .map(|m| m.0.clone())
}
fn unusable() -> String {
    format!("{NAME} gave no usable answer")
}

/// Copilot cannot be held to a schema, so the app looks for the object in the text and checks it.
fn object_in(text: &str, schema: &Value) -> Option<Value> {
    let part = text.get(text.find('{')?..=text.rfind('}')?)?;
    let v = crate::codex::without_nulls(serde_json::from_str(part).ok()?);
    fits(&v, schema).then_some(v)
}
fn fits(v: &Value, schema: &Value) -> bool {
    if let Some(all) = schema["enum"].as_array() {
        return all.contains(v);
    }
    match schema["type"].as_str() {
        Some("object") => v.as_object().is_some_and(|o| {
            let required = schema["required"].as_array().into_iter().flatten();
            required
                .filter_map(Value::as_str)
                .all(|k| o.contains_key(k))
                && o.iter()
                    .all(|(k, x)| schema["properties"].get(k).is_none_or(|s| fits(x, s)))
        }),
        Some("array") => v.as_array().is_some_and(|a| {
            a.iter()
                .all(|x| schema.get("items").is_none_or(|s| fits(x, s)))
        }),
        Some("string") => v.is_string(),
        Some("integer") => v.is_i64() || v.is_u64(),
        Some("number") => v.is_number(),
        Some("boolean") => v.is_boolean(),
        _ => true,
    }
}

impl Copilot {
    pub fn new(i: &crate::db::Settings, workdir: &Path) -> Result<Self, String> {
        Ok(Self {
            path: locate(&i.copilot_path)?,
            workdir: workdir.into(),
            model: i.model.clone(),
            searches: i.searches,
            answered: Mutex::default(),
        })
    }
    pub fn answered(&self) -> String {
        let said = self.answered.lock().unwrap_or_else(|e| e.into_inner());
        said.clone().unwrap_or_else(|| self.model.clone())
    }
    /// With `own` the AI also gets those tools of the app.
    pub async fn question(
        &self,
        system: &str,
        text: &str,
        schema: &Value,
        own: Option<&Toolbox>,
    ) -> Result<(Value, Usage), Failure> {
        let search = if self.searches > 0 {
            format!("Search the web at most {} times.", self.searches)
        } else {
            "You cannot search the web.".into()
        };
        let system = format!(
            "{system}\n\n{search} Do not change files and do not run commands. Leave out fields that do not apply.\n\nYour last message is read by a program. It is one JSON object that fits this JSON schema, with nothing before or after it:\n{schema}"
        );
        let (said, mut used) = self.once(&system, text, own).await?;
        if let Some(v) = object_in(&said, schema) {
            return Ok((v, used));
        }
        let again = format!("{text}\n\n(Your previous answer was not one JSON object that fits the schema. Answer with only that object.)");
        let (said, more) = self.once(&system, &again, own).await?;
        used.added(&more);
        object_in(&said, schema)
            .map(|v| (v, used))
            .ok_or_else(|| Failure::Different(unusable()))
    }
    async fn once(
        &self,
        system: &str,
        text: &str,
        own: Option<&Toolbox>,
    ) -> Result<(String, Usage), Failure> {
        let home = Home::new()?;
        home.write(
            "agents/wikimanitas.agent.md",
            &format!("---\nname: wikimanitas\ndescription: Answers the questions of WikiManitas\n---\n{system}\n"),
        )?;
        let usage = home.0.join("usage.json");
        let tools = own.map(|o| OwnTools::new(NAME, o)).transpose()?;
        let mut c = start(&self.path, &self.workdir, &home);
        c.args(["--agent", "wikimanitas", "--model", &self.model]);
        c.args(["--output-format", "json", "--stream", "off"]);
        c.args(["--no-ask-user", "--no-color", "--disallow-temp-dir"]);
        c.arg("--usage-output-file").arg(&usage);
        // Only these tools exist for the AI: no files, commands or other servers. What is not allowed, is refused.
        let (mut names, mut allowed) = (vec![], vec![]);
        if self.searches > 0 {
            names.push("github-mcp-server-web_search".to_string());
            allowed.push("github-mcp-server(web_search)");
        } else {
            c.arg("--disable-builtin-mcps");
        }
        if let (Some(own), Some(tools)) = (own, &tools) {
            let patience = crate::archive::PATIENCE.as_millis() + 120_000;
            let server = json!({"mcpServers": {"wikimanitas": {"type": "local", "command": tools.app,
                "args": tools.args, "env": {}, "tools": ["*"], "timeout": patience as u64}}});
            let file = home.write("tools.json", &server.to_string())?;
            c.arg("--additional-mcp-config")
                .arg(format!("@{}", file.display()));
            names.extend(
                own.definitions()
                    .iter()
                    .map(|d| format!("wikimanitas-{}", d.0)),
            );
            allowed.push("wikimanitas");
        }
        if names.is_empty() {
            names.push(String::new());
        }
        c.arg("--available-tools").args(names);
        c.args(["--deny-tool", "shell", "write", "read"]);
        if !allowed.is_empty() {
            c.arg("--allow-tool").args(allowed);
        }
        let out = run(NAME, c, text, own.zip(tools.as_ref())).await?;
        let usage = std::fs::read(&usage)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        *self.answered.lock().unwrap_or_else(|e| e.into_inner()) = main_model(&usage);
        read(&out.stdout, &out.stderr, &usage)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tells_who_is_logged_in_and_which_models_there_are() {
        let hello =
            r#"{"jsonrpc":"2.0","id":1,"result":{"agentInfo":{"name":"Copilot","version":"1.0"}}}"#;
        let of = |second: Value| introduced(format!("{hello}\n{second}").as_bytes(), b"");
        let out =
            of(json!({"id": 2, "error": {"code": -32000, "message": "Authentication required"}}))
                .unwrap();
        assert_eq!(
            (out.logged_in, &*out.version),
            (false, "GitHub Copilot 1.0")
        );
        let inside = of(json!({"id": 2, "result": {"models": {"availableModels": [
            {"modelId": "auto", "name": "Auto"},
            {"modelId": "x", "name": "X", "_meta": {"copilotEnablement": "disabled"}},
            {"modelId": "y", "name": "Y", "_meta": {"copilotEnablement": "enabled"}}]}}}))
        .unwrap();
        assert!(inside.logged_in);
        let ids: Vec<&str> = inside.models.iter().map(|m| &*m.id).collect();
        assert_eq!(ids, ["auto", "y"]);
        let other = of(json!({"id": 2, "error": {"code": -32603, "message": "No network"}}));
        assert!(matches!(other, Err(m) if m == "GitHub Copilot: No network"));
        assert!(matches!(introduced(b"", b"\nBroken"), Err(m) if m == "GitHub Copilot: Broken"));
    }
    #[test]
    fn reads_answer_and_errors() {
        let message = |t: &str| json!({"type": "assistant.message", "data": {"content": t}});
        let search = json!({"type": "tool.execution_start", "data": {"mcpToolName": "web_search"}});
        let done = json!({"type": "result", "exitCode": 0});
        let all = [message("I look"), search, message("{}"), message(""), done]
            .map(|v| v.to_string())
            .join("\n");
        let usage = json!({"totalNanoAiu": 2_000_000_000u64, "modelMetrics": {
            "a": {"usage": {"inputTokens": 10, "outputTokens": 3, "cacheReadTokens": 5}},
            "b": {"usage": {"inputTokens": 1, "outputTokens": 1}}}});
        let (t, u) = read(all.as_bytes(), b"", &usage).unwrap();
        assert_eq!((&*t, u.tokens(), u.find), ("{}", 15, 1));
        assert_eq!(main_model(&usage).as_deref(), Some("a"));
        assert_eq!(main_model(&Value::Null), None);
        assert!((u.cost - 0.02).abs() < 1e-9);
        let failed = |e: Value| {
            let all = format!(
                "{}\n{}",
                json!({"type": "session.error", "data": e}),
                json!({"type": "result", "exitCode": 1})
            );
            read(all.as_bytes(), b"", &Value::Null).unwrap_err()
        };
        assert!(matches!(
            failed(json!({"errorType": "query", "statusCode": 402, "message": "All used"})),
            Failure::Quota(m) if m == "The GitHub Copilot limit has been reached. All used"
        ));
        assert!(matches!(
            failed(json!({"errorType": "rate_limit", "message": "Wait"})),
            Failure::Quota(_)
        ));
        assert!(matches!(
            failed(json!({"errorType": "query", "message": "Broken"})),
            Failure::Different(m) if m == "GitHub Copilot: Broken"
        ));
        let out = "Error: No authentication information found.\n\nCopilot can be";
        assert!(matches!(
            read(b"", out.as_bytes(), &Value::Null),
            Err(Failure::Different(m)) if m == "GitHub Copilot is not logged in. Run 'copilot login' in a terminal."
        ));
    }
    #[test]
    fn only_an_object_that_fits() {
        let schema = json!({"type": "object", "properties": {
            "a": {"type": "string"}, "b": {"type": "array", "items": {"type": "integer"}},
            "c": {"type": "string", "enum": ["x", "y"]}}, "required": ["a"]});
        let of = |t: &str| object_in(t, &schema);
        assert_eq!(
            of("Here:\n```json\n{\"a\": \"}é{\", \"b\": null}\n```\n"),
            Some(json!({"a": "}é{"}))
        );
        assert!(of(r#"{"a":"1","b":[1],"c":"y"}"#).is_some());
        for wrong in [
            "no object",
            "} {",
            r#"{"b":[1]}"#,
            r#"{"a":1}"#,
            r#"{"a":"1","b":["1"]}"#,
            r#"{"a":"1","c":"z"}"#,
        ] {
            assert_eq!(of(wrong), None, "{wrong}");
        }
    }
    #[test]
    fn the_folder_of_one_question_disappears() {
        let home = Home::new().unwrap();
        let path = home.0.clone();
        assert!(home.write("agents/x.md", "x").unwrap().is_file());
        drop(home);
        assert!(!path.exists());
    }
    /// The real program against a service on this computer, which answers `{"a":"x"}`:
    #[test]
    fn the_newest_one_of_the_desktop_app() {
        let d = crate::program::temporary().unwrap().with_extension("cli");
        for v in ["1.0.9", "1.0.115-7", "1.0.115-12"] {
            std::fs::create_dir_all(d.join(v)).unwrap();
        }
        let all = from_desktop(&d);
        std::fs::remove_dir_all(&d).unwrap();
        let names: Vec<_> = all.iter().map(|p| p.file_name().unwrap()).collect();
        assert_eq!(names, ["1.0.115-12", "1.0.115-7", "1.0.9"]);
        assert!(from_desktop(&d).is_empty());
    }
    /// `COPILOT=path WIKIMANITAS_COPILOT=http://127.0.0.1:1234/v1 cargo test --lib real_copilot -- --ignored`
    #[tokio::test]
    #[ignore]
    async fn real_copilot() {
        assert!(
            std::env::var("WIKIMANITAS_COPILOT").is_ok(),
            "without it, this asks Copilot itself"
        );
        let path = locate(&std::env::var("COPILOT").unwrap()).unwrap();
        let s = status(&path, &std::env::temp_dir()).await.unwrap();
        assert!(s.logged_in && s.models.iter().any(|m| m.id == "auto"));
        let copilot = Copilot {
            path,
            workdir: std::env::temp_dir(),
            model: "gpt-test".into(),
            searches: 0,
            answered: Mutex::default(),
        };
        let schema =
            json!({"type": "object", "properties": {"a": {"type": "string"}}, "required": ["a"]});
        let (v, u) = copilot
            .question("You \"help\".\nÉ", "Question é", &schema, None)
            .await
            .unwrap();
        assert_eq!((v, u.tokens()), (json!({"a": "x"}), 13));
    }
}
