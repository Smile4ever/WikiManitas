//! Archiving a user talk page by year: whole topics go to a page below it, one for each year. The year of a topic is
//! that of its last comment. The archive is saved first, so nothing is ever lost if it stops halfway.
use crate::aitools::headings;
use crate::error::{Error, Kind};
use crate::preferences::account;
use crate::state::AppState;
use crate::talk::one_title;
use crate::talktext::{blanked, moments, plain, signature};
use crate::wiki::{Storage, Wiki};
use crate::{scan, Res};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use tauri::State;

/// What the year is called in the name of an archive.
const YEAR: &str = "%%year%%";

/// A topic with everything below it, up to the next one.
#[derive(Debug, PartialEq)]
struct Block {
    from: usize,
    end: usize,
    heading: String,
    /// None if no comment in it has a time.
    year: Option<i32>,
    /// A box or table begins or ends outside the topic, so moving it would break the page.
    open: bool,
}

/// The years of the times in a text, also when a template puts the name before them.
fn last_year(text: &str) -> Option<i32> {
    let years = |stamp: &str| {
        let mut all = vec![];
        let mut run = String::new();
        for c in stamp.chars().chain([' ']) {
            match digit(c) {
                Some(d) => run.push(d),
                None => {
                    if run.len() == 4 {
                        all.extend(
                            run.parse::<i32>()
                                .ok()
                                .filter(|y| (2001..=2100).contains(y)),
                        );
                    }
                    run.clear();
                }
            }
        }
        all
    };
    text.lines()
        .flat_map(|l| {
            let mut all: Vec<i32> = moments()
                .find_iter(l)
                .flat_map(|m| years(m.as_str()))
                .collect();
            // A template for who forgot to sign.
            all.extend(signature(l, &[]).iter().flat_map(|s| years(&s.1)));
            all
        })
        .max()
}
/// Also the digits of Arabic, Persian, Hindi and Bengali.
fn digit(c: char) -> Option<char> {
    let n = match c {
        '0'..='9' => return Some(c),
        '٠'..='٩' => c as u32 - '٠' as u32,
        '۰'..='۹' => c as u32 - '۰' as u32,
        '०'..='९' => c as u32 - '०' as u32,
        '০'..='৯' => c as u32 - '০' as u32,
        _ => return None,
    };
    char::from_digit(n, 10)
}
fn is_open(text: &str) -> bool {
    lazy!(BEGIN, r"(?m)^[ \t:*#]*\{\|");
    lazy!(END, r"(?m)^[ \t:*#]*\|\}(?:[^}]|$)");
    lazy!(DIV, r"(?i)<(?:div|table)\b(?:[^<>]*[^<>/])?>");
    lazy!(DIV_END, r"(?i)</(?:div|table)\s*>");
    let n = |r: &regex::Regex| r.find_iter(text).count();
    n(&BEGIN) != n(&END)
        || n(&DIV) != n(&DIV_END)
        || text.matches("{{").count() != text.matches("}}").count()
}

/// The topics of the page. What is above the first one is not among them.
fn blocks(text: &str) -> Vec<Block> {
    lazy!(TOP, r"(?m)^=[^=\n](?:[^\n]*[^=\n])?=[ \t]*\r?$");
    let text = &blanked(text);
    let all = headings(text);
    // A heading of the highest level stays, and ends the topic above it.
    let mut ends: Vec<usize> = TOP.find_iter(text).map(|m| m.start()).collect();
    let mut begins = vec![];
    for h in &all {
        let inside = begins
            .last()
            .is_some_and(|(b, _): &(usize, &str)| !ends.iter().any(|e| (*b..h.from).contains(e)));
        if h.level == 2 || !inside {
            begins.push((h.from, h.name.as_str()));
        }
    }
    ends.extend(begins.iter().map(|b| b.0));
    ends.push(text.len());
    begins
        .iter()
        .map(|&(from, name)| {
            let end = ends.iter().copied().filter(|e| *e > from).min();
            let end = end.unwrap_or(text.len());
            let part = &text[from..end];
            Block {
                from,
                end,
                heading: plain(name),
                year: last_year(part),
                open: is_open(part),
            }
        })
        .collect()
}

