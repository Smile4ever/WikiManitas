//! The conversation with the AI: about the whole wiki in a tab of its own, and in the editor about one page.
//! The AI reads with the tools of `aitools.rs` and answers, also with proposals: a message for a talk page, a page
//! to edit, a list of pages. A proposal does nothing by itself. Only a click of the editor posts or opens something.
use crate::aitools::{headings, title, Reading, Seen, Toolbox};
use crate::db::Settings;
use crate::wiki::{Storage, SESSION_EXPIRED};
use crate::workbench::ai::{
    added_note, existing_archives, given_archives, made_up, missing_notes, new_urls, proposed_text,
};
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
const PROPOSALS: &str = "When the editor asks for something that takes more than an answer, or when it clearly helps, add it to proposals. The editor sees each proposal, can change it, and decides; nothing happens by itself, so never say that you did it. At most ten proposals, and none when an answer is enough. The kinds:\n- message: a new subject on a talk page. Give page (such as Talk:London, User talk:Example or a project page for discussion), heading and text. First read that talk page, and use reply when the subject is already there.\n- reply: an answer below an existing heading. Give page, heading exactly as it is on the page, and text, with the colons at the front that the conversation needs.\n- open_page: another page that needs editing. Give page, and in instruction what should change there, complete enough to carry out without this conversation. Use this instead of writing out new wikitext in your answer. For the page that is open in the editor, give edits instead.\n- wikidata: one change on an item of Wikidata. You can propose this for every item, so never tell the editor to do it by hand because you cannot edit Wikidata. First read the item with wikidata_item. Give item (such as Q84) and action: add, change or remove for a statement, label or description for a name. For a statement give property (such as P856) and value; for change and remove also was, the value that is there now, exactly as the item has it. With change, leave value empty to keep the value and change only rank, qualifiers or sources. A value is the number of an item (Q...), a date as YYYY-MM-DD, YYYY-MM or YYYY, or as in 15 March 44 BC, 1980s and 7th century, a plain number with the item of its unit in unit, an address, or text with its language code in language; somevalue means unknown and novalue means none. Optional are rank (preferred, normal or deprecated), qualifiers (each with property and value) and sources (web addresses that you read and that state the value, never Wikipedia). For a value that was right once, such as the address of a website that is gone, do not propose to remove it: keep it and add for example an end date, an archive link or a reason for a deprecated rank. For label and description give value and language. Use one proposal for each statement or name. Never guess the number of an item or property.\n- move: another title for a page. Give page, new_title with the full title, and text: the reason for the log of the wiki in a few words, in the language of that wiki, or empty. For a page in somebody's own user space, new_title keeps the user page before the /. You can propose this for every page, also for the one that is open in the editor and for a new page that is not on the wiki yet, so never say that you cannot change a title. If the old title should not be seen any more, such as the name of a person, leave it out of text, and tell the editor that the redirect, the page history and the log still show it until an administrator hides that.\n- list: pages for one task with bot edits. Give titles, only of pages that you saw in the results of your tools, and a short name.\nThe text of a message is wikitext, friendly and to the point, in the language of that talk page, about the edits and not the person, with links to the pages and revisions it is about. Do not sign it: the app does that. Only propose messages that the editor asked for or that the question is about. In why, tell the editor in a few words what each proposal is for. Apart from wikidata, all proposals are for the wiki of the editor.";

/// Android has no scheduled tasks, and this makes one.
const REPLACE: &str = "- replace: find and replace on many pages, one time or again and again. This is the way to change a web address, a name or a spelling everywhere, now or at a set time, so never say that you cannot plan work. Give find and replace: the exact text, no pattern; an empty replace takes the text away. http and https are different texts. Say where the pages come from with source and value: external_links with a web address (without a path, the whole site with its subdomains), search with a search such as insource:\"old text\", category, template or whatlinkshere with a title. For a web address use external_links. Say when with every: now (also when the editor names no time), once with date (YYYY-MM-DD) and time (HH:MM), day with time, week with days (1 is Monday) and time, or hours with hours. The time is that of the computer of the editor. Give pages, the most edits in one run, only when the editor asks for a limit, and a short name. The edits wait for the editor; only the editor can choose to have them published by themselves. If the text can also stand where it should stay, say so in why. Work that needs judgement on each page is not for this.";
/// What the AI hears about proposals.
pub fn proposals() -> String {
    if cfg!(mobile) {
        PROPOSALS.into()
    } else {
        format!("{PROPOSALS}\n\nOne more kind:\n{REPLACE}")
    }
}

