//! A task's page list: filling it from a source, pasting, sorting, splitting and combining.
use super::removed::remove_where;
use super::settings_for_task;
use super::storage::clear;
use crate::db::db_error;
use crate::wiki::Wiki;
use crate::{progress::report, state::AppState, Res};
use rusqlite::params;
use std::collections::HashMap;
use std::sync::atomic::Ordering::SeqCst;
use tauri::{AppHandle, State};

pub fn add_titles_to(state: &AppState, id: i64, titles: &[String]) -> Res<usize> {
    add_titles(&mut state.db().0, id, titles)
}

pub(super) fn add_titles(c: &mut rusqlite::Connection, id: i64, titles: &[String]) -> Res<usize> {
    let tx = c.transaction().map_err(db_error)?;
    let mut n = 0;
    {
        let mut q = tx.prepare("INSERT OR IGNORE INTO page(task_id,title,sequence) VALUES(?1,?2,(SELECT coalesce(max(sequence),0) FROM page WHERE task_id=?1))").map_err(db_error)?;
        for t in titles {
            n += q.execute(params![id, t]).map_err(db_error)?;
        }
    }
    tx.commit().map_err(db_error)?;
    Ok(n)
}

/// The name of a category or template as another wiki knows it.
pub(super) fn on_wiki(settings: &crate::db::Settings, kind: &str, value: String) -> String {
    let Some(a) = &settings.other else {
        return value;
    };
    // The English names of namespaces work on every wiki.
    let plain = |names: &[String]| {
        value
            .split_once(':')
            .filter(|x| {
                let given = x.0.trim().to_lowercase();
                names.iter().any(|n| n.to_lowercase() == given)
            })
            .map_or(value.trim(), |x| x.1.trim())
            .to_string()
    };
    match kind {
        "category" => format!("Category:{}", plain(&a.cat)),
        "template" if !value.contains(':') => format!("Template:{}", value.trim()),
        _ => value,
    }
}

/// The watchlist belongs to your main account and needs a login.
pub(super) async fn list_wiki(
    state: &AppState,
    settings: &crate::db::Settings,
    kind: &str,
) -> Res<std::sync::Arc<Wiki>> {
    if kind == "watchlist" {
        state.logged_in(&settings.as_main_account()).await
    } else {
        Ok(std::sync::Arc::new(Wiki::new(
            &settings.api_url,
            &settings.user,
        )?))
    }
}

/// Articles for someone who has no titles at hand, of which the screen picks some. `about` limits marked ones to a subject.
#[tauri::command]
pub async fn list_suggest(
    state: State<'_, AppState>,
    wiki: String,
    kind: String,
    value: String,
    about: Option<String>,
) -> Res<Vec<String>> {
    let _busy = state.start()?;
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let value = if kind == "contributions" {
        // A bot password logs in as Name@app; the edits are under Name.
        let name = settings
            .as_main_account()
            .user
            .split('@')
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        if name.is_empty() {
            return Err("Log in with your account in Settings first.".into());
        }
        name
    } else {
        on_wiki(&settings, &kind, value)
    };
    let w = list_wiki(&state, &settings, &kind).await?;
    let stop = || state.stop.load(SeqCst);
    let about = about.unwrap_or_default();
    match kind.as_str() {
        "marked_template" => crate::linkstart::marked(&w, false, &value, &about, stop).await,
        "marked_category" => crate::linkstart::marked(&w, true, &value, &about, stop).await,
        "external_links" if !value.trim().is_empty() => {
            let site = crate::linkstart::search_address(&value);
            // The wiki gives them in a fixed order; from more of them, the choice is better.
            w.list(&kind, &site, "0", 2000, 0, stop).await
        }
        _ => w.list(&kind, &value, "0", 500, 1, stop).await,
    }
}

#[tauri::command]
pub async fn list_build(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
    kind: String,
    value: String,
    spaces: String,
    max: usize,
    depth: u32,
    mode: String,
) -> Res<String> {
    let _busy = state.start_on(id)?;
    build(&app, &state, id, kind, value, spaces, max, depth, mode).await
}

