//! Your edits in figures, per week. Counted from what is in the database.
//!
//! The log keeps one line per page: a page that you open again loses its earlier line. So every published edit of a page
//! is also in `tally`. The other kinds of edits keep their lines, and are counted where they are. `fate` has what the wikis
//! said about an edit: still there, undone by others, undone by you, or gone with its page.
//!
//! `online` has your edits according to the wikis themselves, if you asked for them. Those that are not from this app are
//! of the kind "other". `online_until` says for each wiki and account until when they are in there.
use super::undone::mine;
use crate::db::{db_error, Db, Settings};
use crate::wiki::{history::Made, Wiki};
use crate::{days, progress::report, state::AppState, wikidata, Res};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::atomic::Ordering::SeqCst;
use tauri::{AppHandle, State};

const WIKIDATA: &str = "www.wikidata.org";
/// So many edits are looked up in one go, fifty per request.
const MOST: i64 = 1000;
/// Of so many undone edits the app looks up by whom, one request each. The rest is for the next time.
const WHO: usize = 50;

/// The setting with the time until which your other edits are in `online`, on every wiki.
const FETCHED: &str = "figures_fetched";

/// Published edits of pages, for `tally`. ?1 is the default wiki.
const PAGES: &str = "INSERT OR IGNORE INTO tally(wiki,rev,title,kind,time,own)
    SELECT coalesce(nullif(t.wiki,''),?1),p.new_revision,p.title,CASE t.single WHEN 1 THEN 'hand' ELSE 'task' END,p.changed,p.status='reverted'
    FROM page p JOIN task t ON t.id=p.task_id WHERE p.status IN ('published','reverted') AND p.new_revision>0 AND t.single<>4";
/// Every edit, with what is known about it. ?1 is the default wiki. What you never looked up is open.
const EDITS: &str = "WITH app(wiki,rev,title,kind,time,own) AS (
    SELECT wiki,rev,title,CASE WHEN EXISTS(SELECT 1 FROM small s WHERE s.rev=tally.rev AND s.wiki=tally.wiki AND s.kind<>'description') THEN 'five' ELSE kind END,time,own FROM tally WHERE rev>0
    UNION ALL SELECT coalesce(nullif(wiki,''),?1),revision,title,'sentence',changed,status='reverted' FROM item WHERE status IN ('published','reverted') AND revision IS NOT NULL
    UNION ALL SELECT coalesce(nullif(wiki,''),?1),updated,title,'vandalism',time,decision='undone' FROM vandal WHERE decision IN ('reverted','undone')
    UNION ALL SELECT 'www.wikidata.org',rev,title,CASE WHEN EXISTS(SELECT 1 FROM small s WHERE s.rev=publication.rev AND s.kind='description') THEN 'five' ELSE 'wikidata' END,time,reverted FROM publication WHERE translation=-1
    UNION ALL SELECT coalesce(nullif(wiki,''),?1),rev,title,'translation',time,reverted FROM publication WHERE translation<>-1),
  e AS (SELECT * FROM app UNION ALL SELECT wiki,rev,title,'other',time,0 FROM online WHERE (wiki,rev) NOT IN (SELECT wiki,rev FROM app WHERE rev IS NOT NULL)),
  known AS (SELECT e.*,CASE WHEN own THEN 'own' ELSE coalesce(f.state,'open') END AS state,f.looked FROM e LEFT JOIN fate f ON f.wiki=e.wiki AND f.rev=e.rev)";

