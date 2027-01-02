//! The recent edits by one user, to look through in "Fighting vandalism".
use crate::{
    db::db_error,
    state::AppState,
    vandal::Edit,
    vandalfilter::patroller,
    wiki::{vandal::edit, Wiki},
    Res,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use tauri::State;

/// Consecutive edits by the user on one page, which a revert takes together. The edit itself is the last one.
#[derive(Serialize)]
pub struct Group {
    #[serde(flatten)]
    edit: Edit,
    /// The revision before the first of them; 0 if the page began with it.
    base: i64,
    count: usize,
    /// Still the latest version of the page.
    last: bool,
    reverted: bool,
    /// What you decided about it before: "fine" or "reverted".
    decision: String,
}
#[derive(Serialize)]
pub struct ByUser {
    user: String,
    rows: Vec<Group>,
}

/// Edits come newest first. Two belong together if there is no other revision in between.
fn groups(edits: &[Value]) -> Vec<Group> {
    let mut out: Vec<Group> = vec![];
    let mut place: HashMap<&str, usize> = HashMap::new();
    for r in edits {
        let size = r["sizediff"].as_i64().unwrap_or(0);
        let Some(e) = edit(&r["title"], r, size) else {
            continue;
        };
        let base = r["parentid"].as_i64().unwrap_or(0);
        let reverted = e.tags.iter().any(|t| t == "mw-reverted");
        let title = r["title"].as_str().unwrap_or("");
        if let Some(g) = place.get(title).map(|n| &mut out[*n]) {
            if g.base == e.rev {
                g.base = base;
                g.count += 1;
                g.edit.diff += size;
                // Partly reverted is not reverted.
                g.reverted &= reverted;
                continue;
            }
        }
        place.insert(title, out.len());
        out.push(Group {
            last: r["top"] == true,
            edit: e,
            base,
            count: 1,
            reverted,
            decision: String::new(),
        });
    }
    out
}
/// A name as people type or paste it: with "User:" in front, or with underscores.
fn name(typed: &str) -> String {
    let t = typed.replace('_', " ");
    let t = t.trim();
    match t.split_once(':') {
        Some((space, rest)) if space.trim().eq_ignore_ascii_case("user") => rest.trim().into(),
        _ => t.into(),
    }
}

#[tauri::command]
pub async fn vandal_by(
    state: State<'_, AppState>,
    wiki: String,
    user: String,
    count: usize,
) -> Res<ByUser> {
    let user = name(&user);
    if user.is_empty() || user.contains(['|', '#', '[', ']', '{', '}', '<', '>']) {
        return Err("Enter a username.".into());
    }
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let v = Wiki::new(&settings.api_url, &settings.user)?
        .edits_by(&user, count.clamp(1, 500))
        .await?;
    let edits = v["query"]["usercontribs"].as_array();
    let edits = edits.map_or(&[][..], Vec::as_slice);
    let who = &v["query"]["users"][0];
    if who["missing"] == true && edits.is_empty() {
        return Err(format!("{user} is not a user on this wiki.").into());
    }
    let mut rows = groups(edits);
    // The name as the wiki writes it, such as with a capital.
    let real = edits.first().map_or(&who["name"], |e| &e["user"]);
    let user = real.as_str().unwrap_or(&user).to_string();
    let waiting = match patroller(&state, &settings).await {
        Some(w) => w.waiting_by(&user).await.unwrap_or_default(),
        None => HashSet::new(),
    };
    let decisions = decided(&state.db().0, &settings.host(), &user)?;
    for g in &mut rows {
        g.edit.changes = who["editcount"].as_i64();
        g.edit.unpatrolled = waiting.contains(&g.edit.rev);
        g.decision = decisions.get(&g.edit.rev).cloned().unwrap_or_default();
    }
    Ok(ByUser { user, rows })
}
/// What you decided about edits by this user. A revert that you undid counts as undecided.
fn decided(c: &rusqlite::Connection, wiki: &str, user: &str) -> Res<HashMap<i64, String>> {
    let mut q = c
        .prepare("SELECT rev,decision FROM vandal WHERE wiki=?1 AND user=?2 AND decision IN ('fine','reverted')")
        .map_err(db_error)?;
    let r = q
        .query_map([wiki, user], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(db_error)?;
    r.collect::<Result<_, _>>().map_err(db_error)
}

/// The text before and after consecutive edits that are no longer the latest version.
#[derive(Serialize)]
pub struct Past {
    old: String,
    updated: String,
}
#[tauri::command]
pub async fn vandal_past(
    state: State<'_, AppState>,
    wiki: String,
    base: i64,
    rev: i64,
) -> Res<Past> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let w = Wiki::new(&settings.api_url, &settings.user)?;
    let old = match base {
        0 => String::new(),
        b => w.revisiontext(b).await?,
    };
    let updated = w.revisiontext(rev).await?;
    Ok(Past { old, updated })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn row(title: &str, rev: i64, parent: i64, top: bool, tags: &[&str]) -> Value {
        json!({"title": title, "revid": rev, "parentid": parent, "user": "~2026-1", "temp": true, "top": top, "sizediff": 10, "tags": tags})
    }
    #[test]
    fn consecutive_edits_belong_together() {
        let g = groups(&[
            row("Coffee", 90, 80, true, &[]),
            row("Tea", 85, 84, false, &["mw-reverted"]),
            // In between on another page does not matter.
            row("Coffee", 80, 70, false, &[]),
            // Somebody else made revision 70, so this one stands alone.
            row("Coffee", 60, 50, false, &["mw-reverted"]),
        ]);
        let short: Vec<_> = g
            .iter()
            .map(|g| (g.edit.rev, g.base, g.count, g.last, g.reverted, g.edit.diff))
            .collect();
        assert_eq!(
            short,
            [
                (90, 70, 2, true, false, 20),
                (85, 84, 1, false, true, 10),
                (60, 50, 1, false, true, 10)
            ]
        );
        assert!(g[0].edit.without_account);
    }
    #[test]
    fn partly_reverted_is_not_reverted() {
        let g = groups(&[
            row("Coffee", 90, 80, false, &["mw-reverted"]),
            row("Coffee", 80, 0, false, &[]),
        ]);
        assert!(g.len() == 1 && !g[0].reverted && g[0].base == 0);
    }
    #[test]
    fn a_name_as_people_type_it() {
        assert_eq!(name(" User:Jan_Jansen "), "Jan Jansen");
        assert_eq!(name("2001:db8::1"), "2001:db8::1");
        assert_eq!(name("~2026-77"), "~2026-77");
    }
    #[test]
    fn an_undone_revert_is_undecided() {
        let d = crate::db::Db::open(std::path::Path::new(":memory:")).unwrap();
        d.0.execute_batch("INSERT INTO vandal(wiki,rev,title,user,decision) VALUES('nl',1,'A','X','fine'),('nl',2,'B','X','undone'),('fr',3,'A','X','fine'),('nl',4,'A','Y','fine');").unwrap();
        let r = decided(&d.0, "nl", "X").unwrap();
        assert_eq!(r, HashMap::from([(1, "fine".to_string())]));
    }
}
