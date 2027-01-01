//! What a bot password or a permission through the browser allows: the names of the grants as the wiki shows them, and what an account still misses.
use crate::{accounts::as_account, state::AppState, wiki::Wiki, Res};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use tauri::State;

/// The grants that the app can use, each with rights that only come with it. The same list is in `Grants.svelte`.
const GRANTS: [(&str, &[&str]); 9] = [
    ("editpage", &["edit"]),
    ("createeditmovepage", &["createpage", "move"]),
    (
        "editprotected",
        &["editprotected", "extendedconfirmed", "templateeditor"],
    ),
    ("viewmywatchlist", &["viewmywatchlist"]),
    ("editmywatchlist", &["editmywatchlist"]),
    ("echo-read-notifications", &["echo-read-notifications"]),
    ("patrol", &["patrol"]),
    ("rollback", &["rollback"]),
    ("highvolume", &["bot"]),
];
/// The buttons and the box on that page that the explanation mentions.
const LABELS: [&str; 3] = ["create", "update", "resetpassword"];

#[derive(Serialize, Default)]
pub struct Names {
    /// In the language of the app, and in that of the wiki: the page is in one of the two.
    app: HashMap<String, String>,
    wiki: HashMap<String, String>,
}

/// The texts from the answer, under the name of the grant or the label.
fn names(v: &Value) -> HashMap<String, String> {
    let all = v["query"]["allmessages"].as_array().into_iter().flatten();
    all.filter(|m| m["missing"] != true)
        .filter_map(|m| {
            let key = m["name"].as_str()?;
            let key = key
                .strip_prefix("grant-")
                .or(key.strip_prefix("botpasswords-label-"))?;
            let text = m["content"].as_str()?.trim().trim_end_matches(['.', '。']);
            (!text.is_empty()).then(|| (key.into(), text.into()))
        })
        .collect()
}

async fn ask(w: &Wiki, language: Option<&str>) -> Res<HashMap<String, String>> {
    let messages: Vec<String> = GRANTS
        .iter()
        .map(|g| format!("grant-{}", g.0))
        .chain(LABELS.map(|l| format!("botpasswords-label-{l}")))
        .collect();
    let messages = messages.join("|");
    let mut q = vec![
        ("action", "query"),
        ("meta", "allmessages"),
        ("ammessages", messages.as_str()),
    ];
    // Without a language, a wiki answers somebody who is not logged in in its own.
    if let Some(l) = language {
        q.push(("amlang", l));
    }
    Ok(names(&w.query(&q).await?))
}

/// What the grants are called on Special:BotPasswords.
#[tauri::command]
pub async fn grant_names(state: State<'_, AppState>, language: String) -> Res<Names> {
    let w = Wiki::new(&state.db().settings()?.api_url, "")?;
    let (app, wiki) = tokio::join!(ask(&w, Some(&language)), ask(&w, None));
    Ok(Names {
        app: app?,
        wiki: wiki.unwrap_or_default(),
    })
}

/// The grants without which this login may do less than the account itself. What the account may not do either is not among them.
fn missing(v: &Value) -> Vec<&'static str> {
    let list = |v: &Value| -> Vec<String> {
        let all = v.as_array().into_iter().flatten();
        all.filter_map(|x| x.as_str().map(String::from)).collect()
    };
    let me = &v["query"]["userinfo"];
    let (Some(_), Some(groups)) = (me["rights"].as_array(), v["query"]["usergroups"].as_array())
    else {
        return vec![];
    };
    let (may, mine) = (list(&me["rights"]), list(&me["groups"]));
    let could: Vec<String> = groups
        .iter()
        .filter(|g| mine.iter().any(|m| g["name"] == m.as_str()))
        .flat_map(|g| list(&g["rights"]))
        .collect();
    let has = |l: &[String], r: &str| l.iter().any(|x| x == r);
    GRANTS
        .iter()
        .filter(|(_, rights)| rights.iter().any(|r| has(&could, r) && !has(&may, r)))
        .map(|g| g.0)
        .collect()
}

/// What the wiki does not allow this login yet. `again` logs in anew: new permissions only count from then on.
#[tauri::command]
pub async fn account_missing(
    state: State<'_, AppState>,
    login: String,
    again: bool,
) -> Res<Vec<&'static str>> {
    let settings = as_account(state.db().settings()?, login);
    if again {
        state.session.lock().await.clear();
    }
    let w = state.logged_in(&settings).await?;
    let q = [
        ("action", "query"),
        ("meta", "userinfo|siteinfo"),
        ("uiprop", "rights|groups"),
        ("siprop", "usergroups"),
    ];
    Ok(missing(&w.query(&q).await?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn answer(groups: &[&str], rights: &[&str]) -> Value {
        json!({"query": {"userinfo": {"name": "Jan", "groups": groups, "rights": rights}, "usergroups": [
            {"name": "*", "rights": ["read", "edit", "createpage", "echo-read-notifications"]},
            {"name": "user", "rights": ["move", "viewmywatchlist", "editmywatchlist"]},
            {"name": "sysop", "rights": ["patrol", "rollback", "editprotected"]},
            {"name": "bot", "rights": ["bot"]}]}})
    }
    #[test]
    fn says_what_a_login_misses_and_the_account_has() {
        let all = [
            "read",
            "edit",
            "createpage",
            "move",
            "viewmywatchlist",
            "editmywatchlist",
            "echo-read-notifications",
        ];
        // An ordinary account may not patrol or roll back, so there is nothing to tick for that.
        assert!(missing(&answer(&["*", "user"], &all)).is_empty());
        assert_eq!(
            missing(&answer(&["*", "user"], &["read", "edit"])),
            [
                "createeditmovepage",
                "viewmywatchlist",
                "editmywatchlist",
                "echo-read-notifications"
            ]
        );
        assert_eq!(
            missing(&answer(&["*", "user", "sysop", "bot"], &all)),
            ["editprotected", "patrol", "rollback", "highvolume"]
        );
        // A wiki that does not tell: then the app says nothing.
        assert!(missing(&json!({"query": {"userinfo": {"rights": ["read"]}}})).is_empty());
        assert!(missing(&json!({"query": {"usergroups": []}})).is_empty());
    }
    #[test]
    fn names_of_the_wiki() {
        let n = names(&json!({"query": {"allmessages": [
            {"name": "grant-editpage", "content": "Bestaande pagina's bewerken"},
            {"name": "grant-highvolume", "content": "Toegang voor veel bewerkingen in korte tijd (robot)."},
            {"name": "botpasswords-label-create", "content": "Aanmaken"},
            {"name": "grant-echo-read-notifications", "missing": true}]}}));
        assert_eq!(n.len(), 3);
        assert_eq!(
            n["highvolume"],
            "Toegang voor veel bewerkingen in korte tijd (robot)"
        );
        assert_eq!(n["create"], "Aanmaken");
    }
}
