//! The same change on many pages, judged once; and which part of the task changed what.
use super::approve::{approve, By};
use super::queue::{changed, has_message, hold, is_away, wait_a_minute, wait_for_turn, CERTAIN};
use super::tasks::is_single;
use super::{row, settings_for_task, task, ListRow, COLS};
use crate::db::db_error;
use crate::merge::{same, words};
use crate::{progress::report, state::AppState, Res};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap};
use std::ops::Range;
use std::sync::atomic::Ordering::SeqCst;
use tauri::{AppHandle, State};

/// Pages of task ?1 with status ?2 that have ?3 in their row and were changed by the part ?5. Both can be empty.
pub(super) const MATCHES: &str = "instr(lower(title||' '||actions||' '||reason),lower(?3))>0 AND (?5='' OR id IN (SELECT p.id FROM page p,json_each(p.causes) j WHERE p.task_id=?1 AND p.status=?2 AND j.value=?5))";

/// Longer changes do not fit on the screen, so they are judged on the page itself.
const MOST_CHANGES: usize = 30;
const MOST_CHARS: usize = 3000;
/// How many groups the screen gets.
const MOST_GROUPS: usize = 200;
/// Characters around a change.
const AROUND: usize = 60;

/// What may be judged as a group: what "Save automatically" would take, without anything by the AI or a choice of links.
/// With the AI in the task, its remark about a page is for the user to read.
fn fit(ai: bool) -> String {
    format!(
        "{CERTAIN} AND causes NOT LIKE '%\"AI instruction\"%' AND causes NOT LIKE '%\"Disambiguation pages\"%'{}",
        if ai { " AND reason=''" } else { "" }
    )
}

/// One place where the text differs, as bytes of the old and the new text.
type Place = (Range<usize>, Range<usize>);

/// Where two series of pieces differ. None if they differ too much to compare.
fn places(a: &[&str], b: &[&str]) -> Option<Vec<Place>> {
    let pairs = same(a, b)?;
    let len = |v: &[&str]| v.iter().map(|x| x.len()).sum::<usize>();
    let (mut i, mut j, mut from, mut to) = (0, 0, 0, 0);
    let mut out = vec![];
    let equal = pairs
        .iter()
        .enumerate()
        .filter_map(|(x, y)| Some((x, (*y)?)));
    for (x, y) in equal.chain([(a.len(), b.len())]) {
        let (gone, came) = (len(&a[i..x]), len(&b[j..y]));
        if gone + came > 0 {
            out.push((from..from + gone, to..to + came));
        }
        let kept = a.get(x).map_or(0, |t| t.len());
        (from, to) = (from + gone + kept, to + came + kept);
        (i, j) = (x + 1, y + 1);
    }
    Some(out)
}

/// The changes on a page, as small as whole words allow. Words with only a space between them are one change.
fn changes(old: &str, new: &str) -> Option<Vec<Place>> {
    let lines = |t| str::split_inclusive(t, '\n').collect::<Vec<_>>();
    let mut out: Vec<Place> = vec![];
    for (a, b) in places(&lines(old), &lines(new))? {
        let (was, now) = (&old[a.clone()], &new[b.clone()]);
        let parts = if was.is_empty() || now.is_empty() {
            None
        } else {
            places(&words(was), &words(now))
        };
        for (x, y) in parts.unwrap_or_else(|| vec![(0..was.len(), 0..now.len())]) {
            let (x, y) = (
                a.start + x.start..a.start + x.end,
                b.start + y.start..b.start + y.end,
            );
            match out.last_mut() {
                Some((p, q))
                    if old[p.end..x.start]
                        .chars()
                        .all(|c| c.is_whitespace() && c != '\n') =>
                {
                    (p.end, q.end) = (x.end, y.end)
                }
                _ => out.push((x, y)),
            }
        }
    }
    Some(out)
}

