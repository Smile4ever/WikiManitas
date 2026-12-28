//! Optional link with an unmodified Codex CLI installed by the user, the counterpart of `claude_code.rs`.
//! The app does not read, keep or change login data; logging in happens with `codex login`.
use crate::ai::{Failure, Usage};
use crate::aitools::Toolbox;
use crate::claude_code::{find_program, instruction, run, turn, OwnTools, Status, Temporary};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Stdio;

pub const NAME: &str = "Codex";
const LOGIN: &str = "codex login";

pub struct Codex {
    pub path: PathBuf,
    /// Empty folder, so that no project files are visible.
    pub workdir: PathBuf,
    pub model: String,
    pub searches: u32,
    /// Dollars per million tokens of the API, to convert what a subscription uses.
    pub price_in: f64,
    pub price_out: f64,
}

pub fn locate(configured: &str) -> Result<PathBuf, String> {
    let mut extra = vec![];
    if let Some(m) = std::env::var_os("LOCALAPPDATA").filter(|_| cfg!(windows)) {
        extra.push(PathBuf::from(m).join("Programs/OpenAI/Codex/bin"));
    }
    if let Some(m) = std::env::var_os("APPDATA").filter(|_| cfg!(windows)) {
        extra.push(PathBuf::from(m).join("npm"));
    }
    let names: &[&str] = if cfg!(windows) {
        &["codex.exe", "codex.cmd"]
    } else {
        &["codex"]
    };
    Ok(program_behind(find_program(
        NAME, configured, names, extra,
    )?))
}
/// npm installs a script for the command prompt, which spoils arguments with quotes in them. The program itself is next to it.
fn program_behind(path: PathBuf) -> PathBuf {
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("cmd"))
    {
        return path;
    }
    let kinds = [
        ("codex-win32-x64", "x86_64-pc-windows-msvc"),
        ("codex-win32-arm64", "aarch64-pc-windows-msvc"),
    ];
    let modules = path.with_file_name("node_modules").join("@openai");
    kinds
        .iter()
        .flat_map(|(package, target)| {
            let inside = format!("{package}/vendor/{target}/bin/codex.exe");
            [
                modules.join("codex/node_modules/@openai").join(&inside),
                modules.join(&inside),
            ]
        })
        .find(|p| p.is_file())
        .unwrap_or(path)
}

pub async fn status(path: &Path, map: &Path) -> Result<Status, String> {
    let mut v = instruction(path, map);
    v.arg("--version");
    let mut a = instruction(path, map);
    a.args(["login", "status"]);
    let (v, a) = tokio::join!(turn(NAME, v, 30), turn(NAME, a, 30));
    let (v, a) = (v?, a?);
    let said = [a.stdout, a.stderr].concat();
    Ok(Status {
        path: path.display().to_string(),
        version: String::from_utf8_lossy(&v.stdout).trim().into(),
        logged_in: a.status.success(),
        // What follows after this is a part of the key.
        method: if String::from_utf8_lossy(&said).contains("API key") {
            "API key"
        } else {
            "ChatGPT"
        }
        .into(),
        // The app takes the key away before it starts Codex.
        key_in_environment: false,
    })
}

/// The schema as OpenAI wants it here: every field is required, and one that may be left out can be null.
fn strict(schema: &Value) -> Value {
    let mut s = schema.clone();
    if let Some(items) = s.get("items").map(strict) {
        s["items"] = items;
    }
    if s["type"] != "object" {
        return s;
    }
    let required: Vec<Value> = s["required"].as_array().cloned().unwrap_or_default();
    let mut fields = serde_json::Map::new();
    for (name, field) in s["properties"].as_object().into_iter().flatten() {
        let mut field = strict(field);
        if !required.iter().any(|r| r == name) {
            field["type"] = json!([field["type"], "null"]);
            if let Some(all) = field["enum"].as_array_mut() {
                all.push(Value::Null);
            }
        }
        fields.insert(name.clone(), field);
    }
    s["required"] = fields.keys().cloned().collect();
    s["properties"] = fields.into();
    s["additionalProperties"] = false.into();
    s
}
/// Takes the fields that were left out away again.
pub(crate) fn without_nulls(v: Value) -> Value {
    match v {
        Value::Object(m) => m
            .into_iter()
            .filter(|(_, v)| !v.is_null())
            .map(|(k, v)| (k, without_nulls(v)))
            .collect::<serde_json::Map<_, _>>()
            .into(),
        Value::Array(a) => a.into_iter().map(without_nulls).collect(),
        v => v,
    }
}

