//! New versions of software at a set time: looks at Tweakers, and saves on Wikidata what is certain if you chose that.
//! The versions of the last run are rows in `page` of a hidden task (single=4), so that a run is counted like any other.
use super::queue::{changed, wait_for_turn};
use super::schedule::{bot, Plan};
use super::unattended;
use crate::db::{db_error, Settings, WikiChoice};
use crate::error::Kind;
use crate::{preferences::account, progress::report, state::AppState, versions, wikidata, Res};
use rusqlite::{params, Connection, OptionalExtension};
use std::sync::atomic::Ordering::SeqCst;
use tauri::AppHandle;

/// The name of the hidden task. The window translates it.
const NAME: &str = "Software versions";

/// The hidden task behind the schedule. There is at most one.
pub(super) fn task(c: &Connection) -> Res<i64> {
    let old = c
        .query_row("SELECT id FROM task WHERE single=4", [], |r| r.get(0))
        .optional()
        .map_err(db_error)?;
    if let Some(id) = old {
        return Ok(id);
    }
    c.query_row(
        "INSERT INTO task(name,config,single) VALUES(?1,'{}',4) RETURNING id",
        [NAME],
        |r| r.get(0),
    )
    .map_err(db_error)
}
pub(super) fn is(c: &Connection, task: i64) -> Res<bool> {
    c.query_row(
        "SELECT EXISTS(SELECT 1 FROM task WHERE id=?1 AND single=4)",
        [task],
        |r| r.get(0),
    )
    .map_err(db_error)
}
/// Without its schedule, the hidden task has no use. What was saved stays in the log.
pub(crate) fn forget(c: &Connection, task: i64) -> Res<()> {
    if is(c, task)? {
        c.execute("DELETE FROM page WHERE task_id=?1", [task])
            .and_then(|_| c.execute("DELETE FROM task WHERE id=?1", [task]))
            .map_err(db_error)?;
    }
    Ok(())
}

/// The same account, on Wikidata: that has bot flags and talk pages of its own.
pub(super) fn on_wikidata(s: &Settings) -> Settings {
    Settings {
        api_url: wikidata::api(),
        other: Some(WikiChoice::guess("www.wikidata.org")),
        away: true,
        bot_unconfirmed: false,
        ..s.clone()
    }
}

fn note(c: &Connection, task: i64, v: &versions::New, status: &str, reason: &str) -> Res<()> {
    c.execute(
        "INSERT OR REPLACE INTO page(task_id,title,status,reason,source_row) VALUES(?1,?2,?3,?4,?5)",
        params![task, v.title(), status, reason, v.item()],
    )
    .map(|_| ())
    .map_err(db_error)
}
fn told(testmode: bool, saved: usize, left: usize) -> String {
    let mut out = vec![];
    if saved > 0 && testmode {
        out.push(format!(
            "{saved} versions approved in test mode, not published."
        ));
    } else if saved > 0 {
        out.push(format!("{saved} versions saved on Wikidata."));
    }
    if left > 0 {
        out.push(format!("{left} new versions are waiting for you."));
    }
    if out.is_empty() {
        out.push("No new versions found.".into());
    }
    out.join("\n")
}