/// The caller holds the running task.
#[allow(clippy::too_many_arguments)]
pub(super) async fn build(
    app: &AppHandle,
    state: &AppState,
    id: i64,
    kind: String,
    value: String,
    spaces: String,
    max: usize,
    depth: u32,
    mode: String,
) -> Res<String> {
    let settings = settings_for_task(state, id)?;
    report(app, "Get list".into(), 0, 0);
    let spaces = if !spaces.is_empty() && spaces.bytes().all(|b| b.is_ascii_digit() || b == b'|') {
        spaces
    } else {
        "0".into()
    };
    if kind == "wikidata" {
        let t = crate::wikidata::list(&settings, &value, max.clamp(1, 50_000)).await?;
        if mode != "add" && t.len() >= max {
            return Err(format!(
                "The source has at least {max} pages. Raise the maximum to compare correctly."
            ));
        }
        return combine(state, id, &t, &mode);
    }
    let most = max.clamp(1, 1_000_000);
    if kind == "checkwiki" || kind == "web" {
        let host = settings.real_host();
        let t = if kind == "checkwiki" {
            crate::listtools::checkwiki(&settings.api_url, &host, &value, most).await?
        } else {
            // The address first, the pattern on the next line.
            let (address, pattern) = value.split_once('\n').unwrap_or((&value, ""));
            crate::listtools::web(address, pattern, &host, most).await?
        };
        if mode != "add" && t.len() >= max {
            return Err(format!(
                "The source has at least {max} pages. Raise the maximum to compare correctly."
            ));
        }
        return combine(state, id, &t, &mode);
    }
    if kind == "petscan" || kind == "pagepile" {
        let stop = || state.stop.load(SeqCst);
        let p = crate::pagesets::get(&settings, &kind, &value, most, stop).await?;
        if mode != "add" && stop() {
            return Err("Stopped. The list did not change.".into());
        }
        if mode != "add" && (p.more || p.titles.len() >= max) {
            return Err(format!(
                "The source has at least {max} pages. Raise the maximum to compare correctly."
            ));
        }
        return Ok(combine(state, id, &p.titles, &mode)? + &p.says());
    }
    if kind == "typos" {
        let typos = super::queue::spelling_list(app, state, &settings, &value).await?;
        if typos.is_empty() {
            return Err("Enter a title.".into());
        }
        let w = Wiki::new(&settings.api_url, &settings.user)?;
        let stop = || state.stop.load(SeqCst);
        // Every time gives other pages, so there is nothing to compare with.
        let t = crate::typoscan::find(&w, &typos, &spaces, most, stop).await?;
        return combine(state, id, &t, "add");
    }
    let w = list_wiki(state, &settings, &kind).await?;
    let (mut t, mut seen) = (vec![], std::collections::HashSet::new());
    for value in several(&kind, &value) {
        let r = w
            .list(
                &kind,
                &on_wiki(&settings, &kind, value),
                &spaces,
                most - t.len(),
                depth.min(100),
                || state.stop.load(SeqCst),
            )
            .await?;
        t.extend(r.into_iter().filter(|x| seen.insert(x.clone())));
        if t.len() >= most || state.stop.load(SeqCst) {
            break;
        }
    }
    // With an incomplete source, comparing would remove the wrong pages.
    if mode != "add" && state.stop.load(SeqCst) {
        return Err("Stopped. The list did not change.".into());
    }
    if mode != "add" && t.len() >= max {
        return Err(format!(
            "The source has at least {max} pages. Raise the maximum to compare correctly."
        ));
    }
    combine(state, id, &t, &mode)
}