/// What a page has in common with the others of its group: the removed and added texts, without their place or number.
fn key(old: &str, new: &str, places: &[Place]) -> Option<String> {
    let long: usize = places.iter().map(|(a, b)| a.len() + b.len()).sum();
    if places.is_empty() || places.len() > MOST_CHANGES || long > MOST_CHARS {
        return None;
    }
    // A new last line begins with the line break instead of ending with it.
    let line = |t: &str, rest: &str| match t.strip_prefix('\n') {
        Some(x) if !x.is_empty() && (rest.is_empty() || rest.starts_with('\n')) => format!("{x}\n"),
        _ => t.to_string(),
    };
    let set: BTreeSet<(String, String)> = places
        .iter()
        .map(|(a, b)| {
            let (was, now) = (&old[a.clone()], &new[b.clone()]);
            if now.is_empty() {
                (line(was, &old[a.end..]), String::new())
            } else if was.is_empty() {
                (String::new(), line(now, &new[b.end..]))
            } else {
                (was.into(), now.into())
            }
        })
        .collect();
    let json = serde_json::to_string(&set).ok()?;
    Some(
        Sha256::digest(json)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
    )
}
fn key_of(old: &str, new: &str) -> Option<String> {
    key(old, new, &changes(old, new)?)
}

/// One change with the text around it on the same line.
#[derive(Serialize, Debug, PartialEq)]
pub struct Shown {
    before: String,
    old: String,
    new: String,
    after: String,
}
fn shown(old: &str, new: &str, (a, b): &Place) -> Shown {
    let before = old[..a.start].rsplit('\n').next().unwrap_or("");
    let after = old[a.end..].split('\n').next().unwrap_or("");
    let skip = before.chars().count().saturating_sub(AROUND);
    Shown {
        before: before.chars().skip(skip).collect(),
        old: old[a.clone()].into(),
        new: new[b.clone()].into(),
        after: after.chars().take(AROUND).collect(),
    }
}

#[derive(Serialize)]
pub struct Group {
    key: String,
    pages: Vec<i64>,
    /// The first page, as the example.
    title: String,
    example: Vec<Shown>,
}
#[derive(Serialize, Default)]
pub struct Groups {
    /// The largest first.
    groups: Vec<Group>,
    /// Groups that did not fit in the list.
    more: usize,
    /// Pages with a change that no other page has, or one that is too long to show here.
    alone: usize,
    /// Pages that always need a look of their own.
    own: i64,
}

/// The proposals that may be in a group, in the order of the list.
fn candidates(c: &Connection, id: i64, ai: bool, find: &str, cause: &str) -> Res<Vec<i64>> {
    let mut q = c
        .prepare(&format!(
            "SELECT id FROM page WHERE task_id=?1 AND status=?2 AND {} AND {MATCHES} ORDER BY sequence,id LIMIT ?4",
            fit(ai)
        ))
        .map_err(db_error)?;
    let r = q
        .query_map(params![id, "ready", find.trim(), -1, cause], |r| r.get(0))
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}

#[derive(Default)]
struct Collected {
    at: HashMap<String, usize>,
    groups: Vec<Group>,
    /// Too long to show.
    long: usize,
}
impl Collected {
    fn add(&mut self, id: i64, title: String, old: &str, new: &str) {
        let places = changes(old, new).unwrap_or_default();
        let Some(key) = key(old, new, &places) else {
            self.long += 1;
            return;
        };
        if let Some(&n) = self.at.get(&key) {
            self.groups[n].pages.push(id);
            return;
        }
        self.at.insert(key.clone(), self.groups.len());
        // Every change once, also if it occurs more often on this page.
        let mut seen = BTreeSet::new();
        let example = places
            .iter()
            .filter(|(a, b)| seen.insert((&old[a.clone()], &new[b.clone()])))
            .map(|p| shown(old, new, p))
            .collect();
        self.groups.push(Group {
            key,
            pages: vec![id],
            title,
            example,
        });
    }
    fn finish(self, own: i64) -> Groups {
        let (mut groups, single): (Vec<_>, Vec<_>) =
            self.groups.into_iter().partition(|g| g.pages.len() > 1);
        groups.sort_by_key(|g| std::cmp::Reverse(g.pages.len()));
        let more = groups.len().saturating_sub(MOST_GROUPS);
        groups.truncate(MOST_GROUPS);
        Groups {
            groups,
            more,
            alone: single.len() + self.long,
            own,
        }
    }
}

