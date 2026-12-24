//! The latest edits by others to a page, for questions to the AI such as "did the last user remove something?".
use crate::vandal::core_of;
use crate::wiki::{Version, Wiki};
use serde_json::{json, Value};

/// How many versions are looked at.
const VERSIONS: usize = 15;
/// Characters per side of one difference, and for all differences together.
const ONE: usize = 10_000;
const ALL: usize = 20_000;

/// The latest edits with what they changed. If they cannot be read, the AI is told so.
pub(super) async fn page_history(w: &Wiki, title: &str) -> Value {
    match w.versions(title, VERSIONS).await {
        Ok(v) => json!(turns(&v)),
        Err(e) => json!({"error": format!("The history could not be read: {e}")}),
    }
}

/// Takes successive edits by one user together, newest first, each with the lines that went and came.
pub(super) fn turns(versions: &[Version]) -> Vec<Value> {
    let mut room = ALL;
    let mut start = 0;
    let mut out = vec![];
    for turn in versions.chunk_by(|a, b| !a.user.is_empty() && a.user == b.user) {
        let before = versions.get(start + turn.len());
        start += turn.len();
        let edits: Vec<Value> = turn
            .iter()
            .map(|v| json!({"revision": v.rev, "time": v.time, "summary": v.summary}))
            .collect();
        let mut t = json!({"user": turn[0].user, "edits": edits});
        let old = match before {
            Some(b) => b.text.as_deref(),
            // The first version of the page: everything in it is new.
            None if turn[turn.len() - 1].first => Some(""),
            None => None,
        };
        match (old, turn[0].text.as_deref()) {
            (Some(old), Some(new)) => {
                let (removed, added) = core_of(old, new, usize::MAX);
                let size = |s: &str| s.chars().count();
                let (r, a) = (size(&removed).min(ONE), size(&added).min(ONE));
                if r + a > room {
                    room = 0;
                    t["changes_unknown"] = json!("too much text to include");
                } else {
                    room -= r + a;
                    let cut = |s: &str| s.chars().take(ONE).collect::<String>();
                    t["removed_lines"] = json!(cut(&removed));
                    t["added_lines"] = json!(cut(&added));
                    if size(&removed) > ONE || size(&added) > ONE {
                        t["cut_off"] = json!(true);
                    }
                }
            }
            _ => {
                t["changes_unknown"] =
                    json!("a version needed for this is hidden or older than what was looked at")
            }
        }
        out.push(t);
    }
    out
}
