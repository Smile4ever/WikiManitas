//! Results of queries on Quarry. Wikimedia does not want programs to run queries there by themselves,
//! so the app reads results, and to run one it opens Quarry in a window where the user logs in and clicks.
use crate::db::Settings;
use crate::problemlist::title_from;
use crate::rules::Task;
use crate::wiki::Wiki;
use crate::{state::AppState, Res};
use regex::Regex;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;
#[cfg(desktop)]
use tauri::{webview::PageLoadEvent, Emitter, WebviewUrl, WebviewWindowBuilder};
use tauri::{AppHandle, Manager, State};
use url::Url;

/// A result: the latest of a query, or one particular run, and which of its tables.
#[derive(Debug, Clone, PartialEq)]
pub struct Source {
    pub run: bool,
    pub nr: u64,
    pub table: usize,
}
impl std::fmt::Display for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            f,
            "quarry:{}{}",
            if self.run { "run/" } else { "" },
            self.nr
        )?;
        if self.table > 0 {
            write!(f, "#{}", self.table)
        } else {
            Ok(())
        }
    }
}
impl Source {
    /// From an address on Quarry, or from the short form that is kept with the task.
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        let number = |x: &str| x.trim().parse::<u64>().ok();
        if let Some(r) = s.strip_prefix("quarry:") {
            let (r, table) = r
                .split_once('#')
                .map_or((r, Some(0)), |(a, b)| (a, b.parse().ok()));
            let (run, r) = r
                .trim()
                .strip_prefix("run/")
                .map_or((false, r), |x| (true, x));
            return Some(Self {
                run,
                nr: number(r)?,
                table: table?,
            });
        }
        let path = s.split_once("quarry.")?.1.split_once('/')?.1;
        let p: Vec<&str> = path.split(['?', '#']).next()?.split('/').collect();
        let table = |i: usize| p.get(i).and_then(|x| x.parse().ok()).unwrap_or(0);
        match p[..] {
            // /query/12/result/latest/1/json
            ["query", n, ..] => Some(Self {
                run: false,
                nr: number(n)?,
                table: table(4),
            }),
            // /run/34/output/1/json
            ["run", n, ..] => Some(Self {
                run: true,
                nr: number(n)?,
                table: table(3),
            }),
            // /history/12/<revision>/<run>
            ["history", _, _, n, ..] => Some(Self {
                run: true,
                nr: number(n)?,
                table: 0,
            }),
            _ => None,
        }
    }
    /// A single run has no page of its own on Quarry; its table does.
    pub fn address(&self) -> String {
        format!(
            "{}/{}{}",
            crate::browser::QUARRY,
            self.path(),
            if self.run {
                format!("/output/{}/html", self.table)
            } else {
                String::new()
            }
        )
    }
    fn path(&self) -> String {
        format!("{}/{}", if self.run { "run" } else { "query" }, self.nr)
    }
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: u64,
    /// The column the app takes as the page; empty if none looks like it.
    pub page: String,
}
/// What Quarry tells about a query.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Info {
    pub source: String,
    pub table: usize,
    pub title: String,
    pub description: String,
    pub database: String,
    /// The database is not that of the wiki of the task.
    pub elsewhere: bool,
    /// UTC, such as 2026-12-23T10:00:00Z.
    pub time: String,
    pub days: i64,
    pub tables: Vec<Table>,
}

pub fn home() -> String {
    std::env::var("WIKIMANITAS_QUARRY")
        .ok()
        .filter(|_| cfg!(debug_assertions))
        .unwrap_or(crate::browser::QUARRY.into())
}

