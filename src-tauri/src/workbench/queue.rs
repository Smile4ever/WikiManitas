//! Going through the list: preparing proposals, and saving by itself what needs nobody.
use super::ai::examples;
use super::approve::approve;
use super::compute::{compute, save_computed, Round};
use super::page::fetch;
use super::tasks::is_single;
use super::typos::{fetch_typos, typokey};
use super::{fitting, set_status, settings_for_task, task};
use crate::db::{db_error, Settings};
use crate::rules::{Rule, Task};
use crate::wiki::{Page, Wiki};
use crate::{assistant::Assistant, progress::report, state::AppState, Res};
use rusqlite::{params, OptionalExtension};
use std::collections::HashMap;
use std::sync::atomic::Ordering::SeqCst;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, State};

/// Computes proposals for waiting pages, until `target` are ready or the list is finished.
#[tauri::command]
pub async fn preparing(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
    target: usize,
) -> Res<String> {
    let r = calculate(&app, &state, id, target).await;
    crate::progress::finished(&app);
    r
}

pub(super) async fn calculate(
    app: &AppHandle,
    state: &AppState,
    id: i64,
    target: usize,
) -> Res<String> {
    let _busy = state.start()?;
    propose(app, state, id, target).await
}

/// Everything that stays the same for all pages of a round.
async fn begin<'a>(
    app: &AppHandle,
    state: &AppState,
    id: i64,
    settings: &Settings,
    t: &Task,
    w: &'a Wiki,
) -> Res<Round<'a>> {
    let ai = if t.ai_instruction.trim().is_empty() && !(t.dp && t.dp_ai) {
        None
    } else {
        Some(Assistant::new(settings, &state.workdir)?)
    };
    Ok(Round {
        language: settings.wikilanguage().into(),
        w,
        ai,
        typos: spelling_list(app, state, settings, &t.typo_page).await?,
        account: crate::preferences::account(settings),
        earlier: if t.ai_learn && !t.ai_instruction.trim().is_empty() {
            examples(state, id)?
        } else {
            vec![]
        },
        conversation: vec![],
        so_far: None,
        history: None,
        chat: None,
        choices: Default::default(),
        wikidata: Default::default(),
        subjects: Default::default(),
        disambiguations: Default::default(),
    })
}
/// The spelling rules on this wiki page, from the database or else from the wiki.
pub(super) async fn spelling_list(
    app: &AppHandle,
    state: &AppState,
    settings: &Settings,
    page: &str,
) -> Res<Vec<Rule>> {
    let title = page.trim();
    if title.is_empty() {
        return Ok(vec![]);
    }
    let read = || -> Res<Option<String>> {
        state
            .db()
            .0
            .query_row(
                "SELECT rules FROM typolist WHERE title=?1",
                [typokey(settings, title)],
                |r| r.get(0),
            )
            .optional()
            .map_err(db_error)
    };
    if read()?.is_none() {
        report(app, format!("Fetching spelling list {title}"), 0, 0);
        fetch_typos(state, settings, title).await?;
    }
    Ok(serde_json::from_str(&read()?.unwrap_or_default()).unwrap_or_default())
}
/// The next pages that wait: number, title, problem from a problem list, and row from Quarry.
fn waiting(state: &AppState, id: i64, count: usize) -> Res<Vec<(i64, String, String, String)>> {
    let db = state.db();
    let mut q = db.0.prepare("SELECT id,title,problem_note,source_row FROM page WHERE task_id=?1 AND status='waiting' ORDER BY sequence,id LIMIT ?2").map_err(db_error)?;
    let r = q
        .query_map(params![id, count as i64], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}
/// The page to work on, or why it is skipped. `missing` is the setting for pages that do not exist.
fn page_for(
    title: &str,
    found: &mut HashMap<String, Page>,
    missing: &str,
) -> Result<Page, &'static str> {
    match (found.remove(title), missing) {
        (Some(_), "only") => Err("This page already exists"),
        (Some(p), _) => Ok(p),
        (None, "") => Err("Page does not exist"),
        // Page number and revision zero: saving creates the page.
        (None, _) => Ok(Page {
            id: 0,
            revision: 0,
            title: title.into(),
            text: String::new(),
            time: String::new(),
            author: String::new(),
        }),
    }
}

