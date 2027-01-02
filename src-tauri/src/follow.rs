//! Following pages: the changes on your watchlist, your notifications, and marking edits as patrolled.
use crate::error::{Error, Kind};
use crate::{db::Settings, preferences::account, state::AppState, vandal::Edit, wiki::Wiki, Res};
use futures_util::stream::{self, StreamExt};
use serde::Serialize;
use serde_json::Value;
use std::{future::Future, sync::Arc, time::Duration};
use tauri::State;

/// The last change of a page you follow.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Watched {
    pub title: String,
    pub space: i64,
    /// 0 for something that is not an edit, such as a protection.
    pub rev: i64,
    /// What happened if it is not an edit: "move", "delete", "protect" and so on.
    pub log: String,
    pub user: String,
    pub time: String,
    pub summary: String,
    pub diff: i64,
    pub minor: bool,
    pub bot: bool,
    /// Time of the first change that you did not see yet; empty if you saw everything.
    pub since: String,
    pub unpatrolled: bool,
}
pub fn watched(v: &Value) -> Vec<Watched> {
    let rows = v["query"]["watchlist"].as_array().into_iter().flatten();
    rows.filter_map(|r| {
        let t = |k: &str| r[k].as_str().unwrap_or("").to_string();
        let log = r["type"] == "log";
        Some(Watched {
            title: r["title"].as_str()?.into(),
            space: r["ns"].as_i64().unwrap_or(0),
            rev: if log {
                0
            } else {
                r["revid"].as_i64().unwrap_or(0)
            },
            log: if log { t("logtype") } else { String::new() },
            user: t("user"),
            time: t("timestamp"),
            summary: t("comment"),
            diff: r["newlen"].as_i64().unwrap_or(0) - r["oldlen"].as_i64().unwrap_or(0),
            minor: r["minor"] == true,
            bot: r["bot"] == true,
            since: t("notificationtimestamp"),
            unpatrolled: r["unpatrolled"] == true,
        })
    })
    .collect()
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Link {
    pub label: String,
    pub url: String,
}
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Notice {
    pub id: String,
    pub text: String,
    pub body: String,
    pub user: String,
    pub time: String,
    /// The page it is about, and the edit; empty and 0 without one.
    pub title: String,
    pub rev: i64,
    pub read: bool,
    pub links: Vec<Link>,
}
/// Text without markup: the wiki sends the sentences as HTML.
pub(crate) fn plain(html: &str) -> String {
    lazy!(TAG, r"<[^>]*>");
    html_escape::decode_html_entities(&TAG.replace_all(html, ""))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
pub fn notices(v: &Value) -> Vec<Notice> {
    let list = &v["query"]["notifications"]["list"];
    let rows: Vec<&Value> = match list {
        Value::Object(o) => o.values().collect(),
        x => x.as_array().into_iter().flatten().collect(),
    };
    let mut out: Vec<Notice> = rows
        .into_iter()
        .filter_map(|r| {
            let id = match &r["id"] {
                Value::Number(n) => n.to_string(),
                x => x.as_str()?.to_string(),
            };
            let model = &r["*"];
            let primary = std::iter::once(&model["links"]["primary"]);
            let more = model["links"]["secondary"].as_array().into_iter().flatten();
            let links = primary
                .chain(more)
                .filter_map(|l| {
                    Some(Link {
                        url: l["url"]
                            .as_str()
                            .filter(|u| u.starts_with("https://") || u.starts_with("http://"))?
                            .into(),
                        label: plain(l["label"].as_str().unwrap_or("")),
                    })
                })
                .filter(|l| !l.label.is_empty())
                .collect();
            Some(Notice {
                id,
                text: plain(model["header"].as_str().unwrap_or("")),
                body: plain(model["body"].as_str().unwrap_or("")),
                user: r["agent"]["name"].as_str().unwrap_or("").into(),
                time: r["timestamp"]["utciso8601"].as_str().unwrap_or("").into(),
                title: r["title"]["full"].as_str().unwrap_or("").into(),
                rev: r["revid"].as_i64().unwrap_or(0),
                read: r["read"].as_str().is_some_and(|x| !x.is_empty()),
                links,
            })
        })
        .filter(|n| !n.text.is_empty())
        .collect();
    out.sort_by(|a, b| b.time.cmp(&a.time));
    out
}

/// Asks something for your main account, and logs in again once if the session has expired.
pub async fn logged_in<T, F, Fut>(state: &AppState, settings: &Settings, ask: F) -> Res<T>
where
    F: Fn(Arc<Wiki>) -> Fut,
    Fut: Future<Output = Res<T>>,
{
    match ask(state.logged_in(settings).await?).await {
        Err(e) if e.is(Kind::SessionExpired) => {
            state.session.lock().await.clear();
            ask(state.logged_in(settings).await?).await
        }
        r => r,
    }
}
fn main_account(state: &AppState, wiki: &str) -> Res<Settings> {
    Ok(state.db().settings()?.for_wiki(wiki)?.as_main_account())
}

#[tauri::command]
pub async fn watch_changes(
    state: State<'_, AppState>,
    wiki: String,
    from: String,
) -> Res<Vec<Watched>> {
    changes_on(&state, &wiki, &from).await
}
async fn changes_on(state: &AppState, wiki: &str, from: &str) -> Res<Vec<Watched>> {
    let settings = main_account(state, wiki)?;
    let mut rows = logged_in(state, &settings, |w| async move {
        let patrol = w.may("patrol").await?;
        w.watchlist(from, patrol).await
    })
    .await?;
    let own = [
        account(&settings),
        account(&state.db().settings()?.for_wiki(wiki)?),
    ];
    // Your own edits are no news.
    rows.retain(|r| !own.contains(&r.user));
    Ok(rows)
}

/// A change in the list of all wikis together.
#[derive(Serialize)]
pub struct Placed {
    /// As a tab names it: empty for the default wiki.
    wiki: String,
    #[serde(flatten)]
    row: Watched,
}
#[derive(Serialize)]
pub struct Missing {
    /// The name of its server.
    wiki: String,
    why: String,
}
#[derive(Serialize)]
pub struct Everywhere {
    rows: Vec<Placed>,
    missing: Vec<Missing>,
}
/// So many wikis are asked at the same time.
const TOGETHER: usize = 4;
/// The watchlists of all your wikis as one list, newest first. A wiki that does not work is named, and does not hold up the rest.
#[tauri::command]
pub async fn watch_everywhere(state: State<'_, AppState>, from: String) -> Res<Everywhere> {
    let settings = state.db().settings()?;
    let home = settings.host();
    let others = settings.wikis.iter().map(|w| w.host.clone());
    let mut wikis = vec![String::new()];
    wikis.extend(others.filter(|h| *h != home));
    // Logging in goes one at a time. Waiting for that turn does not count as a wiki that is slow.
    let turn = tokio::sync::Mutex::new(());
    let (state, from, turn) = (&*state, from.as_str(), &turn);
    let asked = wikis
        .into_iter()
        .map(|wiki| async move {
            let r = patiently(state, &wiki, from, turn).await;
            (wiki, r)
        })
        .collect::<Vec<_>>();
    let found = stream::iter(asked).buffered(TOGETHER).collect().await;
    together(found, &home)
}
async fn patiently(
    state: &AppState,
    wiki: &str,
    from: &str,
    turn: &tokio::sync::Mutex<()>,
) -> Res<Vec<Watched>> {
    let slow = |_| "This wiki does not answer.".to_string();
    let settings = main_account(state, wiki)?;
    {
        let _turn = turn.lock().await;
        let login = state.logged_in(&settings);
        tokio::time::timeout(Duration::from_secs(20), login)
            .await
            .map_err(slow)??;
    }
    let rows = changes_on(state, wiki, from);
    tokio::time::timeout(Duration::from_secs(40), rows)
        .await
        .map_err(slow)?
}
/// An error only if not a single wiki worked.
fn together(found: Vec<(String, Res<Vec<Watched>>)>, home: &str) -> Res<Everywhere> {
    let all = found.len();
    let (mut rows, mut missing) = (vec![], vec![]);
    for (wiki, r) in found {
        match r {
            Ok(r) => rows.extend(r.into_iter().map(|row| Placed {
                wiki: wiki.clone(),
                row,
            })),
            Err(why) => missing.push(Missing {
                wiki: if wiki.is_empty() { home.into() } else { wiki },
                why: why.to_string(),
            }),
        }
    }
    if missing.len() == all {
        return Err(missing.swap_remove(0).why.into());
    }
    rows.sort_by(|a, b| b.row.time.cmp(&a.row.time));
    Ok(Everywhere { rows, missing })
}

/// What changed on a page, as one difference with the edits it is made of.
#[derive(Serialize)]
pub struct Changed {
    pub old: String,
    pub updated: String,
    pub edits: Vec<Edit>,
    /// The revision before these edits; 0 if the page did not exist yet.
    base: i64,
    /// There are more edits than the app looks back.
    pub more: bool,
}
/// How many of these edits, newest first, are new since that time, with the revision before them, and whether there may be more.
/// Without a time only the newest edit is new.
fn new_since(edits: &[(i64, String)], since: &str, most: usize) -> (usize, i64, bool) {
    let n = if since.is_empty() {
        (edits.len() > 1).then_some(1)
    } else {
        edits.iter().position(|e| *e.1 < *since).map(|n| n.max(1))
    };
    match n.filter(|n| *n < edits.len()) {
        Some(n) => (n, edits[n].0, false),
        None if edits.len() >= most => (edits.len() - 1, edits[edits.len() - 1].0, true),
        None => (edits.len(), 0, false),
    }
}
#[tauri::command]
pub async fn watch_diff(
    state: State<'_, AppState>,
    wiki: String,
    title: String,
    rev: i64,
    since: String,
) -> Res<Changed> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let w = Wiki::new(&settings.api_url, &settings.user)?;
    changed(&w, &title, rev, &since).await
}
pub async fn changed(w: &Wiki, title: &str, rev: i64, since: &str) -> Res<Changed> {
    let mut edits = w.edits_from(title, rev).await?;
    if edits.first().map(|e| e.rev) != Some(rev) {
        return Err(format!("{title}: this edit is no longer in the history.").into());
    }
    let times: Vec<_> = edits.iter().map(|e| (e.rev, e.time.clone())).collect();
    let (n, base, more) = new_since(&times, since, 50);
    edits.truncate(n);
    let old = async {
        if base == 0 {
            Ok(String::new())
        } else {
            w.revisiontext(base).await
        }
    };
    let (old, updated) = tokio::try_join!(old, w.revisiontext(rev))?;
    Ok(Changed {
        old,
        updated,
        edits,
        base,
        more,
    })
}

const NOTHING_CHANGED: &str = "Test mode is on: nothing changes on the wiki.";

/// Marks a page as seen up to this edit, or the whole watchlist without a title.
#[tauri::command]
pub async fn watch_seen(
    state: State<'_, AppState>,
    wiki: String,
    title: Option<String>,
    rev: i64,
) -> Res<String> {
    let settings = main_account(&state, &wiki)?;
    if settings.testmode {
        return Ok(NOTHING_CHANGED.into());
    }
    let page = title.as_deref().map(|t| (t, rev));
    logged_in(
        &state,
        &settings,
        |w| async move { w.seen_page(page).await },
    )
    .await?;
    Ok(match title {
        Some(_) => String::new(),
        None => "Everything on your watchlist is marked as seen.".into(),
    })
}

#[tauri::command]
pub async fn watch_titles(state: State<'_, AppState>, wiki: String) -> Res<Vec<String>> {
    let settings = main_account(&state, &wiki)?;
    logged_in(
        &state,
        &settings,
        |w| async move { w.watched_titles().await },
    )
    .await
}

#[tauri::command]
pub async fn watch_remove(
    state: State<'_, AppState>,
    wiki: String,
    titles: Vec<String>,
) -> Res<String> {
    let settings = main_account(&state, &wiki)?;
    if settings.testmode {
        return Ok(NOTHING_CHANGED.into());
    }
    for part in titles.chunks(50) {
        let part = &part.join("|");
        logged_in(&state, &settings, |w| async move {
            w.watch_page(part, false).await
        })
        .await?;
    }
    Ok(format!(
        "{} pages removed from your watchlist.",
        titles.len()
    ))
}

/// Is this page on your watchlist? Without an account it is not.
#[tauri::command]
pub async fn watch_state(state: State<'_, AppState>, wiki: String, title: String) -> Res<bool> {
    let settings = main_account(&state, &wiki)?;
    if settings.user.trim().is_empty() {
        return Ok(false);
    }
    let title = &title;
    logged_in(
        &state,
        &settings,
        |w| async move { w.is_watched(title).await },
    )
    .await
}

/// The edits to mark as patrolled: from `rev` back to `after`, and with a user only as long as they are by that user.
fn to_patrol(
    edits: &[(i64, String, bool)],
    rev: i64,
    after: i64,
    user: &str,
    own: &str,
) -> Vec<i64> {
    edits
        .iter()
        .skip_while(|e| e.0 > rev)
        .take_while(|e| e.0 > after && (user.is_empty() || e.1 == user))
        // You cannot patrol your own edits.
        .filter(|e| e.2 && e.1 != own)
        .map(|e| e.0)
        .collect()
}
#[tauri::command]
pub async fn patrol(
    state: State<'_, AppState>,
    wiki: String,
    title: String,
    rev: i64,
    after: i64,
    user: String,
) -> Res<String> {
    let settings = main_account(&state, &wiki)?;
    if settings.testmode {
        return Ok(NOTHING_CHANGED.into());
    }
    let own = &account(&settings);
    let (t, user) = (&title, &user);
    let _slot = state.saving.lock().await;
    logged_in(&state, &settings, |w| async move {
        for r in to_patrol(&w.waiting_edits(t).await?, rev, after, user, own) {
            w.patrol(r).await?;
        }
        Ok(())
    })
    .await?;
    Ok(format!("{title}: marked as patrolled."))
}

#[tauri::command]
pub async fn notices_list(state: State<'_, AppState>, wiki: String) -> Res<Vec<Notice>> {
    let settings = main_account(&state, &wiki)?;
    logged_in(&state, &settings, |w| async move { w.notices().await }).await
}
/// Marks notifications as read; without numbers all of them on this wiki.
#[tauri::command]
pub async fn notices_read(state: State<'_, AppState>, wiki: String, ids: Vec<String>) -> Res<()> {
    let settings = main_account(&state, &wiki)?;
    if settings.testmode {
        return Err(NOTHING_CHANGED.into());
    }
    let ids = &ids;
    logged_in(
        &state,
        &settings,
        |w| async move { w.read_notices(ids).await },
    )
    .await
}

#[derive(Serialize, Default)]
pub struct News {
    changes: usize,
    notices: usize,
}
/// What is new, for the start screen. What cannot be read counts as nothing: this is only a pointer.
#[tauri::command]
pub async fn follow_news(state: State<'_, AppState>, wiki: String) -> Res<News> {
    let settings = main_account(&state, &wiki)?;
    if settings.user.trim().is_empty() {
        return Ok(News::default());
    }
    logged_in(&state, &settings, |w| async move {
        let (changes, notices) = tokio::join!(w.unseen(), w.unread());
        if matches!(&changes, Err(e) if e.is(Kind::SessionExpired)) {
            return Err(Error::session_expired());
        }
        Ok(News {
            changes: changes.unwrap_or(0),
            notices: notices.unwrap_or(0),
        })
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn changes_on_the_watchlist() {
        let v = json!({"query": {"watchlist": [
            {"type": "edit", "ns": 0, "title": "Coffee", "revid": 9, "old_revid": 8, "user": "A", "timestamp": "2026-12-25T08:00:00Z", "comment": "c", "oldlen": 5, "newlen": 9, "minor": true, "bot": false, "notificationtimestamp": "2026-12-24T08:00:00Z", "unpatrolled": true},
            {"type": "log", "ns": 1, "title": "Talk:Tea", "revid": 0, "user": "B", "timestamp": "2026-12-25T07:00:00Z", "logtype": "protect", "logaction": "protect", "notificationtimestamp": ""}
        ]}});
        let r = watched(&v);
        assert_eq!(
            (r[0].rev, r[0].diff, r[0].minor, r[0].unpatrolled),
            (9, 4, true, true)
        );
        assert_eq!(r[0].since, "2026-12-24T08:00:00Z");
        assert_eq!(
            (r[1].rev, r[1].log.as_str(), r[1].since.as_str(), r[1].space),
            (0, "protect", "", 1)
        );
    }
    #[test]
    fn one_list_of_all_wikis() {
        let at = |time: &str| {
            let v = json!({"query": {"watchlist": [{"type": "edit", "title": "Coffee", "timestamp": time}]}});
            Ok(watched(&v))
        };
        let found = vec![
            (String::new(), at("2026-12-25T08:00:00Z")),
            ("fr.wikipedia.org".into(), Err("No".into())),
            ("de.wikipedia.org".into(), at("2026-12-26T08:00:00Z")),
        ];
        let v = serde_json::to_value(together(found, "en.wikipedia.org").unwrap()).unwrap();
        assert_eq!(
            (&v["rows"][0]["wiki"], &v["rows"][0]["title"]),
            (&json!("de.wikipedia.org"), &json!("Coffee"))
        );
        assert_eq!(v["rows"][1]["wiki"], "");
        assert_eq!(
            v["missing"],
            json!([{"wiki": "fr.wikipedia.org", "why": "No"}])
        );
        // Nothing worked, such as without an account: then it is an ordinary error.
        let none = vec![(String::new(), Err("No account".into()))];
        assert_eq!(together(none, "x").err().unwrap(), "No account");
    }
    #[test]
    fn notifications_as_plain_text() {
        let v = json!({"query": {"notifications": {"list": [
            {"id": "1", "type": "thank-you-edit", "timestamp": {"utciso8601": "2026-12-24T08:00:00Z"}, "agent": {"id": 2, "name": "Ann"}, "read": "20261224090000", "*": {"header": "Ann thanked you", "body": "", "links": {"primary": [], "secondary": []}}},
            {"id": 3, "timestamp": {"utciso8601": "2026-12-25T08:00:00Z"}, "title": {"full": "Talk:Coffee", "namespace": "Talk"}, "revid": 7, "*": {"header": "<strong>Bo</strong> replied in &quot;<b>Beans</b>&quot;.", "body": "Yes &amp; no", "links": {"primary": {"url": "https://en.wikipedia.org/x", "label": "View"}, "secondary": [{"url": "javascript:x", "label": "Bad"}, {"url": "https://en.wikipedia.org/wiki/User:Bo", "label": "Bo"}]}}}
        ]}}});
        let n = notices(&v);
        assert_eq!(
            (n[0].id.as_str(), n[0].text.as_str(), n[0].body.as_str()),
            ("3", "Bo replied in \"Beans\".", "Yes & no")
        );
        assert!(!n[0].read && n[1].read && n[1].links.is_empty());
        assert_eq!(
            n[0].links
                .iter()
                .map(|l| l.label.as_str())
                .collect::<Vec<_>>(),
            ["View", "Bo"]
        );
        assert!(notices(&json!({"query": {"notifications": {"list": {"5": {"id": 5, "*": {"header": "x"}}}}}})).len() == 1);
    }
    #[test]
    fn what_is_new_since_your_visit() {
        let e: Vec<_> = [(9, "2026-12-25"), (8, "2026-12-24"), (7, "2026-12-20")]
            .iter()
            .map(|x| (x.0, x.1.to_string()))
            .collect();
        assert_eq!(new_since(&e, "2026-12-24", 50), (2, 7, false));
        assert_eq!(new_since(&e, "", 50), (1, 8, false));
        assert_eq!(new_since(&e, "2026-12-01", 50), (3, 0, false));
        assert_eq!(new_since(&e, "2026-12-01", 3), (2, 7, true));
        assert_eq!(new_since(&e, "2027-01-01", 50), (1, 8, false));
        assert_eq!(new_since(&e[..1], "", 50), (1, 0, false));
    }
    #[test]
    fn which_edits_to_patrol() {
        let e: Vec<_> = [
            (9, "A", true),
            (8, "B", true),
            (7, "B", false),
            (6, "B", true),
            (5, "C", true),
            (4, "B", true),
        ]
        .iter()
        .map(|x| (x.0, x.1.to_string(), x.2))
        .collect();
        assert_eq!(to_patrol(&e, 8, 0, "B", "Me"), [8, 6]);
        assert_eq!(to_patrol(&e, 9, 5, "", "A"), [8, 6]);
        assert!(to_patrol(&e, 3, 0, "", "Me").is_empty());
    }
}