/// The page without these topics, and how many of them are no longer there as they were.
fn without(text: &str, gone: &[&str]) -> (String, usize) {
    let mut gone: Vec<&str> = gone.iter().map(|g| g.trim_end()).collect();
    let (mut out, mut at) = (String::new(), 0);
    for b in blocks(text) {
        if let Some(n) = gone
            .iter()
            .position(|g| *g == text[b.from..b.end].trim_end())
        {
            gone.remove(n);
            out += &text[at..b.from];
            at = b.end;
        }
    }
    out += &text[at..];
    (out.trim_end().to_string(), gone.len())
}

/// The archive with these topics at the end. What is there already, because it stopped halfway before, is not added again.
fn with(archive: &str, new: &[&str]) -> String {
    let there: Vec<&str> = blocks(archive)
        .iter()
        .map(|b| archive[b.from..b.end].trim_end())
        .collect();
    let mut out = archive.trim_end().to_string();
    for t in new
        .iter()
        .map(|t| t.trim_end())
        .filter(|t| !there.contains(t))
    {
        if !out.is_empty() {
            out += "\n\n";
        }
        out += t;
    }
    out
}

/// The list of archives on a page: lines with a link to a page below the talk page. Nothing if it has none, or if it is an
/// archive itself.
fn listed(text: &str, talk: &str) -> Vec<(usize, usize, String)> {
    lazy!(ITEM, r"(?m)^[*#]+[^\n\[]*\[\[:?([^\[\]|#]+)[^\n]*$");
    let text = &blanked(text);
    if blocks(text).iter().any(|b| b.year.is_some()) {
        return vec![];
    }
    let same = |t: &str| t.trim().replace('_', " ");
    let begin = format!("{talk}/");
    ITEM.captures_iter(text)
        .filter_map(|c| {
            let whole = c.get(0)?;
            let title = same(&c[1]);
            let title = match title.strip_prefix('/') {
                Some(rest) => format!("{begin}{}", rest.trim_end_matches('/')),
                None => title,
            };
            title
                .to_lowercase()
                .starts_with(&begin.to_lowercase())
                .then(|| {
                    (
                        whole.start(),
                        whole.start() + whole.as_str().trim_end().len(),
                        title,
                    )
                })
        })
        .collect()
}
/// The list with a line for each new archive, where the newest ones are. Nothing if there is nothing to add.
fn with_lines(text: &str, talk: &str, names: &[String]) -> Option<String> {
    let all = listed(text, talk);
    let (first, last) = (all.first()?, all.last()?);
    let number = |t: &str| -> i64 {
        let digits = t
            .rsplit(|c: char| !c.is_ascii_digit())
            .find(|s| !s.is_empty());
        digits.and_then(|d| d.parse().ok()).unwrap_or(0)
    };
    let newest_first = number(&first.2) > number(&last.2);
    let mut new: Vec<String> = names
        .iter()
        .filter(|n| !all.iter().any(|x| x.2 == format!("{talk}/{n}")))
        .map(|n| format!("* [[{talk}/{n}|{n}]]"))
        .collect();
    if new.is_empty() {
        return None;
    }
    Some(if newest_first {
        new.reverse();
        let (a, b) = text.split_at(first.0);
        format!("{a}{}\n{b}", new.join("\n"))
    } else {
        let (a, b) = text.split_at(last.1);
        format!("{a}\n{}{b}", new.join("\n"))
    })
}