/// Runs in Quarry's page. It never clicks the button to run: that is up to the user.
/// The page cannot call the app; it only tells how far it is through its title.
const SCRIPT: &str = r#"((fill) => {
  if (typeof vars !== 'object' || !vars.query_id) return;
  const tell = (what, run) => { document.title = `wikimanitas ${what} ${vars.query_id} ${run ?? 0}`; };
  const button = document.getElementById('run-code');
  if (!vars.can_edit) {
    if (document.querySelector('a[href^="/login"]')) {
      if (!sessionStorage.wikimanitas) { sessionStorage.wikimanitas = 1; location.href = `/login?next=/query/${vars.query_id}`; }
    } else tell('other');
    return;
  }
  if (!button || button.dataset.wikimanitas) return;
  button.dataset.wikimanitas = 1;
  let clicked = false;
  button.addEventListener('click', () => { clicked = true; }, true);
  const status = document.getElementById('query-status');
  if (status) new MutationObserver(() => {
    const s = status.querySelector('strong')?.textContent;
    if (clicked && s && s !== 'queued' && s !== 'running') { clicked = false; tell(s === 'complete' ? 'complete' : 'failed', vars.qrun_id); }
  }).observe(status, { childList: true, subtree: true, characterData: true });
  const show = () => { button.scrollIntoView({ block: 'center' }); button.style.outline = '3px solid #e8a33d'; button.style.outlineOffset = '3px'; tell('ready'); };
  if (!fill || vars.qrun_id) return show();
  let n = 0;
  const put = () => {
    const editor = document.querySelector('.CodeMirror')?.CodeMirror, code = document.getElementById('code'), db = document.getElementById('query-db');
    if (!editor && n++ < 20) return setTimeout(put, 150);
    // Never over something that is already there.
    if (!(editor ? editor.getValue() : code?.value ?? 'x').trim()) { if (editor) editor.setValue(fill[0]); else code.value = fill[0]; if (db) db.value = fill[1]; }
    show();
  };
  put();
})"#;

/// Reads what the page tells: how far it is, and the number of the query.
fn told(title: &str) -> Option<(&'static str, u64)> {
    let mut p = title.strip_prefix("wikimanitas ")?.split(' ');
    let what = ["ready", "other", "complete", "failed"]
        .into_iter()
        .find(|x| Some(*x) == p.clone().next())?;
    Some((what, p.nth(1)?.parse().ok()?))
}

#[derive(Clone, Serialize)]
struct Told {
    what: &'static str,
    source: String,
}

/// Opens Quarry in its own window: a new query with this SQL, or an existing query to run again.
#[tauri::command]
pub async fn quarry_run(
    app: AppHandle,
    state: State<'_, AppState>,
    source: String,
    sql: String,
    database: String,
) -> Res<String> {
    let base = home();
    let fresh = source.is_empty();
    let path = if fresh {
        "query/new".into()
    } else {
        Source::parse(&source)
            .filter(|b| !b.run)
            .ok_or("This is not an address of a query on Quarry.")?
            .path()
    };
    let u = Url::parse(&format!("{base}/{path}")).map_err(|_| "Unknown address")?;
    *state.quarry.lock().unwrap_or_else(|e| e.into_inner()) = fresh.then_some((sql, database));
    const OPEN: &str = "Quarry is open in a separate window. Log in there if it asks you to.";
    if let Some(v) = app.get_webview_window("quarry") {
        v.navigate(u).map_err(|e| e.to_string())?;
        let _ = v.set_focus();
        return Ok(OPEN.into());
    }
    #[cfg(mobile)]
    return Err("This does not work on this computer.".into());
    #[cfg(desktop)]
    {
        let (app2, base2) = (app.clone(), base.clone());
        // Asking the window for its address inside the title event would block it, so remember it while loading.
        let here = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let here2 = here.clone();
        // This window is not in capabilities, so the website cannot run commands of the app.
        WebviewWindowBuilder::new(&app, "quarry", WebviewUrl::External(u))
            .title("Quarry")
            .inner_size(1100.0, 800.0)
            .zoom_hotkeys_enabled(cfg!(windows))
            .on_new_window(crate::browser::from_site(&app))
            .on_navigation(move |u| {
                if crate::iabot::mag(u, &base) {
                    return true;
                }
                if matches!(u.scheme(), "http" | "https") {
                    use tauri_plugin_opener::OpenerExt;
                    let _ = app2.opener().open_url(u.as_str(), None::<&str>);
                }
                false
            })
            .on_page_load(move |v, p| {
                // The address in the title bar shows where you log in.
                let _ = v.set_title(&format!("Quarry: {}", p.url().host_str().unwrap_or("")));
                let own = Url::parse(&base2).is_ok_and(|b| b.origin() == p.url().origin());
                here.store(own, std::sync::atomic::Ordering::SeqCst);
                if matches!(p.event(), PageLoadEvent::Finished) && own {
                    let fill = v
                        .state::<AppState>()
                        .quarry
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .clone();
                    let _ = v.eval(format!("{SCRIPT}({})", serde_json::json!(fill)));
                }
            })
            .on_document_title_changed(move |v, title| {
                let Some((what, nr)) =
                    told(&title).filter(|_| here2.load(std::sync::atomic::Ordering::SeqCst))
                else {
                    return;
                };
                if what == "ready" {
                    v.state::<AppState>()
                        .quarry
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .take();
                }
                let _ = v.app_handle().emit(
                    "quarry",
                    Told {
                        what,
                        source: Source {
                            run: false,
                            nr,
                            table: 0,
                        }
                        .to_string(),
                    },
                );
                if what == "complete" {
                    if let Some(m) = crate::main_window(v.app_handle()) {
                        let _ = m.set_focus();
                    }
                }
            })
            .build()
            .map_err(|e| format!("Quarry's window could not open: {e}"))?;
        Ok(OPEN.into())
    }
}

