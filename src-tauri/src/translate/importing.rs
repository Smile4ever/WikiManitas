//! The German Wikipedia wants the history of the source in the article. You ask for that on a page; an administrator
//! imports the source into your user space, you put the translation on top of it, and move that page to the articles.
use super::target::Target;
use crate::error::Kind;
use crate::{
    db::{db_error, Db, Settings},
    preferences::account,
    state::AppState,
    wiki::Wiki,
    Res,
};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tauri::State;

/// Where the request goes, in the form of a template on a subpage.
const PAGE: &str = "Wikipedia:Importwünsche";

/// Kept per translation once you asked.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Import {
    /// The page that gets the history.
    pub page: String,
    pub asked: bool,
    /// The history is there, and the translation goes on top of it.
    pub ready: bool,
    /// The translation was already published as an article: only its history is missing.
    pub later: bool,
}

pub fn is_wanted(settings: &Settings) -> bool {
    settings.host() == "de.wikipedia.org"
}
fn key(id: i64) -> String {
    format!("import {id}")
}
fn kept(db: &Db, id: i64) -> Res<Option<Import>> {
    let text = db.value(&key(id))?;
    Ok(text.and_then(|t| serde_json::from_str(&t).ok()))
}
fn keep(db: &Db, id: i64, import: &Import) -> Res<()> {
    let text = serde_json::to_string(import).map_err(db_error)?;
    db.set_value(&key(id), &text)
}
/// After the page was moved, or with the translation itself.
pub fn forget(db: &Db, id: i64) -> Res<()> {
    db.0.execute("DELETE FROM setting WHERE key=?1", [key(id)])
        .map(|_| ())
        .map_err(db_error)
}
type Placed = HashMap<String, (i64, i64)>;

/// What there is to ask for this translation. None on a wiki that does not import, or if the history is in the article.
pub fn of(
    db: &Db,
    settings: &Settings,
    id: i64,
    (source, title): (&str, &str),
    placed: &Placed,
) -> Res<Option<Import>> {
    if !is_wanted(settings) {
        return Ok(None);
    }
    if let Some(i) = kept(db, id)? {
        return Ok(Some(i));
    }
    if db.value(&format!("imported {id}"))?.is_some() {
        return Ok(None);
    }
    let later = placed.contains_key(title);
    let page = if later {
        title.into()
    } else {
        // The administrators ask for the name of the source: another one makes the import a lot harder.
        let to = Target::of(db, settings)?;
        let account = account(&settings.clone().as_main_account());
        format!("{}:{account}/{source}", to.words.user)
    };
    Ok(Some(Import {
        page,
        later,
        ..Import::default()
    }))
}
/// The page with the imported history, if the translation goes there.
pub fn ready(db: &Db, id: i64) -> Res<Option<String>> {
    Ok(kept(db, id)?.filter(|i| i.ready).map(|i| i.page))
}

struct Row {
    language: String,
    source: String,
    title: String,
    placed: Placed,
}
fn row(db: &Db, id: i64) -> Res<Row> {
    let sql = "SELECT language,source,title,placed FROM translation WHERE id=?1";
    db.0.query_row(sql, [id], |r| {
        Ok(Row {
            language: r.get(0)?,
            source: r.get(1)?,
            title: r.get(2)?,
            placed: serde_json::from_str(&r.get::<_, String>(3)?).unwrap_or_default(),
        })
    })
    .map_err(db_error)
}
fn request(language: &str, source: &str, i: &Import) -> String {
    let why = if i.later {
        "Nachimport zur Übersetzung"
    } else {
        "Übersetzung"
    };
    format!(
        "{{{{subst:{PAGE}/Wunsch\n|Sprache={language}\n|Fremdlemma={source}\n|Ziel={}\n|Begründung={why} --~~~~\n}}}}",
        i.page
    )
}

/// Places the request, with your main account.
#[tauri::command]
pub async fn translate_import_ask(state: State<'_, AppState>, id: i64) -> Res<String> {
    let settings = super::settings_of(&state, "translation", id)?.as_main_account();
    if account(&settings).is_empty() {
        return Err("Log in first.".into());
    }
    let (r, i) = {
        let db = state.db();
        let r = row(&db, id)?;
        let i = of(&db, &settings, id, (&r.source, &r.title), &r.placed)?;
        (r, i)
    };
    let mut i = i
        .filter(|i| !i.asked)
        .ok_or("You already asked for this import.")?;
    let link = format!("[[:{}:{}]]", r.language, r.source);
    let there = Wiki::new(&settings.api_url, &settings.user)?
        .templatecode(PAGE)
        .await?
        .unwrap_or_default();
    if there.contains(&link) {
        return Err(format!("{PAGE} already has a request for {link}.").into());
    }
    if settings.testmode {
        return Ok("Test mode: the request was not placed.".into());
    }
    let text = request(&r.language, &r.source, &i);
    let summary = format!("Importwunsch: {link}");
    {
        let _slot = state.saving.lock().await;
        let mut done = state
            .logged_in(&settings)
            .await?
            .append(PAGE, &text, &summary)
            .await;
        if matches!(&done, Err(e) if e.is(Kind::SessionExpired)) {
            state.session.lock().await.clear();
            let wiki = state.logged_in(&settings).await?;
            done = wiki.append(PAGE, &text, &summary).await;
        }
        done?;
    }
    i.asked = true;
    keep(&state.db(), id, &i)?;
    Ok(format!("The request is on {PAGE}."))
}

