//! "AI, help me!": the AI explains the app itself, with the manual that is built in. It knows on which screen you are and
//! which message you see, but not what is on the screen. It proposes nothing and changes nothing.
use crate::aitools::{Reading, Toolbox};
use crate::{
    assistant::Assistant, chat::stoppable, state::AppState, workbench::single::recent, Res,
};
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, State};

pub const TOOL: &str = "read_manual";

macro_rules! manual {
    ($($name:literal),* $(,)?) => {
        /// The pages of the manual, by the name of their file.
        const MANUAL: &[(&str, &str)] = &[$(($name, include_str!(concat!("../../docs/manual/", $name, ".md")))),*];
    };
}
manual!(
    "index",
    "getting-started",
    "start-screen-and-tabs",
    "shortcuts",
    "settings",
    "using-ai",
    "safety-and-privacy",
    "troubleshooting",
    "glossary",
    "five-small-things",
    "editing-a-page",
    "new-article",
    "translating",
    "assessing-articles",
    "link-maintenance",
    "fighting-vandalism",
    "watchlist",
    "talk-pages",
    "wikidata",
    "outdated-sentences",
    "log",
    "tasks",
    "scheduled-tasks",
    "making-lists",
    "choosing-edits",
    "find-and-replace",
    "recipes",
    "coming-from-autowikibrowser",
    "compared-with-autowikibrowser",
    "android",
);

const SYSTEM: &str = "You help somebody who uses WikiManitas, an app for editing Wikipedia and other wikis. They clicked \"AI, help me!\" because they do not know how to go on. They may never have edited a wiki.\n\nGive your answer in answer. Begin with what they should do now, in short numbered steps when there is more than one. Use plain words, explain a term of Wikipedia when you need it, and leave out what they did not ask. Simple Markdown is fine: short paragraphs and lists.\n\nscreen is the part of the app they are in, step the step within it and tab the name of the tab, often the title of a page. message is what the app says at the bottom of the window; if it is an error, the question is probably about that. You do not see the screen itself: when it matters what is on it, ask, or describe where to look. test_mode true means that nothing is published. logged_in says whether there is an account.\n\nmanual is the page of the manual about this screen, and other_pages lists the rest; read those with the tool read_manual when the answer may be there. Base everything you say about the app on the manual. Never invent a button, setting or function; if the manual does not have it, say that you do not know, and that they can use \"Report a problem\" in Settings, under \"About WikiManitas\".\n\nThe manual uses the English names of buttons, fields, tabs, settings and parts of the app. The user may see them in another language. So write each such name exactly as in the manual between double braces, such as {{Settings}} or {{Find five}}, without quotation marks and without translating it: the app puts in the name that the user sees. Use double braces for nothing else.\n\nYou cannot click, change or publish anything yourself, so never say that you did. If they want something done in the wiki itself, explain where in the app they can do that. conversation_so_far is the earlier conversation, oldest first.";

/// What is told about the tool, next to the others.
pub const RULES: &str = "You can read the manual of the app with the tool read_manual. Use the tools for the wiki only when the question is about something on the wiki.";

fn title(text: &str) -> &str {
    let first = text.lines().next().unwrap_or("");
    first.trim_start_matches('#').trim()
}
pub fn page(name: &str) -> Res<&'static str> {
    let name = name.trim().trim_end_matches(".md");
    let found = MANUAL.iter().find(|(n, _)| *n == name);
    found.map(|(_, t)| *t).ok_or_else(|| {
        let all: Vec<&str> = MANUAL.iter().map(|(n, _)| *n).collect();
        format!("There is no such page. The pages are: {}.", all.join(", ")).into()
    })
}
pub fn definition() -> (&'static str, &'static str, Value) {
    (
        TOOL,
        "Reads a page of the manual of WikiManitas, the app that the user is working in.",
        json!({"type": "object", "properties": {"page": {"type": "string", "description": "Name of the page, such as settings or troubleshooting", "enum": MANUAL.iter().map(|(n, _)| *n).collect::<Vec<_>>()}}, "required": ["page"]}),
    )
}

/// Where you are when you ask.
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Place {
    /// The kind of tab, as in `src/tabs.svelte.js`.
    kind: String,
    step: String,
    tab: String,
    message: String,
}
/// The page of the manual about a screen.
fn about(p: &Place) -> &'static str {
    match (p.kind.as_str(), p.step.as_str()) {
        ("workbench", "list") => "making-lists",
        ("workbench", "rules") => "choosing-edits",
        ("workbench", "run") => "scheduled-tasks",
        ("workbench", _) => "tasks",
        ("vandalism", _) => "fighting-vandalism",
        ("links" | "iabot", _) => "link-maintenance",
        ("page", _) => "editing-a-page",
        ("article", _) => "new-article",
        ("translation", _) => "translating",
        ("wikidata" | "item" | "versions", _) => "wikidata",
        ("assessment", _) => "assessing-articles",
        ("sentences", _) => "outdated-sentences",
        ("watchlist", _) => "watchlist",
        ("talk", _) => "talk-pages",
        ("five", _) => "five-small-things",
        ("log" | "figures", _) => "log",
        ("chat", _) => "using-ai",
        ("settings" | "extension", _) => "settings",
        ("news", _) => "getting-started",
        _ => "start-screen-and-tabs",
    }
}

