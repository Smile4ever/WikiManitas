//! Commands for searching a database dump; the search itself is in `dump.rs`.
use crate::progress::report;
use crate::state::AppState;
use crate::Res;
use crate::{dump, workbench};
use std::sync::atomic::Ordering::SeqCst;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub(crate) async fn choose_dump(app: AppHandle, state: State<'_, AppState>) -> Res<Option<String>> {
    use tauri_plugin_dialog::DialogExt;
    let (send, receive) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .add_filter("Database dump", &["bz2", "xml"])
        .pick_file(move |p| {
            let _ = send.send(p);
        });
    let Some(p) = receive
        .await
        .ok()
        .flatten()
        .and_then(|p| p.into_path().ok())
    else {
        return Ok(None);
    };
    let p = p.display().to_string();
    let db = state.db();
    let mut settings = db.settings()?;
    settings.dump_path = p.clone();
    db.save_settings(&settings)?;
    Ok(Some(p))
}

/// The wiki in the name of a dump file, such as nlwiki in nlwiki-20260101-pages-articles.xml.bz2.
fn dumped_wiki(path: &str) -> Option<&str> {
    let name = path.rsplit(['/', '\\']).next()?;
    let (site, rest) = name.split_once('-')?;
    let dated = rest.starts_with("latest-") || rest.split('-').next()?.parse::<u32>().is_ok();
    (dated && site.contains("wiki")).then_some(site)
}

/// Searches a dump. With `task` the titles go into that task, otherwise they become candidate sentences.
#[tauri::command]
pub(crate) async fn dump_search(
    app: AppHandle,
    s: State<'_, AppState>,
    wiki: String,
    task: Option<i64>,
    question: dump::Question,
) -> Res<String> {
    let _busy = s.start()?;
    let _work = crate::running::long(crate::running::Kind::Kept);
    let mut settings = s.db().settings()?;
    let here = settings.for_wiki(&wiki)?;
    if let Some(site) = dumped_wiki(&question.path).filter(|d| task.is_none() && *d != here.site())
    {
        return Err(format!(
            "This is a dump of {site}. Choose one of {}.",
            here.site()
        ));
    }
    if settings.dump_path != question.path {
        settings.dump_path = question.path.clone();
        s.db().save_settings(&settings)?;
    }
    report(&app, "Opening dump".into(), 0, 0);
    let year = crate::days::year();
    // The task as it is saved now, to find only pages that it would change.
    let trial = match task.filter(|_| question.changed) {
        Some(id) => Some(workbench::compute::dry(&s, id)?),
        None => None,
    };
    let (local, app2) = (here.local(), app.clone());
    let (hits, n, stopped) = tauri::async_runtime::spawn_blocking(move || {
        let s = app2.state::<AppState>();
        let last = std::cell::Cell::new(std::time::Instant::now());
        dump::search_dump(
            &question,
            task.is_none().then_some(&local),
            year,
            trial.as_ref(),
            |done, total, n, t| {
                if last.get().elapsed().as_millis() > 300 {
                    last.set(std::time::Instant::now());
                    report(
                        &app2,
                        format!("{n} pages read, {t} found, {}%", done * 100 / total.max(1)),
                        (done * 100 / total.max(1)) as usize,
                        100,
                    );
                }
                !s.stop.load(SeqCst)
            },
        )
    })
    .await
    .map_err(|e| e.to_string())??;
    let before = if stopped { "Stopped. " } else { "" };
    if let Some(id) = task {
        let titles: Vec<String> = hits.into_iter().map(|t| t.title).collect();
        let k = workbench::list::add_titles_to(&s, id, &titles)?;
        return Ok(format!(
            "{before}{n} pages read, {} found, {k} new in the list.",
            titles.len()
        ));
    }
    let mut k = 0;
    for t in &hits {
        for v in &t.sentences {
            k += s
                .db()
                .add_to(&here.host(), t.id, &t.title, "Database dump", v)?
                as usize;
        }
    }
    Ok(format!("{before}{n} pages read, {k} new candidates."))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wiki_in_the_name_of_a_dump() {
        for (path, site) in [
            (
                r"C:\a-b\dewiki-20260101-pages-articles.xml.bz2",
                Some("dewiki"),
            ),
            ("/x/nlwiki-latest-pages-articles.xml", Some("nlwiki")),
            ("/x/nlwiki-test-pages-articles.xml.bz2", None),
            ("/x/my-20260101-dump.xml", None),
        ] {
            assert_eq!(dumped_wiki(path), site);
        }
    }
}
