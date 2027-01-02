//! Editing a single page by hand, with help from the AI.
use super::approve::catch_up;
use super::compute::{compute, Round};
use super::fitting;
use super::list::{equal_wiki, titles_from};
use crate::db::db_error;
use crate::rules::{self, Task};
use crate::wiki::{Page, Wiki};
use crate::{assistant::Assistant, problemlist, scan, state::AppState, Res};
use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};
use tauri::State;

/// The screen recognises this start and then offers to create the page.
pub(super) const PRESENT_NOT: &str = "This page does not exist: ";

/// Hidden task per wiki with the pages you edit one by one.
pub(super) fn single_id(state: &AppState, host: &str) -> Res<Option<i64>> {
    state
        .db()
        .0
        .query_row(
            "SELECT id FROM task WHERE single=1 AND wiki=?1",
            [host],
            |r| r.get(0),
        )
        .optional()
        .map_err(db_error)
}

/// A redirect that was asked for, and the page it leads to.
#[derive(serde::Serialize)]
pub struct Followed {
    from: String,
    to: String,
}
/// An address such as "…?title=Coffee&redirect=no" asks for the redirect itself.
fn wants_redirect(address: &str) -> bool {
    address.trim_start().starts_with("http")
        && address
            .split(['?', '&', '#'])
            .skip(1)
            .any(|p| p == "redirect=no")
}
/// Where a redirect leads to, as on the wiki itself. Nothing if the page is no redirect, or if you were editing the
/// redirect.
#[tauri::command]
pub async fn single_follow(
    state: State<'_, AppState>,
    wiki: String,
    title: String,
) -> Res<Option<Followed>> {
    let Some(t) = titles_from(&title).into_iter().next() else {
        return Ok(None);
    };
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    if wants_redirect(&title) || equal_wiki(&title, &settings).is_err() {
        return Ok(None);
    }
    let from = problemlist::title_on(&settings.real_host(), &t);
    if let Some(task) = single_id(&state, &settings.host())? {
        let unfinished: bool = state.db().0.query_row(
            "SELECT EXISTS(SELECT 1 FROM page WHERE task_id=?1 AND title=?2 AND status IN ('ready','trial','saving') AND (draft<>'' OR updated<>old))",
            params![task, from],
            |r| r.get(0),
        ).map_err(db_error)?;
        if unfinished {
            return Ok(None);
        }
    }
    let to = Wiki::new(&settings.api_url, &settings.user)?
        .redirect_targets(std::slice::from_ref(&t))
        .await?
        .remove(&t);
    Ok(to.map(|to| Followed { from, to }))
}

/// Opens one page to edit by hand. An unfinished edit stays, except with `fresh`.
#[tauri::command]
pub async fn single_open(
    state: State<'_, AppState>,
    wiki: String,
    title: String,
    fresh: bool,
    create: bool,
) -> Res<i64> {
    let t = titles_from(&title)
        .into_iter()
        .next()
        .ok_or("Enter the title or address of a page.")?;
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    equal_wiki(&title, &settings)?;
    let p = Wiki::new(&settings.api_url, &settings.user)?
        .pages(std::slice::from_ref(&t))
        .await?
        .into_iter()
        .next()
        .map(|x| x.1);
    let p = match p {
        Some(p) => p,
        // Page number and revision zero: the page does not exist yet.
        None if create => Page {
            id: 0,
            revision: 0,
            title: problemlist::title_on(&settings.real_host(), &t),
            text: String::new(),
            time: String::new(),
            author: String::new(),
        },
        None => return Err(format!("{PRESENT_NOT}{t}").into()),
    };
    let task = match single_id(&state, &settings.host())? {
        Some(t) => t,
        None => {
            let db = state.db();
            db.0.execute(
                "INSERT INTO task(name,config,single,wiki) VALUES('Single page''s','{}',1,?1)",
                [settings.host()],
            )
            .map_err(db_error)?;
            db.0.last_insert_rowid()
        }
    };
    let db = state.db();
    let existing: Option<(i64, String, Option<i64>, bool)> = db.0.query_row("SELECT id,status,revision,draft<>'' OR updated<>old FROM page WHERE task_id=?1 AND title=?2", params![task, p.title], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).optional().map_err(db_error)?;
    if let Some((id, status, _, work)) = &existing {
        if status == "saving" {
            return Err(format!("{} is being saved.", p.title).into());
        }
        if !fresh && matches!(status.as_str(), "ready" | "trial") && *work {
            let id = *id;
            drop(db);
            catch_up(&state, id, &p)?;
            return Ok(id);
        }
    }
    let busy = match scan::in_use(&p.text) {
        Some(template) => json!([format!(
            "This page has {template}: somebody else is working on it."
        )]),
        None => json!([]),
    };
    db.0.execute(
        "INSERT INTO page(task_id,title,status,page_id,revision,old,updated,notes) VALUES(?1,?2,'ready',?3,?4,?5,?5,?6)
         ON CONFLICT(task_id,title) DO UPDATE SET status='ready',reason='',page_id=?3,revision=?4,old=?5,updated=?5,actions='[]',notes=?6,summary='',minor=0,draft='',adjusted=0,computed='',new_revision=NULL,reject_reason='',changed=CURRENT_TIMESTAMP",
        params![task, p.title, p.id, p.revision, p.text, busy.to_string()]).map_err(db_error)?;
    db.0.query_row(
        "SELECT id FROM page WHERE task_id=?1 AND title=?2",
        params![task, p.title],
        |r| r.get(0),
    )
    .map_err(db_error)
}