/// "Archiving" in the language of the wiki, for the edit summaries.
fn word(language: &str) -> &'static str {
    match language {
        "nl" => "Archivering",
        "de" => "Archivierung",
        "fr" => "Archivage",
        "es" => "Archivado",
        "it" => "Archiviazione",
        "pt" => "Arquivamento",
        "pl" => "Archiwizacja",
        "sv" => "Arkivering",
        "ru" => "Архивирование",
        "uk" => "Архівування",
        "id" => "Pengarsipan",
        "vi" => "Lưu trữ",
        "ja" => "過去ログ化",
        "zh" => "存档",
        "ar" | "arz" => "أرشفة",
        "fa" => "بایگانی",
        "hi" => "पुरालेखन",
        "bn" => "আর্কাইভ করা",
        "ur" => "وثق بندی",
        _ => "Archiving",
    }
}
/// Which archives the topics went to, as far as it fits in a summary.
fn removed(word: &str, talk: &str, names: &[String]) -> String {
    let links: Vec<String> = names
        .iter()
        .map(|n| format!("[[{talk}/{n}|{n}]]"))
        .collect();
    let all = format!("{word}: {}", links.join(", "));
    if all.chars().count() <= 450 {
        return all;
    }
    let (first, last) = (&links[0], &links[links.len() - 1]);
    format!("{word}: {first} – {last}")
}

/// The name of each archive, below the talk page.
fn named(name: &str, talk: &str, years: impl Iterator<Item = i32>) -> Res<Vec<(i32, String)>> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let wrong = name.contains(['#', '<', '>', '[', ']', '|', '{', '}', '_', ':'])
        || name
            .split('/')
            .any(|p| p.trim().is_empty() || p.trim().chars().all(|c| c == '.'))
        || name.contains("~~~");
    if wrong || !name.contains(YEAR) {
        return Err("The name of the archives must contain %%year%%, and no signs that a title cannot have.".into());
    }
    let all: Vec<_> = years
        .map(|y| (y, name.replace(YEAR, &y.to_string())))
        .collect();
    // The limit of MediaWiki, in bytes.
    if all.iter().any(|(_, n)| talk.len() + 1 + n.len() > 250) {
        return Err("The name of the archives is too long.".into());
    }
    Ok(all)
}

const CHANGED: &str = "The talk page was changed in the meantime. Look at the list again.";
const NOT_HERE: &str = "You can only archive the talk page of a user by year.";

/// The title as the wiki writes it, if this can be archived.
async fn user_talk(w: &Wiki, page: &str) -> Res<String> {
    let p = w.talk_page(page).await?;
    if p.space != 3 || !p.wikitext || p.missing || p.title.contains('/') {
        return Err(NOT_HERE.into());
    }
    Ok(p.title)
}
async fn text_of(w: &Wiki, title: &str) -> Res<Option<crate::wiki::Page>> {
    let all = w.pages(&[title.to_string()]).await?;
    Ok(all.into_iter().next().map(|x| x.1))
}

/// The topics with their year. Nothing is saved. `overview`: the page that lists the archives, if there is one.
#[tauri::command]
pub async fn talk_years(
    state: State<'_, AppState>,
    wiki: String,
    page: String,
    overview: String,
) -> Res<Value> {
    let settings = state.db().settings()?.for_wiki(&wiki)?.as_main_account();
    let page = one_title(&page)?;
    let mut again = true;
    loop {
        let w = state.logged_in(&settings).await?;
        let r = async {
            let title = user_talk(&w, &page).await?;
            let p = text_of(&w, &title).await?.ok_or(NOT_HERE)?;
            let list = match overview.is_empty() {
                true => None,
                false => text_of(&w, &overview).await?,
            };
            let topics: Vec<Value> = blocks(&p.text)
                .iter()
                .map(|b| json!({"heading": b.heading, "year": b.year, "open": b.open}))
                .collect();
            Ok::<_, Error>(
                json!({"title": title, "revision": p.revision, "now": crate::days::year(), "topics": topics,
                "listed": list.is_some_and(|l| !listed(&l.text, &title).is_empty())}),
            )
        };
        match r.await {
            Err(e) if e.is(Kind::SessionExpired) && again => {
                again = false;
                state.session.lock().await.clear();
            }
            r => return r,
        }
    }
}

