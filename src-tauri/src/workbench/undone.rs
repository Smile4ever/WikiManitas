//! While a task saves by itself: were several of its edits undone by others? Then it stops until the user has looked.
//! What is known is kept with the task (`task.undone`), so that each edit is only looked into once.
use crate::db::{db_error, Settings};
use crate::error::{Error, Kind};
use crate::wiki::Wiki;
use crate::{state::AppState, Res};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering::SeqCst;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, State};

/// This many edits undone by others stop the task. One or two can also be a difference of opinion.
const MANY: usize = 3;
/// How many of the latest edits are asked about, fifty per request.
const LATEST: usize = 200;
/// Of so many undone edits the app looks up by whom, one request each.
const WHO: usize = 20;
const EVERY: Duration = Duration::from_secs(5 * 60);
/// In the message, so that a scheduled task can tell this from a failure.

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Known {
    /// By revision: who undid it and what they wrote, if the wiki says so.
    others: BTreeMap<i64, (String, String)>,
    /// Undone by the user, outside the app.
    own: BTreeSet<i64>,
    /// The user saw these and let the task go on.
    seen: BTreeSet<i64>,
    /// The schedule was paused because of this.
    held: bool,
}
fn known(c: &Connection, task: i64) -> Res<Known> {
    let k: Option<String> = c
        .query_row("SELECT undone FROM task WHERE id=?1", [task], |r| r.get(0))
        .optional()
        .map_err(db_error)?;
    Ok(serde_json::from_str(&k.unwrap_or_default()).unwrap_or_default())
}
fn keep(c: &Connection, task: i64, k: &Known) -> Res<()> {
    c.execute(
        "UPDATE task SET undone=?2 WHERE id=?1",
        params![task, serde_json::to_string(k).map_err(db_error)?],
    )
    .map(|_| ())
    .map_err(db_error)
}

/// An edit of the task that somebody else undid.
#[derive(Serialize, Debug, PartialEq)]
pub struct Edit {
    title: String,
    rev: i64,
    user: String,
    comment: String,
}

