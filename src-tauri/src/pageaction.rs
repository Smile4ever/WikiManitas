//! Move, delete, protect or watch one page. Always after a click and a confirmation, never as part of a task.
use crate::{db::Settings, state::AppState, Res};
use serde::Deserialize;
use tauri::State;

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Action {
    /// move, delete, protect, watch or unwatch
    pub what: String,
    pub reason: String,
    /// New title
    pub to: String,
    pub talk: bool,
    /// Leave no redirect behind.
    pub no_redirect: bool,
    /// Who may edit or move: "all", "autoconfirmed" or "sysop".
    pub edit: String,
    pub moving: String,
    /// For example "1 month"; empty is forever.
    pub expiry: String,
}

/// The parameters for the wiki, or what is still missing.
fn request(title: &str, a: &Action) -> Res<Vec<(&'static str, String)>> {
    let t = |x: &str| x.trim().to_string();
    if a.reason.trim().is_empty() && a.what != "move" && !a.what.ends_with("watch") {
        return Err("Enter a reason. It is shown in the log of the wiki.".into());
    }
    let mut p = match a.what.as_str() {
        "move" => {
            if a.to.trim().is_empty() || a.to.trim() == title {
                return Err("Enter a new title that differs from the old one.".into());
            }
            let mut p = vec![
                ("action", "move".to_string()),
                ("from", t(title)),
                ("to", t(&a.to)),
            ];
            if a.talk {
                p.push(("movetalk", "1".into()));
            }
            if a.no_redirect {
                p.push(("noredirect", "1".into()));
            }
            p
        }
        "delete" => vec![("action", "delete".into()), ("title", t(title))],
        "protect" => {
            let level = |x: &str| {
                if ["autoconfirmed", "sysop"].contains(&x) {
                    x.to_string()
                } else {
                    "all".into()
                }
            };
            vec![
                ("action", "protect".into()),
                ("title", t(title)),
                (
                    "protections",
                    format!("edit={}|move={}", level(&a.edit), level(&a.moving)),
                ),
                (
                    "expiry",
                    if a.expiry.trim().is_empty() {
                        "infinite".into()
                    } else {
                        t(&a.expiry)
                    },
                ),
            ]
        }
        _ => return Err("Unknown action".into()),
    };
    p.push(("reason", t(&a.reason)));
    Ok(p)
}

#[tauri::command]
pub async fn page_action(
    state: State<'_, AppState>,
    wiki: String,
    title: String,
    action: Action,
) -> Res<String> {
    let settings = state.db().settings()?.for_wiki(&wiki)?.as_main_account();
    carry_out(&state, &settings, &title, &action).await
}
/// Does it on the wiki, and says what happened. In test mode it only says so.
pub async fn carry_out(
    state: &AppState,
    settings: &Settings,
    title: &str,
    action: &Action,
) -> Res<String> {
    let watching = action.what.ends_with("watch");
    let p = if watching {
        vec![]
    } else {
        request(title, action)?
    };
    if settings.testmode {
        return Ok(format!(
            "{title}: test mode is on, so nothing was changed on the wiki."
        ));
    }
    let _slot = state.saving.lock().await;
    for again in [true, false] {
        let w = state.logged_in(settings).await?;
        let r = if watching {
            w.watch_page(title, action.what == "watch").await
        } else {
            w.with_token(&p.iter().map(|(a, b)| (*a, b.as_str())).collect::<Vec<_>>())
                .await
                .map(|_| ())
        };
        match r {
            Err(e) if again && e == crate::wiki::SESSION_EXPIRED => {
                state.session.lock().await.clear()
            }
            r => {
                r?;
                break;
            }
        }
    }
    Ok(match action.what.as_str() {
        "move" => format!("{title}: moved to {}.", action.to.trim()),
        "delete" => format!("{title}: deleted."),
        "protect" => format!("{title}: protection changed."),
        "watch" => format!("{title}: added to your watchlist."),
        _ => format!("{title}: removed from your watchlist."),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_goes_to_the_wiki() {
        let a = |what: &str, to: &str| Action {
            what: what.into(),
            to: to.into(),
            reason: "x".into(),
            talk: true,
            edit: "sysop".into(),
            moving: "bad|edit=all".into(),
            ..Default::default()
        };
        assert_eq!(
            request("A", &a("move", " B ")).unwrap()[1..4],
            [
                ("from", "A".to_string()),
                ("to", "B".into()),
                ("movetalk", "1".into())
            ]
        );
        // Why a page moves is optional.
        let quiet = Action {
            reason: String::new(),
            ..a("move", "B")
        };
        assert!(request("A", &quiet).is_ok());
        assert!(request("A", &a("move", "A")).is_err() && request("A", &a("what", "")).is_err());
        assert!(request(
            "A",
            &Action {
                what: "delete".into(),
                ..Default::default()
            }
        )
        .is_err());
        let p = request("A", &a("protect", "")).unwrap();
        assert_eq!(
            (p[2].1.as_str(), p[3].1.as_str()),
            ("edit=sysop|move=all", "infinite")
        );
    }
}