/// Gives an unfinished page another title here in the app. True if that worked: what you did under the new title before stays.
fn rename(db: &rusqlite::Connection, task: i64, from: &str, to: &str) -> Res<bool> {
    db.execute("DELETE FROM page WHERE task_id=?1 AND title=?2 AND status<>'saving' AND NOT (status IN ('ready','trial') AND (draft<>'' OR updated<>old)) AND EXISTS(SELECT 1 FROM page WHERE task_id=?1 AND title=?3)", params![task, to, from]).map_err(db_error)?;
    let n = db
        .execute(
            "UPDATE OR IGNORE page SET title=?3 WHERE task_id=?1 AND title=?2 AND status<>'saving'",
            params![task, from, to],
        )
        .map_err(db_error)?;
    Ok(n > 0)
}
#[derive(serde::Serialize)]
pub struct Moved {
    message: String,
    /// The new title, as the wiki writes it. Empty in test mode: then nothing moved.
    title: String,
}
/// Moves a page, and what you have open of it. A page that is not on the wiki yet only gets another title here.
#[tauri::command]
pub async fn page_move(
    state: State<'_, AppState>,
    wiki: String,
    title: String,
    action: crate::pageaction::Action,
) -> Res<Moved> {
    let settings = state.db().settings()?.for_wiki(&wiki)?.as_main_account();
    let to = titles_from(&action.to)
        .into_iter()
        .next()
        .map(|t| problemlist::title_on(&settings.real_host(), &t))
        .ok_or("Enter a new title that differs from the old one.")?;
    if to == title {
        return Err("Enter a new title that differs from the old one.".into());
    }
    let task = single_id(&state, &settings.host())?;
    let draft: bool = match task {
        Some(t) => state.db().0.query_row("SELECT EXISTS(SELECT 1 FROM page WHERE task_id=?1 AND title=?2 AND page_id=0 AND status IN ('ready','trial'))", params![t, title], |r| r.get(0)).map_err(db_error)?,
        None => false,
    };
    let message = if draft {
        let there = Wiki::new(&settings.api_url, &settings.user)?
            .facts(std::slice::from_ref(&to))
            .await?
            .values()
            .any(|f| !f.missing);
        if there {
            return Err(format!("There is already a page with this title: {to}").into());
        }
        format!("The new page is now called {to}. Nothing has been published.")
    } else {
        let action = crate::pageaction::Action {
            what: "move".into(),
            to: to.clone(),
            ..action
        };
        let message = crate::pageaction::carry_out(&state, &settings, &title, &action).await?;
        if settings.testmode {
            return Ok(Moved {
                message,
                title: String::new(),
            });
        }
        message
    };
    if let Some(t) = task {
        rename(&state.db().0, t, &title, &to)?;
    }
    Ok(Moved { message, title: to })
}

/// The newest part of a conversation that still fits with the page, oldest first.
pub(crate) fn recent(conversation: Vec<Value>) -> Vec<Value> {
    let mut room = 40_000usize;
    let mut out: Vec<Value> = conversation
        .into_iter()
        .rev()
        .map_while(|t| {
            room = room.checked_sub(t.to_string().len())?;
            Some(t)
        })
        .collect();
    out.reverse();
    out
}