/// "A|B" stands for several categories, templates or pages: no title can contain that character. Searching uses it itself.
pub(super) fn several(kind: &str, value: &str) -> Vec<String> {
    let v: Vec<String> = value
        .split('|')
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect();
    if v.len() > 1
        && [
            "category",
            "template",
            "whatlinkshere",
            "links",
            "redirects",
            "fileusage",
            "contributions",
            "prefix",
            "links_red",
            "links_blue",
            "here_redirects",
            "page_categories",
            "page_hidden",
            "page_visible",
            "page_files",
            "page_templates",
            "title_search",
        ]
        .contains(&kind)
    {
        v
    } else {
        vec![value.to_string()]
    }
}

/// Adds these titles to the list, or keeps or removes them (`mode` is add, keep or drop).
pub(crate) fn combine(state: &AppState, id: i64, titles: &[String], mode: &str) -> Res<String> {
    if mode == "add" {
        let n = add_titles_to(state, id, titles)?;
        return Ok(format!(
            "{} pages found, {n} new in the list.",
            titles.len()
        ));
    }
    let set: std::collections::HashSet<&str> = titles.iter().map(|t| t.as_str()).collect();
    let n = remove_where(state, id, |t| set.contains(t) != (mode == "keep"))?;
    Ok(format!(
        "{} pages compared, {n} removed from the list.",
        titles.len()
    ))
}

/// Puts one page at the front of the list.
#[tauri::command]
pub fn list_first(state: State<AppState>, id: i64) -> Res<()> {
    clear(&state)?;
    state.db().0.execute("UPDATE page SET sequence=(SELECT min(sequence)-1 FROM page WHERE task_id=(SELECT task_id FROM page WHERE id=?1)) WHERE id=?1", [id]).map(|_| ()).map_err(db_error)
}

#[tauri::command(async)]
pub fn list_reverse(state: State<AppState>, id: i64) -> Res<String> {
    clear(&state)?;
    reverse(&state.db().0, id).map_err(db_error)?;
    Ok("List reversed.".into())
}

pub(super) fn reverse(c: &rusqlite::Connection, id: i64) -> rusqlite::Result<usize> {
    // With the numbers in a subquery of SET they are counted again for every page, while they change.
    c.execute("UPDATE page SET sequence=o.n FROM (SELECT id, row_number() OVER (ORDER BY sequence DESC, id DESC) AS n FROM page WHERE task_id=?1) AS o WHERE o.id=page.id", [id])
}

/// Replaces the waiting pages by their talk pages, or the other way round.
#[tauri::command]
pub async fn list_talk(state: State<'_, AppState>, id: i64, talk: bool) -> Res<String> {
    let _busy = state.start_on(id)?;
    let settings = settings_for_task(&state, id)?;
    let rows: Vec<(i64, String)> = {
        let db = state.db();
        let mut q =
            db.0.prepare(
                "SELECT id,title FROM page WHERE task_id=?1 AND status='waiting' AND is_list=0",
            )
            .map_err(db_error)?;
        let r = q
            .query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db_error)?
            .collect::<Result<_, _>>()
            .map_err(db_error)?;
        r
    };
    let to = Wiki::new(&settings.api_url, &settings.user)?
        .counterparts(&rows.iter().map(|r| r.1.clone()).collect::<Vec<_>>(), talk)
        .await?;
    replace_titles(&state, rows, &to)
}

pub fn replace_titles(
    state: &AppState,
    rows: Vec<(i64, String)>,
    to: &HashMap<String, String>,
) -> Res<String> {
    let mut db = state.db();
    let tx = db.0.transaction().map_err(db_error)?;
    let mut n = 0;
    for (pid, title) in rows {
        let Some(t) = to.get(&title) else { continue };
        if tx
            .execute(
                "UPDATE OR IGNORE page SET title=?2,from_list=0 WHERE id=?1",
                params![pid, t],
            )
            .map_err(db_error)?
            == 0
        {
            // The other page is in the list already.
            tx.execute("DELETE FROM page WHERE id=?1", [pid])
                .map_err(db_error)?;
        }
        n += 1;
    }
    tx.commit().map_err(db_error)?;
    Ok(format!("{n} pages replaced in the list."))
}

