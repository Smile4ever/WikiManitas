//! The test that decides whether the verdict of the AI is in a release. How to use it is in `docs/development.md`,
//! under "Testing the verdict on sources". Both parts read real websites, so they never run by themselves.
use super::*;
use crate::wiki::Wiki;
use std::collections::BTreeMap;
use std::future::Future;
use std::sync::Arc;
use tokio::{sync::Semaphore, task::JoinSet};

const FILE: &str = "../test/claims.json";
/// Per language: so many footnotes, and in so many of them a number is changed.
const EACH: usize = 100;
const CHANGED: usize = 30;

/// Does the same for every one, a few at once: most of the time goes to waiting for websites and for the AI.
async fn each<T: 'static, R: Send + 'static, F: Future<Output = R> + Send + 'static>(
    all: Vec<T>,
    at_once: usize,
    work: impl Fn(T) -> F,
) -> Vec<R> {
    let room = Arc::new(Semaphore::new(at_once));
    let mut set = JoinSet::new();
    for (n, x) in all.into_iter().enumerate() {
        let (room, job) = (room.clone(), work(x));
        set.spawn(async move {
            let _place = room.acquire_owned().await.unwrap();
            (n, job.await)
        });
    }
    let mut out = set.join_all().await;
    out.sort_by_key(|x| x.0);
    out.into_iter().map(|x| x.1).collect()
}

/// One footnote. Whoever reads the source fills in the verdict: yes, partly, no or unclear.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Case {
    language: String,
    article: String,
    sentence: String,
    source: Source,
    /// How the sentence was, if the app changed a number in it.
    was: String,
    verdict: String,
    /// Where the source says it.
    passage: String,
}

/// The same sentence with another number, if the source has that number now.
fn with_other_number(sentence: &str, source: &str) -> Option<String> {
    lazy!(NUMBER, r"\b\d{2,4}\b");
    let foreign = foreign_numbers(source, sentence);
    let m = NUMBER
        .find_iter(sentence)
        .find(|m| !foreign.contains(&m.as_str().to_string()))?;
    let n: u32 = m.as_str().parse().ok()?;
    let other = format!(
        "{}{}{}",
        &sentence[..m.start()],
        n + 3,
        &sentence[m.end()..]
    );
    (!foreign_numbers(source, &other).is_empty()).then_some(other)
}
#[test]
fn changes_a_number_that_the_source_has() {
    let source = "It opened in 1999 with 12 stops.";
    assert_eq!(
        with_other_number("The line has 12 stops.", source).as_deref(),
        Some("The line has 15 stops.")
    );
    assert_eq!(with_other_number("The line has 14 stops.", source), None);
    assert_eq!(with_other_number("The line has stops.", source), None);
}

/// `cargo test --lib collect_claims -- --ignored --nocapture`
#[tokio::test]
#[ignore = "reads real articles and their sources"]
async fn collect_claims() {
    assert!(
        !std::path::Path::new(FILE).exists(),
        "{FILE} is there already. Remove it first if you want another one."
    );
    let mut out: Vec<Case> = vec![];
    for language in ["en", "nl"] {
        let wiki = Wiki::new(&format!("https://{language}.wikipedia.org/w/api.php"), "").unwrap();
        let (mut plain, mut changed) = (0, 0);
        while plain + changed < EACH {
            let titles = wiki.list("random", "", "0", 50, 0, || false).await.unwrap();
            // One per article, so that they are about different subjects.
            let fits = |c: &Claim| {
                c.sources.len() == 1
                    && !c.sources[0].url.is_empty()
                    && (40..400).contains(&c.sentence.chars().count())
            };
            let found: Vec<(String, Claim)> = wiki
                .pages(&titles)
                .await
                .unwrap()
                .into_iter()
                .filter_map(|(_, p)| {
                    let all = claims::every(&p.text, language);
                    Some((p.title, all.into_iter().find(fits)?))
                })
                .collect();
            let read = each(found, 12, |(title, c)| async move {
                let text = read(&c.sources[0]).await.map(|r| r.lines.join("\n"));
                (title, c, text.unwrap_or_default())
            })
            .await;
            for (article, c, text) in read {
                if plain + changed == EACH {
                    break;
                }
                let mut case = Case {
                    language: language.into(),
                    article,
                    sentence: c.sentence.clone(),
                    source: c.sources[0].clone(),
                    ..Default::default()
                };
                match with_other_number(&c.sentence, &text).filter(|_| changed < CHANGED) {
                    Some(other) => {
                        case.was = std::mem::replace(&mut case.sentence, other);
                        changed += 1;
                    }
                    None if plain < EACH - CHANGED => plain += 1,
                    None => continue,
                }
                out.push(case);
            }
            println!("{language}: {plain} as they are, {changed} with another number");
        }
    }
    std::fs::write(FILE, serde_json::to_string_pretty(&out).unwrap()).unwrap();
}

