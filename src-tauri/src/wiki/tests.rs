use super::*;
use serde_json::json;
#[test]
fn a_password_does_not_follow_a_redirect() {
    let k = |a: &str, b: &str| kin(&url::Url::parse(a).unwrap(), &url::Url::parse(b).unwrap());
    assert!(
        k("https://wiki.example/w/api.php", "https://wiki.example/x")
            && k(
                "https://be-x-old.wikipedia.org/a",
                "https://be-tarask.wikipedia.org/a"
            )
    );
    assert!(
        !k("https://nl.wikipedia.org/a", "https://evil.example/a")
            && !k("https://nl.wikipedia.org/a", "http://nl.wikipedia.org/a")
            && !k(
                "https://nl.wikipedia.org/a",
                "https://nl.wikipedia.org:8443/a"
            )
    );
}
#[test]
fn categories_below_the_page() {
    let page = json!({"text": "<div lang=\"nl\">t</div>", "categorieshtml": "<div id=\"catlinks\"></div>"});
    assert_eq!(
        with_categories(&page).unwrap(),
        "<div lang=\"nl\">t</div><div id=\"catlinks\"></div>"
    );
    assert_eq!(with_categories(&json!({"text": "t"})).unwrap(), "t");
    assert!(with_categories(&json!({"error": {}})).is_none());
}
#[test]
fn layout_of_the_wiki() {
    let a = style_address(
        "https://ar.wikipedia.org/w/api.php",
        "<div class=\"x\" lang=\"ar\" dir=\"rtl\">t</div>",
        &json!(["ext.cite.styles", "a b&c"]),
    )
    .unwrap();
    assert_eq!(a, "https://ar.wikipedia.org/w/load.php?lang=ar&modules=skins.vector.styles.legacy%7Csite.styles%7Cext.cite.styles&only=styles&skin=vector");
    assert!(style_address("https://x.org/other", "", &json!(null)).is_none());
    assert_eq!(
        full_addresses("a{b:url(/w/i.svg)}c{d:url(\"//u.org/i\")}</style>", &a),
        "a{b:url(https://ar.wikipedia.org/w/i.svg)}c{d:url(\"https://u.org/i\")}<\\/style>"
    );
}
/// A wiki that drops the connection for the first `lost` requests, half an answer for every second one, and then answers `last`.
/// Counts the requests.
async fn shaky(lost: usize, last: &'static str) -> (Wiki, std::sync::Arc<AtomicU32>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let s = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let api = format!("http://{}/w/api.php", s.local_addr().unwrap());
    let asked = std::sync::Arc::new(AtomicU32::new(0));
    let count = asked.clone();
    tokio::spawn(async move {
        while let Ok((mut c, _)) = s.accept().await {
            let (mut all, mut part) = (vec![], [0u8; 4096]);
            loop {
                let n = c.read(&mut part).await.unwrap_or(0);
                all.extend_from_slice(&part[..n]);
                let text = String::from_utf8_lossy(&all).to_lowercase();
                let whole = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                    let size = head
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length: "));
                    body.len() >= size.map_or(0, |x| x.parse().unwrap())
                });
                if n == 0 || whole {
                    break;
                }
            }
            // A connection that the client opened and never used.
            if all.is_empty() {
                continue;
            }
            let n = count.fetch_add(1, SeqCst) as usize;
            let answer = match n {
                n if n >= lost => last,
                n if n % 2 == 1 => "HTTP/1.1 200 OK\r\ncontent-length: 99\r\n\r\n{\"que",
                _ => "",
            };
            let _ = c.write_all(answer.as_bytes()).await;
            let _ = c.shutdown().await;
        }
    });
    (Wiki::new(&api, "").unwrap(), asked)
}
const FINE: &str =
    "HTTP/1.1 200 OK\r\ncontent-length: 11\r\nconnection: close\r\n\r\n{\"good\":1} ";

