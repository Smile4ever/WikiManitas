//! Going through the list: preparing proposals, and saving by itself what needs nobody.
use super::ai::examples;
use super::approve::{approve, By};
use super::compute::{compute, save_computed, Round};
use super::page::fetch;
use super::tasks::is_single;
use super::typos::{fetch_typos, typokey};
use super::undone::Guard;
use super::{fitting, sample, set_status, settings_for_task, task};
use crate::db::{db_error, Settings};
use crate::error::{Error, Kind};
use crate::rules::{Rule, Task};
use crate::wiki::{Page, Wiki};
use crate::{assistant::Assistant, progress::report, state::AppState, Res};
use futures_util::stream::{FuturesUnordered, StreamExt};
use rusqlite::{params, OptionalExtension};
use std::collections::{HashMap, HashSet};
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
    let _busy = state.start_on(id)?;
    propose(app, state, id, target.clamp(1, 1000)).await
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
    propose_from(app, state, id, target, false).await
}
/// `trial`: with waiting pages chosen at random, which are then part of the trial.
pub(super) async fn propose_from(
    app: &AppHandle,
    state: &AppState,
    id: i64,
    target: usize,
    trial: bool,
) -> Res<String> {
    let settings = settings_for_task(state, id)?;
    let t = fitting(task(state, id)?, &settings);
    let w = Wiki::new(&settings.api_url, &settings.user)?;
    let mut round = begin(app, state, id, &settings, &t, &w).await?;
    let mut c = Count {
        target,
        viewed: 0,
        ready: 0,
        shown: Instant::now(),
    };
    // With AI, pages cost usage; then every page viewed counts towards the target.
    let along_ai = round.ai.is_some();
    while if along_ai { c.viewed } else { c.ready } < c.target {
        let count = if along_ai {
            (c.target - c.viewed).min(10)
        } else {
            50
        };
        let row = if trial {
            sample::draw(&state.db().0, id, count)?
        } else {
            waiting(state, id, count)?
        };
        if row.is_empty() {
            break;
        }
        let titles: Vec<String> = row.iter().map(|r| r.1.clone()).collect();
        let found: HashMap<String, Page> = w.pages(&titles).await?.into_iter().collect();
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
        let drawn: Vec<i64> = row.iter().map(|r| r.0).collect();
        let end = several(app, state, &t, &round, row, found, &mut c).await;
        if trial {
            sample::mark(&state.db().0, &drawn)?;
        }
        let end = end?;
        let _ = app.emit("refreshed", ());
        if let Some(end) = end {
            return end;
        }
    }
    Ok(c.says("")
        + &round
            .ai
            .as_ref()
            .map_or(String::new(), |a| format!(" Usage: {}.", a.usage_line())))
}

/// How far a round is.
struct Count {
    target: usize,
    viewed: usize,
    ready: usize,
    /// When the window last heard of it.
    shown: Instant,
}
impl Count {
    fn says(&self, before: &str) -> String {
        let (viewed, ready) = (self.viewed, self.ready);
        format!("{before}{viewed} pages processed, {ready} with changes.")
    }
    fn show(&self, app: &AppHandle, title: &str, ai: Option<&Assistant>, busy: usize) {
        let usage = ai.map_or(String::new(), |a| format!(", {}", a.usage_line()));
        let done = if ai.is_some() {
            self.viewed - busy
        } else {
            self.ready
        };
        let text = format!("{title}: {} with changes{usage}", self.ready);
        report(app, text, done, self.target);
    }
}

/// How many pages at the same time. It only helps where the app waits for something else than this computer.
fn at_once(t: &Task, ai: Option<&Assistant>) -> usize {
    match ai {
        // A program of the user may not expect to run twice, and a model on this computer does one thing at a time.
        _ if !t.program.trim().is_empty() => 1,
        Some(a) if a.ollama.is_some() => 1,
        Some(_) => 3,
        None if t.dead_links || t.dead_links_plain => 4,
        None => 1,
    }
}