const PAGE: [&str; 6] = ["page_title", "titel", "title", "pagina", "page", "artikel"];
const SPACE: [&str; 4] = ["page_namespace", "naamruimte", "namespace", "ns"];
fn column(headings: &[String], names: &[&str]) -> Option<usize> {
    names
        .iter()
        .find_map(|n| headings.iter().position(|k| k.eq_ignore_ascii_case(n)))
}

/// Reads the metadata. An error means there is no complete result to work with.
fn info(b: &Source, v: &Value, site: &str) -> Res<Info> {
    let (run, rev) = if b.run {
        (&v["run"], &v["rev"])
    } else {
        (&v["latest_run"], &v["latest_rev"])
    };
    match run["status"].as_str() {
        Some("complete") => {}
        Some("queued" | "running") => {
            return Err("The query is still running on Quarry. Try again later.".into())
        }
        Some("failed") => {
            return Err(format!(
                "The query failed on Quarry: {}",
                run["extra"]["error"].as_str().unwrap_or("unknown error")
            )
            .into())
        }
        Some(_) => {
            return Err("The last run was stopped on Quarry. Run the query there again.".into())
        }
        None => return Err("Quarry has no result for this query. Run it there first.".into()),
    }
    let text = |x: &Value| x.as_str().unwrap_or("").trim().to_string();
    let time = jiff::civil::DateTime::strptime(
        "%Y-%m-%dT%H:%M:%S%.f",
        run["timestamp"].as_str().unwrap_or(""),
    )
    .and_then(|t| t.to_zoned_datetime(jiff::tz::TimeZone::UTC))
    .ok();
    let tables = run["extra"]["resultsets"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| {
            let columns: Vec<String> = t["headers"]
                .as_array()
                .into_iter()
                .flatten()
                .map(&text)
                .collect();
            Table {
                page: column(&columns, &PAGE).map_or(String::new(), |i| columns[i].clone()),
                rows: t["rowcount"].as_u64().unwrap_or(0),
                columns,
            }
        })
        .collect();
    let database = text(&rev["query_database"])
        .trim_end_matches("_p")
        .to_string();
    Ok(Info {
        source: b.to_string(),
        table: b.table,
        title: text(&v["query"]["title"]),
        description: text(&v["query"]["description"]),
        elsewhere: !database.is_empty() && database != site,
        database,
        time: time.as_ref().map_or(String::new(), |t| {
            t.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
        }),
        days: time.map_or(0, |t| {
            (jiff::Timestamp::now()
                .duration_since(t.timestamp())
                .as_hours()
                / 24)
                .max(0)
        }),
        tables,
    })
}

