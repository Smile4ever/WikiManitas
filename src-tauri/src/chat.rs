//! The conversation with the AI: about the whole wiki in a tab of its own, and in the editor about one page.
//! The AI reads with the tools of `aitools.rs` and answers, also with proposals: a message for a talk page, a page
//! to edit, a list of pages. A proposal does nothing by itself. Only a click of the editor posts or opens something.
use crate::aitools::{self, headings, title, Reading, Seen, Toolbox};
use crate::db::Settings;
use crate::wiki::{Storage, SESSION_EXPIRED};
use crate::workbench::ai::{added_note, given_archives, made_up, new_urls};
use crate::workbench::single::recent;
use crate::{assistant::Assistant, state::AppState, Res};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, LazyLock, Mutex};
use tauri::{AppHandle, Emitter, State};
use tokio::sync::Notify;

const SYSTEM: &str = "You help an experienced editor of the Dutch Wikipedia with questions about the wiki: articles, talk pages, users, edits, guidelines and what to do next. The editor decides and publishes everything.\n\nGive your answer in answer. Begin with the answer itself. You may use simple Markdown: short paragraphs, headings, lists with every item on its own line, bold and links. Write links to pages of the wiki as [[Title]]. Base what you say about the wiki on what you read there, and say which page or revision it comes from. Say so when you could not find or read something. Never invent facts, users, revisions, sources or URLs. Be fair about other users: describe what they did, with the revision, and do not guess their motives.\n\nwiki is the wiki of the editor. your_editor is the account of the editor: 'my talk page' is the page User talk: of that account. about, if present, is what the editor was looking at when the conversation began. conversation_so_far is your earlier conversation, oldest first; in your_proposals, decision says what the editor did with each proposal. Do not repeat a proposal unless asked.\n\nIf you search the web, use only pages that you found in that search, with their exact address. Only use the tool archive_url when the editor asks for an archive link.";

/// How the AI proposes something, both here and in the editor.
pub const PROPOSALS: &str = "When the editor asks for something that takes more than an answer, or when it clearly helps, add it to proposals. The editor sees each proposal, can change it, and decides; nothing happens by itself, so never say that you did it. At most ten proposals, and none when an answer is enough. The kinds:\n- message: a new subject on a talk page. Give page (such as Talk:London, User talk:Example or a project page for discussion), heading and text. First read that talk page, and use reply when the subject is already there.\n- reply: an answer below an existing heading. Give page, heading exactly as it is on the page, and text, with the colons at the front that the conversation needs.\n- open_page: another page that needs editing. Give page, and in instruction what should change there, complete enough to carry out without this conversation. Use this instead of writing out new wikitext in your answer. For the page that is open in the editor, give edits instead.\n- list: pages for one task with bot edits. Give titles, only of pages that you saw in the results of your tools, and a short name.\nThe text of a message is wikitext, friendly and to the point, in the language of that talk page, about the edits and not the person, with links to the pages and revisions it is about. Do not sign it: the app does that. Only propose messages that the editor asked for or that the question is about. In why, tell the editor in a few words what each proposal is for. All proposals are for the wiki of the editor.";

pub fn proposal_schema() -> Value {
    let t = json!({"type": "string"});
    json!({"type": "array", "items": {"type": "object", "properties": {
        "kind": {"type": "string", "enum": ["message", "reply", "open_page", "list"]},
        "page": t, "heading": t, "text": t, "instruction": t, "name": t, "why": t,
        "titles": {"type": "array", "items": t}
    }, "required": ["kind", "why"]}})
}