/// Moves these topics, by their number, to the archive of their year.
#[tauri::command]
pub async fn talk_archive(
    state: State<'_, AppState>,
    wiki: String,
    page: String,
    revision: i64,
    topics: Vec<usize>,
    name: String,
    overview: String,
) -> Res<String> {
    let settings = state.db().settings()?.for_wiki(&wiki)?.as_main_account();
    let page = one_title(&page)?;
    if topics.is_empty() {
        return Err("Choose at least one topic.".into());
    }
    named(&name, &page, [2001].into_iter())?;
    if settings.testmode {
        return Ok("Test mode: nothing was archived.".into());
    }
    let word = word(crate::customs::language(&settings.host()));
    let own = account(&settings);
    let _slot = state.saving.lock().await;
    let mut again = true;
    loop {
        let w = state.logged_in(&settings).await?;
        let r = archive(&w, &page, revision, &topics, &name, &overview, word, &own);
        match r.await {
            // What is in an archive already is not added twice.
            Err(e) if e.is(Kind::SessionExpired) && again => {
                again = false;
                state.session.lock().await.clear();
            }
            r => return r,
        }
    }
}
#[allow(clippy::too_many_arguments)]
async fn archive(
    w: &Wiki,
    page: &str,
    revision: i64,
    topics: &[usize],
    name: &str,
    overview: &str,
    word: &str,
    own: &str,
) -> Res<String> {
    let talk = user_talk(w, page).await?;
    let p = text_of(w, &talk).await?.ok_or(NOT_HERE)?;
    if p.revision != revision {
        return Err(CHANGED.into());
    }
    let all = blocks(&p.text);
    let now = crate::days::year();
    let mut years: BTreeMap<i32, Vec<&str>> = BTreeMap::new();
    let mut numbers = topics.to_vec();
    numbers.sort_unstable();
    numbers.dedup();
    for n in numbers {
        let b = all.get(n).ok_or(CHANGED)?;
        let year = b.year.filter(|y| *y < now).ok_or(CHANGED)?;
        years.entry(year).or_default().push(&p.text[b.from..b.end]);
    }
    let names = named(name, &talk, years.keys().copied())?;
    let titles: Vec<String> = names.iter().map(|(_, n)| format!("{talk}/{n}")).collect();
    if titles
        .iter()
        .any(|t| t.to_lowercase() == overview.to_lowercase())
    {
        return Err("The archive cannot have the name of the page that lists the archives.".into());
    }
    for (title, new) in titles.iter().zip(years.values()) {
        to_archive(w, title, new, &format!("{word}: [[{talk}]]")).await?;
    }
    let names: Vec<String> = names.into_iter().map(|(_, n)| n).collect();
    let moved: Vec<&str> = years.values().flatten().copied().collect();
    let changed = from_talk(
        w,
        p.id,
        &talk,
        &p,
        &moved,
        &removed(word, &talk, &names),
        own,
    )
    .await?;
    let mut said = vec![format!(
        "Archived {} topics in {} pages.",
        moved.len() - changed,
        names.len()
    )];
    if changed > 0 {
        said.push(format!(
            "Because {changed} topics changed meanwhile, the talk page still has them too."
        ));
    }
    // The topics are safe by now, so this is no reason to call it a failure.
    if !overview.is_empty() && to_list(w, overview, &talk, &names, word).await.is_err() {
        said.push(format!(
            "The list on {overview} could not be updated. Add the archives there yourself."
        ));
    }
    Ok(said.join(" "))
}
/// Puts the topics in the archive, and makes it if it does not exist. If somebody was just ahead, once more.
async fn to_archive(w: &Wiki, title: &str, new: &[&str], summary: &str) -> Res<()> {
    let mut why = String::new();
    for _ in 0..2 {
        let r = match text_of(w, title).await? {
            None => w.make_page(title, &with("", new), summary, false).await?.1,
            Some(p) if scan::is_redirect(&p.text) => {
                return Err(
                    format!("{title} is a redirect. Choose another name for the archives.").into(),
                )
            }
            Some(p) => {
                let all = with(&p.text, new);
                if all == p.text.trim_end() {
                    return Ok(());
                }
                w.edit_page(p.id, p.revision, &all, summary, false, false)
                    .await?
            }
        };
        match r {
            Storage::Succeeded(_) => return Ok(()),
            Storage::Conflict(x) => why = x,
        }
    }
    Err(format!("{title} was not saved, and nothing was removed from the talk page. {why}").into())
}
/// Takes the topics off the talk page. Who wrote there in the meantime keeps their words: a topic that changed stays.
async fn from_talk(
    w: &Wiki,
    id: i64,
    talk: &str,
    first: &crate::wiki::Page,
    moved: &[&str],
    summary: &str,
    own: &str,
) -> Res<usize> {
    let (mut text, mut revision) = (first.text.clone(), first.revision);
    let mut why = String::new();
    for _ in 0..3 {
        let (rest, changed) = without(&text, moved);
        if changed == moved.len() {
            return Ok(changed);
        }
        match w
            .edit_page(id, revision, &rest, summary, false, false)
            .await
        {
            Ok(Storage::Succeeded(_)) => return Ok(changed),
            Ok(Storage::Conflict(x)) => why = x,
            Err(e) if e.is(Kind::SessionExpired) => return Err(e),
            Err(e) => {
                // Without an answer it can be saved after all.
                if let Ok((now, who, said)) = w.last_revision(talk).await {
                    if now != revision && who == own && said == summary {
                        return Ok(changed);
                    }
                }
                why = e.to_string();
                break;
            }
        }
        let p = text_of(w, talk).await?.ok_or(CHANGED)?;
        (text, revision) = (p.text, p.revision);
    }
    Err(format!("The topics are in the archive, but still on the talk page too. Archive them again: nothing is added twice. {why}").into())
}
async fn to_list(w: &Wiki, overview: &str, talk: &str, names: &[String], word: &str) -> Res<()> {
    let Some(p) = text_of(w, overview).await? else {
        return Ok(());
    };
    let Some(all) = with_lines(&p.text, talk, names) else {
        return Ok(());
    };
    match w
        .edit_page(
            p.id,
            p.revision,
            &all,
            &removed(word, talk, names),
            false,
            false,
        )
        .await?
    {
        Storage::Succeeded(_) => Ok(()),
        Storage::Conflict(why) => Err(why.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "{{Welcome}}\n\n== Cup ==\nHot? [[User:An|An]] 10:00, 30 December 2024 (UTC)\n=== Vote ===\n:Yes. {{User:Bo/Signature}} 13 jan 2025 10:05 (CET)\n\n== Tea ==\nNice. [[User:An|An]] 20 okt 2024 11:00 (CEST)\n\n== Empty ==\nNobody signed in 2024.\n== Box ==\n{|\n| x [[User:An|An]] 3 mrt 2024 11:00 (CET)\n\n= Old =\n== Now ==\nHi [[User:An|An]] 31 dec 2024 11:00 (CET)\n:And 1 jan 2027 14:41 (CET)\n";

    fn part(n: usize) -> &'static str {
        let b = &blocks(PAGE)[n];
        &PAGE[b.from..b.end]
    }
    #[test]
    fn the_year_of_the_last_comment() {
        let all = blocks(PAGE);
        let got: Vec<_> = all
            .iter()
            .map(|b| (b.heading.as_str(), b.year, b.open))
            .collect();
        assert_eq!(
            got,
            [
                ("Cup", Some(2025), false),
                ("Tea", Some(2024), false),
                ("Empty", None, false),
                ("Box", Some(2024), true),
                ("Now", Some(2027), false)
            ]
        );
        assert!(!part(3).contains("= Old ="));
    }
    #[test]
    fn years_in_other_languages() {
        for (line, year) in [
            ("[[利用者:An|An]] 2026年5月1日 (金) 10:00 (UTC)", Some(2026)),
            ("[[مستخدم:An|An]] 10:00، 1 مايو 2025 (ت ع م)", Some(2025)),
            ("[[সদস্য:An|An]] ১০:০০, ১ মে ২০২৪ (ইউটিসি)", Some(2024)),
            ("In 2024 (UTC) there was a cup", None),
            ("<!-- 10:00, 1 May 2024 (UTC) -->", None),
        ] {
            let all = blocks(&format!("== A ==\n{line}"));
            assert_eq!(all[0].year, year, "{line}");
        }
    }
    #[test]
    fn what_is_hidden_is_no_topic() {
        assert_eq!(
            blocks("<!--\n== A ==\n-->\n<nowiki>\n== B ==\n</nowiki>\n").len(),
            0
        );
    }
    #[test]
    fn nothing_is_lost() {
        let (rest, changed) = without(PAGE, &[part(0), part(1)]);
        assert_eq!(changed, 0);
        assert!(rest.starts_with("{{Welcome}}\n\n== Empty ==") && rest.ends_with("14:41 (CET)"));
        let archived = with("", &[part(1), part(0)]);
        for line in PAGE.lines().filter(|l| !l.is_empty()) {
            assert!(rest.contains(line) != archived.contains(line), "{line}");
        }
    }
    #[test]
    fn a_topic_that_changed_stays() {
        let page = PAGE.replace("Nice.", "Very nice.");
        let (rest, changed) = without(&page, &[part(0), part(1)]);
        assert_eq!(changed, 1);
        assert!(rest.contains("Very nice.") && !rest.contains("== Cup =="));
        // The same topic twice: each one you chose goes once.
        let twice = "== A ==\nx\n== A ==\nx\n";
        assert_eq!(without(twice, &["== A ==\nx"]).0, "== A ==\nx");
    }
    #[test]
    fn a_second_time_adds_nothing() {
        let once = with("{{Header}}\n", &[part(1)]);
        assert!(once.starts_with("{{Header}}\n\n== Tea ==\n"));
        assert_eq!(with(&once, &[part(1)]), once);
        assert!(with(&once, &[part(1), part(0)]).ends_with("(CET)"));
    }
    #[test]
    fn the_list_of_archives() {
        let talk = "User talk:An";
        let names = ["Archive 2024".to_string(), "Archive 2025".to_string()];
        let page = "{{Notice|'''x'''}}\n* [[User talk:An/Archive1|Archive 1]]\n* [[User_talk:An/Archive2|Archive 2]]\n\n[[Category:An]]";
        let got = with_lines(page, talk, &names).unwrap();
        assert_eq!(got, "{{Notice|'''x'''}}\n* [[User talk:An/Archive1|Archive 1]]\n* [[User_talk:An/Archive2|Archive 2]]\n* [[User talk:An/Archive 2024|Archive 2024]]\n* [[User talk:An/Archive 2025|Archive 2025]]\n\n[[Category:An]]");
        assert_eq!(with_lines(&got, talk, &names), None);
        let down = "* [[/Archive 2023/]]\n* [[/Archive 2022]]\n";
        let got = with_lines(down, talk, &names).unwrap();
        assert!(got.starts_with("* [[User talk:An/Archive 2025|Archive 2025]]\n* [[User talk:An/Archive 2024|Archive 2024]]\n* [[/Archive 2023/]]"));
        assert_eq!(with_lines("* [[Coffee]]", talk, &names), None);
        assert!(listed(&format!("* [[/Archive 1]]\n{PAGE}"), talk).is_empty());
    }
    #[test]
    fn names_of_archives() {
        let all = named(
            " Archive  %%year%%",
            "User talk:An",
            [2024, 2025].into_iter(),
        )
        .unwrap();
        assert_eq!(all[1], (2025, "Archive 2025".to_string()));
        for wrong in [
            "Archive",
            "",
            "%%year%%|x",
            "/%%year%%",
            "a//%%year%%",
            "../%%year%%",
        ] {
            assert!(
                named(wrong, "User talk:An", [2024].into_iter()).is_err(),
                "{wrong}"
            );
        }
    }
    #[test]
    fn a_summary_that_fits() {
        let names = |n: i32| {
            (0..n)
                .map(|y| format!("Archive {}", 2001 + y))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            removed("Archiving", "User talk:An", &names(1)),
            "Archiving: [[User talk:An/Archive 2001|Archive 2001]]"
        );
        assert!(
            removed("Archiving", "User talk:An", &names(25))
                .chars()
                .count()
                < 450
        );
    }
}
