use super::ai::*;
use super::list::*;
use super::log::*;
use super::queue::*;
use super::removed::*;
use super::single::*;
use super::tasks::*;
use crate::rules::{self, Task};
use serde_json::{json, Value};

#[test]
fn reads_pasted_titles() {
    assert_eq!(titles_from("* [[Gent|de stad]]\n# Brugge\n\nhttps://nl.wikipedia.org/wiki/Caf%C3%A9_X#Kop\nhttps://nl.wikipedia.org/wiki/Wat%3F?action=edit\nhttps://nl.wikipedia.org/w/index.php?oldid=1&title=Aalst_(stad)&action=history\nfout|titel\n[[:Categorie:A]]\n100%\n-30-\n- Mechelen"), ["Gent", "Brugge", "Café X", "Wat?", "Aalst (stad)", "Categorie:A", "100%", "-30-", "Mechelen"]);
}
#[test]
fn a_removed_task_keeps_its_log() {
    let c = rusqlite::Connection::open_in_memory().unwrap();
    c.execute_batch("CREATE TABLE task(id INTEGER PRIMARY KEY, single INTEGER NOT NULL DEFAULT 0); INSERT INTO task VALUES(1,0),(2,0),(3,1);
            CREATE TABLE page(id INTEGER PRIMARY KEY, task_id INTEGER NOT NULL, status TEXT NOT NULL);
            INSERT INTO page VALUES(1,1,'published'),(2,1,'waiting'),(3,1,'reverted'),(4,2,'ready'),(5,3,'published');").unwrap();
    remove_task(&c, 1).unwrap();
    remove_task(&c, 2).unwrap();
    let ids = |q: &str| {
        c.prepare(q)
            .unwrap()
            .query_map([], |r| r.get::<_, i64>(0))
            .unwrap()
            .map(|x| x.unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids("SELECT id FROM page ORDER BY id"), [1, 3, 5]);
    // The task without published pages is gone; the other one is no longer listed.
    assert_eq!(ids("SELECT id FROM task ORDER BY id"), [1, 3]);
    assert_eq!(ids("SELECT id FROM task WHERE single=0"), [0i64; 0]);
}
#[test]
fn removed_pages_come_back_complete() {
    let c = rusqlite::Connection::open_in_memory().unwrap();
    c.execute_batch("CREATE TABLE page(id INTEGER PRIMARY KEY, task_id INTEGER NOT NULL, title TEXT NOT NULL, draft TEXT NOT NULL DEFAULT '', sequence INTEGER NOT NULL DEFAULT 0, UNIQUE(task_id,title));
            INSERT INTO page(id,task_id,title,draft) VALUES(1,1,'A','mine'),(2,1,'B',''),(3,1,'C',''),(4,2,'A','');").unwrap();
    let list = || {
        c.prepare("SELECT title||draft FROM page WHERE task_id=1 ORDER BY sequence,id")
            .unwrap()
            .query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .map(|x| x.unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(take_out(&c, &[1, 3]).unwrap(), 2);
    assert_eq!(list(), ["B"]);
    // Removing nothing keeps the earlier removal; another task gets nothing back.
    assert_eq!(
        (take_out(&c, &[]).unwrap(), put_back(&c, 2).unwrap()),
        (0, 0)
    );
    // One number is taken by another page, and one title is in the list again.
    c.execute(
        "INSERT INTO page(id,task_id,title) VALUES(1,2,'X'),(9,1,'C')",
        [],
    )
    .unwrap();
    assert_eq!(put_back(&c, 1).unwrap(), 1);
    assert_eq!(list(), ["B", "C", "Amine"]);
    assert_eq!(put_back(&c, 1).unwrap(), 0);
    assert_eq!(take_out(&c, &[2]).unwrap(), 1);
    assert_eq!(put_back(&c, 1).unwrap(), 1);
    assert_eq!(list()[0], "B");
}
#[test]
fn pages_removed_one_by_one_come_back_together() {
    let d = tables();
    d.0.execute_batch("INSERT INTO task(id,name,config,wiki) VALUES(1,'T','{}','x'),(2,'U','{}','x');
            INSERT INTO page(id,task_id,title,status,sequence) VALUES(1,1,'A','waiting',1),(2,1,'B','ready',2),(3,1,'C','waiting',3),(4,1,'D','published',4),(5,2,'E','waiting',1);").unwrap();
    let list = || {
        d.0.prepare("SELECT title FROM page WHERE task_id=1 ORDER BY sequence,id")
            .unwrap()
            .query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .map(|x| x.unwrap())
            .collect::<String>()
    };
    for id in [1, 2, 4, 99] {
        remove_one(&d.0, id).unwrap();
    }
    assert_eq!(list(), "CD");
    assert_eq!((put_back(&d.0, 1).unwrap(), list().as_str()), (2, "ABCD"));
    reverse(&d.0, 1).unwrap();
    assert_eq!(list(), "DCBA");
    // Another task starts again.
    remove_one(&d.0, 1).unwrap();
    remove_one(&d.0, 5).unwrap();
    assert_eq!(
        (put_back(&d.0, 1).unwrap(), put_back(&d.0, 2).unwrap()),
        (0, 1)
    );
}
#[test]
fn several_sources_at_once() {
    assert_eq!(several("category", "Gent | Brugge|"), ["Gent", "Brugge"]);
    assert_eq!(several("search", "insource:/a|b/"), ["insource:/a|b/"]);
    assert_eq!(several("watchlist", ""), [""]);
}
/// The real tables, without a file.
fn tables() -> crate::db::Db {
    crate::db::Db::open(std::path::Path::new(":memory:")).unwrap()
}
#[test]
fn saves_only_what_needs_nobody() {
    let c = tables();
    let add = |title: &str, more: &str| {
        c.0.execute(
            &format!("INSERT INTO page(task_id,title,status) VALUES(1,'{title}','ready')"),
            [],
        )
        .and_then(|_| {
            if more.is_empty() {
                Ok(0)
            } else {
                c.0.execute(&format!("UPDATE page SET {more} WHERE title='{title}'"), [])
            }
        })
        .unwrap()
    };
    for (t, m) in [
        ("Good", ""),
        ("Warning", "notes='[\"x\"]'"),
        ("Choice", "dp='[{}]'"),
        ("Draft", "draft='{}'"),
        ("Changed", "adjusted=1"),
        ("List", "is_list=1"),
        ("Waiting", "status='waiting'"),
        ("Other", "task_id=2"),
        ("First", "sequence=-1"),
    ] {
        add(t, m);
    }
    let ids = certain(&c.0, 1).unwrap();
    let titles: Vec<String> = ids
        .iter()
        .map(|x| {
            c.0.query_row("SELECT title FROM page WHERE id=?1", [x], |r| r.get(0))
                .unwrap()
        })
        .collect();
    assert_eq!(titles, ["First", "Good"]);
    assert_eq!(
        (
            count(&c.0, 1, "waiting").unwrap(),
            count(&c.0, 1, "ready").unwrap()
        ),
        (1, 7)
    );
}
#[test]
fn the_log_shows_one_kind() {
    let d = tables();
    d.0.execute_batch("INSERT INTO task(id,name,config,wiki) VALUES(1,'T','{}','en.wikipedia.org'),(2,'U','{}','nl.wikipedia.org');
            INSERT INTO page(task_id,title,status,summary,changed) VALUES(1,'Gent','published','x','2026-01-01 10:00:00'),(2,'Brugge','reverted','x','2026-01-02 10:00:00'),(2,'Damme','ready','x','2026-01-03 10:00:00');
            INSERT INTO vandal(rev,title,user,decision,time) VALUES(5,'Tram','A','reverted','2026-01-04 10:00:00'),(6,'Bus','A','fine','2026-01-05 10:00:00');
            INSERT INTO publication(translation,title,summary,time) VALUES(-1,'Q1','label','2026-01-06 10:00:00'),(3,'Gent (stad)','new','2026-01-07 10:00:00');").unwrap();
    let titles = |find: &str, kind: &str| {
        log_lines(&d.0, "nl.wikipedia.org", find, kind)
            .unwrap()
            .into_iter()
            .map(|r| r.title)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        titles("", ""),
        ["Gent (stad)", "Q1", "Tram", "Brugge", "Gent"]
    );
    assert_eq!(titles("", "page"), ["Brugge", "Gent"]);
    assert_eq!(
        [
            titles("", "vandalism"),
            titles("", "wikidata"),
            titles("", "translation")
        ],
        [["Tram"], ["Q1"], ["Gent (stad)"]]
    );
    assert_eq!(titles(" gent ", "page"), ["Gent"]);
    assert!(titles("", "sentence").is_empty());
    // A sentence and an article keep the wiki they were published on; Wikidata has no wiki.
    d.0.execute_batch("INSERT INTO item(page_id,title,category,sentence,paragraph,signal,anchor,score,status,revision,wiki) VALUES(1,'Ghent','A','x','x','x','x',1,'published',5,'en.wikipedia.org'),(2,'Aalst','A','x','x','x','x',1,'published',6,'nl.wikipedia.org');
            UPDATE publication SET wiki='de.wikipedia.org'").unwrap();
    let wikis = |kind: &str| {
        let mut r: Vec<_> = log_lines(&d.0, "nl.wikipedia.org", "", kind)
            .unwrap()
            .into_iter()
            .map(|r| (r.title, r.wiki))
            .collect();
        r.sort();
        r
    };
    let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(
        wikis("sentence"),
        [pair("Aalst", ""), pair("Ghent", "en.wikipedia.org")]
    );
    assert_eq!(
        [wikis("translation"), wikis("wikidata")],
        [[pair("Gent (stad)", "de.wikipedia.org")], [pair("Q1", "")]]
    );
    // Only another wiki than your own is named.
    let r = log_lines(&d.0, "nl.wikipedia.org", "", "page").unwrap();
    assert_eq!(
        r.iter()
            .map(|r| (r.wiki.as_str(), r.reverted))
            .collect::<Vec<_>>(),
        [("", true), ("en.wikipedia.org", false)]
    );
}
#[test]
fn the_whole_log_goes_into_the_table() {
    let d = tables();
    d.0.execute_batch("INSERT INTO task(id,name,config,wiki) VALUES(1,'T','{}','en.wikipedia.org');
            INSERT INTO page(task_id,title,status,summary,changed,new_revision,account) VALUES(1,'=Coffee; \"x\"','reverted','@é','2026-01-02 10:00:00',7,'Ann');
            INSERT INTO publication(translation,title,summary,time) VALUES(-1,'Q1','label','2026-01-01 10:00:00');
            WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM n WHERE x<700) INSERT INTO page(task_id,title,status,changed) SELECT 1,'Tea '||x,'published','2025-01-01 10:00:00' FROM n").unwrap();
    let home = "en.wikipedia.org";
    let table =
        |find: &str, kind: &str| log_table(&lines(&d.0, home, find, kind, -1).unwrap(), home);
    assert_eq!(log_lines(&d.0, home, "", "").unwrap().len(), 500);
    let all = table("", "");
    assert_eq!(all.lines().count(), 703);
    assert_eq!(
        all.lines().take(3).collect::<Vec<_>>(),
        [
            "\u{feff}time_utc;wiki;title;type;summary;revision;account;reverted",
            r#""2026-01-02 10:00:00";"en.wikipedia.org";"'=Coffee; ""x""";"edit";"'@é";"7";"Ann";"yes""#,
            r#""2026-01-01 10:00:00";"www.wikidata.org";"Q1";"wikidata";"label";"";"";"no""#
        ]
    );
    // The search and the type count here too.
    assert_eq!(table("tea 70", "page").lines().count(), 3);
    assert_eq!(table("tea", "wikidata").lines().count(), 1);
}
#[test]
fn recently_published_has_wikidata_too() {
    let d = tables();
    d.0.execute_batch("INSERT INTO task(id,name,config,wiki,single) VALUES(1,'T','{}','en.wikipedia.org',0),(2,'','{}','en.wikipedia.org',1),(3,'','{}','nl.wikipedia.org',1);
            INSERT INTO page(task_id,title,status,summary,changed) VALUES(1,'Bot','published','x','2026-01-09 10:00:00'),(2,'Coffee','published','x','2026-01-02 10:00:00'),(2,'Tea','ready','x','2026-01-03 10:00:00'),(3,'Koffie','published','x','2026-01-04 10:00:00');
            INSERT INTO publication(translation,title,summary,time,reverted,wiki) VALUES(-1,'Q1','new','2026-01-06 10:00:00',0,''),(-1,'Q1','old','2026-01-01 10:00:00',0,''),(-1,'Q2','x','2026-01-07 10:00:00',1,''),(3,'Milk','x','2026-01-05 10:00:00',0,'');").unwrap();
    let on = |wiki: &str| {
        let r = recent_lines(&d.0, "en.wikipedia.org", wiki).unwrap();
        r.into_iter().map(|r| (r.title, r.item)).collect::<Vec<_>>()
    };
    let row = |t: &str, item: bool| (t.to_string(), item);
    assert_eq!(
        on("en.wikipedia.org"),
        [row("Q1", true), row("Milk", false), row("Coffee", false)]
    );
    assert_eq!(
        on("nl.wikipedia.org"),
        [row("Q1", true), row("Koffie", false)]
    );
    // Many newer pages do not push out Wikidata.
    d.0.execute_batch("INSERT INTO page(task_id,title,status,summary,changed) VALUES(3,'A','published','x','2026-01-11 10:00:00'),(3,'B','published','x','2026-01-12 10:00:00'),(3,'C','published','x','2026-01-13 10:00:00'),(3,'D','published','x','2026-01-14 10:00:00'),(3,'E','published','x','2026-01-15 10:00:00');").unwrap();
    assert_eq!(
        on("nl.wikipedia.org"),
        [
            row("E", false),
            row("D", false),
            row("C", false),
            row("B", false),
            row("Q1", true)
        ]
    );
}
#[test]
fn renaming_an_old_task_keeps_what_is_ready() {
    let d = tables();
    // Stored by a version that knew fewer fields.
    d.0.execute_batch("INSERT INTO task(id,name,config) VALUES(1,'Old','{\"append\":\"x\"}');
            INSERT INTO page(task_id,title,status,draft) VALUES(1,'A','ready',''),(1,'B','skipped',''),(1,'C','ready','mine'),(1,'D','published','');").unwrap();
    let status = || {
        d.0.query_row(
            "SELECT group_concat(status) FROM (SELECT status FROM page ORDER BY id)",
            [],
            |r| r.get::<_, String>(0),
        )
        .unwrap()
    };
    let mut config = task_rows(&d.0, Some(""), "").unwrap().remove(0).config;
    // Also while it runs.
    store_task(&d.0, 1, " New ", &config, true).unwrap();
    assert_eq!(
        (
            task_rows(&d.0, Some(""), "").unwrap()[0].name.as_str(),
            status()
        ),
        ("New", "ready,skipped,ready,published".to_string())
    );
    // A real change calculates again, but not your own text or what is published.
    config.append = "y".into();
    assert!(store_task(&d.0, 1, "No", &config, true).is_err());
    assert_eq!(task_rows(&d.0, Some(""), "").unwrap()[0].name, "New");
    store_task(&d.0, 1, "", &config, false).unwrap();
    assert_eq!(
        (
            task_rows(&d.0, Some(""), "").unwrap()[0].name.as_str(),
            status()
        ),
        ("Unnamed", "waiting,waiting,ready,published".to_string())
    );
}
#[test]
fn a_task_shows_its_first_pages() {
    let d = tables();
    d.0.execute_batch("INSERT INTO task(id,name,config,wiki,single) VALUES(1,'b','{}','w',0),(2,'A','{}','w',0),(3,'c','{}','other',0),(4,'d','{}','w',1);
            INSERT INTO page(task_id,title,status,sequence) VALUES(1,'Last','ready',9),(1,'P','waiting',0),(1,'Q','waiting',0),(1,'First','waiting',-1);").unwrap();
    let r = task_rows(&d.0, Some("w"), "").unwrap();
    assert_eq!(
        r.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
        ["A", "b"]
    );
    assert!(r[0].first.is_empty() && r[0].counts.is_empty());
    assert_eq!(
        (
            r[1].first.join(","),
            r[1].counts["waiting"],
            r[1].counts["ready"]
        ),
        ("First,P,Q".to_string(), 3, 1)
    );
    // The list with the tasks of every wiki; the home wiki needs no name.
    let all = task_rows(&d.0, None, "w").unwrap();
    assert_eq!(
        all.iter()
            .map(|t| (t.name.as_str(), t.wiki.as_str()))
            .collect::<Vec<_>>(),
        [("A", ""), ("b", ""), ("c", "other")]
    );
}
#[test]
fn one_summary_for_the_whole_edit() {
    let reasons = ["a".to_string(), "b".to_string()];
    let v = json!({"edits": [{}, {}], "summary": " Coördinaten\ngelijkgetrokken. "});
    assert_eq!(ai_summary(&v, 2, &reasons), ["Coördinaten gelijkgetrokken"]);
    assert_eq!(ai_summary(&v, 1, &reasons[..1]), ["a"]);
    assert_eq!(
        ai_summary(&json!({"edits": [{}, {}]}), 2, &reasons),
        ["a", "b"]
    );
}
#[test]
fn an_edit_summary_is_one_line_that_fits() {
    assert_eq!(one_line(&json!(" Links\n fixed "), 480), "Links fixed");
    assert_eq!(one_line(&json!("é".repeat(500)), 480).chars().count(), 480);
    assert_eq!(one_line(&json!(null), 480), "");
}
#[test]
fn a_long_conversation_keeps_its_newest_part() {
    let turn = |n: usize| json!({"editor": n, "you": "x".repeat(15_000)});
    assert_eq!(
        recent((1..=4).map(turn).collect())
            .iter()
            .map(|t| t["editor"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [3, 4]
    );
    assert!(recent(vec![]).is_empty());
}
#[tokio::test]
async fn says_whether_the_quote_is_on_the_page() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let s = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", s.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((mut c, _)) = s.accept().await {
            let _ = c.read(&mut [0; 2048]).await;
            let h = "<p>Het ministerie werd in 1884 opgericht door de regering.</p>";
            let _ = c.write_all(format!("HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{h}", h.len()).as_bytes()).await;
        }
    });
    let edit = |old: &str, n: u8| json!({"old": old, "updated": format!("{old}<ref>{{{{Citeer web |url={base}/{n} |titel=T}}}}</ref>"), "reason": "bron"});
    let v = json!({"edits": [edit("aa", 1), edit("bb", 2), edit("cc", 3)], "sources": [{"url": format!("{base}/1"), "quote": "werd in 1884 opgericht"}, {"url": format!("{base}/2"), "quote": "werd in 1950 weer afgeschaft"}]});
    let mut u = rules::Outcome {
        text: "aa bb cc".into(),
        ..Default::default()
    };
    let mut done = process_ai(&mut u, &v, &[]);
    check_quotes(&mut u, &mut done, &v, true).await;
    let note = |n: usize| done[n]["notes"][0].as_str().unwrap().to_string();
    assert_eq!(note(0), format!("This quote is on the source page: \"werd in 1884 opgericht\" Check whether it supports the text: {base}/1"));
    assert!(
        note(1).starts_with("The quote of the AI is not confirmed (")
            && note(1).ends_with(&format!(": {base}/2"))
    );
    assert_eq!(
        note(2),
        format!("The AI added a URL. Open and check it: {base}/3")
    );
    assert_eq!(u.notes, [note(0), note(1), note(2)]);
}
#[tokio::test]
async fn an_edit_with_an_invented_address_is_left_out() {
    // The app never opens addresses on this computer, so there is no page. The editor gave the second one.
    let v = json!({"edits": [{"old": "a", "updated": "a<ref>[https://localhost/x X]</ref>", "reason": "r"}, {"old": "b", "updated": "b<ref>[https://localhost/given X]</ref>", "reason": "r"}, {"old": "c", "updated": "d", "reason": "r"}]});
    let (kept, notes) = without_missing(&v, "a b c", "use https://localhost/given", false).await;
    assert_eq!(
        kept["edits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["old"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["b", "c"]
    );
    assert_eq!(notes, ["The app found no page at this address, so the edit of the AI was not used: https://localhost/x"]);
}
#[test]
fn the_ai_adds_no_superfluous_spaces() {
    let mut u = rules::Outcome {
        text: "Een zin. En nog  een. ".into(),
        ..Default::default()
    };
    let v = json!({"edits": [{"old": "Een zin.", "updated": "Een  zin \nerbij.", "reason": "r"}, {"old": "nog  een. ", "updated": "nog  twee. ", "reason": "r"}]});
    let edits = process_ai(&mut u, &v, &[]);
    assert_eq!(edits.len(), 2);
    assert_eq!(u.text, "Een zin\nerbij. En nog  twee. ");
}
#[tokio::test]
async fn warns_about_an_address_without_a_page() {
    let said = "See [a](https://localhost/a_(b)), **https://localhost/c**. Also https://localhost/given and https://web.archive.org/web/2020/http://x.org.";
    let notes = missing_notes(said, "https://localhost/given", false).await;
    let note = |u: &str| {
        format!("The AI gives an address where the app found no page. Do not use it: https://localhost/{u}")
    };
    assert_eq!(notes, [note("a_(b)"), note("c")]);
}
#[test]
fn names_the_urls_the_ai_added() {
    assert_eq!(
        new_urls(
            "[http://a.be x]",
            "[http://a.be x]<ref>{{Citeer web |url=https://b.be/1|titel=B}} https://b.be/1</ref>"
        ),
        ["https://b.be/1"]
    );
    assert_eq!(
        new_urls(
            "[http://a.be x]",
            "[https://web.archive.org/web/1/http://a.be x]"
        ),
        ["https://web.archive.org/web/1/http://a.be"]
    );
    assert!(new_urls("https://a.be", "zie https://a.be").is_empty());
    // The address was in the archive link already.
    let old = "<ref>https://web.archive.org/web/2010/http://a.be/x</ref>";
    let new = "{{Citeer web |url=http://a.be/x |archiefurl=https://web.archive.org/web/2010/http://a.be/x}} http://a.be/y";
    assert_eq!(new_urls(old, new), ["http://a.be/y"]);
}
#[test]
fn a_copy_with_a_made_up_date_is_another_copy() {
    let at = |d: &str, u: &str| format!("https://web.archive.org/web/{d}/{u}");
    let asked = at("20140924173330", "http://www.vim.be/");
    for (shown, expected) in [
        (asked.clone(), true),
        (at("20140924173330", "http://www.vim.be:80/"), true),
        (at("20150101000000", "http://www.vim.be/"), false),
        (at("20150101000000", "https://vim.be"), false),
        // It was a redirect when it was saved.
        (at("20140924173335", "http://www.vim.be/home"), true),
        ("https://web.archive.org/".into(), false),
    ] {
        assert_eq!(same_copy(&asked, &shown), expected, "{shown}");
    }
    assert!(!same_copy("https://archive.ph/x", "https://archive.ph/x"));
}
#[tokio::test]
#[ignore = "asks the real Internet Archive"]
async fn live_archive_links() {
    let real = "https://web.archive.org/web/20140924173330/http://www.vim.be/";
    let made_up = "https://web.archive.org/web/20140101000000/http://www.vim.be/";
    let text = format!("Zie [archief]({real}) en {made_up}.");
    assert_eq!(existing_archives(&text, "", false).await, [real]);
}
#[test]
fn archive_links_are_never_made_up() {
    let real = "https://web.archive.org/web/20261223000000/http://a.be/x";
    let edit = |url: &str| json!({"edits": [{"old": "BRON", "updated": format!("{{{{Citeer web|url=http://a.be/x|archiefurl={url}|archiefdatum=2026-12-23}}}}"), "reason": "r"}], "comment": ""});
    let run = |v: &Value, archives: &[String]| {
        let mut u = rules::Outcome {
            text: "BRON https://web.archive.org/web/1/http://c.be".into(),
            ..Default::default()
        };
        (process_ai(&mut u, v, archives).len(), u.notes)
    };
    assert_eq!(run(&edit(real), &[real.into()]).0, 1);
    assert_eq!(
        run(&edit("https://web.archive.org/web/1/http://c.be"), &[]).0,
        1
    );
    let (n, notes) = run(
        &edit(real),
        &["https://web.archive.org/web/20261223000001/http://a.be/x".into()],
    );
    assert!(
        n == 0 && notes[0].ends_with(&format!("was left out: {real}")),
        "{notes:?}"
    );
    assert!(run(
        &json!({"edits": [], "comment": format!("Zie [archief]({real}).")}),
        &[]
    )
    .1[0]
        .ends_with(real));
    assert!(run(
        &json!({"edits": [], "comment": format!("Zie [archief]({real}).")}),
        &[real.into()]
    )
    .1
    .is_empty());
    assert_eq!(
        given_archives(&[&format!("gebruik {real} en http://b.be")]),
        [real]
    );
}
#[test]
fn ai_changes_only_unambiguous() {
    let mut u = rules::Outcome {
        text: "a b a c".into(),
        ..Default::default()
    };
    let done = process_ai(
        &mut u,
        &json!({"edits": [{"old": "a", "updated": "x", "reason": "r"}, {"old": "b", "updated": "in 2020", "reason": "year"}]}),
        &[],
    );
    assert_eq!(u.text, "a in 2020 a c");
    assert_eq!(u.actions, ["year"]);
    assert_eq!(u.notes.len(), 2);
    // The editor decides per edit, so each one carries its own reason and warnings.
    assert_eq!(
        done,
        [
            json!({"old": "b", "updated": "in 2020", "reason": "year", "notes": [u.notes[1]], "point": 0})
        ]
    );
}
#[test]
fn large_lists_stay_fast() {
    let mut d = crate::db::Db::open(std::path::Path::new(":memory:")).unwrap();
    let titles: Vec<String> = (0..60_000)
        .map(|n| format!("Titel {}", n * 7919 % 60_000))
        .collect();
    let since = std::time::Instant::now();
    assert_eq!(add_titles(&mut d.0, 1, &titles).unwrap(), 60_000);
    sort(&mut d.0, 1).unwrap();
    let first = |d: &crate::db::Db| {
        d.0.query_row(
            "SELECT group_concat(title) FROM (SELECT title FROM page ORDER BY sequence,id LIMIT 2)",
            [],
            |r| r.get::<_, String>(0),
        )
        .unwrap()
    };
    assert_eq!(first(&d), "Titel 0,Titel 1");
    reverse(&d.0, 1).unwrap();
    assert_eq!(first(&d), "Titel 9999,Titel 9998");
    let ids: Vec<i64> = (1..=60_000).collect();
    assert_eq!(
        (take_out(&d.0, &ids).unwrap(), put_back(&d.0, 1).unwrap()),
        (60_000, 60_000)
    );
    // Two seconds or so; when something looks through the whole list for every page it takes minutes.
    assert!(since.elapsed().as_secs() < 40, "{:?}", since.elapsed());
    println!("{:?}", since.elapsed());
}

fn version(rev: i64, user: &str, text: Option<&str>) -> crate::wiki::Version {
    crate::wiki::Version {
        rev,
        first: rev == 1,
        user: user.into(),
        time: String::new(),
        summary: String::new(),
        text: text.map(String::from),
    }
}
#[test]
fn the_ai_sees_what_the_last_user_removed() {
    let t = super::past::turns(&[
        version(4, "Bea", Some("Een\nVier")),
        version(3, "Bea", Some("Een\nTwee")),
        version(2, "An", Some("Een\nTwee\nDrie<ref>x</ref>")),
        version(1, "Cis", Some("Een")),
    ]);
    // Two edits in a row by one user count as one.
    assert_eq!(t.len(), 3);
    assert_eq!(t[0]["user"], "Bea");
    assert_eq!(t[0]["edits"].as_array().unwrap().len(), 2);
    assert_eq!(t[0]["removed_lines"], "Twee\nDrie<ref>x</ref>");
    assert_eq!(t[0]["added_lines"], "Vier");
    assert_eq!(t[1]["added_lines"], "Twee\nDrie<ref>x</ref>");
    assert_eq!(t[2]["added_lines"], "Een");
}
#[test]
fn the_ai_is_told_what_it_cannot_see_of_the_history() {
    // The version before the last one shown is unknown, and a hidden text cannot be compared.
    let t = super::past::turns(&[
        version(9, "", Some("a")),
        version(8, "", None),
        version(7, "An", Some("b")),
    ]);
    assert_eq!(t.len(), 3, "hidden users are not taken together");
    assert!(t
        .iter()
        .all(|x| x["changes_unknown"].is_string() && x["removed_lines"].is_null()));
    // A very large edit is cut off visibly, and what no longer fits after it is not passed over in silence.
    let big = "x".repeat(15_000);
    let other = "y".repeat(15_000);
    let t = super::past::turns(&[
        version(3, "C", Some(&big)),
        version(2, "B", Some(&other)),
        version(1, "A", Some("z")),
    ]);
    assert_eq!(t[0]["cut_off"], true);
    assert_eq!(t[0]["removed_lines"].as_str().unwrap().len(), 10_000);
    assert!(t[1]["changes_unknown"].is_string());
}
#[tokio::test]
#[ignore = "reads the real Wikipedia"]
async fn live_history() {
    let w = crate::wiki::Wiki::new("https://nl.wikipedia.org/w/api.php", "").unwrap();
    let title = std::env::var("PAGE").unwrap_or("Hunebed".into());
    println!("{:#}", super::past::page_history(&w, &title).await);
}
/// A wiki other than the Dutch Wikipedia keeps dead links, disambiguation pages and what suits its language.
#[test]
fn a_task_on_another_wiki() {
    let all = Task {
        fixes: rules::fixes::FIXES.iter().map(|x| x.id.into()).collect(),
        dead_links: true,
        dead_links_plain: true,
        ..Default::default()
    };
    let on = |host: &str| {
        let other = crate::db::WikiChoice {
            host: host.into(),
            ..Default::default()
        };
        let settings = crate::db::Settings {
            other: Some(other),
            ..Default::default()
        };
        super::fitting(all.clone(), &settings)
    };
    let de = on("de.wikipedia.org");
    assert!(de.dead_links && de.dead_links_plain && de.dp_skip);
    let has = |t: &Task, id: &str| t.fixes.iter().any(|x| x == id);
    assert!(has(&de, "dates") && has(&de, "ref_list") && !has(&de, "refs_after"));
    let other = on("en.wiktionary.org");
    assert!(has(&other, "dates") && !has(&other, "ref_list") && !has(&other, "links"));
}
#[test]
fn says_why_nothing_changed() {
    use super::compute::unchanged;
    let hits = "Skipped 2 hits in protected text.";
    assert_eq!(unchanged("", &[], "", ""), "No change needed");
    assert_eq!(unchanged("", &[], "", hits), format!("No change. {hits}"));
    assert_eq!(
        unchanged("", &[], "1 links checked.", hits),
        format!("No change. 1 links checked. {hits}")
    );
    assert_eq!(
        unchanged("", &[], "Not checked: a.be", hits),
        format!("No change. Not checked: a.be. {hits}")
    );
    assert_eq!(
        unchanged("fine", &["note".into()], "", hits),
        "No change. AI: fine"
    );
    assert_eq!(unchanged("", &["note".into()], "", hits), "No change. note");
}