/// Works on these pages, a few at the same time. Gives the outcome of the whole round if it has to end here.
async fn several(
    app: &AppHandle,
    state: &AppState,
    t: &Task,
    round: &Round<'_>,
    rows: Vec<(i64, String, String, String)>,
    mut found: HashMap<String, Page>,
    c: &mut Count,
) -> Res<Option<Res<String>>> {
    let ai = round.ai.as_ref();
    let slow = ai.is_some() || t.dead_links || t.dead_links_plain || t.dp;
    let most = at_once(t, ai);
    let (mut rows, mut busy) = (rows.into_iter(), FuturesUnordered::new());
    let mut end: Option<Res<String>> = None;
    let mut fresh = Instant::now();
    loop {
        if busy.is_empty() && end.is_none() {
            hold(state).await;
        }
        // What is busy may still finish after "Pause", but nothing new begins.
        let paused = !busy.is_empty() && state.paused.load(SeqCst);
        // What is busy may still become a proposal, so there are never more than you asked for.
        while end.is_none()
            && !paused
            && busy.len() < most
            && c.ready + busy.len() < c.target
            && !state.stop.load(SeqCst)
        {
            let Some((pid, title, problem, source_row)) = rows.next() else {
                break;
            };
            c.viewed += 1;
            let p = match page_for(&title, &mut found, &t.missing) {
                Ok(p) => p,
                Err(why) => {
                    set_status(state, pid, "skipped", why)?;
                    continue;
                }
            };
            let name = title.clone();
            busy.push(async move {
                let r = compute(t, &p, &problem, &source_row, round).await;
                (pid, title, p, r)
            });
            if slow || c.shown.elapsed().as_millis() > 120 {
                c.show(app, &name, ai, busy.len());
                c.shown = Instant::now();
            }
        }
        let next = tokio::select! {
            r = busy.next() => r,
            _ = async { while !state.stop.load(SeqCst) { tokio::time::sleep(Duration::from_millis(150)).await } } => {
                // Nothing was kept of the pages that were busy; they go on waiting.
                c.viewed -= busy.len();
                return Ok(Some(Ok(c.says("Stopped. "))));
            }
        };
        let Some((pid, title, p, r)) = next else {
            return Ok(end.map(|end| match end {
                Ok(m) => Ok(format!("{} {m}", c.says(""))),
                Err(e) if ai.is_some() => {
                    let so_far = c.says("Stopped. ");
                    Err(e.with_text(|e| format!("{so_far} {e}")))
                }
                Err(e) => Err(e),
            }));
        };
        let full = ai.and_then(|a| a.book(state));
        match r {
            Ok(b) => {
                c.ready += (b.status == "ready") as usize;
                save_computed(state, pid, t, &p, &b)?;
            }
            // With an AI error (limit, login) there is no point in going on; the page keeps waiting.
            // Without a connection every next page would fail too. What is busy may still finish.
            Err(e) if ai.is_some() || e.is(Kind::NoConnection) => {
                c.viewed -= 1;
                end.get_or_insert(Err(e));
            }
            Err(e) => set_status(state, pid, "error", &e.to_string())?,
        }
        if let Some(m) = full {
            end.get_or_insert(Ok(m));
        }
        if slow {
            c.show(app, &title, ai, busy.len());
            // A proposal can be reviewed while the others are still busy.
            if fresh.elapsed().as_secs() >= 2 {
                let _ = app.emit("refreshed", ());
                fresh = Instant::now();
            }
        }
    }
}