/// A proposal that may still be judged as a group.
fn proposal(c: &Connection, task: i64, page: i64, ai: bool) -> Res<Option<Proposal>> {
    c.prepare_cached(&format!(
        "SELECT title,old,updated,summary,minor FROM page WHERE id=?1 AND task_id=?2 AND {}",
        fit(ai)
    ))
    .and_then(|mut q| {
        q.query_row([page, task], |r| {
            Ok(Proposal {
                title: r.get(0)?,
                old: r.get(1)?,
                updated: r.get(2)?,
                summary: r.get(3)?,
                minor: r.get(4)?,
            })
        })
        .optional()
    })
    .map_err(db_error)
}
struct Proposal {
    title: String,
    old: String,
    updated: String,
    summary: String,
    minor: bool,
}
/// The same, if it still makes the change of this group.
fn still(c: &Connection, task: i64, page: i64, ai: bool, key: &str) -> Res<Option<Proposal>> {
    Ok(proposal(c, task, page, ai)?.filter(|p| key_of(&p.old, &p.updated).as_deref() == Some(key)))
}

fn with_ai(state: &AppState, id: i64) -> Res<bool> {
    Ok(!task(state, id)?.ai_instruction.trim().is_empty())
}

/// The proposals to review by what they change. The texts stay here; only the examples go to the screen.
#[tauri::command(async)]
pub fn groups(state: State<AppState>, id: i64, find: String, cause: String) -> Res<Groups> {
    let ai = with_ai(&state, id)?;
    let (ids, all) = {
        let db = state.db();
        let all: i64 =
            db.0.query_row(
                &format!("SELECT count(*) FROM page WHERE task_id=?1 AND status=?2 AND {MATCHES} LIMIT ?4"),
                params![id, "ready", find.trim(), -1, cause],
                |r| r.get(0),
            )
            .map_err(db_error)?;
        (candidates(&db.0, id, ai, &find, &cause)?, all)
    };
    let own = (all - ids.len() as i64).max(0);
    let mut c = Collected::default();
    // In parts, so that the rest of the app does not wait for the whole list.
    for part in ids.chunks(50) {
        let pages: Vec<_> = {
            let db = state.db();
            part.iter()
                .map(|p| Ok((*p, proposal(&db.0, id, *p, ai)?)))
                .collect::<Res<_>>()?
        };
        for (pid, p) in pages {
            if let Some(p) = p {
                c.add(pid, p.title, &p.old, &p.updated);
            }
        }
    }
    Ok(c.finish(own))
}

/// The pages of a group that still wait for a review, at most 500.
#[tauri::command(async)]
pub fn group_pages(state: State<AppState>, id: i64, pages: Vec<i64>) -> Res<Vec<ListRow>> {
    let db = state.db();
    let mut q =
        db.0.prepare(&format!(
            "SELECT {COLS} FROM page WHERE id=?1 AND task_id=?2 AND status='ready'"
        ))
        .map_err(db_error)?;
    let mut out = vec![];
    for p in pages {
        out.extend(q.query_row([p, id], row).optional().map_err(db_error)?);
        if out.len() == 500 {
            break;
        }
    }
    Ok(out)
}

/// What the user confirmed: this change, on these pages, with this account.
#[derive(serde::Deserialize)]
pub struct Confirmed {
    key: String,
    pages: Vec<i64>,
    user: String,
    testmode: bool,
}

/// Approves the pages of a group one by one, in the way of a single approval.
#[tauri::command]
pub async fn group_approve(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
    group: Confirmed,
) -> Res<String> {
    let r = approve_all(&app, &state, id, group).await;
    crate::progress::finished(&app);
    r
}