/// Puts everything with these statuses back in the queue, for instance after a change on the wiki. Your own drafts stay.
#[tauri::command(async)]
pub fn pages_again(state: State<AppState>, id: i64, statuses: Vec<String>) -> Res<String> {
    clear(&state)?;
    if !statuses
        .iter()
        .all(|s| matches!(s.as_str(), "ready" | "skipped" | "error" | "rejected"))
    {
        return Err("Unknown status".into());
    }
    let n = state.db().0.execute("UPDATE page SET status='waiting',reason='',reject_reason='',changed=CURRENT_TIMESTAMP WHERE task_id=?1 AND status IN (SELECT value FROM json_each(?2)) AND draft='' AND is_list=0", params![id, serde_json::json!(statuses).to_string()]).map_err(db_error)?;
    Ok(format!("{n} pages will be recalculated in the next round."))
}

/// Compares with or copies from the list of another task.
#[tauri::command(async)]
pub fn list_combine(state: State<AppState>, id: i64, others: i64, mode: String) -> Res<String> {
    clear(&state)?;
    let titles: Vec<String> = {
        let db = state.db();
        let mut q =
            db.0.prepare("SELECT title FROM page WHERE task_id=?1 ORDER BY sequence,id")
                .map_err(db_error)?;
        let r = q
            .query_map([others], |r| r.get(0))
            .map_err(db_error)?
            .collect::<Result<_, _>>()
            .map_err(db_error)?;
        r
    };
    combine(&state, id, &titles, &mode)
}

#[tauri::command(async)]
pub fn list_sort(state: State<AppState>, id: i64) -> Res<String> {
    clear(&state)?;
    sort(&mut state.db().0, id)?;
    Ok("List sorted alphabetically.".into())
}

pub(super) fn sort(c: &mut rusqlite::Connection, id: i64) -> Res<()> {
    let tx = c.transaction().map_err(db_error)?;
    let mut r: Vec<(i64, String)> = {
        let mut q = tx
            .prepare("SELECT id,title FROM page WHERE task_id=?1")
            .map_err(db_error)?;
        let r = q
            .query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db_error)?
            .collect::<Result<_, _>>()
            .map_err(db_error)?;
        r
    };
    r.sort_by_cached_key(|x| crate::scan::normal(&x.1));
    for (n, (pid, _)) in r.iter().enumerate() {
        tx.prepare_cached("UPDATE page SET sequence=?2 WHERE id=?1")
            .and_then(|mut q| q.execute(params![pid, n as i64 + 1]))
            .map_err(db_error)?;
    }
    tx.commit().map_err(db_error)
}

/// Divides waiting pages over copies of the task with at most `per` pages.
#[tauri::command(async)]
pub fn list_split(state: State<AppState>, id: i64, per: usize) -> Res<String> {
    clear(&state)?;
    let per = per.max(1);
    let mut db = state.db();
    let tx = db.0.transaction().map_err(db_error)?;
    let ids: Vec<i64> = {
        let mut q = tx
            .prepare(
                "SELECT id FROM page WHERE task_id=?1 AND status='waiting' ORDER BY sequence,id",
            )
            .map_err(db_error)?;
        let r = q
            .query_map([id], |r| r.get(0))
            .map_err(db_error)?
            .collect::<Result<_, _>>()
            .map_err(db_error)?;
        r
    };
    if ids.len() <= per {
        return Err(format!(
            "Only {} pages are waiting; splitting is not needed.",
            ids.len()
        ));
    }
    if ids.len().div_ceil(per) > 100 {
        return Err("That gives more than 100 tasks. Choose larger parts.".into());
    }
    let mut n = 1;
    for part in ids.chunks(per).skip(1) {
        n += 1;
        tx.execute("INSERT INTO task(name,config,problemlist,problem_heading,wiki) SELECT name||' ('||?2||')',config,problemlist,problem_heading,wiki FROM task WHERE id=?1", params![id, n]).map_err(db_error)?;
        let t = tx.last_insert_rowid();
        for pid in part {
            tx.prepare_cached("UPDATE page SET task_id=?2 WHERE id=?1")
                .and_then(|mut q| q.execute(params![pid, t]))
                .map_err(db_error)?;
        }
    }
    tx.commit().map_err(db_error)?;
    Ok(format!("Divided over {n} tasks."))
}

