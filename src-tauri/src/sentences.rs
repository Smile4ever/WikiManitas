//! The screen "Outdated sentences": finding them, asking for a proposal, approving and reverting.
use crate::assistant::Assistant;
use crate::db::{Item, Settings};
use crate::error::{Error, Kind};
use crate::progress::report;
use crate::state::AppState;
use crate::wiki::{Storage, Wiki};
use crate::Res;
use crate::{ai, proposal, rules, scan, signals, source, workbench};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering::SeqCst;
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
pub(crate) fn list(state: State<AppState>, wiki: String, status: String) -> Res<Vec<Item>> {
    let db = state.db();
    let host = db.settings()?.for_wiki(&wiki)?.host();
    db.list(&host, &status, 500)
}

#[tauri::command]
pub(crate) fn counts(state: State<AppState>, wiki: String) -> Res<HashMap<String, i64>> {
    let db = state.db();
    let host = db.settings()?.for_wiki(&wiki)?.host();
    db.counts(&host)
}

#[tauri::command]
pub(crate) async fn find(app: AppHandle, state: State<'_, AppState>, wiki: String) -> Res<String> {
    let _busy = state.start()?;
    let _work = crate::running::long(crate::running::Kind::Sentences);
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let (host, choice, local) = (
        settings.host(),
        settings.sentence_choice(),
        settings.local(),
    );
    if choice.categories.is_empty() {
        return Err("Enter a category first.".into());
    }
    let wiki = Wiki::new(&settings.api_url, &settings.user)?;
    let year = crate::days::year();
    let (mut seen, mut updated, mut errors) = (HashSet::new(), 0, vec![]);
    let n = choice.categories.len();
    // Each start category gets its own share, so that the first does not use up everything.
    for (k, start) in choice.categories.iter().enumerate() {
        let limit = settings.max_articles * (k + 1) / n;
        report(
            &app,
            format!("Fetching subcategories of {start}"),
            seen.len(),
            settings.max_articles,
        );
        let cats = match wiki.categories(start, choice.depth, 1000).await {
            Ok(c) => c,
            Err(e) => {
                errors.push(e);
                continue;
            }
        };
        'cats: for cat in cats {
            let mut further = vec![];
            loop {
                if state.stop.load(SeqCst) {
                    return Ok(format!(
                        "Stopped. {updated} new candidates in {} articles.",
                        seen.len()
                    ));
                }
                if seen.len() >= limit {
                    break 'cats;
                }
                let ps = match wiki.articles(&cat, &mut further).await {
                    Ok(ps) => ps,
                    // What was found before this is saved already; the next start category can still work.
                    Err(e) => {
                        errors.push(e);
                        break 'cats;
                    }
                };
                for p in ps {
                    if seen.len() < limit && seen.insert(p.id) {
                        for v in scan::find(&p.text, &local, year) {
                            updated +=
                                state.db().add_to(&host, p.id, &p.title, start, &v)? as usize;
                        }
                    }
                }
                report(
                    &app,
                    format!("{cat}: {updated} new candidates"),
                    seen.len(),
                    settings.max_articles,
                );
                if further.is_empty() {
                    break;
                }
            }
        }
    }
    let base = format!("{updated} new candidates in {} articles.", seen.len());
    let errors: Vec<String> = errors.iter().map(Error::to_string).collect();
    match (errors.is_empty(), seen.is_empty()) {
        (true, _) => Ok(base),
        (_, true) => Err(errors.join(" ").into()),
        _ => Ok(format!("{base} {}", errors.join(" "))),
    }
}