/// The caller holds the running task.
pub(super) async fn propose(
    app: &AppHandle,
    state: &AppState,
    id: i64,
    target: usize,
) -> Res<String> {
    let settings = settings_for_task(state, id)?;
    let t = fitting(task(state, id)?, &settings);
    let w = Wiki::new(&settings.api_url, &settings.user)?;
    let mut round = begin(app, state, id, &settings, &t, &w).await?;
    let target = target.clamp(1, 1000);
    let (mut viewed, mut ready) = (0, 0);
    let mut last = Instant::now();
    let slot = |viewed: usize, ready: usize, before: &str| {
        format!("{before}{viewed} pages processed, {ready} with changes.")
    };
    // With AI, pages cost usage; then every page viewed counts towards the target.
    let along_ai = round.ai.is_some();
    while if along_ai {
        viewed < target
    } else {
        ready < target
    } {
        let count = if along_ai {
            (target - viewed).min(10)
        } else {
            50
        };
        let row = waiting(state, id, count)?;
        if row.is_empty() {
            break;
        }
        let titles: Vec<String> = row.iter().map(|r| r.1.clone()).collect();
        let mut found: HashMap<String, Page> = w.pages(&titles).await?.into_iter().collect();
        if t.dp_skip {
            // Without an answer the template in the text still tells it.
            let known = w.disambigpages(&titles).await.unwrap_or_default();
            round.disambiguations = known.into_iter().flat_map(|(a, b)| [a, b]).collect();
        }
        if crate::wikidata::used(&t) {
            report(app, "Fetching data from Wikidata".into(), 0, 0);
            round.wikidata =
                crate::wikidata::items(&settings, &w, &titles, || state.stop.load(SeqCst)).await?;
        }
        if crate::classes::used(&t) {
            report(app, "Reading the articles of these talk pages".into(), 0, 0);
            round.subjects = crate::classes::subjects(&w, &titles).await?;
        }
        let ai = &round.ai;
        for (pid, title, problem, source_row) in row {
            if state.stop.load(SeqCst) {
                return Ok(slot(viewed, ready, "Stopped. "));
            }
            if ready >= target {
                break;
            }
            viewed += 1;
            if last.elapsed().as_millis() > 120
                || ai.is_some()
                || t.dead_links
                || t.dead_links_plain
                || t.dp
            {
                let usage = ai
                    .as_ref()
                    .map_or(String::new(), |a| format!(", {}", a.usage_line()));
                let done = if ai.is_some() { viewed - 1 } else { ready };
                let text = format!("{title}: {ready} with changes{usage}");
                report(app, text, done, target);
                last = Instant::now();
            }
            let p = match page_for(&title, &mut found, &t.missing) {
                Ok(p) => p,
                Err(why) => {
                    set_status(state, pid, "skipped", why)?;
                    continue;
                }
            };
            let r = tokio::select! {
                r = compute(&t, &p, &problem, &source_row, &round) => r,
                _ = async { while !state.stop.load(SeqCst) { tokio::time::sleep(Duration::from_millis(150)).await } } => continue,
            };
            let full = ai.as_ref().and_then(|a| a.book(state));
            match r {
                Ok(b) => {
                    ready += (b.status == "ready") as usize;
                    save_computed(state, pid, &t, &p, &b)?;
                }
                // With an AI error (limit, login) there is no point in going on; the page keeps waiting.
                Err(e) if ai.is_some() => {
                    return Err(format!("{} {e}", slot(viewed - 1, ready, "Stopped. ")))
                }
                // Without a connection every next page would fail too.
                Err(e) if e == crate::wiki::NO_CONNECTION => return Err(e),
                Err(e) => set_status(state, pid, "error", &e)?,
            }
            if let Some(m) = full {
                return Ok(format!("{} {m}", slot(viewed, ready, "")));
            }
        }
        let _ = app.emit("refreshed", ());
    }
    Ok(slot(viewed, ready, "")
        + &round
            .ai
            .as_ref()
            .map_or(String::new(), |a| format!(" Usage: {}.", a.usage_line())))
}