/// The day from which every edit of a page is counted. It is a line in `tally` itself, with edit 0, so that it stays with
/// the rest in a backup, where most settings are left out.
fn whole(db: &Db) -> Res<Option<String>> {
    db.0.query_row("SELECT time FROM tally WHERE rev=0", [], |r| r.get(0))
        .optional()
        .map_err(db_error)
}
/// Once: what the log still has from before the edits were counted.
pub(crate) fn begin(db: &Db) -> Res<()> {
    if whole(db)?.is_some() {
        return Ok(());
    }
    db.0.execute(PAGES, [db.settings()?.host()])
        .map_err(db_error)?;
    db.0.execute(
        "INSERT INTO tally(wiki,rev,title,kind,time) VALUES('',0,'','',?1)",
        [days::today().to_string()],
    )
    .map(|_| ())
    .map_err(db_error)
}
/// This page was just published. Without this it is still published, so a mistake here stops nothing.
pub(super) fn count(db: &Db, page: i64) {
    if let Ok(s) = db.settings() {
        let _ =
            db.0.execute(&format!("{PAGES} AND p.id=?2"), params![s.host(), page]);
    }
}
/// You reverted this edit in the app. That is not an edit of its own in the figures.
pub(super) fn reverted(db: &Db, task: i64, rev: i64) {
    if let Ok(s) = db.settings() {
        let _ = db.0.execute("UPDATE tally SET own=1 WHERE rev=?2 AND wiki=(SELECT coalesce(nullif(wiki,''),?3) FROM task WHERE id=?1)", params![task, rev, s.host()]);
    }
}