/// What the wiki answers, as one text.
fn answer(head: &str, body: &str) -> &'static str {
    let size = body.len();
    let all =
        format!("HTTP/1.1 {head}\r\ncontent-length: {size}\r\nconnection: close\r\n\r\n{body}");
    Box::leak(all.into_boxed_str())
}
#[tokio::test]
async fn says_which_errors_go_away() {
    // With an edit, because that is never sent again.
    let edit = [("action", "edit"), ("text", "x"), ("token", "t")];
    for (head, body, away, said) in [
        (
            "502 Bad Gateway",
            "",
            true,
            "Wikipedia returned HTTP 502 Bad Gateway",
        ),
        (
            "404 Not Found",
            "",
            false,
            "Wikipedia returned HTTP 404 Not Found",
        ),
        ("200 OK", "<html>", true, "Unreadable answer from Wikipedia"),
    ] {
        let (w, _) = shaky(0, answer(head, body)).await;
        let e = w.question(&edit, true).await.unwrap_err();
        assert_eq!((e.wiki_is_away(), e.to_string().as_str()), (away, said));
    }
}
#[tokio::test]
async fn says_when_the_session_has_expired_or_the_edit_is_refused() {
    let login = [("action", "edit"), ("assert", "user")];
    let (mut w, _) = shaky(0, answer("401 Unauthorized", "")).await;
    w.bearer = Some("x".into());
    let e = w.question(&login, true).await.unwrap_err();
    assert_eq!(e, Error::session_expired());
    let body = r#"{"error":{"code":"assertuserfailed","info":"Why"}}"#;
    let (w, _) = shaky(0, answer("200 OK", body)).await;
    let e = w.own(&[("action", "query")], ["", ""]).await.unwrap_err();
    assert_eq!(e, Error::session_expired());
    // A refusal is certain: nothing was saved, and logging in again does not help.
    let e = save::not_saved("Why");
    assert!(e.is(Kind::NotSaved) && !e.wiki_is_away());
    assert_eq!(e, "Not saved: Why");
}
#[tokio::test]
async fn silence_is_something_else_than_no_connection() {
    let s = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}/", s.local_addr().unwrap());
    let http = Client::builder().timeout(Duration::from_millis(100));
    let r = http.build().unwrap().get(address).send().await;
    let e = unreachable(r.unwrap_err());
    assert!(e.is(Kind::WikiSilent) && e.wiki_is_away());
    assert_eq!(e, "Wikipedia does not answer. Try again in a moment.");
}
// One test, because "Stop" counts for every request in this process.
#[tokio::test]
async fn a_lost_connection() {
    let ask = [("action", "query")];
    let edit = [("action", "edit"), ("text", "x"), ("token", "t")];
    // Reading goes on by itself, whichever way the question is sent.
    for post in [false, true] {
        let (w, asked) = shaky(3, FINE).await;
        assert_eq!(w.question(&ask, post).await.unwrap()["good"], 1);
        assert_eq!(asked.load(SeqCst), 4);
    }
    // But not for ever.
    let (w, asked) = shaky(99, FINE).await;
    assert!(w.question(&ask, false).await.is_err());
    assert_eq!(asked.load(SeqCst), 4);
    // What may have been processed is sent once, also when only the answer is lost.
    for lost in [1, 2] {
        let (w, asked) = shaky(lost, FINE).await;
        if lost == 2 {
            let _ = w.question(&[("action", "login")], true).await;
        }
        let before = asked.load(SeqCst);
        assert!(w.question(&edit, true).await.is_err());
        assert_eq!(asked.load(SeqCst), before + 1);
    }
    // Nobody listens at all.
    let gone = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let api = format!("http://{}/w/api.php", gone.local_addr().unwrap());
    drop(gone);
    let r = Wiki::new(&api, "").unwrap().question(&ask, false).await;
    assert_eq!(r.unwrap_err(), Error::no_connection());
    // "Stop" ends the wait, and an earlier one does not count.
    let (w, asked) = shaky(
        0,
        "HTTP/1.1 429 X\r\nretry-after: 50\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
    )
    .await;
    stop_waiting();
    let began = Instant::now();
    let (r, ()) = tokio::join!(w.question(&ask, false), async {
        tokio::time::sleep(Duration::from_millis(400)).await;
        stop_waiting();
    });
    assert!(r.is_err() && asked.load(SeqCst) == 1);
    let took = began.elapsed();
    assert!(took > Duration::from_millis(350) && took < Duration::from_secs(20));
}
#[test]
fn only_what_cannot_change_anything_is_sent_again() {
    assert!(only_reads(&[("action", "query"), ("meta", "tokens")]));
    assert!(only_reads(&[("action", "wbgetentities"), ("ids", "Q1")]));
    for a in [
        "edit",
        "login",
        "move",
        "purge",
        "thank",
        "wbeditentity",
        "echomarkread",
    ] {
        assert!(!only_reads(&[("action", a)]), "{a}");
    }
    assert!(!only_reads(&[("action", "query"), ("token", "t")]) && !only_reads(&[]));
}
#[test]
fn names_the_app_in_what_is_saved() {
    fn edit(s: &str) -> Option<String> {
        named(&[("action", "edit"), ("summary", s)]).map(|x| x.1)
    }
    assert_eq!(edit("typo #AI").unwrap(), "typo #AI via WikiManitas");
    assert_eq!(edit("").unwrap(), "via WikiManitas");
    // Once is enough, and what the wiki would cut off stays as it is.
    assert_eq!(edit("Reverted own edit, via WikiManitas"), None);
    assert!(edit(&"é".repeat(484)).unwrap().chars().count() == 500);
    assert_eq!(edit(&"é".repeat(485)), None);
    let undo = |s| named(&[("action", "edit"), ("undo", "5"), ("summary", s)]);
    assert!(undo("").is_none() && undo("vandalism").is_some());
    let moved = named(&[("action", "move"), ("reason", "typo")]).unwrap();
    assert_eq!(moved, ("reason", "typo via WikiManitas".into()));
    // The wiki writes its own summary, or there is none.
    assert!(named(&[("action", "edit"), ("section", "new")]).is_none());
    assert!(named(&[("action", "query"), ("summary", "x")]).is_none());
}