pub(crate) async fn make_proposal(
    wiki: &Wiki,
    ai: &Assistant,
    settings: &Settings,
    mut it: Item,
    earlier: &[serde_json::Value],
) -> Res<Item> {
    let today = crate::days::today();
    let language = settings.wikilanguage();
    // Already filled in for when you write a new sentence yourself.
    if it.summary.is_empty() && settings.other.is_some() {
        it.summary = signals::summary(language, false).into();
    }
    // The sentence may have disappeared by now, especially if it came from an older dump. That saves an AI question.
    let still = wiki
        .pages(std::slice::from_ref(&it.title))
        .await?
        .first()
        .is_some_and(|(_, p)| p.text.matches(&it.sentence).count() == 1);
    if !still {
        it.status = "conflict".into();
        it.note = "This sentence is no longer like this in the article.".into();
        return Ok(it);
    }
    if it.added.is_none() {
        it.added = wiki.redate(&it.title, &it.anchor).await.unwrap_or(None);
    }
    let question = ai::questiontext(
        &ai::Sentence {
            title: &it.title,
            paragraph: &it.paragraph,
            sentence: &it.sentence,
            signal: &it.signal,
            added: it.added.as_deref().and_then(|t| t.get(..10)),
            today: &today.to_string(),
        },
        earlier,
    );
    let (o, origin) = ai
        .question(&ai::system_for(settings), &question, &ai::schema())
        .await?;
    let o: ai::Verdict =
        serde_json::from_value(o).map_err(|_| "The AI gave an unreadable answer")?;
    it.origin = origin.into();
    it.draft.clear();
    it.ai_new.clear();
    it.reject_reason.clear();
    it.reason = o.reason.clone();
    it.kind = o.kind.clone();
    it.note.clear();
    rules::at(&settings.host());
    it.updated = rules::fixes::plain_links(&it.sentence, o.new_sentence.trim(), "", "");
    it.source_url = o.source_url.trim().into();
    it.source_title = o.source_title.clone();
    it.source_quote = o.source_quote.clone();
    it.source_error = None;
    it.summary = signals::summary(language, o.kind == "date").into();
    let usable = !it.updated.is_empty() && it.updated != it.sentence;
    // Without a new sentence of the AI, you write it yourself.
    if usable {
        it.summary = rules::summary::with_ai(&it.summary);
    }
    it.status = match o.verdict.as_str() {
        "timeless" => "timeless",
        "outdated" if usable => "proposal",
        _ => "doubt",
    }
    .into();
    if it.status != "timeless" && usable && o.kind == "refresh" {
        let local = cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some();
        match source::verify(&it.source_url, &it.source_quote, local).await {
            Ok(language) => {
                it.updated
                    .push_str(&proposal::footnote(&o, today, &settings.host(), &language))
            }
            Err(e) => {
                it.source_error = Some(e.to_string());
                it.status = "doubt".into();
            }
        }
    }
    Ok(it)
}

#[tauri::command]
pub(crate) async fn make_proposals(
    app: AppHandle,
    state: State<'_, AppState>,
    wiki: String,
) -> Res<String> {
    let _busy = state.start()?;
    let _work = crate::running::long(crate::running::Kind::Sentences);
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let host = settings.host();
    let ai = Assistant::new(&settings, &state.workdir)?;
    let wiki = Wiki::new(&settings.api_url, &settings.user)?;
    let row = state.db().list(&host, "candidate", settings.per_round)?;
    let (total, mut good) = (row.len(), 0);
    let earlier = if settings.ai_learn {
        state.db().sentence_examples(&host)?
    } else {
        vec![]
    };
    if total == 0 {
        return Err("There are no candidates. Search the categories first.".into());
    }
    for (k, it) in row.into_iter().enumerate() {
        if state.stop.load(SeqCst) {
            return Ok(format!(
                "Stopped after {k} sentences; {good} ready to review."
            ));
        }
        report(
            &app,
            format!("AI is judging {}, {}", it.title, ai.usage_line()),
            k,
            total,
        );
        let r = tokio::select! {
            r = make_proposal(&wiki, &ai, &settings, it, &earlier) => r,
            // Stopping also breaks off a running request or subprocess.
            _ = async { while !state.stop.load(SeqCst) { tokio::time::sleep(std::time::Duration::from_millis(150)).await } } => continue,
        };
        let full = ai.book(&state);
        let it = r.map_err(|e| e.with_text(|e| format!("Stopped after {k} sentences. {e}")))?;
        good += (it.status == "proposal") as usize;
        state.db().save(&it)?;
        let _ = app.emit("refreshed", ());
        if let Some(m) = full.filter(|_| k + 1 < total) {
            return Ok(format!(
                "{} sentences assessed, {good} proposals ready. {m}",
                k + 1
            ));
        }
    }
    if state.stop.load(SeqCst) {
        return Ok(format!("Stopped; {good} proposals ready."));
    }
    let quota = if ai.quota.load(SeqCst) {
        " Claude Code's limit was reached; the rest went through the API."
    } else {
        ""
    };
    Ok(format!(
        "{total} sentences assessed, {good} proposals ready ({}).{quota}",
        ai.usage_line()
    ))
}