/// What the task published in the last thirty days and was not reverted from the app, newest first.
fn recent(c: &Connection, task: i64) -> Res<Vec<(i64, String)>> {
    let mut q = c.prepare("SELECT new_revision,title FROM page WHERE task_id=?1 AND status='published' AND new_revision>0 AND changed>=datetime('now','-30 days') ORDER BY changed DESC,id DESC").map_err(db_error)?;
    let r = q
        .query_map([task], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}
/// Of the latest edits, those that are not known to be undone.
fn to_ask(c: &Connection, task: i64) -> Res<Vec<(i64, String)>> {
    let k = known(c, task)?;
    let mut rows = recent(c, task)?;
    rows.truncate(LATEST);
    rows.retain(|(rev, _)| !k.others.contains_key(rev) && !k.own.contains(rev));
    Ok(rows)
}
/// Undone by others, and not seen by the user yet.
fn unseen(c: &Connection, task: i64) -> Res<Vec<Edit>> {
    let k = known(c, task)?;
    if k.others.len() < MANY {
        return Ok(vec![]);
    }
    let rows = recent(c, task)?.into_iter();
    Ok(rows
        .filter(|(rev, _)| !k.seen.contains(rev))
        .filter_map(|(rev, title)| {
            let (user, comment) = k.others.get(&rev)?.clone();
            Some(Edit {
                title,
                rev,
                user,
                comment,
            })
        })
        .collect())
}
/// The edits because of which the task may not save by itself now. Empty if it may.
pub(super) fn stopping(c: &Connection, task: i64) -> Res<Vec<Edit>> {
    Ok(Some(unseen(c, task)?)
        .filter(|e| e.len() >= MANY)
        .unwrap_or_default())
}

fn plain(name: &str) -> String {
    let name = name.split('@').next().unwrap_or("");
    name.replace('_', " ").trim().to_lowercase()
}
/// Is this one of the accounts of the user?
pub(super) fn mine(s: &Settings, user: &str) -> bool {
    let user = plain(user);
    !user.is_empty()
        && [&s.user, &s.mainuser]
            .into_iter()
            .chain(&s.accounts)
            .any(|a| plain(a) == user)
}
/// Adds what was found: revision, who undid it and what they wrote.
fn add(c: &Connection, task: i64, s: &Settings, found: Vec<(i64, String, String)>) -> Res<()> {
    if found.is_empty() {
        return Ok(());
    }
    let mut k = known(c, task)?;
    for (rev, user, comment) in found {
        if mine(s, &user) {
            k.own.insert(rev);
        } else {
            k.others.insert(rev, (user, comment));
        }
    }
    keep(c, task, &k)
}

/// Asks the wiki, in the same way as the log.
async fn look(state: &AppState, task: i64, s: &Settings) -> Res<()> {
    let rows = to_ask(&state.db().0, task)?;
    if rows.is_empty() {
        return Ok(());
    }
    let found = ask(&Wiki::new(&s.api_url, &s.user)?, rows).await?;
    add(&state.db().0, task, s, found)
}
async fn ask(w: &Wiki, rows: Vec<(i64, String)>) -> Res<Vec<(i64, String, String)>> {
    let revs: Vec<i64> = rows.iter().map(|r| r.0).collect();
    let undone = w.reverted(&revs).await?;
    let mut found = vec![];
    for (rev, title) in rows.into_iter().filter(|r| undone.contains(&r.0)) {
        let (user, comment) = if found.len() < WHO {
            w.undone_by(&title, rev).await?
        } else {
            Default::default()
        };
        found.push((rev, user, comment));
    }
    Ok(found)
}

/// Ends the run, which said `so_far`, because others undid `n` of its edits.
fn stops(so_far: &str, n: usize) -> Error {
    let text = format!(
        "{so_far} {n} edits of this task were undone by others. Look at them before it goes on."
    );
    Error::new(Kind::Undone, text)
}

/// Looks now and then, during a run that saves by itself.
#[derive(Default)]
pub(super) struct Guard {
    last: Option<Instant>,
}
impl Guard {
    fn due(&self) -> bool {
        self.last.is_none_or(|t| t.elapsed() >= EVERY)
    }
    /// An error if the run has to stop here, which begins with `so_far`. Without an answer from the wiki it goes on, and asks again later.
    pub(super) async fn check(
        &mut self,
        state: &AppState,
        task: i64,
        s: &Settings,
        so_far: &str,
    ) -> Res<()> {
        if s.testmode || !self.due() {
            return Ok(());
        }
        if stopping(&state.db().0, task)?.is_empty() {
            tokio::select! {
                _ = tokio::time::timeout(Duration::from_secs(30), look(state, task, s)) => {}
                _ = async { while !state.stop.load(SeqCst) { tokio::time::sleep(Duration::from_millis(150)).await } } => {}
            }
        }
        self.last = Some(Instant::now());
        match stopping(&state.db().0, task)?.len() {
            0 => Ok(()),
            n => Err(stops(so_far, n)),
        }
    }
}

/// Remembers whether the schedule was paused because of this, or no longer is.
pub(super) fn hold(c: &Connection, task: i64, held: bool) -> Res<()> {
    let k = known(c, task)?;
    if k.held == held {
        return Ok(());
    }
    keep(c, task, &Known { held, ..k })
}
/// The user looked at them. Only new ones stop the task again. True if its schedule was paused because of this.
fn accept(c: &Connection, task: i64) -> Res<bool> {
    let mut k = known(c, task)?;
    k.seen.extend(k.others.keys());
    let held = std::mem::take(&mut k.held);
    keep(c, task, &k)?;
    Ok(held)
}

#[tauri::command]
pub fn undone_seen(app: AppHandle, state: State<AppState>, id: i64) -> Res<String> {
    let db = state.db();
    if accept(&db.0, id)? {
        super::schedule::resume(&db.0, id)?;
    }
    drop(db);
    // Another tab or window may show the same task.
    let _ = app.emit("refreshed", ());
    Ok("This task may save automatically again.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_why_it_stops() {
        let e = stops("Stopped.", 3);
        assert!(e.is(Kind::Undone));
        assert_eq!(
            e,
            "Stopped. 3 edits of this task were undone by others. Look at them before it goes on."
        );
    }
    fn some(revs: &[i64], user: &str) -> Vec<(i64, String, String)> {
        revs.iter()
            .map(|r| (*r, user.to_string(), "why".to_string()))
            .collect()
    }
    fn task_with_edits() -> crate::db::Db {
        let d = crate::db::Db::open(std::path::Path::new(":memory:")).unwrap();
        d.0.execute_batch("INSERT INTO task(id,name,config) VALUES(1,'T','{}'),(2,'U','{}');
            INSERT INTO page(task_id,title,status,new_revision) VALUES(1,'A','published',11),(1,'B','published',12),(1,'C','published',13),(1,'D','published',14),(1,'E','published',15),(1,'F','reverted',16),(1,'G','waiting',NULL),(2,'A','published',21);
            INSERT INTO page(task_id,title,status,new_revision,changed) VALUES(1,'Old','published',5,'2020-01-01 00:00:00');").unwrap();
        d
    }
    #[test]
    fn three_by_others_stop_the_task() {
        let d = task_with_edits();
        let c = &d.0;
        let s = Settings {
            user: "My_Bot@app".into(),
            mainuser: "Me".into(),
            accounts: vec!["Third".into()],
            ..Default::default()
        };
        let asked = || -> Vec<i64> { to_ask(c, 1).unwrap().into_iter().map(|r| r.0).collect() };
        // Not what the app reverted itself, not what is long ago, and not another task.
        assert_eq!(asked(), [15, 14, 13, 12, 11]);
        add(c, 1, &s, some(&[11], "My Bot")).unwrap();
        add(c, 1, &s, some(&[12], "me")).unwrap();
        add(c, 1, &s, some(&[13, 5], "Other")).unwrap();
        // If the wiki does not say who, it was not certainly you.
        add(c, 1, &s, some(&[14], "")).unwrap();
        assert_eq!(asked(), [15]);
        assert!(stopping(c, 1).unwrap().is_empty());
        add(c, 1, &s, some(&[15], "Other")).unwrap();
        let revs = |e: Vec<Edit>| e.into_iter().map(|e| e.rev).collect::<Vec<_>>();
        assert_eq!(revs(stopping(c, 1).unwrap()), [15, 14, 13]);
        assert!(stopping(c, 2).unwrap().is_empty());
        // You looked: they no longer count, and three new ones do.
        assert!(!accept(c, 1).unwrap());
        assert!(stopping(c, 1).unwrap().is_empty());
        c.execute_batch("INSERT INTO page(task_id,title,status,new_revision) VALUES(1,'X','published',31),(1,'Y','published',32),(1,'Z','published',33)").unwrap();
        add(c, 1, &s, some(&[31, 32], "Other")).unwrap();
        assert!(stopping(c, 1).unwrap().is_empty());
        add(c, 1, &s, some(&[33], "Other")).unwrap();
        assert_eq!(revs(stopping(c, 1).unwrap()), [33, 32, 31]);
        // Once you revert one of them from the app, two are left.
        c.execute("UPDATE page SET status='reverted' WHERE title='X'", [])
            .unwrap();
        assert!(stopping(c, 1).unwrap().is_empty());
    }
    #[tokio::test]
    async fn asks_the_wiki_who_undid_it() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let s = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let api = format!("http://{}/w/api.php", s.local_addr().unwrap());
        tokio::spawn(async move {
            while let Ok((mut c, _)) = s.accept().await {
                let mut got = String::new();
                let mut b = [0; 4096];
                while !got.contains("revids=") && !got.contains("rvstartid=") {
                    match c.read(&mut b).await {
                        Ok(n) if n > 0 => got += &String::from_utf8_lossy(&b[..n]),
                        _ => break,
                    }
                }
                let h = if got.contains("revids=") {
                    r#"{"query":{"pages":[{"revisions":[{"revid":11,"tags":["mw-reverted"]}]},{"revisions":[{"revid":12,"tags":[]}]}]}}"#
                } else {
                    r#"{"query":{"pages":[{"revisions":[{"revid":11,"user":"Bot","comment":"x","tags":["mw-reverted"]},{"revid":19,"user":"Other","comment":"wrong","tags":["mw-undo"]}]}]}}"#
                };
                let _ = c.write_all(format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{h}", h.len()).as_bytes()).await;
            }
        });
        let w = Wiki::new(&api, "Bot").unwrap();
        let found = ask(&w, vec![(11, "A".into()), (12, "B".into())]).await;
        assert_eq!(found.unwrap(), [(11, "Other".into(), "wrong".into())]);
    }
    #[test]
    fn asks_now_and_then() {
        let mut g = Guard::default();
        assert!(g.due());
        g.last = Some(Instant::now());
        assert!(!g.due());
    }
}
