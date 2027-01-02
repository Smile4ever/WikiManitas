//! Scheduled tasks: a task that starts by itself at a set time, as long as the app is open.
//! The work itself is that of `queue.rs`; here is when it starts, with which account, and what came of it.
use super::address::{self, Change};
use super::problems;
use super::queue::{count, propose, save_round, CERTAIN};
use super::tasks::make_task;
use super::{list, settings_for_task, software, task, unattended, undone};
use crate::days;
use crate::db::{db_error, Settings};
use crate::error::{Error, Kind};
use crate::progress::report;
use crate::rules::Task;
use crate::{pagesets, preferences::account, quarry, state::AppState, versions, Res};
use jiff::{
    civil::{DateTime, Time},
    SignedDuration, ZonedDateTime,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::atomic::{AtomicI64, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

/// When a task runs, on which pages, and what happens with the result.
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Plan {
    /// "day", "week", "hours" or "once"
    every: String,
    /// "03:00", in the time of this computer
    time: String,
    /// For "week": 1 is Monday.
    days: Vec<u32>,
    /// For "hours".
    hours: u32,
    /// For "once": "2027-01-31"
    date: String,
    /// At most this many edits in one run; with the AI, at most this many pages. Zero: no limit.
    pub(super) pages: usize,
    /// Publish by itself, or keep the proposals for the user.
    pub(super) publish: bool,
    /// Look again at pages that were skipped or went wrong before.
    again: bool,
    /// Where new pages come from at the start of each run, as in `list_build`. Empty: only what is in the list already.
    source: String,
    value: String,
    /// With "quarry": the column with the page. Empty: the one that looks like it.
    column: String,
    /// With the source "address": the articles with the old address, which the rule of the task replaces.
    change: Option<Change>,
    /// Once, as soon as it is saved. After that, `date` and `time` say when that was.
    #[serde(skip_serializing)]
    now: bool,
}

/// How a run went, or how far it is.
#[derive(Serialize, Clone, Default)]
pub struct Run {
    id: i64,
    started: String,
    finished: Option<String>,
    /// "running", "done", "stopped" or "failed"
    state: String,
    account: String,
    total: i64,
    saved: i64,
    ready: i64,
    skipped: i64,
    errors: i64,
    text: String,
    /// It failed because the connection or a source was away.
    #[serde(skip)]
    away: bool,
}

#[derive(Serialize)]
pub struct Row {
    id: i64,
    task: i64,
    name: String,
    /// Empty on the home wiki.
    wiki: String,
    /// "ai", "script", "rules" or "versions"
    by: &'static str,
    plan: Plan,
    enabled: bool,
    /// Seconds since 1970.
    next: Option<i64>,
    /// Asked for with "Run now", but another task is still running.
    queued: bool,
    /// Its time has come or it was asked for, but other work has to finish first.
    after: bool,
    waiting: i64,
    review: i64,
    /// Newest first.
    runs: Vec<Run>,
    /// Its edits that others undid, if it stopped because of them.
    undone: Vec<undone::Edit>,
}

/// The schedule that is running; 0 is none.
static RUNNING: AtomicI64 = AtomicI64::new(0);
pub(crate) fn running_id() -> i64 {
    RUNNING.load(SeqCst)
}
/// What was started with "Run now".
static ASKED: Mutex<Vec<i64>> = Mutex::new(vec![]);
/// After this many failures in a row, a schedule pauses itself.
const FAILURES: usize = 3;
const KEEP: i64 = 30;
/// Without a connection, or when a source is away, nothing is wrong with the task itself.
fn is_away(e: &Error) -> bool {
    e.is(Kind::NoConnection) || e.is(Kind::SourceAway)
}
/// From this age, a run says how old the result of Quarry is: nobody but you can run the query again.
const OLD: i64 = 7;

fn asked() -> std::sync::MutexGuard<'static, Vec<i64>> {
    ASKED.lock().unwrap_or_else(|e| e.into_inner())
}

fn by(t: &Task) -> &'static str {
    if !t.ai_instruction.trim().is_empty() || (t.dp && t.dp_ai) {
        "ai"
    } else if !t.program.trim().is_empty() || (t.module_on && !t.module.trim().is_empty()) {
        "script"
    } else {
        "rules"
    }
}

/// The first time after `now`.
fn following(p: &Plan, now: DateTime) -> Option<DateTime> {
    let time = || Time::strptime("%H:%M", &p.time).ok();
    match p.every.as_str() {
        "hours" => now
            .checked_add(SignedDuration::from_hours(p.hours.clamp(1, 720).into()))
            .ok(),
        "once" => {
            let day = days::read(&p.date)?;
            Some(day.to_datetime(time()?)).filter(|x| *x > now)
        }
        "day" | "week" => {
            let time = time()?;
            (0..=7)
                .filter_map(|n| {
                    now.date()
                        .checked_add(SignedDuration::from_hours(24 * n))
                        .ok()
                })
                .filter(|d| {
                    p.every == "day"
                        || p.days
                            .contains(&(d.weekday().to_monday_one_offset() as u32))
                })
                .map(|d| d.to_datetime(time))
                .find(|x| *x > now)
        }
        _ => None,
    }
}
fn next(p: &Plan) -> Option<i64> {
    if p.now {
        return Some(days::seconds());
    }
    days::moment(following(p, ZonedDateTime::now().datetime())?)
}

impl Plan {
    /// How much one run may do, when there is work for `all`.
    pub(super) fn most(&self, all: usize) -> usize {
        if self.pages == 0 {
            all.max(1)
        } else {
            self.pages
        }
    }
}