#[tauri::command]
pub(crate) fn verify(state: State<AppState>, id: i64, text: String) -> Res<Vec<String>> {
    let it = state.db().fetch(id)?;
    Ok(proposal::checks(
        &it.sentence,
        &text,
        &it.source_quote,
        it.added.as_deref(),
        it.kind == "refresh",
    ))
}

/// The only place where something is saved on Wikipedia: one item, after a click.
#[tauri::command]
pub(crate) async fn approve(
    state: State<'_, AppState>,
    id: i64,
    text: String,
    summary: String,
) -> Res<Item> {
    let _slot = state.saving.lock().await;
    let mut it = state.db().fetch(id)?;
    let settings = state.db().settings()?.for_wiki(&it.wiki)?;
    if !matches!(
        it.status.as_str(),
        "proposal" | "doubt" | "trial" | "conflict"
    ) {
        return Err("This proposal has already been handled.".into());
    }
    let text = text.trim();
    if text.is_empty() || text == it.sentence {
        return Err("The new sentence is empty or the same as the old one.".into());
    }
    if it.ai_new.is_empty() && !it.updated.is_empty() && text != it.updated {
        it.ai_new = it.updated.clone();
    }
    it.draft.clear();
    it.updated = text.into();
    it.summary = summary.trim().into();
    it.note.clear();
    if settings.testmode {
        it.status = "trial".into();
    } else {
        settings.bot_allowed()?;
        state
            .verify_stopswitch(&settings, state.logged_in(&settings).await?.as_ref())
            .await?;
        state.wait_turn(&settings).await;
        let mut r = state
            .logged_in(&settings)
            .await?
            .edit(
                it.page_id,
                &it.sentence,
                &it.updated,
                &it.summary,
                settings.botflag,
            )
            .await;
        if matches!(&r, Err(e) if e.is(Kind::SessionExpired)) {
            state.session.lock().await.clear();
            r = state
                .logged_in(&settings)
                .await?
                .edit(
                    it.page_id,
                    &it.sentence,
                    &it.updated,
                    &it.summary,
                    settings.botflag,
                )
                .await;
        }
        match r? {
            Storage::Succeeded(r) => {
                it.status = "published".into();
                it.revision = Some(r);
            }
            Storage::Conflict(m) => {
                it.status = "conflict".into();
                it.note = m;
            }
        }
    }
    let db = state.db();
    db.save(&it)?;
    if it.status == "published" {
        db.0.execute(
            "UPDATE item SET account=?2 WHERE id=?1",
            rusqlite::params![it.id, crate::preferences::account(&settings)],
        )
        .map_err(crate::db::db_error)?;
    }
    drop(db);
    Ok(it)
}

#[tauri::command]
pub(crate) fn reject_sentence(state: State<AppState>, id: i64, reason: String) -> Res<()> {
    let db = state.db();
    let mut it = db.fetch(id)?;
    if matches!(it.status.as_str(), "published" | "reverted") {
        return Err("This is already published; revert it on Wikipedia.".into());
    }
    it.status = "rejected".into();
    it.reject_reason = reason.trim().chars().take(300).collect();
    db.save(&it)
}