/// What belongs to one question in a conversation: the tools, and the proposals that came back.
pub struct Asked {
    pub tools: Toolbox,
    proposals: Mutex<Vec<Value>>,
}
impl Asked {
    /// `chat` is the name that the screen gave this conversation; it hears what the AI is looking at.
    pub fn new(app: &AppHandle, chat: &str, home: &Settings, here: &Settings) -> Self {
        let (app, chat) = (app.clone(), chat.to_string());
        let tools = Toolbox::reading(Reading::of(home, here))
            .limited(here)
            .telling(move |s| {
                let _ = app.emit("ai-looks", json!({"chat": chat, "seen": s}));
            });
        Self {
            tools,
            proposals: Default::default(),
        }
    }
    /// Checks the proposals and keeps the good ones. Returns warnings.
    pub fn keep(&self, v: &Value, archives: &[String], given: &str) -> Vec<String> {
        let (good, notes) = checked(v, archives, given);
        *self.proposals.lock().unwrap_or_else(|e| e.into_inner()) = good;
        notes
    }
    pub fn result(self) -> (Vec<Value>, Vec<Seen>) {
        let p = self.proposals.into_inner();
        (p.unwrap_or_else(|e| e.into_inner()), self.tools.seen())
    }
}

/// Without the signature: the app puts one there itself.
fn unsigned(text: &str) -> &str {
    text.trim_end().trim_end_matches('~').trim_end()
}
fn heading_ok(h: &str) -> bool {
    !h.is_empty() && h.chars().count() <= 200 && !h.contains(['\n', '\r'])
}

/// Only proposals that can be carried out, each with its warnings.
fn checked(v: &Value, archives: &[String], given: &str) -> (Vec<Value>, Vec<String>) {
    let (mut good, mut notes) = (vec![], vec![]);
    for p in v.as_array().into_iter().flatten().take(10) {
        let t = |k: &str| p[k].as_str().unwrap_or("").trim().to_string();
        let (kind, why) = (t("kind"), t("why"));
        let ready = match kind.as_str() {
            "message" | "reply" => title(p, "page").ok().and_then(|page| {
                let (heading, text) = (t("heading").trim_matches('=').trim().to_string(), t("text"));
                let text = unsigned(&text).to_string();
                if !heading_ok(&heading) || text.is_empty() {
                    return None;
                }
                if let Some(url) = made_up(given, &text, archives) {
                    notes.push(format!("The answer has an archive link that did not come from the Internet Archive. Do not use it: {url}"));
                    return None;
                }
                let warnings: Vec<String> = new_urls(given, &text).into_iter().map(added_note).collect();
                Some(json!({"kind": kind, "why": why, "page": page, "heading": heading, "text": text, "notes": warnings}))
            }),
            "open_page" => title(p, "page").ok().map(|page| json!({"kind": kind, "why": why, "page": page, "instruction": t("instruction"), "notes": []})),
            "list" => {
                let mut titles: Vec<String> = vec![];
                for x in p["titles"].as_array().into_iter().flatten() {
                    if let Ok(x) = title(&json!({"t": x}), "t") {
                        if !titles.contains(&x) && titles.len() < 500 {
                            titles.push(x);
                        }
                    }
                }
                let name: String = t("name").chars().take(80).collect();
                (!titles.is_empty()).then(|| json!({"kind": kind, "why": why, "name": name, "titles": titles, "notes": []}))
            }
            _ => None,
        };
        match ready {
            Some(r) => good.push(r),
            None => notes.push("A proposal of the AI was incomplete and was left out.".into()),
        }
    }
    notes.dedup();
    (good, notes)
}

/// The conversations that are waiting for an answer, by name.
static WAITING: LazyLock<Mutex<HashMap<String, Arc<Notify>>>> = LazyLock::new(Default::default);

/// Does this until it is finished or the user stops this conversation.
pub async fn stoppable<T>(chat: &str, work: impl Future<Output = Res<T>>) -> Res<T> {
    if chat.is_empty() {
        return work.await;
    }
    let stop = Arc::new(Notify::new());
    let all = || WAITING.lock().unwrap_or_else(|e| e.into_inner());
    all().insert(chat.into(), stop.clone());
    let r = tokio::select! {
        r = work => r,
        _ = stop.notified() => Err("Stopped.".into()),
    };
    all().remove(chat);
    r
}
#[tauri::command]
pub fn chat_stop(chat: String) {
    let all = WAITING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(n) = all.get(&chat) {
        n.notify_one();
    }
}