pub(super) async fn run(
    app: &AppHandle,
    state: &AppState,
    task: i64,
    plan: &Plan,
    run: i64,
) -> Res<String> {
    let read = || -> Res<Settings> { Ok(unattended(state.db().settings()?)) };
    let settings = read()?;
    let there = on_wikidata(&settings);
    let stopped = || state.stop.load(SeqCst);
    // Only looking needs no account.
    if plan.publish {
        choose_account(state, &settings, &there, run).await?;
    }
    let new = versions::look(app, state, &settings).await?;
    if stopped() {
        return Ok("Stopped.".into());
    }
    start_list(&state.db().0, task, run, new.len())?;
    let (mut saved, mut left, mut errors_in_a_row) = (0, 0, 0);
    for v in &new {
        let doubt = if plan.publish {
            versions::doubt(&state.db(), v)?
        } else {
            Some("")
        };
        if doubt.is_some() || saved >= plan.most(new.len()) || stopped() {
            left += 1;
            note(&state.db().0, task, v, "ready", doubt.unwrap_or(""))?;
            continue;
        }
        if !settings.testmode {
            wait_for_turn(state, &settings).await;
            if stopped() {
                left += 1;
                note(&state.db().0, task, v, "ready", "")?;
                continue;
            }
        }
        let stopped_by = |why: &str| {
            let so_far = told(settings.testmode, saved, 0).replace("No new versions found.", "");
            format!("Stopped. {so_far} {why}").replace("  ", " ")
        };
        if let Some(why) = changed(&settings, &read()?, true) {
            return Err(stopped_by(why).into());
        }
        let text = format!("Saving on Wikidata: {}", v.title());
        report(app, text, saved + left, new.len());
        if !settings.testmode {
            check_stopswitch(state, &there).await?;
            state.wait_turn(&settings).await;
        }
        match versions::publish(state, &settings, v).await {
            Ok(()) => {
                (saved, errors_in_a_row) = (saved + 1, 0);
                let status = if settings.testmode {
                    "trial"
                } else {
                    "published"
                };
                note(&state.db().0, task, v, status, "")?;
            }
            Err(e) => {
                errors_in_a_row += 1;
                note(&state.db().0, task, v, "error", &e.to_string())?;
                if errors_in_a_row >= 3 || e.is(Kind::NoConnection) {
                    return Err(e.with_text(|e| stopped_by(&e)));
                }
            }
        }
    }
    let text = told(settings.testmode, saved, left);
    Ok(if stopped() {
        format!("Stopped.\n{text}")
    } else {
        text
    })
}

/// Writes down which account this run saves with, and checks that it may.
async fn choose_account(
    state: &AppState,
    settings: &Settings,
    there: &Settings,
    run: i64,
) -> Res<()> {
    let who = if settings.testmode {
        account(settings)
    } else {
        bot(state, there).await?
    };
    state
        .db()
        .0
        .execute("UPDATE run SET account=?2 WHERE id=?1", params![run, who])
        .map_err(db_error)?;
    if !settings.testmode {
        check_stopswitch(state, there).await?;
    }
    Ok(())
}

async fn check_stopswitch(state: &AppState, there: &Settings) -> Res<()> {
    let wiki = state.logged_in(there).await?;
    state.verify_stopswitch(there, &wiki).await
}

/// Forgets the versions of the last run, and writes down how many this one has.
fn start_list(c: &Connection, task: i64, run: i64, total: usize) -> Res<()> {
    c.execute("DELETE FROM page WHERE task_id=?1", [task])
        .and_then(|_| {
            c.execute(
                "UPDATE run SET total=?2 WHERE id=?1",
                params![run, total as i64],
            )
        })
        .map(|_| ())
        .map_err(db_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_hidden_task() {
        let d = crate::db::Db::open(std::path::Path::new(":memory:")).unwrap();
        let t = task(&d.0).unwrap();
        assert_eq!(task(&d.0).unwrap(), t);
        assert!(is(&d.0, t).unwrap() && !is(&d.0, t + 1).unwrap());
        d.0.execute(
            "INSERT INTO page(task_id,title,status) VALUES(?1,'A 1.0','published')",
            [t],
        )
        .unwrap();
        // The edit itself is in the log as one on Wikidata, so this line must not be there too.
        assert_eq!(
            super::super::log::log_lines(&d.0, "", "", "")
                .unwrap()
                .len(),
            0
        );
        forget(&d.0, t).unwrap();
        let n: i64 =
            d.0.query_row(
                "SELECT (SELECT count(*) FROM task)+(SELECT count(*) FROM page)",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 0);
    }
    #[test]
    fn what_came_of_it() {
        assert_eq!(told(false, 0, 0), "No new versions found.");
        assert_eq!(
            told(false, 2, 1),
            "2 versions saved on Wikidata.\n1 new versions are waiting for you."
        );
        assert!(told(true, 1, 0).contains("test mode"));
    }
}