fn saved_line(testmode: bool, saved: usize) -> String {
    if testmode {
        format!("{saved} pages approved in test mode, not published.")
    } else {
        format!("{saved} pages saved automatically.")
    }
}
/// Wikipedia or the connection is gone for a while. Then the app tries again every minute, half an hour long.
/// `waits` is how many minutes it already waited.
pub(super) fn can_wait(e: &Error, waits: usize) -> bool {
    e.wiki_is_away() && waits < 30
}
/// Every next page would fail in the same way, so there is no point in going on.
pub(super) fn every_page_fails(state: &AppState, e: &Error) -> bool {
    e.is(Kind::NoConnection) || has_message(state)
}
pub(super) async fn wait_a_minute(app: &AppHandle, state: &AppState, saved: usize, target: usize) {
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
/// Waits as long as the task is paused, or until somebody stops it.
pub(super) async fn hold(state: &AppState) {
    while state.paused.load(SeqCst) && !state.stop.load(SeqCst) {
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
}
/// The pause between two edits, or until somebody stops the work.
pub(super) async fn wait_for_turn(state: &AppState, settings: &Settings) {
    while !state.stop.load(SeqCst) && !state.turn_in(settings).is_zero() {
        tokio::time::sleep(state.turn_in(settings).min(Duration::from_millis(150))).await;
    }
    hold(state).await;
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
    if r.is_ok() {
        sample::close(&state.db().0, id)?;
    }
    r
}

pub(super) async fn save_all(
    app: &AppHandle,
    state: &AppState,
    id: i64,
    target: usize,
) -> Res<String> {
    let _busy = state.start_on(id)?;
    save_round(app, state, id, target, None).await
}

/// Test mode or the account was changed meanwhile: what was agreed at the start no longer holds.
pub(super) fn changed(before: &Settings, now: &Settings, planned: bool) -> Option<&'static str> {
    if now.testmode != before.testmode {
        Some("Test mode was changed during the work.")
    } else if planned && now.user != before.user {
        Some("The account for tasks was changed during the work.")
    } else {
        None
    }
}

/// Saving without anybody looking is only for edits that follow from rules. At a set time the AI may be part of the task.
pub(super) fn refuse(state: &AppState, id: i64, planned: bool) -> Res<()> {
    let t = task(state, id)?;
    let ai = !t.ai_instruction.trim().is_empty();
    if is_single(state, id)? || (ai && !planned) || t.dp {
        return Err(
            "Saving automatically does not work with an AI instruction or disambiguation pages."
                .into(),
        );
    }
    Ok(())
}

/// The caller holds the running task. `planned`: at a set time, with the proposals that were waiting for the user before that.
/// Only then the AI may be part of the task, and what was waiting stays for the user.
pub(super) async fn save_round(
    app: &AppHandle,
    state: &AppState,
    id: i64,
    target: usize,
    planned: Option<&HashSet<i64>>,
) -> Res<String> {
    let (t, settings) = (task(state, id)?, settings_for_task(state, id)?);
    let with_ai = !t.ai_instruction.trim().is_empty();
    refuse(state, id, planned.is_some())?;
    if !settings.testmode {
        settings.bot_allowed()?;
    }
    let mut saving = Saving {
        app,
        state,
        id,
        settings,
        target,
        planned: planned.is_some(),
        saved: 0,
        errors_in_a_row: 0,
        waits: 0,
        tried: planned.filter(|_| with_ai).cloned().unwrap_or_default(),
        guard: Guard::default(),
    };
    // At the start too: what was undone since the last run, before the AI costs anything.
    saving.check_undone("Stopped.").await?;
    // Every page costs usage, so the AI gets one round of at most `target` pages.
    let mut asked = false;
    while !saving.save_ready().await? {
        let finished = saving.stopped() || saving.saved >= target || (with_ai && asked);
        if finished || count(&state.db().0, id, "waiting")? == 0 {
            break;
        }
        // In small groups, so that little time passes between reading and saving.
        let part = if with_ai {
            target
        } else {
            (target - saving.saved).min(25)
        };
        match propose(app, state, id, part).await {
            Ok(_) => asked = true,
            Err(e) if saving.can_wait(&e) => saving.wait_for_connection().await,
            Err(e) => return Err(e.with_text(|e| saving.stopped_by(&e))),
        }
    }
    let start = if saving.stopped() { "Stopped. " } else { "" };
    Ok(format!("{start}{}{}", saving.line(), left(state, id)?))
}

/// How far `save_round` is.
struct Saving<'a> {
    app: &'a AppHandle,
    state: &'a AppState,
    id: i64,
    /// As they were at the start. If they change, the round stops.
    settings: Settings,
    target: usize,
    planned: bool,
    saved: usize,
    errors_in_a_row: usize,
    /// How many minutes it waited for the connection since the last page that was saved.
    waits: usize,
    /// A page that failed or changed in the meantime is not tried again in this run.
    tried: HashSet<i64>,
    guard: Guard,
}