/// You published the whole article: proposals for sentences that are no longer in it are handled.
/// They get no revision of their own, because the edit already counts as one of the page.
pub(crate) fn published_with(db: &crate::db::Db, page: i64, host: &str) -> Res<usize> {
    db.0.execute(
        "UPDATE item SET status='published',revision=NULL,draft='',note=?3,changed=CURRENT_TIMESTAMP
         WHERE wiki=?2 AND status IN ('proposal','doubt','trial','conflict') AND page_id=(SELECT page_id FROM page WHERE id=?1)
         AND (SELECT instr(old,sentence)>0 AND instr(updated,sentence)=0 FROM page WHERE id=?1)",
        rusqlite::params![page, host, WITH_PAGE],
    )
    .map_err(crate::db::db_error)
}
const WITH_PAGE: &str = "Published together with your edit of the whole article.";
/// That edit was reverted, so the sentences are back in the article.
pub(crate) fn reverted_with(db: &crate::db::Db, page: i64, host: &str) -> Res<usize> {
    db.0.execute(
        "UPDATE item SET status='reverted',note='',changed=CURRENT_TIMESTAMP
         WHERE wiki=?2 AND status='published' AND revision IS NULL AND page_id=(SELECT page_id FROM page WHERE id=?1)
         AND (SELECT instr(old,sentence)>0 AND instr(updated,sentence)=0 FROM page WHERE id=?1)",
        rusqlite::params![page, host],
    )
    .map_err(crate::db::db_error)
}

/// Puts a handled item back in the queue.
#[tauri::command]
pub(crate) fn requeue(state: State<AppState>, id: i64) -> Res<()> {
    let db = state.db();
    let mut it = db.fetch(id)?;
    if matches!(it.status.as_str(), "published" | "reverted") {
        return Err("This is already published.".into());
    }
    it.status = if it.updated.is_empty() {
        "candidate"
    } else if it.source_error.is_some() {
        "doubt"
    } else {
        "proposal"
    }
    .into();
    it.note.clear();
    db.save(&it)
}

/// Reverts one of your own edits, with one new attempt if the session expired.
pub(crate) async fn reverting(
    state: &AppState,
    mut settings: Settings,
    page_id: i64,
    revision: i64,
    summary: &str,
    main: bool,
) -> Res<Storage> {
    if main {
        settings = settings.as_main_account();
    }
    if settings.testmode {
        return Err("Turn off test mode first to revert an edit.".into());
    }
    let _slot = state.saving.lock().await;
    state.wait_turn(&settings).await;
    // No stop switch here: after a complaint you want to be able to revert.
    let short: String = format!(
        "{}: {summary}",
        crate::rules::phrases::translate("Reverted own edit", settings.wikilanguage())
    )
    .chars()
    .take(480)
    .collect();
    let r = state
        .logged_in(&settings)
        .await?
        .revert_edit(page_id, revision, &short, settings.botflag)
        .await;
    if matches!(&r, Err(e) if e.is(Kind::SessionExpired)) {
        state.session.lock().await.clear();
        return state
            .logged_in(&settings)
            .await?
            .revert_edit(page_id, revision, &short, settings.botflag)
            .await;
    }
    r
}

#[tauri::command]
pub(crate) async fn sentence_revert(state: State<'_, AppState>, id: i64) -> Res<String> {
    let mut it = state.db().fetch(id)?;
    let (Some(rev), true) = (it.revision.filter(|r| *r > 0), it.status == "published") else {
        return Err("Only a published edit can be reverted.".into());
    };
    let settings = state.db().settings()?.for_wiki(&it.wiki)?;
    match reverting(&state, settings, it.page_id, rev, &it.summary, false).await? {
        Storage::Succeeded(r) => {
            it.status = "reverted".into();
            it.revision = Some(r);
            state.db().save(&it)?;
            Ok(format!("{}: reverted.", it.title))
        }
        Storage::Conflict(m) => Err(format!("{}: {m}", it.title).into()),
    }
}

#[tauri::command]
pub(crate) fn sentence_draft(state: State<AppState>, id: i64, draft: String) -> Res<()> {
    state.db().0.execute("UPDATE item SET draft=?2 WHERE id=?1 AND status IN ('proposal','doubt','trial','conflict')", rusqlite::params![id, draft]).map(|_| ()).map_err(|e| e.to_string().into())
}

#[derive(Serialize)]
pub(crate) struct UsageRow {
    pub(crate) route: String,
    pub(crate) tokens: i64,
    pub(crate) find: i64,
    pub(crate) cost: f64,
}

