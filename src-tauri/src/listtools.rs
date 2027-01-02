//! More to do with the list of a task: choose by namespace, follow redirects, refresh pages, and titles from a web page or Check Wikipedia.
use crate::error::Error;
use crate::{progress::report, state::AppState, wiki::Wiki, workbench, Res};
use rusqlite::params;
use std::collections::HashMap;
use std::sync::atomic::Ordering::SeqCst;
use std::time::Duration;
use tauri::{AppHandle, State};

fn f(e: impl std::fmt::Display) -> Error {
    e.to_string().into()
}
fn waiting(state: &AppState, id: i64) -> Res<Vec<(i64, String)>> {
    let db = state.db();
    let mut q = db.0.prepare("SELECT id,title FROM page WHERE task_id=?1 AND status='waiting' AND is_list=0 ORDER BY sequence,id").map_err(f)?;
    let r = q
        .query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(f)?
        .collect::<Result<_, _>>()
        .map_err(f);
    r
}

/// Keeps or removes waiting pages by what the wiki says about them: `what` is "spaces", "missing" or "redirects".
#[tauri::command]
pub async fn list_choose(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
    what: String,
    spaces: Vec<i64>,
    preserve: bool,
) -> Res<String> {
    let _busy = state.start()?;
    let _work = crate::running::long(crate::running::Kind::Kept);
    let settings = workbench::settings_for_task(&state, id)?;
    let rows = waiting(&state, id)?;
    let wiki = Wiki::new(&settings.api_url, &settings.user)?;
    let mut facts = HashMap::new();
    for (n, part) in rows.chunks(500).enumerate() {
        if state.stop.load(SeqCst) {
            return Err("Stopped. The list did not change.".into());
        }
        report(&app, "Looking up pages".into(), n * 500, rows.len());
        facts.extend(
            wiki.facts(&part.iter().map(|r| r.1.clone()).collect::<Vec<_>>())
                .await?,
        );
    }
    let hit = |t: &str| {
        facts.get(t).is_some_and(|x| match what.as_str() {
            "missing" => x.missing,
            "redirects" => x.redirect,
            _ => spaces.contains(&x.space),
        })
    };
    // A title that the wiki says nothing about stays in the list.
    let n = workbench::removed::remove_waiting(&state, id, |t| {
        facts.contains_key(t) && hit(t) != preserve
    })?;
    Ok(format!("{n} pages removed from the list."))
}

/// Replaces redirects in the list by the pages they lead to.
#[tauri::command]
pub async fn list_targets(state: State<'_, AppState>, id: i64) -> Res<String> {
    let _busy = state.start()?;
    let _work = crate::running::long(crate::running::Kind::Kept);
    let settings = workbench::settings_for_task(&state, id)?;
    let rows = waiting(&state, id)?;
    let to = Wiki::new(&settings.api_url, &settings.user)?
        .redirect_targets(&rows.iter().map(|r| r.1.clone()).collect::<Vec<_>>())
        .await?;
    workbench::list::replace_titles(&state, rows, &to)
}

#[tauri::command]
pub fn list_last(state: State<AppState>, id: i64) -> Res<()> {
    workbench::storage::clear(&state)?;
    state.db().0.execute("UPDATE page SET sequence=(SELECT max(sequence)+1 FROM page WHERE task_id=(SELECT task_id FROM page WHERE id=?1)) WHERE id=?1", params![id]).map(|_| ()).map_err(f)
}