/// `CLAIMS_MODEL=… cargo test --lib judge_claims -- --ignored --nocapture`
#[tokio::test]
#[ignore = "costs tokens"]
async fn judge_claims() {
    let cases: Vec<Case> = serde_json::from_str(&std::fs::read_to_string(FILE).unwrap()).unwrap();
    let judged: Vec<Case> = cases
        .iter()
        .filter(|c| !c.verdict.is_empty())
        .cloned()
        .collect();
    println!(
        "{} of {} footnotes were judged by a person.",
        judged.len(),
        cases.len()
    );
    let mut settings = Settings {
        searches: 0,
        ..Default::default()
    };
    if let Ok(m) = std::env::var("CLAIMS_MODEL") {
        settings.model = m;
    }
    if let Ok(r) = std::env::var("CLAIMS_ROUTE") {
        settings.ai_route = r;
    }
    let ai = Assistant::new(&settings, &std::env::temp_dir()).unwrap();
    let mut table: BTreeMap<(String, String), usize> = BTreeMap::new();
    let ai = Arc::new(ai);
    let answers = each(judged.clone(), 5, move |c| {
        let ai = ai.clone();
        async move {
            let about = About {
                title: &c.article,
                paragraph: "",
            };
            let v = judge(&ai, &c.sentence, &c.source, &about).await;
            (c, v)
        }
    })
    .await;
    for (c, v) in answers {
        let v = v.unwrap();
        if v.verdict != c.verdict {
            println!(
                "{} | person: {} | AI: {} | {}\n  {}\n  {}",
                c.article, c.verdict, v.verdict, v.why, c.sentence, c.source.url
            );
        }
        *table.entry((v.verdict, c.verdict.clone())).or_default() += 1;
    }
    let kinds = ["yes", "partly", "no", "unclear"];
    println!(
        "\n{:<12}{}",
        "AI \\ person",
        kinds.map(|k| format!("{k:>9}")).concat()
    );
    let n = |a: &str, p: &str| {
        table
            .get(&(a.to_string(), p.to_string()))
            .copied()
            .unwrap_or(0)
    };
    for a in kinds {
        println!(
            "{a:<12}{}",
            kinds.map(|p| format!("{:>9}", n(a, p))).concat()
        );
    }
    let wrong: usize = kinds[1..].iter().map(|p| n("yes", p)).sum();
    let unclear: usize = kinds.iter().map(|p| n("unclear", p)).sum();
    println!(
        "\nWrong \"yes\": {wrong} (at most 2). Could not be checked: {unclear} of {}.",
        judged.len()
    );
    println!(
        "{}",
        if judged.len() >= 2 * EACH && wrong <= 2 {
            "Passed: TESTED in claimcheck.rs can be true."
        } else {
            "Not passed."
        }
    );
}

/// `cargo test --lib copied_claims -- --ignored --nocapture`: to see for yourself whether what looks copied is.
#[tokio::test]
#[ignore = "reads the sources of test/claims.json"]
async fn copied_claims() {
    let cases: Vec<Case> = serde_json::from_str(&std::fs::read_to_string(FILE).unwrap()).unwrap();
    let all = each(cases, 12, |c| async move {
        let r = read(&c.source).await.ok()?;
        let found = copied::find(&c.sentence, &r.lines, &r.title);
        Some((c, found))
    })
    .await;
    let read: Vec<_> = all.into_iter().flatten().collect();
    for (c, found) in &read {
        if let Some(f) = found {
            println!(
                "{} | {}\n  yours:  {}\n  theirs: {}",
                c.article, c.source.url, f.yours, f.theirs
            );
        }
    }
    let n = read.iter().filter(|x| x.1.is_some()).count();
    println!("{n} of {} sources that could be read", read.len());
}