pub fn proposal_schema() -> Value {
    let t = json!({"type": "string"});
    let more = json!({"type": "object", "properties": {"property": t, "value": t, "language": t, "unit": t}, "required": ["property", "value"]});
    json!({"type": "array", "items": {"type": "object", "properties": {
        "kind": {"type": "string", "enum": ["message", "reply", "open_page", "move", "list", "wikidata", "replace"]},
        "find": t, "replace": t, "source": {"type": "string", "enum": SOURCES},
        "every": {"type": "string", "enum": ["now", "once", "day", "week", "hours"]}, "time": t, "date": t,
        "days": {"type": "array", "items": {"type": "integer"}}, "hours": {"type": "integer"}, "pages": {"type": "integer"},
        "item": t, "action": {"type": "string", "enum": ["add", "change", "remove", "label", "description"]},
        "property": t, "value": t, "was": t, "language": t, "unit": t,
        "rank": {"type": "string", "enum": ["", "preferred", "normal", "deprecated"]},
        "qualifiers": {"type": "array", "items": more}, "sources": {"type": "array", "items": t},
        "page": t, "new_title": t, "heading": t, "text": t, "instruction": t, "name": t, "why": t,
        "titles": {"type": "array", "items": t}
    }, "required": ["kind", "why"]}})
}

/// What belongs to one question in a conversation: the tools, and the proposals that came back.
pub struct Asked {
    pub tools: Toolbox,
    proposals: Mutex<Vec<Value>>,
    /// The points to improve that the editor sees next to the text, numbered from 1. None where there is no such list.
    pub points: Option<Vec<Value>>,
    points_changed: Mutex<Value>,
    /// What is in the field with the edit summary. None where there is no such field.
    pub summary: Option<String>,
    new_summary: Mutex<String>,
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
            points: None,
            points_changed: Default::default(),
            summary: None,
            new_summary: Default::default(),
        }
    }
    pub fn with_summary(self, summary: Option<String>) -> Self {
        Self { summary, ..self }
    }
    pub fn keep_summary(&self, new: String) {
        *self.new_summary.lock().unwrap_or_else(|e| e.into_inner()) = new;
    }
    /// The edit summary that the editor asked for; empty if it stays as it is.
    pub fn new_summary(&self) -> String {
        self.new_summary
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
    pub fn with_points(self, points: Option<Vec<Value>>) -> Self {
        let points = points.map(|p| numbered(&p));
        Self { points, ..self }
    }
    /// What the AI changed in the list of points.
    pub fn keep_points(&self, v: &Value, page: &str) {
        let n = self.points.as_ref().map_or(0, Vec::len);
        *self
            .points_changed
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = changed_points(v, n, page);
    }
    pub fn points_changed(&self) -> Value {
        self.points_changed
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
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

const POINTS: usize = 80;
fn numbered(points: &[Value]) -> Vec<Value> {
    let short = |v: &Value| -> String { v.as_str().unwrap_or("").chars().take(500).collect() };
    points
        .iter()
        .take(POINTS)
        .enumerate()
        .map(|(i, p)| json!({"number": i + 1, "kind": short(&p["kind"]), "text": short(&p["text"]), "about": short(&p["quote"]), "done": p["ready"] == true}))
        .collect()
}
/// Only numbers that are in the list of `n` points, and new points that say something. A quote has to be in the page.
fn changed_points(v: &Value, n: usize, page: &str) -> Value {
    let list = |k: &str| -> Vec<u64> {
        let all = v[k].as_array().into_iter().flatten();
        all.filter_map(Value::as_u64)
            .filter(|x| (1..=n as u64).contains(x))
            .collect()
    };
    let t = |p: &Value, k: &str| p[k].as_str().unwrap_or("").trim().to_string();
    let new: Vec<Value> = v["add"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| !t(p, "text").is_empty())
        .take(20)
        .map(|p| {
            let quote = Some(t(p, "about")).filter(|q| page.contains(q.as_str()));
            json!({"text": t(p, "text"), "quote": quote.unwrap_or_default(), "instruction": t(p, "instruction")})
        })
        .collect();
    json!({"done": list("done"), "reopen": list("reopen"), "add": new})
}
/// Without the signature: the app puts one there itself.
pub(crate) fn unsigned(text: &str) -> &str {
    text.trim_end().trim_end_matches('~').trim_end()
}
pub(crate) fn heading_ok(h: &str) -> bool {
    !h.is_empty() && h.chars().count() <= 200 && !h.contains(['\n', '\r'])
}

/// A change on Wikidata with everything the screen needs, or nothing if a part is missing or impossible.
fn on_wikidata(p: &Value) -> Option<Value> {
    static PROPERTY: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"^P[1-9]\d*$").unwrap());
    let t = |v: &Value, k: &str| v[k].as_str().unwrap_or("").trim().to_string();
    let item = t(p, "item").to_uppercase();
    let (action, value, was) = (t(p, "action"), t(p, "value"), t(p, "was"));
    let property = t(p, "property").to_uppercase();
    let name = matches!(action.as_str(), "label" | "description");
    let fits = match action.as_str() {
        "label" | "description" | "add" => !value.is_empty(),
        "change" | "remove" => true,
        _ => false,
    };
    if !crate::wikidata::is_item(&item) || !fits || !(name || PROPERTY.is_match(&property)) {
        return None;
    }
    let mut qualifiers = vec![];
    for q in p["qualifiers"].as_array().into_iter().flatten().take(10) {
        let (property, value) = (t(q, "property").to_uppercase(), t(q, "value"));
        if !PROPERTY.is_match(&property) || value.is_empty() {
            return None;
        }
        qualifiers.push(json!({"property": property, "value": value, "language": t(q, "language"), "unit": t(q, "unit")}));
    }
    let sources: Vec<&str> = p["sources"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| Some(s.as_str()?.trim()))
        .filter(|s| !s.is_empty() && crate::wdwrite::check_source(s).is_ok())
        .take(5)
        .collect();
    let rank = t(p, "rank");
    let rank = if matches!(rank.as_str(), "preferred" | "normal" | "deprecated") {
        rank
    } else {
        String::new()
    };
    Some(json!({
        "kind": "wikidata", "why": t(p, "why"), "item": item, "action": action,
        "property": if name { String::new() } else { property }, "value": value, "was": was, "rank": rank,
        "language": t(p, "language"), "unit": t(p, "unit"), "qualifiers": qualifiers, "sources": sources
    }))
}

