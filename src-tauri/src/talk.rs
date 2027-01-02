//! Talk pages as a conversation: the topics of a page with who said what, and answering without wikitext.
//! Reading and answering go through DiscussionTools of the wiki. Where that is missing, `talktext.rs` does it.
use crate::chat::heading_ok;
use crate::error::{Error, Kind};
use crate::preferences::account;
use crate::state::AppState;
use crate::talktext::{self, gone, Target};
use crate::wiki::talk::{Placed, TalkPage};
use crate::wiki::{Storage, Wiki};
use crate::{db::Settings, Res};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;
use tauri::State;

const SEEN: &str = "talkseen";
const DRAFTS: &str = "talkdrafts";
/// How many pages and drafts are remembered.
const MOST: usize = 500;

/// A message that is not placed yet. Without a target it is a new topic.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Debug)]
#[serde(default)]
pub struct Draft {
    /// The comment it answers, as the screen calls it, or "new".
    key: String,
    /// What it answers, to show when that comment is gone.
    about: String,
    heading: String,
    text: String,
    time: i64,
}
type Drafts = BTreeMap<String, Vec<Draft>>;

/// Keeps this draft, or forgets it when nothing is in it.
fn kept(mut all: Drafts, page: &str, d: Draft) -> Drafts {
    let of_page = all.entry(page.into()).or_default();
    of_page.retain(|x| x.key != d.key);
    if !(d.text.trim().is_empty() && d.heading.trim().is_empty()) {
        of_page.push(d);
    }
    all.retain(|_, v| !v.is_empty());
    while all.values().map(Vec::len).sum::<usize>() > MOST {
        let oldest = all
            .iter()
            .min_by_key(|(_, v)| v.iter().map(|d| d.time).max())
            .map(|(k, _)| k.clone());
        oldest.and_then(|k| all.remove(&k));
    }
    all
}
fn read<T: serde::de::DeserializeOwned + Default>(state: &AppState, key: &str) -> Res<T> {
    let v = state.db().value(key)?;
    Ok(v.and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default())
}
fn page_key(settings: &Settings, title: &str) -> String {
    format!("{} {title}", settings.host())
}

/// Everything in a thread of DiscussionTools, in order. A reply comes after what it answers, one level deeper.
fn spread(v: &Value, from: &Value, out: &mut Vec<Value>) {
    let s = |k: &str| v[k].as_str().unwrap_or("");
    if v["type"] == "heading" {
        out.push(json!({"heading": talktext::plain(s("html")), "level": v["headingLevel"], "id": s("id"), "html": s("othercontent")}));
    } else {
        // Shown here, but it is on another page: true if the wiki does not know which.
        let elsewhere = match &from[s("id")] {
            Value::String(t) => t.clone(),
            Value::Bool(true) => "?".into(),
            _ => String::new(),
        };
        out.push(json!({"id": s("id"), "author": s("author"), "time": s("timestamp"), "depth": v["level"].as_i64().unwrap_or(1).max(1),
            "html": s("html"), "elsewhere": elsewhere}));
    }
    for r in v["replies"].as_array().into_iter().flatten() {
        spread(r, from, out);
    }
}
/// The topics for the screen. A smaller heading goes with the topic above it.
fn gathered(all: Vec<Value>) -> Vec<Value> {
    let mut out: Vec<Value> = vec![];
    for x in all {
        if x.get("heading").is_some() {
            let small = x["level"].as_i64().unwrap_or(0) > 2;
            let fits = small && out.last().is_some_and(|t| t["level"] == 2);
            if !fits {
                out.push(json!({"id": x["id"], "heading": x["heading"], "level": x["level"], "intro": x["html"], "items": []}));
                continue;
            }
        }
        if let Some(items) = out.last_mut().and_then(|t| t["items"].as_array_mut()) {
            items.push(x);
        }
    }
    out
}
fn from_tools(info: &Value) -> Vec<Value> {
    let mut all = vec![];
    for t in info["threaditemshtml"].as_array().into_iter().flatten() {
        spread(t, &info["transcludedfrom"], &mut all);
    }
    gathered(all)
}
fn from_text(text: &str, spaces: &[String]) -> Vec<Value> {
    let mut all = vec![];
    for (n, t) in talktext::topics(text, spaces).iter().enumerate() {
        // Without comments there are only templates, which look like nothing without the wiki.
        all.push(
            json!({"heading": t.heading, "level": t.level, "id": format!("t{n}"), "html": ""}),
        );
        for s in &t.said {
            all.push(json!({"id": "", "author": s.author, "stamp": s.stamp, "time": "", "depth": s.depth() + 1,
                "html": talktext::html(&text[s.from..s.to]), "elsewhere": ""}));
        }
    }
    gathered(all)
}