/// Titles from pasted text: one per line, with or without [[brackets]], bullets or URLs.
pub fn titles_from(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|r| {
            let r = r.trim().trim_start_matches(['*', '#', ':', ' ']);
            // A dash is a bullet when a space follows; "-30-" is a title.
            let r = r.strip_prefix("- ").or(r.strip_prefix("– ")).unwrap_or(r);
            let r = r.trim_start();
            let r = match (r.find("[["), r.find("]]")) {
                (Some(a), Some(b)) if a + 2 <= b => r[a + 2..b].split('|').next().unwrap_or(""),
                _ => r,
            };
            // In an address, what is behind ? is no part of the title; a real question mark is %3F there.
            let r = match r
                .starts_with("http")
                .then(|| r.split_once("/wiki/"))
                .flatten()
            {
                Some((_, t)) => t.split('?').next().unwrap_or(""),
                None if r.starts_with("http") => r
                    .split_once("index.php?")
                    .and_then(|x| x.1.split(['&', '#']).find_map(|p| p.strip_prefix("title=")))
                    .unwrap_or(r),
                None => r,
            };
            // Percent encoding from pasted addresses.
            let b = r.as_bytes();
            let (mut out, mut i) = (vec![], 0);
            while i < b.len() {
                match (
                    b[i],
                    b.get(i + 1..i + 3)
                        .and_then(|h| std::str::from_utf8(h).ok())
                        .and_then(|h| u8::from_str_radix(h, 16).ok()),
                ) {
                    (b'%', Some(x)) => {
                        out.push(x);
                        i += 3
                    }
                    (x, _) => {
                        out.push(x);
                        i += 1
                    }
                }
            }
            let t = String::from_utf8_lossy(&out).replace('_', " ");
            let t = t
                .split('#')
                .next()
                .unwrap_or("")
                .trim()
                .trim_start_matches(':')
                .to_string();
            (!t.is_empty() && t.len() <= 255 && !t.contains(['|', '[', ']', '{', '}', '<', '>']))
                .then_some(t)
        })
        .collect()
}

/// Refuses addresses of another wiki, because the same title is another page there.
pub(crate) fn equal_wiki(text: &str, settings: &crate::db::Settings) -> Res<()> {
    let here = settings.host();
    if !here.ends_with(".org") {
        return Ok(());
    }
    let different = text
        .split_whitespace()
        .filter(|w| w.starts_with("http") && w.contains("/wiki/"))
        .find_map(|w| crate::db::wikihost(w).filter(|h| *h != here));
    different.map_or(Ok(()), |h| {
        Err(format!(
            "This address belongs to {h}, and this tab works on {here}. Open a tab for {h}."
        ))
    })
}

#[tauri::command(async)]
pub fn list_paste(
    state: State<AppState>,
    id: i64,
    text: String,
    mode: Option<String>,
) -> Res<String> {
    equal_wiki(&text, &settings_for_task(&state, id)?)?;
    let t = titles_from(&text);
    if let Some(mode) = mode.filter(|m| m != "add") {
        clear(&state)?;
        return combine(&state, id, &t, &mode);
    }
    let n = add_titles_to(&state, id, &t)?;
    Ok(format!("{} titles read, {n} new in the list.", t.len()))
}

/// Removes waiting pages from the list: all of them, or by a filter on the title.
#[tauri::command(async)]
pub fn list_filter(
    state: State<AppState>,
    id: i64,
    pattern: String,
    preserve: bool,
) -> Res<String> {
    state.free(id)?;
    let re = fancy_regex::Regex::new(&format!("(?i){pattern}"))
        .map_err(|e| format!("Invalid filter: {e}"))?;
    let n = remove_where(&state, id, |t| re.is_match(t).unwrap_or(false) != preserve)?;
    Ok(format!("{n} pages removed from the list."))
}