/// Looks whether the administrator imported the history.
#[tauri::command]
pub async fn translate_import_check(state: State<'_, AppState>, id: i64) -> Res<String> {
    let settings = super::settings_of(&state, "translation", id)?;
    let (r, i) = {
        let db = state.db();
        (row(&db, id)?, kept(&db, id)?)
    };
    let mut i = i.ok_or("Ask for the import first.")?;
    let wiki = Wiki::new(&settings.api_url, &settings.user)?;
    let from = format!("{}:{}", r.language, r.source);
    let Some(found) = wiki.imported(&i.page, &from).await? else {
        return Ok("The history is not there yet.".into());
    };
    let db = state.db();
    if i.later {
        db.set_value(&format!("imported {id}"), "1")?;
        forget(&db, id)?;
        return Ok("The history is there.".into());
    }
    // The administrator puts a template on it. What anybody else did must not disappear under the translation.
    if !found.untouched {
        return Err(format!(
            "Somebody changed {} after the import. Look at that page first.",
            i.page
        )
        .into());
    }
    let mut placed = r.placed;
    placed.insert(i.page.clone(), (found.page_id, found.revision));
    let map = serde_json::to_string(&placed).map_err(db_error)?;
    db.0.execute(
        "UPDATE translation SET placed=?2 WHERE id=?1",
        params![id, map],
    )
    .map_err(db_error)?;
    i.ready = true;
    keep(&db, id, &i)?;
    Ok("The history is there.".into())
}

/// Moves the page with the history and the translation to the articles. Returns the new map.
pub async fn move_to(
    state: &AppState,
    settings: &Settings,
    id: i64,
    (page, title): (&str, &str),
    (placed, summary): (&str, &str),
) -> Res<(String, i64)> {
    let mut map: Placed = serde_json::from_str(placed).unwrap_or_default();
    let (page_id, old) = map.remove(page).ok_or("The page no longer exists.")?;
    let wiki = state.logged_in(settings).await?;
    wiki.move_page(page, title, summary)
        .await
        .map_err(|e| format!("Your translation is on {page}, but that page was not moved. {e}"))?;
    // Moving adds a revision of its own. Without an answer the next update asks to look at the page first.
    let rev = wiki.last_revision(title).await.map_or(old, |r| r.0);
    map.insert(title.into(), (page_id, rev));
    let db = state.db();
    db.set_value(&format!("imported {id}"), "1")?;
    forget(&db, id)?;
    Ok((serde_json::to_string(&map).map_err(db_error)?, rev))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_request_follows_the_form() {
        let mut i = Import {
            page: "Benutzer:A/Ghent".into(),
            ..Import::default()
        };
        assert_eq!(
            request("en", "Ghent", &i),
            "{{subst:Wikipedia:Importwünsche/Wunsch\n|Sprache=en\n|Fremdlemma=Ghent\n|Ziel=Benutzer:A/Ghent\n|Begründung=Übersetzung --~~~~\n}}"
        );
        i.later = true;
        assert!(request("en", "Ghent", &i).contains("Nachimport"));
    }

    #[test]
    fn only_where_it_is_the_custom() {
        let db = Db::open(std::path::Path::new(":memory:")).unwrap();
        let mut s = crate::db::Settings::dutch();
        s.mainuser = "A@b".into();
        let placed = Placed::new();
        assert!(of(&db, &s, 1, ("Ghent", "Gent"), &placed)
            .unwrap()
            .is_none());
        s.api_url = "https://de.wikipedia.org/w/api.php".into();
        let i = of(&db, &s, 1, ("Ghent", "Gent"), &placed).unwrap().unwrap();
        assert!(i.page.ends_with(":A/Ghent") && !i.asked && !i.later);
        // An article that is already there only misses its history.
        let placed = Placed::from([("Gent".to_string(), (1, 2))]);
        let i = of(&db, &s, 1, ("Ghent", "Gent"), &placed).unwrap().unwrap();
        assert!(i.page == "Gent" && i.later);
        assert!(ready(&db, 1).unwrap().is_none());
        keep(&db, 1, &Import { ready: true, ..i }).unwrap();
        assert_eq!(ready(&db, 1).unwrap().as_deref(), Some("Gent"));
        forget(&db, 1).unwrap();
        assert!(ready(&db, 1).unwrap().is_none());
    }
}