fn checked(mut p: Plan) -> Res<Plan> {
    p.days.retain(|d| (1..=7).contains(d));
    p.days.sort_unstable();
    p.days.dedup();
    p.value = p.value.trim().into();
    if p.source == "external_links" && !p.value.is_empty() {
        p.value = crate::linkstart::search_address(&p.value);
    }
    if p.now {
        let now = ZonedDateTime::now();
        p.every = "once".into();
        p.date = now.strftime("%Y-%m-%d").to_string();
        p.time = now.strftime("%H:%M").to_string();
    }
    if p.every == "week" && p.days.is_empty() {
        return Err("Choose at least one day.".into());
    }
    if ![
        "",
        "address",
        "category",
        "template",
        "whatlinkshere",
        "external_links",
        "search",
        "updated",
        "problemlist",
        "quarry",
        "petscan",
        "pagepile",
    ]
    .contains(&p.source.as_str())
    {
        return Err("Unknown source".into());
    }
    if !["", "address", "updated"].contains(&p.source.as_str()) && p.value.is_empty() {
        return Err("Fill in where the pages come from.".into());
    }
    let change = p.change.take().filter(|_| p.source == "address");
    let column = std::mem::take(&mut p.column);
    match p.source.as_str() {
        "address" => {
            let change = change.ok_or("Fill in where the pages come from.")?;
            p.change = Some(change.checked()?);
            p.value.clear();
        }
        "quarry" => {
            let bare = p.value.bytes().all(|b| b.is_ascii_digit());
            let s = format!("{}{}", if bare { "quarry:" } else { "" }, p.value);
            let s = quarry::Source::parse(&s);
            p.value = s
                .ok_or("This is not an address of a query on Quarry.")?
                .to_string();
            p.column = column.trim().into();
        }
        "petscan" | "pagepile" => p.value = pagesets::tidy(&p.source, &p.value)?,
        _ => {}
    }
    if next(&p).is_none() {
        return Err("Choose a time that is still to come.".into());
    }
    Ok(p)
}