/// One page from a result, with what the other columns say about it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Row {
    pub title: String,
    pub note: String,
    pub values: BTreeMap<String, String>,
}

fn cell(x: &Value) -> String {
    x.as_str().map_or_else(
        || {
            if x.is_null() {
                String::new()
            } else {
                x.to_string()
            }
        },
        String::from,
    )
}
/// The cells of a row by column. Titles are stored with underscores; other values stay as they are.
fn values(headings: &[String], title: usize, r: &Value) -> BTreeMap<String, String> {
    headings
        .iter()
        .enumerate()
        .filter(|(_, k)| !k.is_empty())
        .map(|(i, k)| {
            let w = cell(&r[i]);
            (
                k.clone(),
                if i == title || k.contains("title") || k.contains("link") {
                    w.replace('_', " ")
                } else {
                    w
                }
                .trim()
                .to_string(),
            )
        })
        .collect()
}
/// Rows about the same page are taken together. Also returns how many rows had no usable page.
pub fn rows(v: &Value, page: &str, english: bool, host: &str) -> Res<(Vec<Row>, usize)> {
    const SHOWN: usize = 10;
    let headings: Vec<String> = v["headers"]
        .as_array()
        .ok_or("Quarry did not return a table.")?
        .iter()
        .map(|h| h.as_str().unwrap_or("").to_lowercase())
        .collect();
    let wrong = || {
        format!(
            "This result has no column {}. The columns are: {}.",
            if page.is_empty() { "page_title" } else { page },
            headings.join(", ")
        )
    };
    let title = if page.is_empty() {
        column(&headings, &PAGE)
    } else {
        column(&headings, &[page])
    }
    .ok_or_else(wrong)?;
    let space = column(&headings, &SPACE);
    let (mut out, mut lost): (Vec<(Row, usize)>, usize) = (vec![], 0);
    let mut spot: HashMap<String, usize> = HashMap::new();
    for r in v["rows"].as_array().into_iter().flatten() {
        let ns = space.map_or(Some(0), |i| {
            r[i].as_i64().or_else(|| r[i].as_str()?.trim().parse().ok())
        });
        let t = crate::problemlist::title_on(host, &cell(&r[title]));
        let Some(t) = ns
            .and_then(|n| crate::problemlist::in_namespace(&t, n, english))
            .filter(|_| !t.is_empty())
        else {
            lost += 1;
            continue;
        };
        let values = values(&headings, title, r);
        let note = headings
            .iter()
            .enumerate()
            .filter(|(i, k)| {
                *i != title
                    && Some(*i) != space
                    && *k != "page_id"
                    && values.get(*k).is_some_and(|w| !w.is_empty())
            })
            .map(|(_, k)| format!("{k}: {}", values[k].replace('_', " ")))
            .collect::<Vec<_>>()
            .join(", ");
        match spot.get(&t) {
            Some(&k) => {
                out[k].1 += 1;
                if !note.is_empty() && out[k].1 <= SHOWN {
                    let n = &mut out[k].0.note;
                    *n = if n.is_empty() {
                        note
                    } else {
                        format!("{n}; {note}")
                    };
                }
            }
            None => {
                spot.insert(t.clone(), out.len());
                out.push((
                    Row {
                        title: t,
                        note,
                        values,
                    },
                    1,
                ));
            }
        }
    }
    Ok((
        out.into_iter()
            .map(|(mut r, n)| {
                if n > SHOWN {
                    r.note.push_str(&format!("; … ({n}×)"));
                }
                r
            })
            .collect(),
        lost,
    ))
}