/// Answers a question about the app. Saves nothing and publishes nothing.
#[tauri::command]
pub async fn help_ask(
    app: AppHandle,
    webview: tauri::Webview,
    state: State<'_, AppState>,
    wiki: String,
    chat: String,
    question: String,
    place: Place,
    conversation: Vec<Value>,
) -> Res<Value> {
    let question = question.trim();
    if question.is_empty() {
        return Err("Write a question first.".into());
    }
    let home = state.db().settings()?;
    let settings = home.for_wiki(&wiki)?;
    let ai = Assistant::new(&settings, &state.workdir)?;
    let _work = crate::running::beside(crate::running::Kind::Ai, webview.label());
    let name = chat.clone();
    let tools = Toolbox::reading(Reading {
        manual: true,
        ..Reading::of(&home, &settings)
    })
    .limited(&settings)
    .telling(move |s| {
        let _ = app.emit("ai-looks", json!({"chat": name, "seen": s}));
    });
    let here = about(&place);
    let others = MANUAL.iter().filter(|(n, _)| *n != here);
    let others: Vec<String> = others.map(|(n, t)| format!("{n}: {}", title(t))).collect();
    let data = json!({"question": question, "screen": place.kind, "step": place.step, "tab": place.tab, "message": place.message,
        "wiki": settings.real_host(), "test_mode": settings.testmode, "logged_in": !settings.accounts.is_empty(),
        "system": std::env::consts::OS, "version": env!("CARGO_PKG_VERSION"), "other_pages": others, "conversation_so_far": recent(conversation)});
    let schema = json!({"type": "object", "properties": {"answer": {"type": "string"}}, "required": ["answer"]});
    let system = format!("{SYSTEM}\n\n{}", tools.rules());
    let text = format!(
        "Answer the question about the app:\n{data:#}\n\n<manual page=\"{here}\">\n{}\n</manual>",
        page(here)?
    );
    let r = stoppable(&chat, ai.question_with(&system, &text, &schema, &tools)).await;
    ai.book(&state);
    let v = r?;
    let answer = v["answer"].as_str().unwrap_or("").trim();
    Ok(json!({"answer": answer, "proposals": [], "seen": tools.seen(), "by": ai.answered_by()}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_whole_manual_is_there() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../docs/manual");
        let files = std::fs::read_dir(folder).unwrap().flatten();
        let mut files: Vec<String> = files
            .filter_map(|f| Some(f.file_name().to_str()?.strip_suffix(".md")?.to_string()))
            .collect();
        let mut own: Vec<&str> = MANUAL.iter().map(|(n, _)| *n).collect();
        files.sort();
        own.sort();
        assert_eq!(own, files);
        assert!(MANUAL.iter().all(|(_, t)| !title(t).is_empty()));
        assert!(page("settings.md").is_ok() && page("../../README").is_err());
    }
    #[test]
    fn every_screen_has_a_page() {
        let screens = include_str!("../../src/tabs.svelte.js");
        let names = screens.split("NAMES = {").nth(1).unwrap();
        let names = names.split('}').next().unwrap();
        let kinds: Vec<&str> = names
            .split(',')
            .filter_map(|x| Some(x.split_once(':')?.0.trim()))
            .collect();
        assert!(kinds.len() > 15);
        for kind in kinds {
            let p = Place {
                kind: kind.into(),
                ..Default::default()
            };
            assert!(page(about(&p)).is_ok());
            let general = about(&p) == "start-screen-and-tabs";
            assert_eq!(general, ["start", "trash"].contains(&kind), "{kind}");
        }
    }
    #[tokio::test]
    async fn reads_the_manual_only_for_help() {
        let without = Toolbox::reading(Reading::default());
        assert!(!without.has(TOOL) && !without.rules().contains(TOOL));
        let t = Toolbox::reading(Reading {
            manual: true,
            ..Default::default()
        });
        assert!(t.has(TOOL) && t.rules().contains(TOOL));
        let r = t.call(TOOL, &json!({"page": "log"})).await.unwrap();
        assert!(r.starts_with("# "));
        assert!(t.call(TOOL, &json!({"page": "x"})).await.is_err());
        assert_eq!(t.seen()[0].what, "log");
        // The program of an AI route starts the app again with this.
        let again: Reading = serde_json::from_str(&t.config().unwrap()).unwrap();
        assert!(again.manual);
    }
    /// One question to the AI that you use by default: `cargo test --lib help_live -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "costs tokens"]
    async fn help_live() {
        let settings = crate::db::Settings::default();
        let ai = Assistant::new(&settings, &std::env::temp_dir()).unwrap();
        let schema = json!({"type": "object", "properties": {"answer": {"type": "string"}}, "required": ["answer"]});
        let data = json!({"question": "What can I do on this screen?", "screen": "five", "test_mode": true, "logged_in": false});
        let text = format!(
            "{data:#}\n\n<manual page=\"five-small-things\">\n{}\n</manual>",
            page("five-small-things").unwrap()
        );
        let (v, _) = ai.question(SYSTEM, &text, &schema).await.unwrap();
        println!("{}", v["answer"].as_str().unwrap());
    }
}