const RUN: &str = "id,started,finished,state,account,total,saved,ready,skipped,errors,text,away";
/// SQLite has the time without a zone; the window must know that it is UTC.
fn utc(s: String) -> String {
    s.replace(' ', "T") + "Z"
}
fn runs(c: &Connection, schedule: i64) -> Res<Vec<Run>> {
    let mut q = c
        .prepare(&format!(
            "SELECT {RUN} FROM run WHERE schedule_id=?1 ORDER BY id DESC LIMIT 10"
        ))
        .map_err(db_error)?;
    let r = q
        .query_map([schedule], |r| {
            Ok(Run {
                id: r.get(0)?,
                started: utc(r.get(1)?),
                finished: r.get::<_, Option<String>>(2)?.map(utc),
                state: r.get(3)?,
                account: r.get(4)?,
                total: r.get(5)?,
                saved: r.get(6)?,
                ready: r.get(7)?,
                skipped: r.get(8)?,
                errors: r.get(9)?,
                text: r.get(10)?,
                away: r.get(11)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}

/// Brings the numbers of a run up to date, from the pages that were handled since it started.
fn tally(c: &Connection, run: i64) -> Res<()> {
    let n = |status: &str| {
        format!("(SELECT count(*) FROM page WHERE task_id=(SELECT task_id FROM schedule WHERE id=run.schedule_id) AND changed>=run.started AND status IN ({status}))")
    };
    c.execute(
        &format!(
            "UPDATE run SET saved={},ready={},skipped={},errors={} WHERE id=?1",
            n("'published','trial'"),
            n("'ready'"),
            n("'skipped'"),
            n("'error'")
        ),
        [run],
    )
    .map(|_| ())
    .map_err(db_error)
}

/// Proposals that the open run made and publishes by itself in a moment: those do not wait for you.
fn passing(c: &Connection, schedule: i64) -> Res<i64> {
    c.query_row(
        &format!("SELECT count(*) FROM page WHERE task_id=(SELECT task_id FROM schedule WHERE id=?1) AND {CERTAIN} AND changed>=(SELECT started FROM run WHERE schedule_id=?1 AND state='running' ORDER BY id DESC LIMIT 1)"),
        [schedule],
        |r| r.get(0),
    )
    .map_err(db_error)
}

#[tauri::command]
pub fn schedules(state: State<AppState>) -> Res<Vec<Row>> {
    let db = state.db();
    let home = db.settings()?.host();
    db.0.prepare("SELECT id FROM run WHERE state='running'")
        .and_then(|mut q| {
            q.query_map([], |r| r.get::<_, i64>(0))?
                .collect::<Result<Vec<_>, _>>()
        })
        .map_err(db_error)?
        .into_iter()
        .try_for_each(|r| tally(&db.0, r))?;
    let mut q = db
        .0
        .prepare("SELECT s.id,s.task_id,t.name,t.wiki,t.config,s.plan,s.enabled,s.next,t.single=4 FROM schedule s JOIN task t ON t.id=s.task_id WHERE t.single IN (0,4) AND s.id NOT IN (SELECT item FROM trash WHERE kind='schedule') ORDER BY s.enabled DESC,s.next IS NULL,s.next,t.name COLLATE NOCASE")
        .map_err(db_error)?;
    let rows = q
        .query_map([], |r| {
            let (config, plan): (String, String) = (r.get(4)?, r.get(5)?);
            Ok(Row {
                id: r.get(0)?,
                task: r.get(1)?,
                name: r.get(2)?,
                wiki: Some(r.get::<_, String>(3)?)
                    .filter(|w| *w != home)
                    .unwrap_or_default(),
                by: if r.get(8)? {
                    "versions"
                } else {
                    by(&serde_json::from_str(&config).unwrap_or_default())
                },
                plan: serde_json::from_str(&plan).unwrap_or_default(),
                enabled: r.get(6)?,
                next: r.get(7)?,
                queued: false,
                after: false,
                waiting: 0,
                review: 0,
                runs: vec![],
                undone: vec![],
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    let queue = asked().clone();
    let now = crate::days::seconds();
    let other = |id| state.busy.load(SeqCst) && RUNNING.load(SeqCst) != id;
    rows.into_iter()
        .map(|r| {
            Ok(Row {
                queued: queue.contains(&r.id),
                after: other(r.id)
                    && (queue.contains(&r.id) || r.enabled && r.next.is_some_and(|x| x <= now)),
                waiting: count(&db.0, r.task, "waiting")?,
                // You may have saved some of them since the last run.
                review: if r.by == "versions" {
                    versions::waiting_for_you(&db)? as i64
                } else {
                    let passing = if r.plan.publish {
                        passing(&db.0, r.id)?
                    } else {
                        0
                    };
                    count(&db.0, r.task, "ready")? - passing
                },
                runs: runs(&db.0, r.id)?,
                undone: undone::stopping(&db.0, r.task)?,
                ..r
            })
        })
        .collect()
}

/// The tasks on a wiki as the AI hears about them, if the editor lets it open and start tasks. The newest first.
/// Two kinds only start with a click: those that publish by themselves, and those that run a program.
pub(crate) fn for_ai(
    state: &AppState,
    settings: &Settings,
    allowed: bool,
) -> Res<Option<Vec<serde_json::Value>>> {
    if !allowed || cfg!(mobile) {
        return Ok(None);
    }
    told(&state.db().0, &settings.host()).map(Some)
}
fn told(c: &Connection, host: &str) -> Res<Vec<serde_json::Value>> {
    let mut rows = super::tasks::task_rows(c, Some(host), "")?;
    rows.sort_by_key(|t| std::cmp::Reverse(t.id));
    rows.truncate(100);
    let mut plan = c
        .prepare("SELECT plan FROM schedule WHERE task_id=?1")
        .map_err(db_error)?;
    rows.into_iter()
        .map(|t| {
            let p: Option<String> = plan
                .query_row([t.id], |r| r.get(0))
                .optional()
                .map_err(db_error)?;
            let p: Plan = p
                .and_then(|p| serde_json::from_str(&p).ok())
                .unwrap_or_default();
            let does = by(&t.config);
            Ok(serde_json::json!({"number": t.id, "name": t.name, "does": does, "pages": t.counts, "first_pages": t.first,
                "starts_with_a_click": p.publish || does == "script"}))
        })
        .collect()
}

/// Makes or changes a schedule. Without a task, `name` and `config` make a new one.
/// With `software` it looks for new versions of software, and there is no list of pages.
#[tauri::command]
pub fn schedule_save(
    state: State<AppState>,
    task: Option<i64>,
    wiki: String,
    mut name: String,
    mut config: Option<Task>,
    plan: Plan,
    software: bool,
) -> Res<i64> {
    let plan = checked(plan)?;
    let db = state.db();
    if software {
        return store(&db.0, software::task(&db.0)?, &plan);
    }
    if let Some(id) = task {
        return store(&db.0, id, &plan);
    }
    if let Some(c) = &plan.change {
        config = Some(c.config());
        if name.trim().is_empty() {
            name = c.name(80);
        }
    }
    if name.trim().is_empty() {
        return Err("Give the task a name.".into());
    }
    let does = config.clone().unwrap_or_default();
    let replaces = does.rules.iter().any(|r| r.on && !r.find.is_empty());
    if by(&does) == "rules" && !replaces && !does.dead_links && !does.dead_links_plain {
        return Err("Fill in what should happen on each page.".into());
    }
    let new = make_task(&db, &wiki, &name, config)?;
    store(&db.0, new, &plan).inspect_err(|_| {
        let _ = db.0.execute("DELETE FROM task WHERE id=?1", [new]);
    })
}
fn store(c: &Connection, task: i64, plan: &Plan) -> Res<i64> {
    let t: String = c
        .query_row(
            "SELECT config FROM task WHERE id=?1 AND single IN (0,4)",
            [task],
            |r| r.get(0),
        )
        .optional()
        .map_err(db_error)?
        .ok_or("This task no longer exists.")?;
    let t: Task = serde_json::from_str(&t).unwrap_or_default();
    if plan.publish && t.dp {
        return Err("This task solves links to disambiguation pages, and there you choose yourself. Have the proposals kept for you.".into());
    }
    // A new schedule takes the place of one in the trash.
    let old: bool = c
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM trash JOIN schedule ON id=item WHERE kind='schedule' AND task_id=?1)",
            [task],
            |r| r.get(0),
        )
        .map_err(db_error)?;
    if old {
        forget(c, task)?;
    }
    c.query_row(
        "INSERT INTO schedule(task_id,plan,ai,next) VALUES(?1,?2,?3,?4) ON CONFLICT(task_id) DO UPDATE SET plan=?2,ai=?3,next=?4,enabled=1 RETURNING id",
        params![task, serde_json::to_string(plan).map_err(db_error)?, by(&t) == "ai", next(plan)],
        |r| r.get(0),
    )
    .map_err(db_error)
}

fn plan_of(c: &Connection, id: i64) -> Res<(i64, Plan, bool)> {
    c.query_row(
        "SELECT task_id,plan,ai FROM schedule WHERE id=?1",
        [id],
        |r| Ok((r.get(0)?, r.get::<_, String>(1)?, r.get(2)?)),
    )
    .optional()
    .map_err(db_error)?
    .map(|(t, p, ai)| (t, serde_json::from_str(&p).unwrap_or_default(), ai))
    .ok_or("This scheduled task no longer exists.".into())
}

/// Pauses a schedule, or lets it go on. A run that is busy goes on.
#[tauri::command]
pub fn schedule_on(state: State<AppState>, id: i64, on: bool) -> Res<()> {
    let db = state.db();
    let (task, plan, _) = plan_of(&db.0, id)?;
    let at = next(&plan);
    if on && at.is_none() {
        return Err("Choose a time that is still to come.".into());
    }
    db.0.execute(
        "UPDATE schedule SET enabled=?2,next=?3 WHERE id=?1",
        params![id, on, at.filter(|_| on)],
    )
    .map_err(db_error)?;
    undone::hold(&db.0, task, false)
}
/// Pauses it because others undid its edits, until the user has looked at them.
fn hold(c: &Connection, id: i64, task: i64) -> Res<()> {
    let on = c
        .query_row("SELECT enabled FROM schedule WHERE id=?1", [id], |r| {
            r.get(0)
        })
        .map_err(db_error)?;
    pause(c, task)?;
    undone::hold(c, task, on)
}
/// The user has looked: it goes on at its next time, if there is one.
pub(super) fn resume(c: &Connection, task: i64) -> Res<()> {
    let id: Option<i64> = c
        .query_row("SELECT id FROM schedule WHERE task_id=?1", [task], |r| {
            r.get(0)
        })
        .optional()
        .map_err(db_error)?;
    let Some(id) = id else { return Ok(()) };
    let at = next(&plan_of(c, id)?.1);
    c.execute(
        "UPDATE schedule SET enabled=?2,next=?3 WHERE id=?1",
        params![id, at.is_some(), at],
    )
    .map(|_| ())
    .map_err(db_error)
}

/// Puts the schedule in the trash, with what is known about its runs. The task stays.
#[tauri::command]
pub fn schedule_remove(state: State<AppState>, id: i64) -> Res<()> {
    if RUNNING.load(SeqCst) == id {
        return Err("Wait until the running task is finished, or stop it first.".into());
    }
    to_trash(&state.db().0, id)
}
pub(crate) fn to_trash(c: &Connection, id: i64) -> Res<()> {
    pause(c, plan_of(c, id)?.0)?;
    crate::trash::put(c, "schedule", id)
}
/// Nothing in the trash starts by itself. It is still paused when it comes back.
pub(super) fn pause(c: &Connection, task: i64) -> Res<()> {
    let id: Option<i64> = c
        .query_row(
            "UPDATE schedule SET enabled=0,next=NULL WHERE task_id=?1 RETURNING id",
            [task],
            |r| r.get(0),
        )
        .optional()
        .map_err(db_error)?;
    asked().retain(|x| Some(*x) != id);
    undone::hold(c, task, false)
}
/// Deletes the schedule of a task for good.
pub(crate) fn forget(c: &Connection, task: i64) -> Res<()> {
    c.execute("DELETE FROM trash WHERE kind='schedule' AND item IN (SELECT id FROM schedule WHERE task_id=?1)", [task])
    .and_then(|_| c.execute(
        "DELETE FROM run WHERE schedule_id IN (SELECT id FROM schedule WHERE task_id=?1)",
        [task],
    ))
    .and_then(|_| c.execute("DELETE FROM schedule WHERE task_id=?1", [task]))
    .map(|_| ())
    .map_err(db_error)
}

/// Starts it within a second, or as soon as the task that is running now is finished.
#[tauri::command]
pub fn schedule_now(state: State<AppState>, id: i64) -> Res<()> {
    plan_of(&state.db().0, id)?;
    let mut a = asked();
    if !a.contains(&id) && RUNNING.load(SeqCst) != id {
        a.push(id);
    }
    Ok(())
}

#[derive(Serialize)]
pub struct Handled {
    title: String,
    status: String,
    reason: String,
    rev: Option<i64>,
    /// For a version of software: its item on Wikidata.
    item: String,
}
/// The pages of the last run, the latest first.
#[tauri::command]
pub fn schedule_pages(state: State<AppState>, id: i64) -> Res<Vec<Handled>> {
    let db = state.db();
    let mut q = db.0.prepare("SELECT title,status,CASE WHEN reason<>'' THEN reason ELSE summary END,new_revision,CASE WHEN task_id IN (SELECT id FROM task WHERE single=4) THEN source_row ELSE '' END FROM page,(SELECT started,coalesce(finished,CURRENT_TIMESTAMP) AS finished FROM run WHERE schedule_id=?1 ORDER BY id DESC LIMIT 1) AS r
        WHERE task_id=(SELECT task_id FROM schedule WHERE id=?1) AND changed BETWEEN r.started AND r.finished AND status IN ('published','trial','ready','skipped','error') ORDER BY changed DESC,page.id DESC LIMIT 200").map_err(db_error)?;
    let r = q
        .query_map([id], |r| {
            Ok(Handled {
                title: r.get(0)?,
                status: r.get(1)?,
                reason: r.get(2)?,
                rev: r.get(3)?,
                item: r.get(4)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}

/// The schedule that is running, its name and task, how many pages are done how many there are, and whether it is paused. For the title and the bottom of the window.
#[tauri::command]
pub fn schedule_running(state: State<AppState>) -> Option<(i64, String, i64, i64, i64, bool)> {
    let id = Some(RUNNING.load(SeqCst)).filter(|x| *x != 0)?;
    let db = state.db();
    let (done, total) = progress_of(&db.0, id).unwrap_or_default();
    Some((
        id,
        name_of(&db.0, id).ok()?,
        plan_of(&db.0, id).ok()?.0,
        done,
        total,
        state.paused.load(SeqCst),
    ))
}
/// How many pages the open run of this schedule handled, and how many there are.
fn progress_of(c: &Connection, id: i64) -> Option<(i64, i64)> {
    let run = c
        .query_row(
            "SELECT id FROM run WHERE schedule_id=?1 AND state='running' ORDER BY id DESC LIMIT 1",
            [id],
            |r| r.get(0),
        )
        .ok()?;
    tally(c, run).ok()?;
    c.query_row(
        "SELECT saved+ready+skipped+errors,total FROM run WHERE id=?1",
        [run],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .ok()
}
fn name_of(c: &Connection, id: i64) -> Res<String> {
    c.query_row(
        "SELECT name FROM task WHERE id=(SELECT task_id FROM schedule WHERE id=?1)",
        [id],
        |r| r.get(0),
    )
    .map_err(db_error)
}

/// The account that does this work on a wiki, or why it cannot. "wikidata" is for the versions of software.
#[tauri::command]
pub async fn schedule_account(state: State<'_, AppState>, wiki: String) -> Res<String> {
    let settings = state.db().settings()?;
    let settings = if wiki == "wikidata" {
        software::on_wikidata(&settings)
    } else {
        settings.for_wiki(&wiki)?
    };
    bot(&state, &settings).await
}
/// Publishing by itself is only for an account that the wiki itself knows as a bot.
pub(super) async fn bot(state: &AppState, settings: &Settings) -> Res<String> {
    let name = account(settings);
    if name.is_empty() {
        return Err("First log in with your bot account in Settings, under Accounts.".into());
    }
    settings.bot_allowed()?;
    if !state.logged_in(settings).await?.is_bot().await? {
        return Err(format!(
            "{name} has no bot flag on {}. A task that publishes by itself needs an approved bot account.",
            settings.host()
        ).into());
    }
    Ok(name)
}

/// Looks every second whether something was asked for, and every ten seconds whether it is time for something.
pub fn watch(app: AppHandle) {
    std::thread::spawn(move || {
        let state = app.state::<AppState>();
        // What was running when the app closed did not finish.
        let _ = state.db().0.execute("UPDATE run SET state='stopped',finished=CURRENT_TIMESTAMP,text='The app was closed during this run.' WHERE state='running'", []);
        // The connection may need a moment after the computer starts.
        let mut n = 0u64;
        loop {
            n += 1;
            std::thread::sleep(Duration::from_secs(1));
            if state.busy.load(SeqCst) {
                continue;
            }
            let first = asked().first().copied();
            let Some(id) = first.or_else(|| {
                (n > 20 && n.is_multiple_of(10))
                    .then(|| due(&state.db().0))
                    .flatten()
            }) else {
                continue;
            };
            let own = app.clone();
            // In a task of its own, so that an error in one run never ends the watching.
            let ran = tauri::async_runtime::block_on(tauri::async_runtime::spawn(async move {
                start(&own, id).await
            }));
            if ran.is_err() {
                let _ = finish(
                    &state.db().0,
                    id,
                    "failed",
                    "The app made a mistake during this run.",
                    false,
                );
            }
            RUNNING.store(0, SeqCst);
            let _ = app.emit("schedule", ());
        }
    });
}
/// The schedule whose time has come. What was missed while the app was closed runs once.
fn due(c: &Connection) -> Option<i64> {
    c.query_row(
        "SELECT id FROM schedule WHERE enabled=1 AND next<=?1 ORDER BY next LIMIT 1",
        [crate::days::seconds()],
        |r| r.get(0),
    )
    .optional()
    .ok()
    .flatten()
}

/// Ends the run that is open, and pauses the schedule when it keeps failing. `away`: it failed, but that says nothing about the task.
fn finish(c: &Connection, schedule: i64, state: &str, text: &str, away: bool) -> Res<String> {
    let run: Option<i64> = c
        .query_row(
            "SELECT id FROM run WHERE schedule_id=?1 AND state='running' ORDER BY id DESC LIMIT 1",
            [schedule],
            |r| r.get(0),
        )
        .optional()
        .map_err(db_error)?;
    let Some(run) = run else {
        return Ok(text.into());
    };
    tally(c, run)?;
    c.execute(
        "UPDATE run SET state=?2,text=?3,away=?4,finished=CURRENT_TIMESTAMP WHERE id=?1",
        params![run, state, text, away],
    )
    .map_err(db_error)?;
    c.execute("DELETE FROM run WHERE schedule_id=?1 AND id NOT IN (SELECT id FROM run WHERE schedule_id=?1 ORDER BY id DESC LIMIT ?2)", params![schedule, KEEP]).map_err(db_error)?;
    let last = runs(c, schedule)?;
    let bad = |r: &Run| r.state == "failed" && !r.away;
    if last.len() < FAILURES || !last.iter().take(FAILURES).all(bad) {
        return Ok(text.into());
    }
    let text = format!("{text}\nPaused, because it failed three times in a row.");
    c.execute(
        "UPDATE schedule SET enabled=0,next=NULL WHERE id=?1",
        [schedule],
    )
    .and_then(|_| c.execute("UPDATE run SET text=?2 WHERE id=?1", params![run, text]))
    .map_err(db_error)?;
    Ok(text)
}

/// What the window says when a run is over.
#[derive(Serialize, Clone)]
struct Over {
    name: String,
    text: String,
    failed: bool,
}

/// How a run ended, as the window shows it.
fn outcome(r: &Res<String>, stopped: bool) -> &'static str {
    match r {
        // It did what it should; the user has to look first.
        Err(e) if e.is(Kind::Undone) => "stopped",
        Err(_) => "failed",
        Ok(_) if stopped => "stopped",
        Ok(_) => "done",
    }
}

async fn start(app: &AppHandle, id: i64) {
    let state = app.state::<AppState>();
    // Somebody started a task just now: then it is the turn of this one afterwards.
    let Ok(_busy) = state.start() else { return };
    asked().retain(|x| *x != id);
    let begun = {
        let db = state.db();
        plan_of(&db.0, id).and_then(|(task, plan, ai)| {
            let at = next(&plan);
            // The time is over now, whatever comes of it: otherwise it would start again and again.
            db.0.execute("UPDATE schedule SET next=CASE WHEN enabled=1 THEN ?2 END,enabled=enabled AND ?2 IS NOT NULL WHERE id=?1", params![id, at])
                .and_then(|_| db.0.execute("INSERT INTO run(schedule_id) VALUES(?1)", [id]))
                .map_err(db_error)?;
            Ok((task, plan, ai, name_of(&db.0, id)?, db.0.last_insert_rowid()))
        })
    };
    let Ok((task, plan, ai, name, run)) = begun else {
        return;
    };
    state.working.store(task, SeqCst);
    RUNNING.store(id, SeqCst);
    let _ = app.emit("schedule", ());
    let r = work(app, &state, task, &plan, ai, run).await;
    let how = outcome(&r, state.stop.load(SeqCst));
    if r.as_ref().is_err_and(|e| e.is(Kind::Undone)) {
        let _ = hold(&state.db().0, id, task);
    }
    let away = r.as_ref().is_err_and(is_away);
    let text = match &r {
        Ok(text) => text.clone(),
        Err(e) => e.to_string(),
    };
    let text = finish(&state.db().0, id, how, &text, away).unwrap_or_else(|e| e.to_string());
    let _ = app.emit("refreshed", ());
    let _ = app.emit(
        "schedule-over",
        Over {
            name,
            text,
            failed: r.is_err(),
        },
    );
    crate::progress::finished(app);
}

/// Gets the new pages for a run. An error ends the run, before anything is done.
async fn gather(
    app: &AppHandle,
    state: &AppState,
    settings: &Settings,
    id: i64,
    plan: &Plan,
) -> Res<String> {
    let (value, add) = (plan.value.clone(), "add".to_string());
    match plan.source.as_str() {
        "" => Ok(String::new()),
        "address" => {
            let change = plan.change.as_ref();
            let change = change.ok_or("Fill in where the pages come from.")?;
            report(app, "Get list".into(), 0, 0);
            let titles = address::articles(state, settings, change).await?;
            list::combine(state, id, &titles, &add)
        }
        "problemlist" | "quarry" => {
            report(app, "Get list".into(), 0, 0);
            let (found, days) = problems::load(state, id, value, plan.column.clone(), add).await?;
            Ok(if days < OLD {
                found
            } else {
                format!("{found}\nThis result is {days} days old. Run the query again on Quarry for a current list.")
            })
        }
        kind => {
            // These two can have all kinds of pages, always in the same order, so a low limit would hide the rest for good.
            let most = if ["petscan", "pagepile"].contains(&kind) {
                50_000
            } else {
                5000
            };
            let (kind, spaces) = (kind.to_string(), "0".to_string());
            list::build(app, state, id, kind, value, spaces, most, 0, add).await
        }
    }
}

async fn work(
    app: &AppHandle,
    state: &AppState,
    id: i64,
    plan: &Plan,
    ai: bool,
    run: i64,
) -> Res<String> {
    let versions = software::is(&state.db().0, id)?;
    if versions {
        return software::run(app, state, id, plan, run).await;
    }
    let settings = unattended(settings_for_task(state, id)?);
    let t = task(state, id)?;
    // Without publishing nothing goes to the wiki: the proposals are for you. So that needs no bot.
    let who = if settings.testmode || !plan.publish {
        account(&settings)
    } else {
        bot(state, &settings).await?
    };
    state
        .db()
        .0
        .execute("UPDATE run SET account=?2 WHERE id=?1", params![run, who])
        .map_err(db_error)?;
    // You agreed that rules publish by themselves; for the AI you must do that again.
    let now = by(&t) == "ai";
    if plan.publish && now && !ai {
        return Err(
            "This task uses the AI now. Open the schedule, check it and save it again.".into(),
        );
    }
    // Before the AI costs anything: somebody may have asked the bot to stop.
    if plan.publish && !settings.testmode {
        let wiki = state.logged_in(&settings).await?;
        state.verify_stopswitch(&settings, &wiki).await?;
    }
    let found = gather(app, state, &settings, id, plan).await?;
    let _ = app.emit("refreshed", ());
    if state.stop.load(SeqCst) {
        return Ok("Stopped.".into());
    }
    let (before, most) = {
        let db = state.db();
        if plan.again {
            db.0.execute("UPDATE page SET status='waiting',reason='' WHERE task_id=?1 AND status IN ('skipped','error') AND draft='' AND is_list=0", [id]).map_err(db_error)?;
        }
        let waiting = count(&db.0, id, "waiting")?;
        let before = super::queue::certain(&db.0, id)?
            .into_iter()
            .collect::<HashSet<_>>();
        let most = plan.most(waiting as usize + before.len());
        let total = if now {
            waiting.min(most as i64)
        } else {
            waiting
        };
        db.0.execute("UPDATE run SET total=?2 WHERE id=?1", params![run, total])
            .map_err(db_error)?;
        (before, most)
    };
    let done = if plan.publish {
        save_round(app, state, id, most, Some(&before)).await?
    } else {
        propose(app, state, id, most).await?
    };
    // One part per line: the window translates them one by one.
    Ok(format!("{found}\n{done}").trim().into())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(s: &str) -> DateTime {
        DateTime::strptime("%Y-%m-%d %H:%M", s).unwrap()
    }
    fn plan(every: &str) -> Plan {
        Plan {
            every: every.into(),
            time: "03:00".into(),
            pages: 25,
            ..Default::default()
        }
    }
    #[test]
    fn the_ai_hears_which_tasks_need_a_click() {
        let db = crate::db::Db::open(std::path::Path::new(":memory:")).unwrap();
        let c = &db.0;
        c.execute_batch("INSERT INTO task(id,name,config,wiki) VALUES(901,'Rules','{}','a.org'),(902,'Publishes','{}','a.org'),(903,'Program','{\"program\":\"x\"}','a.org'),(904,'Elsewhere','{}','b.org')").unwrap();
        store(
            c,
            902,
            &Plan {
                publish: true,
                ..plan("day")
            },
        )
        .unwrap();
        let all: Vec<(i64, bool)> = told(c, "a.org")
            .unwrap()
            .iter()
            .map(|t| {
                (
                    t["number"].as_i64().unwrap(),
                    t["starts_with_a_click"] == true,
                )
            })
            .collect();
        assert_eq!(all, [(903, true), (902, true), (901, false)]);
    }
    #[test]
    fn the_next_time() {
        // 30 December 2026 is a Wednesday.
        let now = at("2026-12-30 03:00");
        let f = |p: &Plan| following(p, now);
        assert_eq!(f(&plan("day")), Some(at("2026-12-31 03:00")));
        assert_eq!(
            following(&plan("day"), at("2026-12-30 02:59")),
            Some(at("2026-12-30 03:00"))
        );
        let week = |days: &[u32]| Plan {
            days: days.to_vec(),
            ..plan("week")
        };
        assert_eq!(f(&week(&[3])), Some(at("2027-01-06 03:00")));
        assert_eq!(f(&week(&[1, 5])), Some(at("2027-01-01 03:00")));
        assert_eq!(f(&week(&[])), None);
        let hours = Plan {
            hours: 6,
            ..plan("hours")
        };
        assert_eq!(f(&hours), Some(at("2026-12-30 09:00")));
        let once = |date: &str| Plan {
            date: date.into(),
            ..plan("once")
        };
        assert_eq!(f(&once("2027-01-02")), Some(at("2027-01-02 03:00")));
        assert_eq!((f(&once("2026-12-30")), f(&once("x"))), (None, None));
        assert_eq!(f(&plan("")), None);
    }
    #[test]
    fn refuses_half_a_plan() {
        let most = |pages, all| {
            checked(Plan {
                pages,
                ..plan("day")
            })
            .unwrap()
            .most(all)
        };
        assert_eq!(most(10000, 3), 10000);
        assert_eq!((most(0, 7000), most(0, 0)), (7000, 1));
        assert!(checked(plan("week")).is_err());
        for (source, value, fine) in [
            ("category", " ", false),
            ("category", "Bridges", true),
            ("updated", "", true),
            ("external_links", "", false),
            ("external_links", "http://a.example/x", true),
            ("web", "x", false),
            ("quarry", "12", true),
            ("quarry", "Coffee", false),
            ("petscan", "https://petscan.wmcloud.org/?psid=12", true),
            ("petscan", "Coffee", false),
            ("pagepile", "12", true),
            ("address", "", false),
        ] {
            let p = Plan {
                source: source.into(),
                value: value.into(),
                ..plan("day")
            };
            assert_eq!(checked(p).is_ok(), fine, "{source}");
        }
    }
    #[test]
    fn keeps_a_source_in_its_short_form() {
        let of = |source: &str, value: &str| {
            let p = Plan {
                source: source.into(),
                value: value.into(),
                column: " Title ".into(),
                ..plan("day")
            };
            let p = checked(p).unwrap();
            (p.value, p.column)
        };
        let q = "https://quarry.wmcloud.org/query/12";
        for s in ["12", q, "quarry:12"] {
            assert_eq!(of("quarry", s), ("quarry:12".into(), "Title".into()));
        }
        assert_eq!(of("quarry", "quarry:12#1").0, "quarry:12#1");
        assert_eq!(of("pagepile", " 7 "), ("7".into(), String::new()));
        // A plan of an older version has no column and no address.
        let old: Plan = serde_json::from_str(
            r#"{"every":"day","time":"03:00","source":"category","value":"A"}"#,
        )
        .unwrap();
        let old = checked(old).unwrap();
        assert!(old.column.is_empty() && old.change.is_none());
    }
    #[test]
    fn replaces_an_address() {
        let of = |new: &str| {
            let change = serde_json::json!({"old": "http://a.example/x", "new": new, "variants": true, "starts": false});
            checked(Plan {
                source: "address".into(),
                change: serde_json::from_value(change).unwrap(),
                ..plan("day")
            })
        };
        assert!(of("a.example").is_err() && of("http://a.example/x").is_err());
        let p = of("https://b.example/y").unwrap();
        // It is kept with the schedule, for the search of each run.
        let kept: Plan = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(kept.change.unwrap().name(80), "a.example/x → b.example/y");
        let other = Plan {
            source: "updated".into(),
            ..p
        };
        assert!(checked(other).unwrap().change.is_none());
    }
    #[test]
    fn at_once_runs_one_time() {
        let d = tables();
        let t = make_task(&d, "", "T", None).unwrap();
        let p = checked(Plan {
            now: true,
            ..plan("once")
        })
        .unwrap();
        let s = store(&d.0, t, &p).unwrap();
        assert_eq!(due(&d.0), Some(s));
        // What is kept is an ordinary time, which is over: it does not start again.
        let (_, kept, _) = plan_of(&d.0, s).unwrap();
        assert!(!kept.now && !kept.date.is_empty() && next(&kept).is_none());
    }
    fn tables() -> crate::db::Db {
        crate::db::Db::open(std::path::Path::new(":memory:")).unwrap()
    }
    fn number(c: &Connection, q: &str) -> i64 {
        c.query_row(q, [], |r| r.get(0)).unwrap()
    }
    #[test]
    fn counts_and_pauses_after_three_failures() {
        let d = tables();
        let ai = Task {
            ai_instruction: "Fix".into(),
            ..Default::default()
        };
        assert_eq!((by(&ai), by(&Task::default())), ("ai", "rules"));
        let t = make_task(&d, "", "T", Some(ai)).unwrap();
        let s = store(&d.0, t, &plan("day")).unwrap();
        // The same task again changes its schedule.
        assert_eq!(store(&d.0, t, &plan("day")).unwrap(), s);
        assert!(plan_of(&d.0, s).unwrap().2 && due(&d.0).is_none());
        d.0.execute("UPDATE schedule SET next=1", []).unwrap();
        assert_eq!(due(&d.0), Some(s));
        // Only what was handled since the start counts, and waiting pages do not.
        d.0.execute_batch(&format!("INSERT INTO page(task_id,title,status,changed) VALUES({t},'Old','published','2020-01-01 00:00:00'),({t},'A','published','2099-01-01 00:00:00'),({t},'B','skipped','2099-01-01 00:00:00'),({t},'C','waiting','2099-01-01 00:00:00')")).unwrap();
        let failed = |e: Error| {
            d.0.execute("INSERT INTO run(schedule_id) VALUES(?1)", [s])
                .unwrap();
            finish(&d.0, s, "failed", &e.to_string(), is_away(&e)).unwrap()
        };
        let fail = |text: &str| failed(text.into());
        fail("x");
        let r = &runs(&d.0, s).unwrap()[0];
        assert_eq!((r.saved, r.skipped, r.ready, r.errors), (1, 1, 0, 0));
        assert!(r.finished.is_some() && r.started.ends_with('Z'));
        // Being offline is no reason to pause.
        failed(Error::no_connection().with_text(|e| format!("Stopped. {e}")));
        failed(Error::new(Kind::SourceAway, "Quarry cannot be reached."));
        fail("x");
        fail("x");
        assert_eq!(number(&d.0, "SELECT enabled FROM schedule"), 1);
        assert!(fail("x").contains("Paused"));
        assert_eq!(number(&d.0, "SELECT enabled FROM schedule"), 0);
        // A new task can get the number of a removed one, and must not inherit its schedule.
        forget(&d.0, t).unwrap();
        assert_eq!(
            number(
                &d.0,
                "SELECT (SELECT count(*) FROM schedule)+(SELECT count(*) FROM run)"
            ),
            0
        );
    }
    #[test]
    fn undone_edits_are_no_failure() {
        let undone = Err(Error::new(Kind::Undone, "x"));
        assert_eq!(outcome(&undone, false), "stopped");
        assert_eq!(outcome(&Err("x".into()), true), "failed");
        assert_eq!(outcome(&Ok(String::new()), true), "stopped");
        assert_eq!(outcome(&Ok(String::new()), false), "done");
    }
    #[test]
    fn only_a_source_or_the_connection_is_no_fault_of_the_task() {
        assert!(is_away(&Error::no_connection()));
        assert!(is_away(&Error::new(Kind::SourceAway, "")));
        assert!(!is_away(&Error::new(Kind::WikiAway, "")) && !is_away(&"x".into()));
    }
    #[test]
    fn what_a_run_publishes_does_not_wait_for_you() {
        let d = tables();
        let t = make_task(&d, "", "T", Some(Task::default())).unwrap();
        let s = store(&d.0, t, &plan("day")).unwrap();
        // One from before the run, one with a warning, and one that is published in a moment.
        d.0.execute_batch(&format!("INSERT INTO page(task_id,title,status,changed,notes) VALUES({t},'Old','ready','2020-01-01 00:00:00','[]'),({t},'A','ready','2099-01-01 00:00:00','[\"x\"]'),({t},'B','ready','2099-01-01 00:00:00','[]')")).unwrap();
        assert_eq!(passing(&d.0, s).unwrap(), 0);
        d.0.execute("INSERT INTO run(schedule_id) VALUES(?1)", [s])
            .unwrap();
        assert_eq!(passing(&d.0, s).unwrap(), 1);
        finish(&d.0, s, "stopped", "", false).unwrap();
        assert_eq!(passing(&d.0, s).unwrap(), 0);
    }
    #[test]
    fn stays_paused_until_you_have_looked() {
        let d = tables();
        let t = make_task(&d, "", "T", None).unwrap();
        let s = store(&d.0, t, &plan("day")).unwrap();
        let on = || number(&d.0, "SELECT enabled AND next IS NOT NULL FROM schedule") == 1;
        let held = || number(&d.0, "SELECT undone LIKE '%\"held\":true%' FROM task") == 1;
        hold(&d.0, s, t).unwrap();
        assert!(!on() && held());
        resume(&d.0, t).unwrap();
        assert!(on());
        // In the trash, or paused by the user before "Run now", it does not start again when they have looked.
        hold(&d.0, s, t).unwrap();
        to_trash(&d.0, s).unwrap();
        assert!(!on() && !held());
        hold(&d.0, s, t).unwrap();
        assert!(!held());
    }
    #[test]
    fn choices_are_never_published() {
        let d = tables();
        let dp = Task {
            dp: true,
            ..Default::default()
        };
        let t = make_task(&d, "", "T", Some(dp)).unwrap();
        let publish = Plan {
            publish: true,
            ..plan("day")
        };
        assert!(store(&d.0, t, &publish).is_err() && store(&d.0, t, &plan("day")).is_ok());
        assert!(store(&d.0, 99, &plan("day")).is_err());
    }
}