impl Source {
    pub async fn info(&self, wiki: &Wiki, settings: &Settings) -> Res<Info> {
        info(
            self,
            &wiki.quarry(&format!("{}/meta", self.path())).await?,
            &settings.site(),
        )
    }
    /// The pages, how many rows had none, and how many days old the result is.
    /// Checks first that the run is complete: Quarry also hands out half a table.
    pub async fn fetch(
        &self,
        wiki: &Wiki,
        settings: &Settings,
        page: &str,
    ) -> Res<(Vec<Row>, usize, i64)> {
        let about = self.info(wiki, settings).await?;
        if about
            .tables
            .get(self.table)
            .is_some_and(|t| t.rows > 200_000)
        {
            return Err("This result has more than 200000 rows. Add a LIMIT to the query.".into());
        }
        let v = wiki
            .quarry(&format!(
                "{}/{}/json",
                self.path(),
                if self.run {
                    format!("output/{}", self.table)
                } else {
                    format!("result/latest/{}", self.table)
                }
            ))
            .await?;
        let (found, lost) = rows(&v, page, settings.other.is_some(), &settings.real_host())?;
        Ok((found, lost, about.days))
    }
}

static SPOT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"%%(quarry|csv):([^%\n]+)%%").unwrap());
pub fn used(t: &Task) -> bool {
    serde_json::to_string(t).is_ok_and(|j| SPOT.is_match(&j))
}
/// Task with the values of this page. `row` is what `Row::values` was stored as.
pub fn task_along(t: &Task, row: &str) -> Task {
    let values: BTreeMap<String, String> = serde_json::from_str(row).unwrap_or_default();
    let get = |c: &regex::Captures| values.get(&c[2].trim().to_lowercase()).cloned();
    let mut t = t.clone();
    // A whole new page can be in the fixed text. An empty cell of your own table is then just empty, if another one is not.
    for v in [&mut t.prepend, &mut t.append] {
        let own = |c: &regex::Captures| &c[1] == "csv";
        if SPOT
            .captures_iter(v)
            .any(|c| own(&c) && get(&c).is_some_and(|w| !w.is_empty()))
        {
            *v = SPOT
                .replace_all(v, |c: &regex::Captures| {
                    if own(c) && get(c).is_some_and(|w| w.is_empty()) {
                        String::new()
                    } else {
                        c[0].to_string()
                    }
                })
                .into_owned();
        }
    }
    crate::rules::fill_in(&t, &SPOT, &|c| get(c))
}

#[tauri::command]
pub async fn quarry_look(state: State<'_, AppState>, wiki: String, source: String) -> Res<Info> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let b = Source::parse(&source).ok_or("This is not an address of a query on Quarry.")?;
    b.info(&Wiki::new(&settings.api_url, &settings.user)?, &settings)
        .await
}