/// Where the pages for find and replace can come from.
const SOURCES: [&str; 5] = [
    "external_links",
    "search",
    "category",
    "template",
    "whatlinkshere",
];
/// Find and replace with a plan that the screen can show, or nothing if it is unclear what should change.
/// Whether it publishes by itself is not for the AI to say.
fn replacing(p: &Value) -> Option<Value> {
    let t = |k: &str| p[k].as_str().unwrap_or("").trim().to_string();
    // Spaces at the ends can matter here.
    let (find, replace) = (p["find"].as_str()?, p["replace"].as_str().unwrap_or(""));
    if find.trim().is_empty()
        || find == replace
        || [find, replace].iter().any(|x| x.contains(['\n', '\r']))
    {
        return None;
    }
    let (mut source, mut value) = (t("source"), t("value"));
    if !SOURCES.contains(&source.as_str()) || value.is_empty() {
        let address = find.trim().starts_with("http://") || find.trim().starts_with("https://");
        (source, value) = if address {
            ("external_links".into(), find.trim().into())
        } else {
            (
                "search".into(),
                format!("insource:\"{}\"", find.replace('"', " ").trim()),
            )
        };
    }
    let mut days: Vec<u64> = p["days"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .filter(|d| (1..=7).contains(d))
        .collect();
    days.sort_unstable();
    days.dedup();
    let every = t("every");
    let every = match every.as_str() {
        "once" | "day" | "week" | "hours" => every,
        _ => "now".into(),
    };
    let time = jiff::civil::Time::strptime("%H:%M", t("time"))
        .map_or("03:00".into(), |x| x.strftime("%H:%M").to_string());
    let date = crate::days::read(&t("date")).map_or(String::new(), |x| x.to_string());
    let name: String = t("name").chars().take(80).collect();
    Some(
        json!({"kind": "replace", "why": t("why"), "name": name, "find": find, "replace": replace, "source": source, "value": value,
        "every": every, "time": time, "date": date, "days": days, "hours": p["hours"].as_u64().unwrap_or(24).clamp(1, 720), "pages": p["pages"].as_u64().unwrap_or(0)}),
    )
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
                    notes.push(format!("The app could not find this archive link at the Internet Archive. Open it before you use it: {url}"));
                    return None;
                }
                let warnings: Vec<String> = new_urls(given, &text).into_iter().map(added_note).collect();
                Some(json!({"kind": kind, "why": why, "page": page, "heading": heading, "text": text, "notes": warnings}))
            }),
            "wikidata" => on_wikidata(p).and_then(|mut w| {
                let text = proposed_text(&json!([w]));
                if let Some(url) = made_up(given, &text, archives) {
                    notes.push(format!("The app could not find this archive link at the Internet Archive. Open it before you use it: {url}"));
                    return None;
                }
                let warnings: Vec<String> = new_urls(given, &text).into_iter().map(added_note).collect();
                w["notes"] = json!(warnings);
                Some(w)
            }),
            "replace" if cfg!(not(mobile)) => replacing(p).and_then(|mut r| {
                let text = r["replace"].as_str().unwrap_or("").to_string();
                if let Some(url) = made_up(given, &text, archives) {
                    notes.push(format!("The app could not find this archive link at the Internet Archive. Open it before you use it: {url}"));
                    return None;
                }
                let warnings: Vec<String> = new_urls(given, &text).into_iter().map(added_note).collect();
                r["notes"] = json!(warnings);
                Some(r)
            }),
            "open_page" => title(p, "page").ok().map(|page| json!({"kind": kind, "why": why, "page": page, "instruction": t("instruction"), "notes": []})),
            "move" => title(p, "page").ok().zip(title(p, "new_title").ok()).filter(|(page, to)| page != to).map(|(page, to)| {
                let reason: String = unsigned(&t("text")).replace('\n', " ").chars().take(400).collect();
                json!({"kind": kind, "why": why, "page": page, "to": to, "reason": reason, "talk": true, "no_redirect": false, "notes": []})
            }),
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
    webview: tauri::Webview,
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
    let _work = crate::running::beside(crate::running::Kind::Ai, webview.label());
    let mut data = json!({"question": question, "wiki": settings.real_host(), "today": crate::days::today().to_string(), "time_now": jiff::ZonedDateTime::now().strftime("%H:%M").to_string(),
        "your_editor": crate::preferences::account(&settings.as_main_account()), "conversation_so_far": recent(conversation.clone())});
    if let Some(a) = about.filter(|a| !a.is_null()) {
        data["about"] = a;
    }
    let t = json!({"type": "string"});
    let schema = json!({"type": "object", "properties": {"answer": t, "proposals": proposal_schema()}, "required": ["answer", "proposals"]});
    let system = format!("{SYSTEM}\n\n{}\n\n{}", asked.tools.rules(), proposals());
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
    let local = cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some();
    let text = format!("{answer}\n{}", proposed_text(&v["proposals"]));
    let known = format!("{} {}", said.join(" "), archives.join(" "));
    let look = async { Ok(existing_archives(&text, &known, local).await) };
    archives.extend(stoppable(&chat, look).await.unwrap_or_default());
    let mut notes = asked.keep(&v["proposals"], &archives, &said.join(" "));
    if let Some(url) = made_up("", answer, &archives) {
        notes.push(format!("The app could not find this archive link at the Internet Archive. Open it before you use it: {url}"));
    }
    let known = said.join(" ");
    // Whoever stops here still gets the answer.
    let look = async { Ok(missing_notes(&text, &known, local).await) };
    notes.extend(stoppable(&chat, look).await.unwrap_or_default());
    let (proposals, seen) = asked.result();
    Ok(
        json!({"answer": answer, "proposals": proposals, "seen": seen, "notes": notes, "by": ai.answered_by()}),
    )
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
/// The AI drafted it, so the edit summary says so.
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
                let summary = format!("/* {heading} */ {}", crate::rules::summary::AI_TAG);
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
    fn the_ai_can_only_change_points_that_are_there() {
        let given = numbered(&[
            json!({"kind": "links", "text": "Dead", "quote": "x", "ready": true}),
            json!({}),
        ]);
        assert_eq!(
            given[0],
            json!({"number": 1, "kind": "links", "text": "Dead", "about": "x", "done": true})
        );
        assert_eq!(given[1]["done"], false);
        let v = json!({"done": [1, 3, 0, "2"], "reopen": [2], "add": [
            {"text": " Add a map ", "about": "A tram", "instruction": "Do"}, {"text": "Other", "about": "not there"}, {"text": ""}]});
        assert_eq!(
            changed_points(&v, 2, "A tram runs."),
            json!({"done": [1], "reopen": [2], "add": [
            {"text": "Add a map", "quote": "A tram", "instruction": "Do"}, {"text": "Other", "quote": "", "instruction": ""}]})
        );
        assert_eq!(
            changed_points(&Value::Null, 2, ""),
            json!({"done": [], "reopen": [], "add": []})
        );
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
    #[test]
    fn find_and_replace_has_a_plan() {
        let of = |v: Value| checked(&json!([v]), &[], "https://b.example/x").0;
        let r = of(
            json!({"kind": "replace", "find": "http://a.example/x", "replace": "https://b.example/x", "publish": true, "why": "w"}),
        );
        assert_eq!(
            (&r[0]["source"], &r[0]["value"], &r[0]["every"]),
            (
                &json!("external_links"),
                &json!("http://a.example/x"),
                &json!("now")
            )
        );
        assert_eq!(
            (&r[0]["publish"], &r[0]["notes"]),
            (&Value::Null, &json!([]))
        );
        let r = of(
            json!({"kind": "replace", "find": " ,", "replace": ",", "every": "week", "days": [5, 1, 9, 1], "time": "7:05", "why": ""}),
        );
        assert_eq!(
            (&r[0]["find"], &r[0]["value"], &r[0]["days"], &r[0]["time"]),
            (
                &json!(" ,"),
                &json!("insource:\",\""),
                &json!([1, 5]),
                &json!("07:05")
            )
        );
        // An address that the editor did not give comes with a warning.
        let r = of(
            json!({"kind": "replace", "find": "http://a.example/x", "replace": "https://c.example/", "why": ""}),
        );
        assert_eq!(r[0]["notes"].as_array().unwrap().len(), 1);
        for (find, replace) in [
            ("", "x"),
            ("a", "a"),
            ("a\nb", "x"),
            ("a", "https://web.archive.org/web/2020/http://x.org"),
        ] {
            assert!(
                of(json!({"kind": "replace", "find": find, "replace": replace, "why": ""}))
                    .is_empty(),
                "{find}"
            );
        }
    }
    #[test]
    fn a_change_on_wikidata_is_complete() {
        let of = |v: Value| checked(&json!([v]), &[], "").0;
        let good = of(
            json!({"kind": "wikidata", "item": "q84", "action": "change", "property": "P856", "was": "http://a.org/", "rank": "deprecated",
            "qualifiers": [{"property": "P582", "value": "2020-01-01"}], "sources": ["https://b.org/x", "https://en.wikipedia.org/wiki/A"], "why": "w"}),
        );
        assert_eq!(
            (&good[0]["item"], &good[0]["rank"]),
            (&json!("Q84"), &json!("deprecated"))
        );
        assert_eq!(good[0]["sources"], json!(["https://b.org/x"]));
        assert_eq!(good[0]["notes"].as_array().unwrap().len(), 1);
        assert_eq!(of(json!({"kind": "wikidata", "item": "Q84", "action": "description", "value": "city", "language": "en", "why": ""})).len(), 1);
        for bad in [
            json!({"kind": "wikidata", "item": "London", "action": "remove", "property": "P856"}),
            json!({"kind": "wikidata", "item": "Q84", "action": "add", "property": "P856"}),
            json!({"kind": "wikidata", "item": "Q84", "action": "add", "property": "website", "value": "x"}),
            json!({"kind": "wikidata", "item": "Q84", "action": "merge", "property": "P856", "value": "x"}),
            json!({"kind": "wikidata", "item": "Q84", "action": "change", "property": "P856", "qualifiers": [{"property": "end", "value": "2020"}]}),
            json!({"kind": "wikidata", "item": "Q84", "action": "change", "property": "P856", "value": "https://web.archive.org/web/2020/http://x.org"}),
        ] {
            assert!(of(bad.clone()).is_empty(), "{bad}");
        }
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
