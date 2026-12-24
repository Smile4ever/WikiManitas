//! The JavaScript engine for extensions. It runs in a process of its own, because the engine cannot stop
//! every script in time: a loop around a slow built-in function goes on. The app then ends the process.
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Starts the program as the engine: one question on stdin, one answer on stdout.
pub const ARGUMENT: &str = "--extension-engine";

#[derive(Serialize, Deserialize)]
pub struct Question {
    /// The scripts of the extension, in order: file name and code.
    pub scripts: Vec<(String, String)>,
    /// What the prelude gets.
    pub given: Value,
    pub event: String,
    pub data: Value,
    /// Milliseconds.
    pub limit: u64,
}
#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Reply {
    /// Does the extension listen to this event?
    #[serde(default)]
    pub heard: bool,
    #[serde(default)]
    pub result: Value,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub log: Vec<String>,
    /// Everything it stored, if that changed.
    #[serde(default)]
    pub storage: Option<Value>,
}

#[cfg(desktop)]
pub fn serve() {
    use std::io::Read;
    let mut s = String::new();
    let r = std::io::stdin()
        .take(20 << 20)
        .read_to_string(&mut s)
        .map_err(|e| e.to_string())
        .and_then(|_| serde_json::from_str::<Question>(&s).map_err(|e| e.to_string()))
        .and_then(|q| run(&q))
        .unwrap_or_else(|e| Reply {
            error: Some(e),
            ..Default::default()
        });
    if let Ok(t) = serde_json::to_string(&r) {
        println!("{t}");
    }
}

#[cfg(desktop)]
pub fn run(q: &Question) -> Result<Reply, String> {
    use rquickjs::{CatchResultExt, CaughtError, Context, Ctx, Function, Promise, Runtime};
    use std::time::{Duration, Instant};
    const PRELUDE: &str = include_str!("prelude.js");
    let plain = |e: rquickjs::Error| e.to_string();
    let said = |e: CaughtError| e.to_string().chars().take(600).collect::<String>();
    let rt = Runtime::new().map_err(plain)?;
    rt.set_memory_limit(64 << 20);
    rt.set_max_stack_size(512 << 10);
    let end = Instant::now() + Duration::from_millis(q.limit);
    rt.set_interrupt_handler(Some(Box::new(move || Instant::now() > end)));
    let cx = Context::full(&rt).map_err(plain)?;
    cx.with(|c: Ctx| {
        let value = |v: &Value| c.json_parse(v.to_string());
        let begin: Function = c.eval(PRELUDE).catch(&c).map_err(said)?;
        let given = value(&q.given).catch(&c).map_err(said)?;
        let ask: Function = begin.call((given,)).catch(&c).map_err(said)?;
        for (name, code) in &q.scripts {
            c.eval::<(), _>(code.as_str())
                .catch(&c)
                .map_err(|e| format!("{name}: {}", said(e)))?;
        }
        let data = value(&q.data).catch(&c).map_err(said)?;
        let answer: Promise = ask.call((q.event.as_str(), data)).catch(&c).map_err(said)?;
        let text: String = match answer.finish().catch(&c) {
            Ok(t) => t,
            // It waits for something that never comes.
            Err(CaughtError::Error(rquickjs::Error::WouldBlock)) => {
                return Err("The answer never came".into())
            }
            Err(e) => return Err(said(e)),
        };
        serde_json::from_str(&text).map_err(|e| e.to_string())
    })
}

#[cfg(all(test, desktop))]
mod tests {
    use super::*;
    use serde_json::json;

    fn ask(code: &str, event: &str, data: Value, storage: Value) -> Result<Reply, String> {
        let messages = json!({"Hello": {"message": "Dag $WHO$, $2", "placeholders": {"who": {"content": "$1"}}}});
        let q = Question {
            scripts: vec![("a.js".into(), code.into())],
            given: json!({"id": "a@b", "manifest": {"name": "A"}, "messages": messages, "language": "nl", "storage": storage, "app": "1.0.0"}),
            event: event.into(),
            data,
            limit: 400,
        };
        // The stack of a test is small; the engine has the whole program for itself.
        std::thread::Builder::new()
            .stack_size(4 << 20)
            .spawn(move || run(&q))
            .unwrap()
            .join()
            .unwrap()
    }
    fn command(body: &str) -> Reply {
        let code = format!(
            "wikimanitas.commands.onRun.addListener(async ({{ command, page }}) => {{ {body} }})"
        );
        let r = ask(
            &code,
            "commands.onRun",
            json!({"command": "x", "page": {"text": "5km 😀"}}),
            json!({"n": 1}),
        );
        r.unwrap_or_else(|e| Reply {
            error: Some(e),
            ..Default::default()
        })
    }

    #[test]
    fn a_command_gives_a_text() {
        let r = command(r#"return { text: page.text.replace(/(\d)km/g, "$1 km") }"#);
        assert_eq!((r.heard, r.result), (true, json!({"text": "5 km 😀"})));
        let r = ask("", "commands.onRun", json!({}), Value::Null).unwrap();
        assert!(!r.heard && r.result.is_null());
        let r = command("console.log('a', { b: 1 }); throw new Error('niet goed')");
        assert_eq!(r.error.as_deref(), Some("niet goed"));
        assert_eq!(r.log[0], "a {\"b\":1}");
    }
    #[test]
    fn storage_and_messages() {
        let r = command("const { n, z } = await browser.storage.local.get({ n: 0, z: 9 }); await chrome.storage.local.set({ n: n + 1 }); return { message: `${n} ${z} ` + browser.i18n.getMessage('hello', ['Gent', 'X']) }");
        assert_eq!(r.result["message"], "1 9 Dag Gent, X");
        assert_eq!(r.storage, Some(json!({"n": 2})));
        let r = ask("wikimanitas.commands.onRun.addListener(() => browser.storage.local.get('a').catch((e) => e.code))", "commands.onRun", json!({}), Value::Null);
        assert_eq!(r.unwrap().result, "permission");
    }
    /// Whatever it does, it gets no further than an error. What the engine itself cannot stop, the app stops by ending the process.
    #[test]
    fn hostile_scripts() {
        for body in [
            "for (;;);",
            "for (;;) { try { for (;;); } catch {} }",
            "try { for (;;); } finally { return { text: 'escaped' } }",
            "const a = []; for (;;) a.push(page.text + a.length)",
            "return { text: 'x'.repeat(2 ** 30 - 1) }",
            "const f = () => f() + 1; f()",
            "return /^(a+)+$/.test('a'.repeat(40) + 'b')",
            "await new Promise(() => {})",
            "return JSON.parse('['.repeat(1e6))",
        ] {
            let r = command(body);
            assert!(r.error.is_some(), "{body}: {r:?}");
        }
        let r = command("return { message: ['std', 'os', 'require', 'fetch', 'process', 'window', '__TAURI__', 'setTimeout', 'Worker'].filter((x) => x in globalThis).join() }");
        assert_eq!(r.result["message"], "");
        let twice = "const f = () => {}; wikimanitas.commands.onRun.addListener(f); wikimanitas.commands.onRun.addListener(f)";
        assert!(ask(twice, "commands.onRun", json!({}), Value::Null)
            .unwrap_err()
            .contains("already"));
    }
}