/// Help in the editor: returns an adjusted text, for the AI also each edit apart, and saves nothing.
#[tauri::command]
pub async fn single_help(
    app: tauri::AppHandle,
    webview: tauri::Webview,
    state: State<'_, AppState>,
    wiki: String,
    title: String,
    text: String,
    original: Option<String>,
    what: String,
    instruction: String,
    conversation: Vec<Value>,
    chat: Option<String>,
    points: Option<Vec<Value>>,
    summary: Option<String>,
    tasks: Option<bool>,
) -> Res<Value> {
    let home = state.db().settings()?;
    let settings = home.for_wiki(&wiki)?;
    let chat = chat.unwrap_or_default();
    let t = fitting(help_task(&what, instruction)?, &settings);
    let own_tasks = super::schedule::for_ai(&state, &settings, tasks == Some(true))?;
    let w = Wiki::new(&settings.api_url, &settings.user)?;
    let ai = if what == "ai" {
        Some(Assistant::new(&settings, &state.workdir)?)
    } else {
        None
    };
    let _work =
        (ai.is_some()).then(|| crate::running::beside(crate::running::Kind::Ai, webview.label()));
    // The AI can then also answer questions about what others changed.
    let history = if ai.is_some() {
        Some(super::past::page_history(&w, &title).await)
    } else {
        None
    };
    let so_far = original
        .filter(|o| *o != text)
        .map(|o| crate::vandal::core(&o, &text));
    let p = Page {
        id: 0,
        revision: 0,
        title,
        text,
        time: String::new(),
        author: String::new(),
    };
    let round = Round {
        language: settings.wikilanguage().into(),
        ai,
        typos: vec![],
        account: String::new(),
        w: &w,
        choices: Default::default(),
        wikidata: Default::default(),
        subjects: Default::default(),
        disambiguations: Default::default(),
        earlier: vec![],
        conversation: recent(conversation),
        so_far,
        history,
        chat: (what == "ai").then(|| {
            crate::chat::Asked::new(&app, &chat, &home, &settings)
                .with_points(points)
                .with_summary(summary)
                .with_tasks(own_tasks)
        }),
    };
    let r = crate::chat::stoppable(&chat, compute(&t, &p, "", "", &round)).await;
    if let Some(a) = &round.ai {
        a.book(&state);
    }
    let b = r?;
    let answer = if what == "ai" { ai_answer(&b) } else { "" };
    let by = round.ai.as_ref().map(Assistant::answered_by);
    let points = round.chat.as_ref().map(|c| c.points_changed());
    let new_summary = round.chat.as_ref().map(|c| c.new_summary());
    let (proposals, seen) = round
        .chat
        .map_or_else(Default::default, crate::chat::Asked::result);
    Ok(json!({
        "by": by,
        "points": points,
        "new_summary": new_summary,
        "proposals": proposals,
        "seen": seen,
        "answer": answer,
        "edits": b.ai_edits,
        "actions": b.u.actions,
        "text": b.u.text,
        "changed": b.u.text != p.text && b.status == "ready",
        "summary": b.summary,
        "substantive": b.u.substantive,
        "notes": b.u.notes,
        "reason": b.reason,
    }))
}

/// The task behind a button for help: "cleanup", "links" or "ai".
fn help_task(what: &str, instruction: String) -> Res<Task> {
    // Whoever clicks the button wants the result, also when it is only cosmetic.
    let mut t = Task {
        redirects_skip: false,
        dp_skip: false,
        skip_templates_over: vec![],
        only_minor_skip: false,
        ..Default::default()
    };
    match what {
        "cleanup" => {
            t.tight_columns = true;
            t.fixes = rules::fixes::FIXES
                .iter()
                .map(|x| x.id)
                .filter(|x| !rules::skip::BY_CHOICE.contains(x))
                .map(String::from)
                .collect()
        }
        "links" => (t.dead_links, t.dead_links_plain) = (true, true),
        "ai" if !instruction.trim().is_empty() => t.ai_instruction = instruction,
        _ => return Err("Write an instruction for the AI first.".into()),
    }
    Ok(t)
}

/// What the AI says itself gets its own place on the screen.
fn ai_answer(b: &super::compute::Computed) -> &str {
    if b.status == "ready" {
        &b.reason
    } else {
        b.reason.strip_prefix("No change. AI: ").unwrap_or("")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_address_can_ask_for_the_redirect() {
        for (address, expected) in [
            (
                "https://en.wikipedia.org/w/index.php?title=Cofee&redirect=no",
                true,
            ),
            ("https://en.wikipedia.org/wiki/Cofee?redirect=no", true),
            ("https://en.wikipedia.org/wiki/Cofee", false),
            ("Cofee", false),
        ] {
            assert_eq!(wants_redirect(address), expected, "{address}");
        }
    }
}

#[cfg(test)]
mod moving {
    use super::*;
    #[test]
    fn a_draft_follows_its_page() {
        let db = crate::db::Db::open(std::path::Path::new(":memory:")).unwrap();
        db.0.execute_batch("INSERT INTO page(task_id,title,status,old,updated) VALUES(9,'A','ready','a','b'),(9,'B','published','',''),(9,'C','ready','c','d')").unwrap();
        // What is left of an earlier visit makes room, but unfinished work does not.
        assert!(rename(&db.0, 9, "A", "B").unwrap());
        assert!(!rename(&db.0, 9, "B", "C").unwrap());
        assert!(!rename(&db.0, 9, "X", "Y").unwrap());
        let all: String = db.0.query_row("SELECT group_concat(title||updated,' ') FROM (SELECT * FROM page WHERE task_id=9 ORDER BY title)", [], |r| r.get(0)).unwrap();
        assert_eq!(all, "Bb Cd");
    }
}