/// Reads the events of `codex exec --json`, one per line.
fn read(stdout: &[u8], stderr: &[u8]) -> Result<(Value, Usage), Failure> {
    let (mut answer, mut wrong) = (None, None);
    let (mut used, mut ready) = (Usage::default(), false);
    for line in String::from_utf8_lossy(stdout).lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let text = |v: &Value| v.as_str().map(String::from);
        match (v["type"].as_str(), v["item"]["type"].as_str()) {
            (Some("item.completed"), Some("agent_message")) => answer = text(&v["item"]["text"]),
            (Some("item.completed"), Some("web_search")) => used.find += 1,
            (Some("turn.completed"), _) => {
                ready = true;
                // The part from the cache is counted in the input already.
                used.input += v["usage"]["input_tokens"].as_u64().unwrap_or(0);
                used.output += v["usage"]["output_tokens"].as_u64().unwrap_or(0);
            }
            // An "error" can also be a connection that is tried again, so this one counts.
            (Some("turn.failed"), _) => wrong = text(&v["error"]["message"]),
            (Some("error"), _) if wrong.is_none() => wrong = text(&v["message"]),
            _ => {}
        }
    }
    if !ready {
        let said = String::from_utf8_lossy(stderr);
        // Codex begins with warnings that say nothing about the failure.
        let line = said
            .lines()
            .find(|l| l.to_lowercase().starts_with("error"))
            .or(said.lines().rfind(|l| !l.trim().is_empty()));
        let m = wrong.unwrap_or_else(|| line.unwrap_or("no answer").into());
        let low = m.to_lowercase();
        if low.contains("401 unauthorized") || low.contains("not logged in") {
            return Err(Failure::Different(format!(
                "{NAME} is not logged in. Run '{LOGIN}' in a terminal."
            )));
        }
        let m: String = m.chars().take(300).collect();
        return Err(if low.contains("usage limit") {
            Failure::Quota(format!("The {NAME} limit has been reached. {m}"))
        } else {
            Failure::Different(format!("{NAME}: {m}"))
        });
    }
    answer
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .filter(Value::is_object)
        .map(|v| (without_nulls(v), used))
        .ok_or_else(|| Failure::Different(format!("{NAME} gave no usable answer")))
}

/// Everything Codex can do by itself on a computer. The AI only gets web search and the tools of the app.
const OFF: [&str; 14] = [
    "shell_tool",
    "unified_exec",
    "apps",
    "plugins",
    "hooks",
    "multi_agent",
    "image_generation",
    "view_image",
    "goals",
    "browser_use",
    "computer_use",
    "in_app_browser",
    "memories",
    "tool_suggest",
];