async fn approve_all(app: &AppHandle, state: &AppState, id: i64, g: Confirmed) -> Res<String> {
    let _busy = state.start_on(id)?;
    let i = settings_for_task(state, id)?;
    if is_single(state, id)? {
        return Err("Unknown status".into());
    }
    if i.user != g.user || i.testmode != g.testmode {
        return Err("Your settings changed in the meantime. Confirm it once more.".into());
    }
    if !i.testmode {
        i.bot_allowed()?;
    }
    let ai = with_ai(state, id)?;
    let line = |saved: usize| {
        let left = match g.pages.len() - saved {
            0 => String::new(),
            n => format!(" Not approved: {n}."),
        };
        if i.testmode {
            format!("{saved} pages approved in test mode, not published.{left}")
        } else {
            format!("{saved} pages published.{left}")
        }
    };
    let (mut saved, mut in_a_row, mut waits) = (0, 0, 0);
    let mut pages = g.pages.iter().enumerate().peekable();
    let mut guard = super::undone::Guard::default();
    while let Some(&(n, &pid)) = pages.peek() {
        // Stopping during the pause means that the next page is not saved any more.
        if i.testmode {
            hold(state).await;
        } else {
            wait_for_turn(state, &i).await;
        }
        if state.stop.load(SeqCst) {
            return Ok(format!("Stopped. {}", line(saved)));
        }
        if let Some(why) = changed(&i, &settings_for_task(state, id)?, true) {
            return Err(format!("Stopped. {} {why}", line(saved)));
        }
        // Others may have undone this change on the pages before.
        let so_far = format!("Stopped. {}", line(saved));
        guard.check(state, id, &i, &so_far).await?;
        // What was handled, changed or recalculated since you confirmed is no longer what you judged.
        let p = still(&state.db().0, id, pid, ai, &g.key)?;
        let Some(p) = p else {
            pages.next();
            continue;
        };
        report(app, format!("Approving: {}", p.title), n, g.pages.len());
        let text = p.updated;
        let r = approve(
            app,
            state,
            pid,
            text.clone(),
            p.summary,
            p.minor,
            text,
            By::Task,
        )
        .await;
        match r {
            Ok(_) => (saved, in_a_row, waits) = (saved + 1, 0, 0),
            // If it was saved just before the connection was lost, saving again gives a conflict and not a second edit.
            Err(e) if is_away(&e) && waits < 30 => {
                waits += 1;
                wait_a_minute(app, state, n, g.pages.len()).await;
                continue;
            }
            Err(e) => {
                in_a_row += 1;
                if e.contains(crate::wiki::NO_CONNECTION) || has_message(state) || in_a_row >= 3 {
                    return Err(format!("Stopped. {} {e}", line(saved)));
                }
            }
        }
        pages.next();
    }
    Ok(line(saved))
}

/// Rejects the pages of a group that still make this change. Gives their numbers, to put them back.
#[tauri::command(async)]
pub fn group_reject(
    state: State<AppState>,
    id: i64,
    key: String,
    pages: Vec<i64>,
) -> Res<Vec<i64>> {
    let ai = with_ai(&state, id)?;
    let mut out = vec![];
    for part in pages.chunks(50) {
        reject(&state.db().0, id, ai, &key, part, &mut out)?;
    }
    Ok(out)
}
fn reject(
    c: &Connection,
    id: i64,
    ai: bool,
    key: &str,
    pages: &[i64],
    out: &mut Vec<i64>,
) -> Res<()> {
    for p in pages {
        if still(c, id, *p, ai, key)?.is_some()
            && c.execute("UPDATE page SET status='rejected',reason='',reject_reason='',changed=CURRENT_TIMESTAMP WHERE id=?1 AND status='ready'", [p]).map_err(db_error)? > 0
        {
            out.push(*p);
        }
    }
    Ok(())
}

/// Undoes the rejection of a group; the proposals are still there.
#[tauri::command(async)]
pub fn group_put_back(state: State<AppState>, id: i64, pages: Vec<i64>) -> Res<()> {
    let mut db = state.db();
    let tx = db.0.transaction().map_err(db_error)?;
    put_back(&tx, id, &pages)?;
    tx.commit().map_err(db_error)
}
fn put_back(c: &Connection, id: i64, pages: &[i64]) -> Res<()> {
    let mut q = c.prepare("UPDATE page SET status='ready',reject_reason='',changed=CURRENT_TIMESTAMP WHERE id=?1 AND task_id=?2 AND status='rejected' AND updated<>'' AND updated<>old").map_err(db_error)?;
    for p in pages {
        q.execute([*p, id]).map_err(db_error)?;
    }
    Ok(())
}