/// So many edits of one kind, on one wiki, in one week.
#[derive(Serialize, Debug, PartialEq)]
pub struct Cell {
    /// The Monday it begins on, such as 2026-12-28.
    week: String,
    wiki: String,
    kind: String,
    /// there, others, own, gone or open.
    state: String,
    n: i64,
}
#[derive(Serialize)]
pub struct Figures {
    cells: Vec<Cell>,
    /// The Monday of this week, so that empty weeks are there too.
    week: String,
    /// The day of the first edit from this app; empty without one.
    first: String,
    /// From this day on no edit is missing.
    whole: String,
    /// Until when your other edits are included, in UTC; empty if you never asked for them.
    fetched: String,
}
fn cells(db: &Db, home: &str) -> Res<Vec<Cell>> {
    let sql = format!("{EDITS} SELECT date(time,'localtime','-6 days','weekday 1') AS week,wiki,kind,state,count(*) FROM known GROUP BY week,wiki,kind,state ORDER BY week,wiki,kind,state");
    let mut q = db.0.prepare(&sql).map_err(db_error)?;
    let r = q
        .query_map([home], |r| {
            Ok(Cell {
                week: r.get(0)?,
                wiki: r.get(1)?,
                kind: r.get(2)?,
                state: r.get(3)?,
                n: r.get(4)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error);
    r
}
#[tauri::command(async)]
pub fn figures(state: State<AppState>) -> Res<Figures> {
    let db = state.db();
    let home = db.settings()?.host();
    let sql = format!("{EDITS} SELECT coalesce(date(min(time),'localtime'),''),date('now','localtime','-6 days','weekday 1') FROM app");
    let (first, week) =
        db.0.query_row(&sql, [&home], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db_error)?;
    Ok(Figures {
        cells: cells(&db, &home)?,
        week,
        first,
        whole: whole(&db)?.unwrap_or_default(),
        fetched: db.value(FETCHED)?.unwrap_or_default(),
    })
}

/// The newest edits that may have been undone since the last time, per wiki. What was looked up today waits until tomorrow,
/// so that a second time goes on with older ones.
fn to_look(db: &Db, home: &str) -> Res<BTreeMap<String, Vec<(i64, String)>>> {
    let sql = format!("{EDITS} SELECT DISTINCT wiki,rev,title FROM known WHERE rev>0 AND (state='open' OR (state='there' AND looked<datetime('now','-1 day'))) ORDER BY time DESC LIMIT {MOST}");
    let mut q = db.0.prepare(&sql).map_err(db_error)?;
    let rows = q
        .query_map([home], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))
        .map_err(db_error)?;
    let mut out: BTreeMap<String, Vec<(i64, String)>> = BTreeMap::new();
    for row in rows {
        let (wiki, edit) = row.map_err(db_error)?;
        out.entry(wiki).or_default().push(edit);
    }
    Ok(out)
}
fn keep(db: &Db, wiki: &str, rev: i64, state: &str) -> Res<()> {
    db.0.execute(
        "INSERT OR REPLACE INTO fate(wiki,rev,state) VALUES(?1,?2,?3)",
        params![wiki, rev, state],
    )
    .map(|_| ())
    .map_err(db_error)
}
fn client(s: &Settings, wiki: &str) -> Res<Wiki> {
    if wiki == WIKIDATA {
        return wikidata::client(s);
    }
    // Your other edits can be on a wiki that is not in your list. This only reads, without logging in.
    let api = match s.for_wiki(wiki) {
        Ok(s) => s.api_url,
        Err(_) if wikimedia(wiki) => s.api_from(wiki),
        Err(e) => return Err(e),
    };
    Wiki::new(&api, &s.user)
}
/// Is this the name of a server of Wikimedia?
fn wikimedia(host: &str) -> bool {
    host == WIKIDATA
        || ["www.wikifunctions.org", "wikisource.org"].contains(&host)
        || host.ends_with(".wikimedia.org")
        || crate::db::wikihost(host).as_deref() == Some(host)
}
/// Asks about fifty edits. Gives how many were answered, and how many of those others undid.
async fn look(
    state: &AppState,
    s: &Settings,
    wiki: &str,
    part: &[(i64, String)],
    who: &mut usize,
) -> Res<(usize, usize)> {
    let w = client(s, wiki)?;
    let revs: Vec<i64> = part.iter().map(|e| e.0).collect();
    let now = w.fates(&revs).await?;
    let (mut known, mut others) = (0, 0);
    for (rev, title) in part {
        let is = match now.get(rev) {
            None => "gone",
            Some(false) => "there",
            Some(true) if *who == 0 => continue,
            Some(true) => {
                *who -= 1;
                // Without an answer it stays open until the next time.
                let Ok((user, _)) = w.undone_by(title, *rev).await else {
                    continue;
                };
                if mine(s, &user) {
                    "own"
                } else {
                    others += 1;
                    "others"
                }
            }
        };
        keep(&state.db(), wiki, *rev, is)?;
        known += 1;
    }
    Ok((known, others))
}
/// Asks the wikis which edits are still there. Changes nothing on them.
#[tauri::command]
pub async fn figures_look(app: AppHandle, state: State<'_, AppState>) -> Res<String> {
    let _busy = state.start()?;
    let _work = crate::running::long(crate::running::Kind::Kept);
    let s = state.db().settings()?;
    let wikis = to_look(&state.db(), &s.host())?;
    let total: usize = wikis.values().map(Vec::len).sum();
    let (mut asked, mut known, mut others, mut who) = (0, 0, 0, WHO);
    let mut missed = vec![];
    'all: for (wiki, edits) in &wikis {
        for part in edits.chunks(50) {
            if state.stop.load(SeqCst) {
                break 'all;
            }
            report(&app, format!("Looking up edits on {wiki}"), asked, total);
            asked += part.len();
            match look(&state, &s, wiki, part, &mut who).await {
                Ok((k, o)) => {
                    known += k;
                    others += o;
                }
                // The other wikis may still answer.
                Err(_) => {
                    missed.push(wiki.as_str());
                    break;
                }
            }
        }
    }
    let mut out = format!("{known} edits looked up. {others} undone by others.");
    if !missed.is_empty() {
        out += &format!(" No answer from {}.", missed.join(", "));
    }
    Ok(out)
}

/// From when on to ask: where the last time ended, or else the 52 weeks that the screen can show. A day more, because
/// the clock here can differ, and a wiki can be a little behind.
fn since(db: &Db, wiki: &str, account: &str) -> Res<String> {
    db.0.query_row(
        "SELECT strftime('%Y-%m-%dT%H:%M:%SZ',coalesce((SELECT time FROM online_until WHERE wiki=?1 AND account=?2),date('now','localtime','-6 days','weekday 1','-357 days')),'-1 day')",
        [wiki, account],
        |r| r.get(0),
    )
    .map_err(db_error)
}
/// Keeps a part of the contributions, and until when they are complete now. Gives how many were new.
fn store(db: &Db, wiki: &str, account: &str, made: &[Made], until: &str) -> Res<usize> {
    let t = db.0.unchecked_transaction().map_err(db_error)?;
    let mut new = 0;
    for m in made {
        new += t
            .execute(
                "INSERT OR IGNORE INTO online(wiki,rev,title,time) VALUES(?1,?2,?3,?4)",
                params![wiki, m.rev, m.title, m.time],
            )
            .map_err(db_error)?;
        // This also says whether an edit is still there. By whom it was undone is for "Look up what was undone".
        let fate = if m.reverted {
            "DELETE FROM fate WHERE wiki=?1 AND rev=?2 AND state='there'"
        } else {
            "INSERT INTO fate(wiki,rev,state) VALUES(?1,?2,'there') ON CONFLICT(wiki,rev) DO UPDATE SET looked=CURRENT_TIMESTAMP WHERE state='there'"
        };
        t.execute(fate, params![wiki, m.rev]).map_err(db_error)?;
    }
    t.execute(
        "INSERT OR REPLACE INTO online_until(wiki,account,time) VALUES(?1,?2,?3)",
        [wiki, account, until],
    )
    .map_err(db_error)?;
    t.commit().map_err(db_error)?;
    Ok(new)
}
/// The time in UTC, as the database writes it.
fn now(db: &Db) -> Res<String> {
    db.0.query_row("SELECT CURRENT_TIMESTAMP", [], |r| r.get(0))
        .map_err(db_error)
}
/// Gets what is new on one wiki by one account. Each part is kept at once, so stopping loses nothing.
async fn fetch(
    state: &AppState,
    s: &Settings,
    wiki: &str,
    account: &str,
    stopped: impl Fn() -> bool,
) -> Res<usize> {
    let w = client(s, wiki)?;
    let (from, begun) = {
        let db = state.db();
        (since(&db, wiki, account)?, now(&db)?)
    };
    let (mut next, mut new) = (None::<String>, 0);
    while !stopped() {
        let (made, more) = w.made(account, &from, next.as_deref()).await?;
        let until = match (&more, made.last()) {
            (Some(_), Some(last)) => &last.time,
            _ => &begun,
        };
        new += store(&state.db(), wiki, account, &made, until)?;
        next = more;
        if next.is_none() {
            break;
        }
    }
    Ok(new)
}
/// Gets your edits from the wikis themselves, also those from outside this app. Changes nothing on them.
/// `quiet` is for bringing them up to date when the screen opens: other work does not wait for that.
#[tauri::command]
pub async fn figures_fetch(app: AppHandle, state: State<'_, AppState>, quiet: bool) -> Res<String> {
    let _busy = if quiet { None } else { Some(state.start()?) };
    let _work = (!quiet).then(|| crate::running::long(crate::running::Kind::Kept));
    // The button to stop belongs to the other work then.
    let stopped = || !quiet && state.stop.load(SeqCst);
    let s = state.db().settings()?;
    let begun = now(&state.db())?;
    let home = s.host();
    let accounts = crate::accounts::names(&s);
    if accounts.is_empty() {
        return Err("First log in with your Wikipedia account in Settings, under Accounts.".into());
    }
    let mut places = vec![];
    for a in &accounts {
        let on = Wiki::new(&s.api_url, &s.user)?.servers(a).await?;
        // A wiki of its own, without global accounts, only knows about itself.
        let on = on.unwrap_or_else(|| vec![home.clone()]);
        places.extend(
            on.into_iter()
                .filter(|w| *w == home || wikimedia(w))
                .map(|w| (w, a)),
        );
    }
    let (mut new, mut missed) = (0, std::collections::BTreeSet::new());
    for (i, (wiki, account)) in places.iter().enumerate() {
        if stopped() {
            break;
        }
        if !quiet {
            report(&app, format!("Getting edits on {wiki}"), i, places.len());
        }
        match fetch(&state, &s, wiki, account, stopped).await {
            Ok(n) => new += n,
            // The other wikis may still answer.
            Err(_) => {
                missed.insert(wiki.as_str());
            }
        }
    }
    if missed.is_empty() && !stopped() {
        state.db().set_value(FETCHED, &begun)?;
    }
    let mut out = format!("{new} edits fetched.");
    if !missed.is_empty() {
        let names: Vec<&str> = missed.into_iter().collect();
        out += &format!(" No answer from {}.", names.join(", "));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    const HOME: &str = "en.wikipedia.org";
    fn db() -> Db {
        let d = Db::open(std::path::Path::new(":memory:")).unwrap();
        d.0.execute_batch("INSERT INTO task(id,name,config,single,wiki) VALUES(1,'x','{}',1,'en.wikipedia.org'),(2,'Links','{}',0,'fr.wikipedia.org'),(3,'Versions','{}',4,'en.wikipedia.org');
            INSERT INTO page(id,task_id,title,status,new_revision,changed) VALUES(1,1,'Coffee','published',11,'2026-12-30 12:00:00'),(2,2,'Café','published',12,'2026-12-31 12:00:00'),
              (3,2,'Thé','trial',NULL,'2026-12-31 12:00:00'),(4,3,'Q5','published',13,'2026-12-31 12:00:00'),(5,1,'Milk','published',14,'2026-12-20 12:00:00');
            INSERT INTO item(page_id,title,category,sentence,paragraph,signal,anchor,score,status,revision,changed,wiki) VALUES(1,'Tea','','','','','',1,'reverted',15,'2026-12-30 12:00:00','en.wikipedia.org'),(2,'Tea','','','','','',1,'trial',NULL,'2026-12-30 12:00:00','en.wikipedia.org');
            INSERT INTO vandal(wiki,rev,title,user,decision,updated,time) VALUES('en.wikipedia.org',1,'Tram','A','reverted',16,'2026-12-30 12:00:00'),('en.wikipedia.org',2,'Bus','A','fine',NULL,'2026-12-30 12:00:00');
            INSERT INTO publication(translation,title,summary,rev,time) VALUES(-1,'Q1','x',17,'2026-12-30 12:00:00'),(-1,'Q2','x',18,'2026-12-30 12:00:00');
            INSERT INTO small(wiki,title,kind,rev) VALUES('en.wikipedia.org','Milk','meaning',14),('en.wikipedia.org','Q2','description',18);").unwrap();
        for id in 1..=5 {
            count(&d, id);
        }
        d
    }
    fn all(d: &Db) -> Vec<String> {
        let one = |c: Cell| format!("{} {} {} {} {}", c.week, c.wiki, c.kind, c.state, c.n);
        cells(d, HOME).unwrap().into_iter().map(one).collect()
    }
    #[test]
    fn counts_per_week_kind_and_wiki() {
        assert_eq!(
            all(&db()),
            [
                "2026-12-14 en.wikipedia.org five open 1",
                "2026-12-28 en.wikipedia.org hand open 1",
                "2026-12-28 en.wikipedia.org sentence own 1",
                "2026-12-28 en.wikipedia.org vandalism open 1",
                "2026-12-28 fr.wikipedia.org task open 1",
                "2026-12-28 www.wikidata.org five open 1",
                "2026-12-28 www.wikidata.org wikidata open 1",
            ]
        );
    }
    #[test]
    fn a_page_counts_each_time() {
        let d = db();
        // Opened again, and published again.
        d.0.execute_batch("UPDATE page SET status='ready',new_revision=NULL WHERE id=1")
            .unwrap();
        assert!(all(&d).contains(&"2026-12-28 en.wikipedia.org hand open 1".into()));
        d.0.execute_batch("UPDATE page SET status='published',new_revision=21 WHERE id=1")
            .unwrap();
        count(&d, 1);
        count(&d, 1);
        assert!(all(&d).contains(&"2026-12-28 en.wikipedia.org hand open 2".into()));
        // A revert is not one more edit.
        reverted(&d, 1, 21);
        d.0.execute_batch("UPDATE page SET status='reverted',new_revision=22 WHERE id=1")
            .unwrap();
        begin(&d).unwrap();
        let v = all(&d);
        assert!(v.contains(&"2026-12-28 en.wikipedia.org hand open 1".into()));
        assert!(v.contains(&"2026-12-28 en.wikipedia.org hand own 1".into()));
    }
    #[test]
    fn what_to_look_up() {
        let d = db();
        let n = |d: &Db| -> usize { to_look(d, HOME).unwrap().values().map(Vec::len).sum() };
        // Not the sentence you reverted yourself.
        assert_eq!(n(&d), 6);
        keep(&d, HOME, 11, "others").unwrap();
        keep(&d, HOME, 14, "there").unwrap();
        keep(&d, "fr.wikipedia.org", 12, "gone").unwrap();
        assert_eq!(n(&d), 3);
        assert!(all(&d).contains(&"2026-12-28 en.wikipedia.org hand others 1".into()));
        d.0.execute_batch("UPDATE fate SET looked=datetime('now','-2 days')")
            .unwrap();
        assert_eq!(to_look(&d, HOME).unwrap()[HOME].len(), 2);
    }
    fn made(rev: i64, reverted: bool) -> Made {
        Made {
            rev,
            title: "Bread".into(),
            time: "2026-12-30 13:00:00".into(),
            reverted,
        }
    }
    #[test]
    fn other_edits_come_next_to_those_of_the_app() {
        let d = db();
        let before = all(&d);
        // A line without an edit must not hide the others.
        d.0.execute_batch("INSERT INTO vandal(wiki,rev,title,user,decision,updated,time) VALUES('en.wikipedia.org',3,'Car','A','reverted',NULL,'2026-12-30 12:00:00')").unwrap();
        // 11 is from this app.
        let list = [made(11, false), made(31, false), made(32, true)];
        assert_eq!(store(&d, HOME, "Ann", &list, "2026-12-31 00:00:00"), Ok(3));
        assert_eq!(store(&d, HOME, "Ann", &list, "2026-12-31 00:00:00"), Ok(0));
        let v = all(&d);
        assert!(v.contains(&"2026-12-28 en.wikipedia.org other there 1".into()));
        assert!(v.contains(&"2026-12-28 en.wikipedia.org other open 1".into()));
        // The one of the app stays what it was, and is known to be there now.
        assert!(v.contains(&"2026-12-28 en.wikipedia.org hand there 1".into()));
        assert!(before.contains(&"2026-12-28 en.wikipedia.org hand open 1".into()));
        // Undone since: by whom is still to be looked up. What is known about that stays.
        keep(&d, HOME, 32, "others").unwrap();
        store(
            &d,
            HOME,
            "Ann",
            &[made(31, true), made(32, true)],
            "2026-12-31 00:00:00",
        )
        .unwrap();
        let v = all(&d);
        assert!(v.contains(&"2026-12-28 en.wikipedia.org other open 1".into()));
        assert!(v.contains(&"2026-12-28 en.wikipedia.org other others 1".into()));
    }
    #[test]
    fn goes_on_where_it_ended() {
        let d = db();
        assert!(since(&d, HOME, "Ann").unwrap().ends_with("T00:00:00Z"));
        store(&d, HOME, "Ann", &[], "2026-12-31 08:30:00").unwrap();
        assert_eq!(since(&d, HOME, "Ann").unwrap(), "2026-12-30T08:30:00Z");
        // Another account on the same wiki begins at the beginning.
        assert_ne!(since(&d, HOME, "AnnBot").unwrap(), "2026-12-30T08:30:00Z");
    }
    #[test]
    fn only_asks_wikimedia() {
        for host in [
            "nl.wikipedia.org",
            "www.wikidata.org",
            "commons.wikimedia.org",
            "www.mediawiki.org",
            "wikisource.org",
        ] {
            assert!(wikimedia(host), "{host}");
        }
        for host in [
            "example.org",
            "wikimedia.org.example.com",
            "evilwikimedia.org",
        ] {
            assert!(!wikimedia(host), "{host}");
        }
    }
    #[test]
    fn weeks_begin_on_monday() {
        let d = Db::open(std::path::Path::new(":memory:")).unwrap();
        for (day, monday) in [
            ("2026-12-28", "2026-12-28"),
            ("2027-01-03", "2026-12-28"),
            ("2027-01-04", "2027-01-04"),
        ] {
            let m: String =
                d.0.query_row("SELECT date(?1,'-6 days','weekday 1')", [day], |r| r.get(0))
                    .unwrap();
            assert_eq!(m, monday);
        }
    }
}