impl Codex {
    /// With `own` the AI also gets those tools of the app.
    pub async fn question(
        &self,
        system: &str,
        text: &str,
        schema: &Value,
        own: Option<&Toolbox>,
    ) -> Result<(Value, Usage), Failure> {
        let system = format!(
            "{system}\n\nSearch the web at most {} times. Do not change files and do not run commands. Leave fields that do not apply empty.",
            self.searches
        );
        let instructions = Temporary::with(NAME, &system)?;
        let form = Temporary::with(NAME, &strict(schema).to_string())?;
        let tools = own.map(|o| OwnTools::new(NAME, o)).transpose()?;
        let mut c = instruction(&self.path, &self.workdir);
        // A key in the environment would be charged, although you chose your subscription.
        c.env_remove("CODEX_API_KEY").env_remove("OPENAI_API_KEY");
        c.args(["exec", "--json", "--ephemeral", "--skip-git-repo-check"]);
        c.args(["--ignore-user-config", "--ignore-rules", "--no-subagents"]);
        c.args(["--sandbox", "read-only", "--color", "never"]);
        c.args(["--model", &self.model, "--output-schema"])
            .arg(&form.0);
        c.args([
            "--web-search",
            if self.searches > 0 {
                "live"
            } else {
                "disabled"
            },
        ]);
        for (key, value) in self.config(&instructions.0, tools.as_ref(), own) {
            // A text in JSON is also a text in TOML.
            c.args(["-c", &format!("{key}={value}")]);
        }
        c.arg("-").stdin(Stdio::piped());
        let out = run(NAME, c, text, own.zip(tools.as_ref())).await?;
        let (answer, mut used) = read(&out.stdout, &out.stderr)?;
        used.price(self.price_in, self.price_out);
        Ok((answer, used))
    }
    fn config(
        &self,
        instructions: &Path,
        tools: Option<&OwnTools>,
        own: Option<&Toolbox>,
    ) -> Vec<(String, Value)> {
        let mut all: Vec<(String, Value)> = [
            ("model_instructions_file", json!(instructions)),
            ("approval_policy", json!("never")),
            ("project_doc_max_bytes", json!(0)),
            ("skills.bundled.enabled", json!(false)),
            ("skills.include_instructions", json!(false)),
            ("include_permissions_instructions", json!(false)),
            ("include_environment_context", json!(false)),
        ]
        .map(|(k, v)| (k.to_string(), v))
        .into();
        all.extend(OFF.map(|f| (format!("features.{f}"), json!(false))));
        if let (Some(tools), Some(own)) = (tools, own) {
            let names: Vec<&str> = own.definitions().iter().map(|d| d.0).collect();
            let patience = crate::archive::PATIENCE.as_secs() + 120;
            all.extend(
                [
                    ("command", json!(tools.app)),
                    ("args", json!(tools.args)),
                    ("enabled_tools", json!(names)),
                    ("required", json!(true)),
                    ("default_tools_approval_mode", json!("approve")),
                    ("tool_timeout_sec", json!(patience)),
                ]
                .map(|(k, v)| (format!("mcp_servers.wikimanitas.{k}"), v)),
            );
        }
        // The tests have a service of their own.
        if let Some(base) = std::env::var("WIKIMANITAS_CODEX")
            .ok()
            .filter(|_| cfg!(debug_assertions))
        {
            all.push(("model_provider".into(), json!("test")));
            for (k, v) in [
                ("name", "test"),
                ("base_url", &base),
                ("wire_api", "responses"),
            ] {
                all.push((format!("model_providers.test.{k}"), json!(v)));
            }
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_field_is_required_and_may_be_null() {
        let s = strict(&json!({"type": "object", "properties": {
            "a": {"type": "string"}, "b": {"type": "string", "enum": ["x"]},
            "c": {"type": "array", "items": {"type": "object", "properties": {"d": {"type": "integer"}}}}
        }, "required": ["a"]}));
        assert_eq!(s["required"], json!(["a", "b", "c"]));
        assert_eq!(s["additionalProperties"], false);
        assert_eq!(s["properties"]["a"]["type"], "string");
        assert_eq!(
            s["properties"]["b"],
            json!({"type": ["string", "null"], "enum": ["x", null]})
        );
        let inner = &s["properties"]["c"]["items"];
        assert_eq!(inner["required"], json!(["d"]));
        assert_eq!(inner["properties"]["d"]["type"], json!(["integer", "null"]));
        assert_eq!(
            without_nulls(json!({"a": null, "c": [{"d": null, "e": 1}]})),
            json!({"c": [{"e": 1}]})
        );
    }
    #[test]
    fn reads_answer_and_errors() {
        let message = |t: &str| {
            json!({"type": "item.completed", "item": {"id": "1", "type": "agent_message", "text": t}}).to_string()
        };
        let done = r#"{"type":"turn.completed","usage":{"input_tokens":10,"cached_input_tokens":4,"output_tokens":3}}"#;
        let again = r#"{"type":"error","message":"Reconnecting... 2/5"}"#;
        let search =
            r#"{"type":"item.completed","item":{"id":"0","type":"web_search","query":"x"}}"#;
        let all = [
            again,
            search,
            &message("Hm"),
            &message(r#"{"a":"x","b":null}"#),
            done,
        ];
        let (v, u) = read(all.join("\n").as_bytes(), b"").unwrap();
        assert_eq!((v, u.tokens(), u.find), (json!({"a": "x"}), 13, 1));
        let failed = |m: &str| {
            let v = json!({"type": "turn.failed", "error": {"message": m}});
            read(format!("{again}\n{v}").as_bytes(), b"").unwrap_err()
        };
        assert!(matches!(
            failed("You’ve hit your usage limit. Try again at 2:06 PM."),
            Failure::Quota(m) if m.starts_with("The Codex limit has been reached. You")
        ));
        assert!(matches!(
            failed("unexpected status 401 Unauthorized: x"),
            Failure::Different(m) if m == "Codex is not logged in. Run 'codex login' in a terminal."
        ));
        assert!(matches!(
            read(b"", b"WARNING: x\nerror: unexpected argument '--no-subagents'\n\nUsage: codex"),
            Err(Failure::Different(m)) if m == "Codex: error: unexpected argument '--no-subagents'"
        ));
        assert!(matches!(
            read(format!("{}\n{done}", message("text")).as_bytes(), b""),
            Err(Failure::Different(m)) if m == "Codex gave no usable answer"
        ));
    }
    /// The real program against a service on this computer: `CODEX=path cargo test --lib real_codex -- --ignored`
    #[tokio::test]
    #[ignore]
    async fn real_codex() {
        let codex = Codex {
            path: locate(&std::env::var("CODEX").unwrap()).unwrap(),
            workdir: std::env::temp_dir(),
            model: "gpt-6.2-sol".into(),
            searches: 0,
            price_in: 1.0,
            price_out: 1.0,
        };
        let schema = json!({"type": "object", "properties": {"a": {"type": "string"}, "b": {"type": "string"}}, "required": ["a"]});
        let (v, u) = codex
            .question("You \"help\".\nÉ", "Question é", &schema, None)
            .await
            .unwrap();
        assert_eq!((v, u.tokens()), (json!({"a": "x"}), 13));
    }
}