/// Answers a question about the wiki. Saves nothing and publishes nothing.
#[tauri::command]
pub async fn chat_ask(
    app: AppHandle,
    state: State<'_, AppState>,
    wiki: String,
    chat: String,
    question: String,
    about: Option<Value>,
    conversation: Vec<Value>,
) -> Res<Value> {
    let question = question.trim();
    if question.is_empty() {
        return Err("Write a question first.".into());
    }
    let home = state.db().settings()?;
    let settings = home.for_wiki(&wiki)?;
    let ai = Assistant::new(&settings, &state.workdir)?;
    let asked = Asked::new(&app, &chat, &home, &settings);
    let mut data = json!({"question": question, "wiki": settings.real_host(), "today": chrono::Local::now().date_naive().to_string(),
        "your_editor": crate::preferences::account(&settings.as_main_account()), "conversation_so_far": recent(conversation.clone())});
    if let Some(a) = about.filter(|a| !a.is_null()) {
        data["about"] = a;
    }
    let t = json!({"type": "string"});
    let schema = json!({"type": "object", "properties": {"answer": t, "proposals": proposal_schema()}, "required": ["answer", "proposals"]});
    let system = format!("{SYSTEM}\n\n{}\n\n{PROPOSALS}", aitools::RULES);
    let text = format!("Answer the question of the editor about the wiki:\n{data:#}");
    let r = stoppable(
        &chat,
        ai.question_with(&system, &text, &schema, &asked.tools),
    )
    .await;
    ai.book(&state);
    let v = r?;
    let said: Vec<&str> = conversation
        .iter()
        .filter_map(|c| c["editor"].as_str())
        .chain([question])
        .collect();
    let mut archives = asked.tools.given();
    archives.extend(given_archives(&said));
    let answer = v["answer"].as_str().unwrap_or("").trim();
    let mut notes = asked.keep(&v["proposals"], &archives, &said.join(" "));
    if let Some(url) = made_up("", answer, &archives) {
        // A link that is on a page the AI read is not made up, but the app cannot tell.
        notes.push(format!("The answer has an archive link that did not come from the Internet Archive. Do not use it: {url}"));
    }
    let (proposals, seen) = asked.result();
    Ok(json!({"answer": answer, "proposals": proposals, "seen": seen, "notes": notes}))
}

/// Puts `text` below the heading, before the next one. The heading has to be there exactly once.
fn with_reply(page: &str, heading: &str, text: &str) -> Res<String> {
    let all = headings(page);
    let mut found = all.iter().enumerate().filter(|(_, h)| h.name == heading);
    let (n, h) = found
        .next()
        .ok_or("This heading is no longer on the talk page.")?;
    if found.next().is_some() {
        return Err(
            "This heading is on the talk page more than once. Reply there yourself.".into(),
        );
    }
    let end = all.get(n + 1).map_or(page.len(), |x| x.from);
    let (before, after) = (page[..end].trim_end(), &page[end..]);
    debug_assert!(end >= h.body);
    Ok(if after.is_empty() {
        format!("{before}\n{text}")
    } else {
        format!("{before}\n{text}\n\n{after}")
    })
}