/// Which rules and other parts changed something on the pages with these statuses, and on how many.
#[tauri::command(async)]
pub fn page_causes(
    state: State<AppState>,
    id: i64,
    statuses: Vec<String>,
) -> Res<Vec<(String, i64)>> {
    causes(&state.db().0, id, &statuses)
}
const CAUSES: &str = "SELECT j.value,count(DISTINCT p.id) FROM page p,json_each(p.causes) j WHERE p.task_id=?1 AND p.status IN (SELECT value FROM json_each(?2)) GROUP BY j.value ORDER BY 2 DESC,1";
fn causes(c: &Connection, id: i64, statuses: &[String]) -> Res<Vec<(String, i64)>> {
    let mut q = c.prepare(CAUSES).map_err(db_error)?;
    let r = q
        .query_map(params![id, serde_json::json!(statuses).to_string()], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(old: &str, new: &str) -> Vec<(String, String)> {
        changes(old, new)
            .unwrap()
            .into_iter()
            .map(|(a, b)| (old[a].to_string(), new[b].to_string()))
            .collect()
    }
    fn pair(a: &str, b: &str) -> (String, String) {
        (a.into(), b.into())
    }

    #[test]
    fn the_same_change_in_another_text_is_the_same_group() {
        let a = key_of(
            "Coffee is definately hot.\nMore.",
            "Coffee is definitely hot.\nMore.",
        );
        // Elsewhere on the page, and twice.
        let b = key_of(
            "Tea.\n\nIt definately is, definately.",
            "Tea.\n\nIt definitely is, definitely.",
        );
        assert!(a.is_some());
        assert_eq!(a, b);
        // Another word, the other way around, or something extra is another change.
        for (old, new) in [
            ("It is definately.", "It is certainly."),
            ("It is definitely.", "It is definately."),
            ("It is definately so .", "It is definitely so."),
        ] {
            assert_ne!(a, key_of(old, new), "{old}");
        }
        assert_eq!(key_of("x", "x"), None);
    }
    #[test]
    fn finds_the_changes_themselves() {
        assert_eq!(
            set("Zoë: the red car, 10 km\n", "Zoë: a blue car, 10&nbsp;km\n"),
            [pair("the red", "a blue"), pair(" ", "&nbsp;")]
        );
        assert_eq!(set("a\nb\nc\n", "a\nc\n"), [pair("b\n", "")]);
        assert_eq!(set("", "new"), [pair("", "new")]);
    }
    #[test]
    fn a_new_line_is_the_same_at_the_end_of_the_page() {
        let line = "[[Category:Coffee]]";
        let last = key_of("Text", &format!("Text\n{line}"));
        assert!(last.is_some());
        assert_eq!(last, key_of("Text\n", &format!("Text\n{line}\n")));
        assert_eq!(last, key_of("A\nB\n", &format!("A\n{line}\nB\n")));
        assert_eq!(
            key_of(&format!("Text\n{line}"), "Text"),
            key_of(&format!("A\n{line}\nB\n"), "A\nB\n")
        );
    }
    #[test]
    fn what_does_not_fit_on_the_screen_is_no_group() {
        assert_eq!(key_of("", &"word ".repeat(700)), None);
        let many = |x: &str| {
            (0..40)
                .map(|n| format!("line {n}\n{x}{n}\n"))
                .collect::<String>()
        };
        assert_eq!(key_of(&many("a"), &many("b")), None);
    }
    #[test]
    fn the_example_has_the_text_around_it() {
        let (old, new) = (
            "First\nIt is definately é so.\nLast",
            "First\nIt is definitely é so.\nLast",
        );
        let p = &changes(old, new).unwrap()[0];
        assert_eq!(
            shown(old, new, p),
            Shown {
                before: "It is ".into(),
                old: "definately".into(),
                new: "definitely".into(),
                after: " é so.".into()
            }
        );
    }

    fn table() -> crate::db::Db {
        let d = crate::db::Db::open(std::path::Path::new(":memory:")).unwrap();
        for (title, more) in [
            ("One", ""),
            ("Two", "old='Some teh text',updated='Some the text'"),
            ("Other", "updated='tea a'"),
            ("Warning", "notes='[\"x\"]'"),
            ("Choice", "dp='[{}]'"),
            ("Chosen", "causes='[\"Disambiguation pages\"]'"),
            ("Draft", "draft='{}'"),
            ("Changed", "adjusted=1"),
            ("List", "is_list=1"),
            ("By AI", "causes='[\"Rule: a\",\"AI instruction\"]'"),
            ("Remark", "reason='Look at this'"),
            ("Trial", "status='trial'"),
            ("Skipped", "status='skipped'"),
            ("Elsewhere", "task_id=2"),
        ] {
            d.0.execute("INSERT INTO page(task_id,title,status,old,updated,causes) VALUES(1,?1,'ready','teh a','the a','[\"Rule: a\",\"Spelling list\"]')", [title]).unwrap();
            if !more.is_empty() {
                d.0.execute(&format!("UPDATE page SET {more} WHERE title=?1"), [title])
                    .unwrap();
            }
        }
        d
    }
    fn titles(c: &Connection, ids: &[i64]) -> Vec<String> {
        ids.iter()
            .map(|x| {
                c.query_row("SELECT title FROM page WHERE id=?1", [x], |r| r.get(0))
                    .unwrap()
            })
            .collect()
    }

    #[test]
    fn what_needs_a_look_is_never_in_a_group() {
        let d = table();
        let names = |ai, find: &str, cause: &str| {
            titles(&d.0, &candidates(&d.0, 1, ai, find, cause).unwrap())
        };
        assert_eq!(names(true, "", ""), ["One", "Two", "Other"]);
        assert_eq!(names(false, "", ""), ["One", "Two", "Other", "Remark"]);
        assert_eq!(names(true, "two", ""), ["Two"]);
        assert_eq!(names(true, "", "Spelling list"), ["One", "Two", "Other"]);
        assert_eq!(names(true, "", "Spelling"), [""; 0]);
        // Also not when you give their numbers.
        let key = key_of("teh a", "the a").unwrap();
        let ok: Vec<i64> = (1..=14)
            .filter(|p| still(&d.0, 1, *p, true, &key).unwrap().is_some())
            .collect();
        assert_eq!(titles(&d.0, &ok), ["One", "Two"]);
    }
    #[test]
    fn the_largest_group_comes_first() {
        let mut c = Collected::default();
        for (n, (old, new)) in [
            ("a", "b"),
            ("teh x", "the x"),
            ("y teh", "y the"),
            ("alone", "single"),
            ("a", "b"),
            ("teh", "the"),
        ]
        .iter()
        .enumerate()
        {
            c.add(n as i64, format!("P{n}"), old, new);
        }
        let g = c.finish(3);
        let pages: Vec<_> = g.groups.iter().map(|g| g.pages.clone()).collect();
        assert_eq!(pages, [vec![1, 2, 5], vec![0, 4]]);
        assert_eq!((g.groups[0].title.as_str(), g.alone, g.own), ("P1", 1, 3));
    }
    #[test]
    fn rejecting_a_group_can_be_undone() {
        let d = table();
        let status = |t: &str| -> String {
            d.0.query_row("SELECT status FROM page WHERE title=?1", [t], |r| r.get(0))
                .unwrap()
        };
        let (key, mut out) = (key_of("teh a", "the a").unwrap(), vec![]);
        reject(&d.0, 1, true, &key, &(1..=14).collect::<Vec<_>>(), &mut out).unwrap();
        assert_eq!(titles(&d.0, &out), ["One", "Two"]);
        assert_eq!(
            (status("One"), status("Draft")),
            ("rejected".into(), "ready".into())
        );
        put_back(&d.0, 2, &out).unwrap();
        assert_eq!(status("One"), "rejected");
        put_back(&d.0, 1, &out).unwrap();
        assert_eq!(
            (status("One"), status("Two")),
            ("ready".into(), "ready".into())
        );
    }
    #[test]
    fn counts_the_pages_per_part_without_reading_the_texts() {
        let d = table();
        let r = causes(&d.0, 1, &["trial".into(), "skipped".into()]).unwrap();
        assert_eq!(r, [("Rule: a".to_string(), 2), ("Spelling list".into(), 2)]);
        let r = causes(&d.0, 1, &["ready".into()]).unwrap();
        assert_eq!(r[0], ("Rule: a".to_string(), 10));
        let plan: Vec<String> =
            d.0.prepare(&format!("EXPLAIN QUERY PLAN {CAUSES}"))
                .unwrap()
                .query_map(params![1, "[]"], |r| r.get(3))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
        assert!(
            plan.iter()
                .any(|p| p.contains("COVERING INDEX page_causes")),
            "{plan:?}"
        );
    }
    #[test]
    fn thousands_of_long_pages_do_not_take_long() {
        let body = "A sentence about coffee, with some words in it.\n".repeat(1000);
        let t = std::time::Instant::now();
        let mut c = Collected::default();
        for n in 0..1000 {
            let old = format!("{n}\n{body}It is definately so.\n{body}");
            c.add(
                n,
                String::new(),
                &old,
                &old.replace("definately", "definitely"),
            );
        }
        assert_eq!(c.finish(0).groups[0].pages.len(), 1000);
        println!("{:?}", t.elapsed());
        assert!(t.elapsed().as_secs() < 60);
    }
}