/// With your account if that works, because the wiki then says whether you can edit the page.
async fn reader(state: &AppState, settings: &Settings) -> Res<(Arc<Wiki>, bool)> {
    if !settings.user.trim().is_empty() {
        if let Ok(w) = state.logged_in(settings).await {
            return Ok((w, true));
        }
    }
    Ok((
        Arc::new(Wiki::new(&settings.api_url, &settings.user)?),
        false,
    ))
}
pub fn one_title(page: &str) -> Res<String> {
    crate::aitools::title(&json!({ "page": page }), "page")
}

/// The talk page with this title, or the one of the page with this title.
#[tauri::command]
pub async fn talk_load(state: State<'_, AppState>, wiki: String, page: String) -> Res<Value> {
    let settings = state.db().settings()?.for_wiki(&wiki)?.as_main_account();
    let asked = one_title(&page)?;
    let (mut w, mut known) = reader(&state, &settings).await?;
    let mut p = w.talk_page(&asked).await;
    if p.as_ref().is_err_and(|e| e.is(Kind::SessionExpired)) {
        state.session.lock().await.clear();
        (w, known) = reader(&state, &settings).await?;
        p = w.talk_page(&asked).await;
    }
    let p = p?;
    if !p.wikitext {
        return Ok(json!({"title": p.title, "other": true, "topics": []}));
    }
    let (topics, below) = tokio::join!(content(&w, &p), w.below(&p.title, p.space));
    let (topics, tools) = topics?;
    let key = page_key(&settings, &p.title);
    let seen: BTreeMap<String, String> = read(&state, SEEN)?;
    let drafts: Drafts = read(&state, DRAFTS)?;
    Ok(
        json!({"title": p.title, "space": p.space, "missing": p.missing, "open": p.open, "account": if known { account(&settings) } else { String::new() },
        "topics": topics, "tools": tools, "below": below.unwrap_or_default(), "since": seen.get(&key), "drafts": drafts.get(&key)}),
    )
}
/// The topics, and whether DiscussionTools gave them.
async fn content(w: &Wiki, p: &TalkPage) -> Res<(Vec<Value>, bool)> {
    if p.missing {
        return Ok((vec![], true));
    }
    // A very long page can be too much for it. Then the text itself still works.
    if let Ok(Some(info)) = w.threads(&p.title).await {
        return Ok((from_tools(&info), true));
    }
    let text = w.pages(std::slice::from_ref(&p.title)).await?;
    let text = text.into_iter().next().map_or(String::new(), |x| x.1.text);
    Ok((from_text(&text, &w.user_spaces().await?), false))
}

/// Remembers up to when you read this page. What is newer next time is marked.
#[tauri::command]
pub fn talk_seen(state: State<AppState>, wiki: String, page: String, time: String) -> Res<()> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let mut all: BTreeMap<String, String> = read(&state, SEEN)?;
    let key = page_key(&settings, &page);
    if all.get(&key).is_some_and(|t| *t >= time) {
        return Ok(());
    }
    all.insert(key, time);
    while all.len() > MOST {
        let oldest = all.iter().min_by_key(|x| x.1).map(|x| x.0.clone());
        oldest.and_then(|k| all.remove(&k));
    }
    let all = serde_json::to_string(&all).map_err(|e| e.to_string())?;
    state.db().set_value(SEEN, &all)
}

/// Keeps what you typed. An empty one is forgotten.
#[tauri::command]
pub fn talk_draft(state: State<AppState>, wiki: String, page: String, draft: Draft) -> Res<()> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let draft = Draft {
        time: crate::days::seconds(),
        ..draft
    };
    let all = kept(read(&state, DRAFTS)?, &page_key(&settings, &page), draft);
    let all = serde_json::to_string(&all).map_err(|e| e.to_string())?;
    state.db().set_value(DRAFTS, &all)
}

/// The message as wikitext, in paragraphs, with one signature. Who signs out of habit gets it where they typed it: on a
/// line of its own, or behind the last words.
fn message(text: &str, between: &str) -> Res<String> {
    let typed = text.trim_end();
    // One or two are no signature.
    let signed = typed.ends_with("~~~");
    let words = if signed {
        typed.trim_end_matches('~')
    } else {
        typed
    };
    let apart = signed && words.trim_end_matches([' ', '\t']).ends_with('\n');
    let lines = talktext::from_plain(words);
    if lines.is_empty() {
        return Err("Write a message first.".into());
    }
    let space = if apart { between } else { " " };
    Ok(format!("{}{space}~~~~", lines.join(between)))
}
/// The heading of a new topic.
fn checked_subject(heading: &str) -> Res<String> {
    let heading = heading.trim();
    if !heading_ok(heading) {
        return Err("Enter a subject and a message.".into());
    }
    Ok(talktext::subject(heading))
}