/// Has the wiki build the pages in the list again, for instance after a change in a template. Changes no text.
#[tauri::command]
pub async fn list_purge(app: AppHandle, state: State<'_, AppState>, id: i64) -> Res<String> {
    let _busy = state.start()?;
    let _work = crate::running::long(crate::running::Kind::Kept);
    let settings = workbench::settings_for_task(&state, id)?;
    let titles: Vec<String> = waiting(&state, id)?.into_iter().map(|r| r.1).collect();
    let wiki = Wiki::new(&settings.api_url, &settings.user)?;
    let mut n = 0;
    for (k, part) in titles.chunks(25).enumerate() {
        // Wikipedia allows about thirty of these a minute.
        let end = std::time::Instant::now() + Duration::from_secs(if k == 0 { 0 } else { 55 });
        while std::time::Instant::now() < end && !state.stop.load(SeqCst) {
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
        if state.stop.load(SeqCst) {
            return Ok(format!("Stopped. {n} pages refreshed."));
        }
        report(&app, "Refreshing pages".into(), n, titles.len());
        wiki.query(&[
            ("action", "purge"),
            ("forcelinkupdate", "1"),
            ("titles", &part.join("|")),
        ])
        .await?;
        n += part.len();
    }
    Ok(format!("{n} pages refreshed."))
}

fn browser() -> Res<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .user_agent(concat!("WikiManitas/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(f)
}
async fn get(url: &str) -> Res<String> {
    let r = browser()?
        .get(url)
        .send()
        .await
        .map_err(|e| format!("The page cannot be fetched: {}", e.without_url()))?;
    if !r.status().is_success() {
        return Err(format!("The page cannot be fetched: HTTP {}", r.status().as_u16()).into());
    }
    let kind = r.headers().get("content-type");
    let kind = kind.and_then(|h| h.to_str().ok()).unwrap_or("").to_string();
    let (mut r, mut b) = (r, vec![]);
    while let Some(c) = r.chunk().await.map_err(|_| "The page cannot be fetched.")? {
        b.extend_from_slice(&c);
        if b.len() > 30_000_000 {
            return Err("This page is too large.".into());
        }
    }
    Ok(crate::source::decode(&b, &kind))
}
/// Check Wikipedia gives a plain list per error number.
pub async fn checkwiki(api: &str, host: &str, number: &str, max: usize) -> Res<Vec<String>> {
    let Ok(n) = number.trim().parse::<u32>() else {
        return Err("Enter the number of the error, for example 16.".into());
    };
    let language = host.split('.').next().unwrap_or("nl").replace('-', "_");
    if !host.ends_with(".wikipedia.org") {
        return Err("Check Wikipedia only has lists for Wikipedia.".into());
    }
    let local = cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some();
    let base = if local {
        api.split("/w/").next().unwrap_or(api).trim_end_matches('/')
    } else {
        "https://checkwiki.toolforge.org"
    };
    let page = get(&format!(
        "{base}/cgi-bin/checkwiki.cgi?project={language}wiki&view=bots&id={n}&offset=0&limit={max}"
    ))
    .await?;
    Ok(from_pre(&page, max))
}
fn from_pre(page: &str, max: usize) -> Vec<String> {
    let list = page
        .split_once("<pre>")
        .map_or("", |x| x.1)
        .split("</pre>")
        .next()
        .unwrap_or("");
    list.lines()
        .map(|l| html_escape::decode_html_entities(l.trim()).into_owned())
        .filter(|l| !l.is_empty())
        .take(max)
        .collect()
}
/// Titles from any web page: the links to this wiki, or what a pattern of your own finds.
pub async fn web(address: &str, pattern: &str, host: &str, max: usize) -> Res<Vec<String>> {
    let u = url::Url::parse(address.trim())
        .ok()
        .filter(|u| ["http", "https"].contains(&u.scheme()))
        .ok_or("Enter an address that starts with https://.")?;
    let own = u.host_str() == Some(host);
    in_page(&get(u.as_str()).await?, pattern, host, own, max)
}
fn in_page(page: &str, pattern: &str, host: &str, own: bool, max: usize) -> Res<Vec<String>> {
    // On the wiki itself links do not name the site.
    let source = if !pattern.trim().is_empty() {
        pattern.trim().to_string()
    } else {
        format!(
            r##"href="(?:https?:)?(?://{}){}/wiki/([^"#?]+)"##,
            regex::escape(host),
            if own { "?" } else { "" }
        )
    };
    let re =
        fancy_regex::Regex::new(&source).map_err(|e| format!("Invalid pattern '{source}': {e}"))?;
    let (mut seen, mut out) = (std::collections::HashSet::new(), vec![]);
    for c in re.captures_iter(page) {
        let c = c.map_err(|_| "This pattern is too heavy for this page.")?;
        let found =
            html_escape::decode_html_entities(c.get(1).or(c.get(0)).map_or("", |m| m.as_str()))
                .into_owned();
        for t in workbench::list::titles_from(&found) {
            // Special pages cannot be edited.
            if !crate::scan::is_special(&t) && seen.insert(t.clone()) {
                out.push(t);
            }
        }
        if out.len() >= max {
            break;
        }
    }
    out.truncate(max);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn titles_in_web_pages() {
        assert_eq!(
            from_pre("<html><pre>\nA &amp; B\nCordón\n</pre>x", 9),
            ["A & B", "Cordón"]
        );
        let p = r##"<a href="/wiki/Caf%C3%A9_X#k">x</a> <a href="https://nl.wikipedia.org/wiki/Gent">g</a> <a href="//nl.wikipedia.org/wiki/Gent">g</a> <a href="/wiki/Speciaal:Alle">s</a> <td>Brugge</td>"##;
        assert_eq!(
            in_page(p, "", "nl.wikipedia.org", true, 9).unwrap(),
            ["Café X", "Gent"]
        );
        assert_eq!(
            in_page(p, "", "nl.wikipedia.org", false, 9).unwrap(),
            ["Gent"]
        );
        assert_eq!(
            in_page(p, "<td>(.*?)</td>", "nl.wikipedia.org", false, 9).unwrap(),
            ["Brugge"]
        );
        assert!(in_page(p, "(", "x", false, 9).is_err());
    }
}