/// Usage of this month per AI route.
#[tauri::command]
pub(crate) fn usage(state: State<AppState>) -> Res<Vec<UsageRow>> {
    let db = state.db();
    let mut q = db.0.prepare("SELECT route,sum(input+output),sum(find),sum(cost) FROM usage WHERE day>=date('now','localtime','start of month') GROUP BY route ORDER BY route").map_err(|e| e.to_string())?;
    let r = q
        .query_map([], |r| {
            Ok(UsageRow {
                route: r.get(0)?,
                tokens: r.get(1)?,
                find: r.get(2)?,
                cost: r.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string().into());
    r
}

#[tauri::command]
pub(crate) fn sentences_insight(
    state: State<AppState>,
    wiki: String,
) -> Res<workbench::tasks::Insight> {
    let db = state.db();
    let host = db.settings()?.for_wiki(&wiki)?.host();
    let mut q = db.0.prepare("SELECT signal,status,ai_new<>'',title,reject_reason FROM item WHERE wiki=?1 AND status IN ('trial','published','rejected','reverted') ORDER BY changed DESC").map_err(|e| e.to_string())?;
    let rows = q
        .query_map([&host], |r| {
            Ok((
                vec![r.get::<_, String>(0)?],
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
            ))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    // "zal in 2009" and "zal in 2011" belong to the same signal.
    let digits = regex::Regex::new(r"\b(?:19|20)\d\d\b").unwrap();
    Ok(workbench::tasks::Insight::out(rows.into_iter().map(
        |(v, a, b, c, d)| {
            (
                v.iter()
                    .map(|x| {
                        rules::summary::short(&digits.replace_all(&x.to_lowercase(), "[jaar]"), 50)
                    })
                    .collect(),
                a,
                b,
                c,
                d,
            )
        },
    )))
}

#[tauri::command]
pub(crate) fn open_link(app: AppHandle, state: State<AppState>, id: i64, what: String) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let (it, i) = {
        let db = state.db();
        let it = db.fetch(id)?;
        let settings = db.settings()?.for_wiki(&it.wiki)?;
        (it, settings)
    };
    let base = i.api_url.replace("api.php", "index.php");
    let u = match (what.as_str(), it.revision) {
        ("source", _) => it.source_url,
        ("edit", Some(r)) => crate::browser::diff_address(&base, &it.title, r, None)?.into(),
        ("history", _) => format!("{base}?curid={}&action=history", it.page_id),
        _ => format!("{base}?curid={}", it.page_id),
    };
    if !matches!(
        url::Url::parse(&u).map_err(|_| "Invalid link")?.scheme(),
        "http" | "https"
    ) {
        return Err("Invalid link".into());
    }
    app.opener()
        .open_url(u, None::<&str>)
        .map_err(|e| e.to_string().into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_edit_of_the_article_handles_its_sentences() {
        let d = crate::db::Db::open(std::path::Path::new(":memory:")).unwrap();
        d.0.execute_batch("INSERT INTO task(id,name,config,single,wiki) VALUES(1,'x','{}',1,'en.wikipedia.org');
            INSERT INTO page(id,task_id,title,status,page_id,old,updated,new_revision) VALUES(1,1,'Coffee','published',7,'One now. Two now. Three now.','One in 2019. Two now. Three then.',11);
            INSERT INTO item(id,page_id,title,category,sentence,paragraph,signal,anchor,score,status,wiki) VALUES
              (1,7,'Coffee','','One now.','','','',1,'proposal','en.wikipedia.org'),(2,7,'Coffee','','Two now.','','','',1,'proposal','en.wikipedia.org'),
              (3,7,'Coffee','','Three now.','','','',1,'rejected','en.wikipedia.org'),(4,7,'Kaffee','','One now. ','','','',1,'proposal','de.wikipedia.org'),
              (5,7,'Coffee','','Never there.','','','',1,'conflict','en.wikipedia.org');").unwrap();
        let states = || {
            (1..=5)
                .map(|i| d.fetch(i).unwrap().status)
                .collect::<Vec<_>>()
        };
        assert_eq!(published_with(&d, 1, "en.wikipedia.org").unwrap(), 1);
        assert_eq!(
            states(),
            ["published", "proposal", "rejected", "proposal", "conflict"]
        );
        assert_eq!(reverted_with(&d, 1, "en.wikipedia.org").unwrap(), 1);
        assert_eq!(states()[0], "reverted");
    }
}