/// How the message will look, with your signature. Nothing is saved.
#[tauri::command]
pub async fn talk_look(
    state: State<'_, AppState>,
    wiki: String,
    page: String,
    heading: Option<String>,
    text: String,
) -> Res<String> {
    let settings = state.db().settings()?.for_wiki(&wiki)?.as_main_account();
    let page = one_title(&page)?;
    let mut all = message(&text, "\n\n")?;
    if let Some(h) = heading {
        all = format!("== {} ==\n\n{all}", checked_subject(&h)?);
    }
    state.logged_in(&settings).await?.example(&page, &all).await
}

/// Places a message that you saw: an answer with `to`, and otherwise a new topic.
#[tauri::command]
pub async fn talk_place(
    state: State<'_, AppState>,
    wiki: String,
    page: String,
    heading: String,
    text: String,
    to: Option<Target>,
) -> Res<String> {
    let settings = state.db().settings()?.for_wiki(&wiki)?.as_main_account();
    let page = one_title(&page)?;
    let (heading, text) = match &to {
        None => (checked_subject(&heading)?, message(&text, "\n\n")?),
        Some(_) => (String::new(), message(&text, "\n")?),
    };
    if settings.testmode {
        return Ok("Test mode: the message was not placed.".into());
    }
    let _slot = state.saving.lock().await;
    let mut again = true;
    loop {
        let w = state.logged_in(&settings).await?;
        let r = place(&w, &page, &heading, &text, to.as_ref(), &account(&settings)).await;
        match r {
            // Nothing was placed then, so once more with a new session.
            Err(e) if e.is(Kind::SessionExpired) && again => {
                again = false;
                state.session.lock().await.clear();
            }
            r => return r.map(|()| format!("Message posted on {page}.")),
        }
    }
}
/// Without an answer of the wiki, a message can be on the page after all.
fn unclear(e: &Error) -> bool {
    let certain = [Kind::NotSaved, Kind::SessionExpired, Kind::NoConnection];
    !certain.iter().any(|kind| e.is(*kind))
}
const ELSEWHERE: &str = "This comment is on another page, which is shown here. Reply there.";
async fn place(
    w: &Wiki,
    page: &str,
    heading: &str,
    text: &str,
    to: Option<&Target>,
    own: &str,
) -> Res<()> {
    let before = w.last_revision(page).await?.0;
    let r = match to {
        None => w.section(page, heading, text, None).await,
        Some(t) if t.id.is_empty() => in_text(w, page, t, text).await,
        Some(t) => match w.answer(page, &t.id, text).await {
            Ok(Placed::Yes) => Ok(()),
            Ok(Placed::Gone) => Err(gone()),
            Ok(Placed::Elsewhere) => Err(Error::new(Kind::NotSaved, ELSEWHERE)),
            Err(e) => Err(e),
        },
    };
    let Err(e) = r else { return Ok(()) };
    if !unclear(&e) {
        return Err(e);
    }
    match w.last_revision(page).await {
        Ok((now, who, _)) if now != before && who == own => Ok(()),
        // After a timeout it can still be on its way.
        Ok((now, ..)) if now == before && !e.is(Kind::WikiSilent) => Err(e),
        _ => Err("Wikipedia gave no clear answer. Look at the page before you post again: your message may be there already.".into()),
    }
}
/// Puts the answer in the text of the page. If somebody was just ahead, once more in the newest version.
async fn in_text(w: &Wiki, page: &str, to: &Target, text: &str) -> Res<()> {
    let spaces = w.user_spaces().await?;
    let mut conflict = String::new();
    for _ in 0..2 {
        let p = w.pages(&[page.to_string()]).await?;
        let p = p.into_iter().next().ok_or_else(gone)?.1;
        let all = talktext::with_answer(&p.text, to, text, &spaces)?;
        let summary = format!("/* {} */", to.heading);
        match w
            .edit_page(p.id, p.revision, &all, &summary, false, false)
            .await?
        {
            Storage::Succeeded(_) => return Ok(()),
            Storage::Conflict(why) => conflict = why,
        }
    }
    Err(Error::new(
        Kind::NotSaved,
        format!("Message not placed: {conflict}"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As the English Wikipedia answers, without what the app does not use.
    fn example() -> Value {
        json!({"threaditemshtml": [
            {"headingLevel": null, "type": "heading", "level": 0, "id": "h-", "html": "", "othercontent": "<div>Header</div>", "replies": []},
            {"headingLevel": 2, "type": "heading", "level": 0, "id": "h-Cup-1", "html": "A <i>cup</i> &amp; more", "replies": [
                {"type": "comment", "level": 1, "id": "c-An-1", "author": "An", "timestamp": "2026-05-01T10:00:00Z", "html": "<p>Hot?</p>", "replies": [
                    {"type": "comment", "level": 2, "id": "c-Bo-2", "author": "Bo", "timestamp": "2026-05-01T10:05:00Z", "html": "Yes", "replies": []}]}]},
            {"headingLevel": 3, "type": "heading", "level": 0, "id": "h-Vote", "html": "Vote", "replies": [
                {"type": "comment", "level": 1, "id": "c-Cy-3", "author": "Cy", "timestamp": "2026-05-02T10:00:00Z", "html": "For", "replies": []}]},
            {"headingLevel": 2, "type": "heading", "level": 0, "id": "h-Empty", "html": "Empty", "othercontent": "<p>Nobody signed</p>", "replies": []}
        ], "transcludedfrom": {"c-An-1": false, "c-Bo-2": "Talk:Cups", "c-Cy-3": true}})
    }
    #[test]
    fn topics_from_the_wiki() {
        let t = from_tools(&example());
        let names: Vec<_> = t.iter().map(|t| t["heading"].as_str().unwrap()).collect();
        assert_eq!(names, ["", "A cup & more", "Empty"]);
        assert_eq!(t[0]["intro"], "<div>Header</div>");
        let items = t[1]["items"].as_array().unwrap();
        assert_eq!(items.len(), 4);
        assert_eq!(
            (&items[1]["author"], &items[1]["depth"]),
            (&json!("Bo"), &json!(2))
        );
        assert_eq!(items[1]["elsewhere"], "Talk:Cups");
        assert_eq!(items[2]["heading"], "Vote");
        assert_eq!(
            (&items[0]["elsewhere"], &items[3]["elsewhere"]),
            (&json!(""), &json!("?"))
        );
    }
    #[test]
    fn the_same_from_the_text() {
        let text = "{{Header}}\n== A ==\nHi [[User:An|An]] 10:00, 1 May 2026 (UTC)\n:Yes\n=== B ===\nNo\n== C ==\n";
        let t = from_text(text, &[]);
        assert_eq!(t.len(), 3);
        let items = t[1]["items"].as_array().unwrap();
        assert_eq!(items.len(), 4);
        assert_eq!(items[0]["stamp"], "10:00, 1 May 2026 (UTC)");
        assert_eq!(
            (&items[1]["author"], &items[1]["depth"]),
            (&json!(""), &json!(2))
        );
        assert_eq!(items[2]["heading"], "B");
    }
    #[test]
    fn one_signature() {
        assert_eq!(message("Hi\n\nthere ~~~~", "\n").unwrap(), "Hi\nthere ~~~~");
        assert!(message(" ~~~~ ", "\n").is_err());
        for (typed, placed) in [
            ("Hi", "Hi ~~~~"),
            ("Hi ~~~", "Hi ~~~~"),
            ("Hi~", "Hi~ ~~~~"),
            ("Hi,\n~~~~\n", "Hi,\n\n~~~~"),
            ("Hi,\r\n\r\n ~~~~", "Hi,\n\n~~~~"),
        ] {
            assert_eq!(message(typed, "\n\n").unwrap(), placed, "{typed}");
        }
        assert!(checked_subject(" ").is_err() && checked_subject("a\nb").is_err());
    }
    #[test]
    fn drafts_per_comment() {
        let d = |key: &str, text: &str, time| Draft {
            key: key.into(),
            text: text.into(),
            time,
            ..Default::default()
        };
        let all = kept(Drafts::new(), "w A", d("c1", "x", 1));
        let all = kept(all, "w A", d("new", "y", 2));
        let all = kept(all, "w A", d("c1", "z", 3));
        assert_eq!(all["w A"], [d("new", "y", 2), d("c1", "z", 3)]);
        let all = kept(all, "w A", d("new", " ", 4));
        assert_eq!(all["w A"].len(), 1);
        assert!(kept(all, "w A", d("c1", "", 5)).is_empty());
        let many = (0..=MOST as i64).fold(Drafts::new(), |a, n| {
            kept(a, &format!("w {n}"), d("new", "x", n))
        });
        assert!(many.len() == MOST && !many.contains_key("w 0"));
    }
    #[test]
    fn only_looks_again_when_it_is_not_clear() {
        assert!(unclear(&crate::wiki::returned(
            reqwest::StatusCode::BAD_GATEWAY
        )));
        assert!(unclear(&Error::new(Kind::WikiSilent, "")) && unclear(&"Other".into()));
        assert!(!unclear(&gone()) && !unclear(&Error::new(Kind::NotSaved, "")));
        assert!(!unclear(&Error::no_connection()) && !unclear(&Error::session_expired()));
    }
}