/// Posts on a talk page: a new subject, or with `reply` below an existing heading. This is the text the user saw and sent.
#[tauri::command]
pub async fn talk_post(
    state: State<'_, AppState>,
    wiki: String,
    page: String,
    heading: String,
    text: String,
    reply: bool,
) -> Res<String> {
    let settings = state.db().settings()?.for_wiki(&wiki)?.as_main_account();
    let page = title(&json!({ "page": page }), "page")?;
    let (heading, text) = (heading.trim(), unsigned(text.trim_start_matches('\n')));
    if !heading_ok(heading) || text.trim().is_empty() {
        return Err("Enter a subject and a message.".into());
    }
    let reader = crate::wiki::Wiki::new(&settings.api_url, &settings.user)?;
    let facts = reader.facts(std::slice::from_ref(&page)).await?;
    let facts = facts.values().next().ok_or("This is not a talk page.")?;
    // Discussions are in the talk namespaces, and in the project namespace.
    if facts.space % 2 == 0 && facts.space != 4 {
        return Err("This is not a talk page.".into());
    }
    if facts.redirect {
        return Err("This talk page is a redirect. Post on the page it leads to.".into());
    }
    if facts.space == 4 && facts.missing {
        return Err("This page does not exist.".into());
    }
    let signed = format!("{text} ~~~~");
    let old = if reply {
        let p = reader.pages(std::slice::from_ref(&page)).await?;
        let p = p.into_iter().next().ok_or("This page does not exist.")?.1;
        Some((p.id, p.revision, with_reply(&p.text, heading, &signed)?))
    } else {
        None
    };
    if settings.testmode {
        return Ok("Test mode: the message was not placed.".into());
    }
    let _slot = state.saving.lock().await;
    let mut again = true;
    loop {
        let w = state.logged_in(&settings).await?;
        let r = match &old {
            None => w.new_section(&page, heading, &signed).await,
            Some((id, revision, all)) => {
                let summary = format!("/* {heading} */");
                match w
                    .edit_page(*id, *revision, all, &summary, false, false)
                    .await
                {
                    Ok(Storage::Succeeded(_)) => Ok(()),
                    Ok(Storage::Conflict(why)) => Err(format!("Message not placed: {why}")),
                    Err(e) => Err(e),
                }
            }
        };
        match r {
            // Nothing was placed then, so once more with a new session.
            Err(e) if e == SESSION_EXPIRED && again => {
                again = false;
                state.session.lock().await.clear();
            }
            r => return r.map(|()| format!("Message posted on {page}.")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn puts_a_reply_below_its_heading() {
        let page = "Hi\n== A ==\nQuestion\n\n== B ==\nMore\n";
        assert_eq!(
            with_reply(page, "A", ":Yes ~~~~").unwrap(),
            "Hi\n== A ==\nQuestion\n:Yes ~~~~\n\n== B ==\nMore\n"
        );
        assert_eq!(
            with_reply(page, "B", ":Yes").unwrap(),
            "Hi\n== A ==\nQuestion\n\n== B ==\nMore\n:Yes"
        );
        assert!(with_reply(page, "C", "x").is_err());
        assert!(with_reply("== A ==\n== A ==", "A", "x").is_err());
    }
    #[test]
    fn keeps_only_complete_proposals() {
        let v = json!([
            {"kind": "message", "page": "User talk:An", "heading": "== Hi ==", "text": "Hello https://x.org/a ~~~~", "why": "w"},
            {"kind": "message", "page": "User talk:An|Talk:B", "heading": "Hi", "text": "Hello", "why": ""},
            {"kind": "reply", "page": "Talk:B", "heading": "", "text": "Hello", "why": ""},
            {"kind": "message", "page": "Talk:B", "heading": "H", "text": "See https://web.archive.org/web/2020/http://x.org", "why": ""},
            {"kind": "list", "titles": ["A", "A", "[[x]]", "B#c", 3], "name": "N", "why": ""},
            {"kind": "open_page", "page": "C", "instruction": "Do", "why": ""},
            {"kind": "delete", "page": "C", "why": ""}
        ]);
        let (good, notes) = checked(&v, &[], "");
        assert_eq!(good.len(), 3, "{good:?}");
        assert_eq!(
            (&good[0]["heading"], &good[0]["text"]),
            (&json!("Hi"), &json!("Hello https://x.org/a"))
        );
        assert_eq!(good[0]["notes"].as_array().unwrap().len(), 1);
        assert_eq!(good[1]["titles"], json!(["A", "B"]));
        assert!(
            notes.iter().any(|n| n.contains("archive link"))
                && notes.iter().any(|n| n.contains("incomplete"))
        );
    }
    #[tokio::test]
    async fn stops_one_conversation() {
        let slow = stoppable("a", async {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            Ok(1)
        });
        let (r, ()) = tokio::join!(slow, async {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            chat_stop("b".into());
            chat_stop("a".into());
        });
        assert_eq!(r.unwrap_err(), "Stopped.");
        assert_eq!(stoppable("a", async { Ok(2) }).await, Ok(2));
    }
}