/// A ready-made query to run on Quarry. All of them stay within one category, so that they finish in time.
#[tauri::command]
pub fn quarry_sql(
    state: State<AppState>,
    wiki: String,
    kind: String,
    category: String,
    value: String,
) -> Res<(String, String)> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let mut names: Vec<String> = vec!["categorie".into(), "category".into()];
    names.extend(settings.other.iter().flat_map(|a| a.cat.clone()));
    let year = i32::from(crate::days::utc().year());
    Ok((
        format!("{}_p", settings.site()),
        sql(&kind, bare(&category, &names), &value, year)?,
    ))
}
/// The name of a category without its namespace, of which `names` are the names.
pub(crate) fn bare<'a>(s: &'a str, names: &[String]) -> &'a str {
    let s = s.trim();
    s.split_once(':')
        .filter(|x| {
            names
                .iter()
                .any(|n| n.to_lowercase() == x.0.trim().to_lowercase())
        })
        .map_or(s, |x| x.1.trim())
}
fn sql(kind: &str, category: &str, value: &str, year: i32) -> Res<String> {
    let db = |t: &str| {
        title_from(t)
            .replace(' ', "_")
            .replace('\\', "\\\\")
            .replace('\'', "''")
    };
    if category.trim().is_empty() {
        return Err("Enter a category first.".into());
    }
    let number = || {
        value
            .trim()
            .parse::<i32>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or("Enter a number above zero.")
    };
    let without = |names: &str| {
        format!("\n  AND NOT EXISTS (SELECT 1 FROM page_props WHERE pp_page = p.page_id AND pp_propname IN ({names}))")
    };
    let links = "\nJOIN pagelinks ON pl_from = p.page_id\nJOIN linktarget AS t ON t.lt_id = pl_target_id AND t.lt_namespace = 0";
    let (columns, join, and, order) = match kind {
        "no_image" => (String::new(), String::new(), without("'page_image_free', 'page_image'"), "p.page_len DESC"),
        "no_item" => (String::new(), String::new(), without("'wikibase_item'"), "p.page_title"),
        "short" => (String::new(), String::new(), format!("\n  AND p.page_len < {}", number()?), "p.page_len"),
        "old" => (", rev_timestamp AS last_edit".into(), "\nJOIN revision ON rev_id = p.page_latest".into(), format!("\n  AND rev_timestamp < '{}'", year - number()?.min(100)), "rev_timestamp"),
        "template" if value.trim().is_empty() => return Err("Enter the name of a template first.".into()),
        "template" => (String::new(), String::new(), format!("\n  AND EXISTS (SELECT 1 FROM templatelinks JOIN linktarget AS s ON s.lt_id = tl_target_id\n    WHERE tl_from = p.page_id AND s.lt_namespace = 10 AND s.lt_title = '{}')", db(bare(value, &["sjabloon".into(), "template".into()]))), "p.page_title"),
        "red" => (", t.lt_title AS red_link".into(), format!("{links}\nLEFT JOIN page AS d ON d.page_namespace = 0 AND d.page_title = t.lt_title"), "\n  AND d.page_id IS NULL".into(), "p.page_title"),
        "disambig" => (", t.lt_title AS link_to".into(), format!("{links}\nJOIN page AS d ON d.page_namespace = 0 AND d.page_title = t.lt_title\nJOIN page_props ON pp_page = d.page_id AND pp_propname = 'disambiguation'"), String::new(), "p.page_title"),
        _ => return Err("Unknown query".into()),
    };
    Ok(format!("SELECT p.page_namespace, p.page_title, p.page_len AS bytes{columns}\nFROM categorylinks\nJOIN linktarget AS c ON c.lt_id = cl_target_id AND c.lt_namespace = 14\nJOIN page AS p ON p.page_id = cl_from{join}\nWHERE c.lt_title = '{}'\n  AND p.page_namespace = 0 AND p.page_is_redirect = 0{and}\nORDER BY {order}\nLIMIT 5000;", db(category)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn b(run: bool, nr: u64, table: usize) -> Option<Source> {
        Some(Source { run, nr, table })
    }

    #[test]
    fn values_from_a_table_of_your_own() {
        let t = Task {
            prepend: "{{Infobox|a=%%csv:a%%|b=%%csv:B%%}}".into(),
            category_removed: vec!["%%csv:a%%".into(), "%%csv:b%%".into()],
            files: vec!["x.jpg > %%csv:a%%".into()],
            ..Default::default()
        };
        let go = |row: &str| task_along(&t, row);
        let u = go(r#"{"a":"1","b":""}"#);
        // One empty cell does not take a whole new page away; a column that does not exist does.
        assert_eq!(u.prepend, "{{Infobox|a=1|b=}}");
        assert_eq!(
            (u.category_removed, u.files),
            (vec!["1".to_string()], vec!["x.jpg > 1".to_string()])
        );
        assert_eq!(go(r#"{"a":"1"}"#).prepend, "");
        assert_eq!(go(r#"{"a":"","b":""}"#).prepend, "");
    }
    #[test]
    fn addresses() {
        for (s, r) in [
            ("https://quarry.wmcloud.org/query/1234?x", b(false, 1234, 0)),
            (
                "https://quarry.wmcloud.org/query/12/result/latest/1/json",
                b(false, 12, 1),
            ),
            (
                "https://quarry.wmcloud.org/run/34/output/2/csv",
                b(true, 34, 2),
            ),
            ("https://quarry.wmcloud.org/history/12/5/99", b(true, 99, 0)),
            ("quarry:7", b(false, 7, 0)),
            ("quarry:7#1", b(false, 7, 1)),
            ("quarry:run/8#2", b(true, 8, 2)),
            ("Wikipedia:Quarry", None),
            ("https://quarry.wmcloud.org/", None),
            ("https://quarry.wmcloud.org/query/new", None),
            ("quarry:x", None),
        ] {
            assert_eq!(Source::parse(s), r, "{s}");
            if let Some(r) = r {
                assert_eq!(Source::parse(&r.to_string()), Some(r));
            }
        }
    }
    #[test]
    fn page_tells() {
        assert_eq!(
            (
                told("wikimanitas complete 12 34"),
                told("wikimanitas ready 12 0")
            ),
            (Some(("complete", 12)), Some(("ready", 12)))
        );
        for t in [
            "Trams - Quarry",
            "wikimanitas complete",
            "wikimanitas evil 12 3",
            "wikimanitas complete x 3",
        ] {
            assert_eq!(told(t), None, "{t}");
        }
    }
    #[test]
    fn metadata() {
        let v = |status: &str| {
            json!({"latest_run": {"status": status, "timestamp": "2020-01-02T03:04:05", "extra": {"error": "bad SQL", "resultsets": [{"headers": ["page_title", "n"], "rowcount": 3}, {"headers": ["x"], "rowcount": 1}]}},
            "latest_rev": {"query_database": "nlwiki_p"}, "query": {"title": "Trams", "description": null}})
        };
        let i = info(&b(false, 7, 0).unwrap(), &v("complete"), "nlwiki").unwrap();
        assert_eq!(
            (
                i.title.as_str(),
                i.database.as_str(),
                i.elsewhere,
                i.time.as_str(),
                i.tables.len(),
                i.tables[0].page.as_str(),
                i.tables[1].page.as_str()
            ),
            (
                "Trams",
                "nlwiki",
                false,
                "2020-01-02T03:04:05Z",
                2,
                "page_title",
                ""
            )
        );
        assert!(
            i.days > 2000
                && info(&b(false, 7, 0).unwrap(), &v("complete"), "dewiki")
                    .unwrap()
                    .elsewhere
        );
        assert!(info(&b(false, 7, 0).unwrap(), &v("running"), "nlwiki")
            .unwrap_err()
            .contains("still running"));
        assert!(info(&b(false, 7, 0).unwrap(), &v("failed"), "nlwiki")
            .unwrap_err()
            .contains("bad SQL"));
        assert!(info(&b(false, 7, 0).unwrap(), &json!({}), "nlwiki").is_err());
    }
    #[test]
    fn reads_rows() {
        let v = json!({"headers": ["page_namespace", "page_title", "aantal", "wat"], "rows": [[0, "Rode_tram", 3, null], ["14", "Trams", 1, "leeg_x"], [0, "Rode_tram", 4, "a"], [9999, "Weg", 1, ""]]});
        let (r, lost) = rows(&v, "", false, "").unwrap();
        assert_eq!(
            r.iter()
                .map(|x| (x.title.as_str(), x.note.as_str()))
                .collect::<Vec<_>>(),
            [
                ("Rode tram", "aantal: 3; aantal: 4, wat: a"),
                ("Categorie:Trams", "aantal: 1, wat: leeg x")
            ]
        );
        assert_eq!(
            (
                lost,
                r[1].values["wat"].as_str(),
                rows(&v, "", true, "").unwrap().0[1].title.as_str()
            ),
            (1, "leeg_x", "Category:Trams")
        );
        let e = rows(
            &json!({"headers": ["naam"], "rows": [["Gent"]]}),
            "",
            false,
            "",
        )
        .unwrap_err();
        assert!(e.contains("page_title") && e.contains("naam"), "{e}");
        assert_eq!(
            rows(
                &json!({"headers": ["naam"], "rows": [["Gent"]]}),
                "naam",
                false,
                ""
            )
            .unwrap()
            .0[0]
                .title,
            "Gent"
        );
    }
    #[test]
    fn values_in_edits() {
        let r = |find: &str, door: &str, regex: bool| crate::rules::Rule {
            find: find.into(),
            door: door.into(),
            regex,
            ..Default::default()
        };
        let mut nested = r("a", "b", false);
        nested.sub = vec![
            r("x", "%%quarry:nothing%%", false),
            r("x", "%%quarry:N%%", false),
        ];
        let t = Task {
            rules: vec![
                r("[[%%quarry:old%%]]", "%%quarry:n%%", false),
                r("%%quarry:old%%", "%%quarry:price%%", true),
                r("a", "%%quarry:empty%%", false),
                nested,
            ],
            category_added: vec!["Jaar %%quarry:n%%".into(), "%%quarry:nothing%%".into()],
            append: "%%quarry:nothing%%".into(),
            ..Default::default()
        };
        assert!(used(&t) && !used(&Task::default()));
        let u = task_along(&t, r#"{"old":"A (b)","n":"3","price":"$1","empty":""}"#);
        assert_eq!(
            u.rules
                .iter()
                .map(|r| (r.find.as_str(), r.door.as_str()))
                .collect::<Vec<_>>(),
            [("[[A (b)]]", "3"), (r"A \(b\)", "$$1"), ("a", "b")]
        );
        assert_eq!(
            (u.rules[2].sub.len(), u.category_added, u.append.as_str()),
            (1, vec!["Jaar 3".to_string()], "")
        );
        assert!(task_along(&t, "").category_added.is_empty());
    }
    /// Runs every query on a small copy of the MediaWiki tables.
    #[test]
    fn queries_work() {
        let c = rusqlite::Connection::open_in_memory().unwrap();
        c.execute_batch("CREATE TABLE page(page_id,page_namespace,page_title,page_is_redirect,page_len,page_latest); CREATE TABLE categorylinks(cl_from,cl_target_id); CREATE TABLE linktarget(lt_id,lt_namespace,lt_title);
            CREATE TABLE page_props(pp_page,pp_propname,pp_value); CREATE TABLE revision(rev_id,rev_timestamp); CREATE TABLE pagelinks(pl_from,pl_target_id); CREATE TABLE templatelinks(tl_from,tl_target_id);
            INSERT INTO page VALUES(1,0,'Oud',0,100,11),(2,0,'Nieuw',0,9000,12),(3,0,'Gent',0,50,13),(4,0,'Weg',1,1,14);
            INSERT INTO linktarget VALUES(1,14,'''s-Gravenhage_stad'),(2,0,'Gent'),(3,0,'Bestaat_niet'),(4,10,'Bron?');
            INSERT INTO categorylinks VALUES(1,1),(2,1),(4,1); INSERT INTO page_props VALUES(2,'page_image_free','x'),(2,'wikibase_item','Q1'),(3,'disambiguation','');
            INSERT INTO revision VALUES(11,'20100101000000'),(12,'20260101000000'),(14,'20000101000000'); INSERT INTO pagelinks VALUES(1,2),(1,3),(2,2); INSERT INTO templatelinks VALUES(2,4);").unwrap();
        for (kind, value, expected) in [
            ("no_image", "", "Oud"),
            ("no_item", "", "Oud"),
            ("short", "500", "Oud"),
            ("old", "5", "Oud"),
            ("template", "Sjabloon:Bron?", "Nieuw"),
            ("red", "", "Oud"),
            ("disambig", "", "Nieuw,Oud"),
        ] {
            let q = sql(kind, "'s-Gravenhage stad", value, 2026).unwrap();
            let r: Vec<String> = c
                .prepare(&q)
                .unwrap_or_else(|e| panic!("{kind}: {e}\n{q}"))
                .query_map([], |r| r.get(1))
                .unwrap()
                .map(|x| x.unwrap())
                .collect();
            assert_eq!(r.join(","), expected, "{kind}");
        }
        assert!(
            sql("short", "X", "0", 2026).is_err()
                && sql("no_item", " ", "", 2026).is_err()
                && sql("template", "X", "", 2026).is_err()
        );
        assert_eq!(
            (
                bare("Categorie: Trams", &["categorie".into()]),
                bare("Star Wars: X", &["categorie".into()])
            ),
            ("Trams", "Star Wars: X")
        );
    }
}