fn saved_line(testmode: bool, saved: usize) -> String {
    if testmode {
        format!("{saved} pages approved in test mode, not published.")
    } else {
        format!("{saved} pages saved automatically.")
    }
}
/// Wikipedia or the connection is gone for a while. Then the app tries again every minute, half an hour long.
fn is_away(e: &str) -> bool {
    [
        crate::wiki::NO_CONNECTION,
        "Wikipedia does not answer",
        "Wikipedia cannot be reached",
        "Wikipedia is overloaded",
        "Wikipedia returned HTTP 5",
        "Unreadable answer from Wikipedia",
    ]
    .iter()
    .any(|x| e.contains(x))
}
async fn wait_a_minute(app: &AppHandle, state: &AppState, saved: usize, target: usize) {
    report(
        app,
        "Wikipedia cannot be reached. Trying again in a minute.".into(),
        saved,
        target,
    );
    let test = cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some();
    let end = Instant::now() + Duration::from_secs(if test { 2 } else { 60 });
    while Instant::now() < end && !state.stop.load(SeqCst) {
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
}
/// The pause between two edits, or until somebody stops the work.
async fn wait_for_turn(state: &AppState, settings: &Settings) {
    while !state.stop.load(SeqCst) && !state.turn_in(settings).is_zero() {
        tokio::time::sleep(state.turn_in(settings).min(Duration::from_millis(150))).await;
    }
}
/// The emergency stop is on, because somebody wrote on the talk page.
fn has_message(state: &AppState) -> bool {
    let stop = state.stopswitch.lock().unwrap_or_else(|e| e.into_inner());
    stop.is_some()
}

/// Saves proposals without anybody looking at them, until `target` are saved or the list is finished.
/// Only for edits that follow from rules: with the AI or disambiguation pages you choose yourself.
#[tauri::command]
pub async fn autosave(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
    target: usize,
) -> Res<String> {
    let r = save_all(&app, &state, id, target.clamp(1, 1000)).await;
    crate::progress::finished(&app);
    r
}

pub(super) async fn save_all(
    app: &AppHandle,
    state: &AppState,
    id: i64,
    target: usize,
) -> Res<String> {
    let _busy = state.start()?;
    let (t, i) = (task(state, id)?, settings_for_task(state, id)?);
    if is_single(state, id)? || !t.ai_instruction.trim().is_empty() || t.dp {
        return Err(
            "Saving automatically does not work with an AI instruction or disambiguation pages."
                .into(),
        );
    }
    if !i.testmode {
        i.bot_allowed()?;
    }
    let line = |saved: usize| saved_line(i.testmode, saved);
    let stopped = || state.stop.load(SeqCst);
    let (mut saved, mut in_a_row, mut waits) = (0, 0, 0);
    // A page that failed or changed in the meantime is not tried again in this run.
    let mut tried = std::collections::HashSet::new();
    'all: loop {
        loop {
            let sure = certain(&state.db().0, id)?;
            let Some(pid) = sure.into_iter().find(|x| !tried.contains(x)) else {
                break;
            };
            if saved >= target {
                break 'all;
            }
            // Stopping during the pause means that the next page is not saved any more.
            if !i.testmode {
                wait_for_turn(state, &i).await;
            }
            if stopped() {
                break 'all;
            }
            // Test mode was switched on or off meanwhile: what was agreed at the start no longer holds.
            if settings_for_task(state, id)?.testmode != i.testmode {
                return Err(format!(
                    "Stopped. {} Test mode was changed during the work.",
                    line(saved)
                ));
            }
            tried.insert(pid);
            let p = fetch(state, pid)?;
            report(
                app,
                format!("Saving automatically: {}", p.row.title),
                saved,
                target,
            );
            match approve(
                app,
                state,
                pid,
                p.updated.clone(),
                p.summary,
                p.minor,
                p.updated,
            )
            .await
            {
                Ok(_) => (saved, in_a_row, waits) = (saved + 1, 0, 0),
                // If it was saved just before the connection was lost, saving again gives a conflict and not a second edit.
                Err(e) if is_away(&e) && waits < 30 => {
                    waits += 1;
                    tried.remove(&pid);
                    wait_a_minute(app, state, saved, target).await;
                }
                Err(e) => {
                    in_a_row += 1;
                    let all = e.contains(crate::wiki::NO_CONNECTION) || has_message(state);
                    if all || in_a_row >= 3 {
                        return Err(format!("Stopped. {} {e}", line(saved)));
                    }
                }
            }
        }
        if stopped() || saved >= target || count(&state.db().0, id, "waiting")? == 0 {
            break;
        }
        // In small groups, so that little time passes between reading and saving.
        match propose(app, state, id, (target - saved).min(25)).await {
            Ok(_) => {}
            Err(e) if is_away(&e) && waits < 30 => {
                waits += 1;
                wait_a_minute(app, state, saved, target).await;
            }
            Err(e) => return Err(format!("Stopped. {} {e}", line(saved))),
        }
    }
    let left = match count(&state.db().0, id, "ready")? {
        0 => String::new(),
        n => format!(" {n} pages are waiting for your review."),
    };
    let start = if stopped() { "Stopped. " } else { "" };
    Ok(format!("{start}{}{left}", line(saved)))
}

pub(super) fn count(c: &rusqlite::Connection, task: i64, status: &str) -> Res<i64> {
    c.query_row(
        "SELECT count(*) FROM page WHERE task_id=?1 AND status=?2",
        params![task, status],
        |r| r.get(0),
    )
    .map_err(db_error)
}

/// Proposals that need nobody: no warning, nothing to choose, and you did not start changing them.
pub(super) fn certain(c: &rusqlite::Connection, task: i64) -> Res<Vec<i64>> {
    let mut q = c.prepare("SELECT id FROM page WHERE task_id=?1 AND status='ready' AND notes='[]' AND dp='[]' AND draft='' AND adjusted=0 AND is_list=0 ORDER BY sequence,id").map_err(db_error)?;
    let r = q
        .query_map([task], |r| r.get(0))
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}