impl Saving<'_> {
    fn line(&self) -> String {
        saved_line(self.settings.testmode, self.saved)
    }

    fn stopped(&self) -> bool {
        self.state.stop.load(SeqCst)
    }

    /// The error that ends the round, with what was saved before it.
    fn stopped_by(&self, why: &str) -> String {
        format!("Stopped. {} {why}", self.line())
    }

    async fn check_undone(&mut self, so_far: &str) -> Res<()> {
        self.guard
            .check(self.state, self.id, &self.settings, so_far)
            .await
    }

    /// Saves the proposals that need nobody, one by one. True if the whole round ends here, false if there are none left.
    async fn save_ready(&mut self) -> Res<bool> {
        loop {
            let sure = certain(&self.state.db().0, self.id)?;
            let Some(page) = sure.into_iter().find(|x| !self.tried.contains(x)) else {
                return Ok(false);
            };
            if self.saved >= self.target || !self.may_save_next().await? {
                return Ok(true);
            }
            self.save(page).await?;
        }
    }

    /// Waits until the next page may be saved. False if you stopped it, an error if something changed in the meantime.
    async fn may_save_next(&mut self) -> Res<bool> {
        if self.settings.testmode {
            hold(self.state).await;
        } else {
            wait_for_turn(self.state, &self.settings).await;
        }
        // Stopping during the pause means that the next page is not saved any more.
        if self.stopped() {
            return Ok(false);
        }
        let now = settings_for_task(self.state, self.id)?;
        if let Some(why) = changed(&self.settings, &now, self.planned) {
            return Err(self.stopped_by(why).into());
        }
        let so_far = format!("Stopped. {}", self.line());
        self.check_undone(&so_far).await?;
        Ok(!self.stopped())
    }

    /// Saves one page. An error only if there is no point in going on with the next one.
    async fn save(&mut self, page: i64) -> Res<()> {
        self.tried.insert(page);
        let p = fetch(self.state, page)?;
        let title = format!("Saving automatically: {}", p.row.title);
        report(self.app, title, self.saved, self.target);
        let by = if self.planned { By::Planned } else { By::Task };
        let (text, computed) = (p.updated.clone(), p.updated);
        let result = approve(
            self.app, self.state, page, text, p.summary, p.minor, computed, by,
        );
        match result.await {
            Ok(_) => {
                self.saved += 1;
                (self.errors_in_a_row, self.waits) = (0, 0);
            }
            // If it was saved just before the connection was lost, saving again gives a conflict and not a second edit.
            Err(e) if self.can_wait(&e) => {
                self.tried.remove(&page);
                self.wait_for_connection().await;
            }
            Err(e) => {
                self.errors_in_a_row += 1;
                if every_page_fails(self.state, &e) || self.errors_in_a_row >= 3 {
                    return Err(e.with_text(|e| self.stopped_by(&e)));
                }
            }
        }
        Ok(())
    }

    fn can_wait(&self, error: &Error) -> bool {
        can_wait(error, self.waits)
    }

    async fn wait_for_connection(&mut self) {
        self.waits += 1;
        wait_a_minute(self.app, self.state, self.saved, self.target).await;
    }
}
fn left(state: &AppState, id: i64) -> Res<String> {
    Ok(match count(&state.db().0, id, "ready")? {
        0 => String::new(),
        n => format!(" {n} pages are waiting for your review."),
    })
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
pub(super) const CERTAIN: &str =
    "status='ready' AND notes='[]' AND dp='[]' AND draft='' AND adjusted=0 AND is_list=0";
pub(super) fn certain(c: &rusqlite::Connection, task: i64) -> Res<Vec<i64>> {
    let mut q = c
        .prepare(&format!(
            "SELECT id FROM page WHERE task_id=?1 AND {CERTAIN} ORDER BY sequence,id"
        ))
        .map_err(db_error)?;
    let r = q
        .query_map([task], |r| r.get(0))
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn waits_half_an_hour_for_the_wiki_and_for_nothing_else() {
        let gone = Error::no_connection().with_text(|e| format!("London: {e}"));
        assert!(can_wait(&gone, 0) && can_wait(&gone, 29) && !can_wait(&gone, 30));
        assert!(!can_wait(&Error::session_expired(), 0));
        // The sentence alone says nothing.
        assert!(!can_wait(&gone.to_string().into(), 0));
    }
    #[test]
    fn only_waiting_goes_side_by_side() {
        let mut t = Task::default();
        assert_eq!(at_once(&t, None), 1);
        t.dead_links = true;
        assert_eq!(at_once(&t, None), 4);
        // Two copies of the program of the user could get in the way of each other.
        t.program = "python".into();
        assert_eq!(at_once(&t, None), 1);
    }
}
