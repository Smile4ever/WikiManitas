//! Working out what a task changes on one page: rules, corrections, a program and the AI.
use super::ai::{
    ai_schema, ai_summary, check_links, check_quotes, existing_archives, given_archives,
    missing_notes, one_line, points_schema, process_ai, proposed_text, without_missing, AI_SYSTEM,
    NEW_SUMMARY, NEW_TEXT, POINTS,
};
use super::list::titles_from;
use super::page::fetch;
use super::typos::typokey;
use super::{fitting, settings_for_task, task};
use crate::aitools::Toolbox;
use crate::db::db_error;
use crate::disambig::{self, Choice, Dplink};
use crate::rules::{self, Rule, Task};
use crate::wiki::{Page, Wiki};
use crate::{assistant::Assistant, links, quarry, state::AppState, Res};
use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use tauri::State;

pub(super) struct Computed {
    pub(super) status: &'static str,
    pub(super) reason: String,
    pub(super) u: rules::Outcome,
    pub(super) summary: String,
    pub(super) dp: Vec<Dplink>,
    /// What the AI replaced, for the rest of the conversation.
    pub(super) ai_edits: Vec<Value>,
}

/// What is the same for every page of a run.
pub(super) struct Round<'a> {
    pub(super) w: &'a Wiki,
    /// Language of the wiki, for summaries.
    pub(super) language: String,
    pub(super) ai: Option<Assistant>,
    pub(super) typos: Vec<Rule>,
    pub(super) account: String,
    pub(super) earlier: Vec<Value>,
    /// What was said before about this page, in the editor.
    pub(super) conversation: Vec<Value>,
    /// Lines that were removed and added in the editor before this.
    pub(super) so_far: Option<(String, String)>,
    /// The latest edits to the page on the wiki, in the editor.
    pub(super) history: Option<Value>,
    /// In the editor: what the AI may read, and what it proposes next to its edits.
    pub(super) chat: Option<crate::chat::Asked>,
    pub(super) choices: tokio::sync::Mutex<HashMap<String, Vec<Choice>>>,
    /// Items of the pages in this batch, if the task uses data from Wikidata.
    pub(super) wikidata: HashMap<String, crate::wikidata::Item>,
    /// The articles of the talk pages in this batch, if the task uses their class.
    pub(super) subjects: HashMap<String, crate::classes::Subject>,
    /// Which pages of this batch the wiki itself calls a disambiguation page, if the task skips those.
    pub(super) disambiguations: HashSet<String>,
}

pub(super) fn too_recent(t: &Task, p: &Page, account: &str) -> bool {
    t.recent_hours > 0
        && p.author != account
        && p.time.parse::<jiff::Timestamp>().is_ok_and(|d| {
            jiff::Timestamp::now().duration_since(d).as_mins() < i64::from(t.recent_hours) * 60
        })
}

/// The program of the user first, if there is one, and then the rules. The inner error is a reason to skip the page.
pub(super) async fn along_program(
    t: &Task,
    title: &str,
    text: &str,
    typos: &[Rule],
) -> Res<Result<rules::Outcome, String>> {
    let (mut now, mut did) = (text.to_string(), vec![]);
    for module in [false, true] {
        let ran = match module {
            false if !t.program.trim().is_empty() => {
                crate::program::run(&t.host, &t.program, &t.program_args, title, &now).await?
            }
            true if t.module_on && !t.module.trim().is_empty() => {
                let wiki = crate::program::wiki_for_module(&t.host, t.spaces.as_ref());
                crate::program::run_module(&t.module, title, &now, &wiki).await?
            }
            _ => continue,
        };
        if let Some(why) = ran.skip {
            return Ok(Err(format!(
                "The program skips this page: {}",
                if why.is_empty() { "-" } else { &why }
            )));
        }
        if ran.text != now {
            did.push(if ran.summary.is_empty() {
                "edited with a script".into()
            } else {
                ran.summary
            });
            now = ran.text;
        }
    }
    let mut u = rules::apply(t, title, &now, typos);
    if !did.is_empty() {
        u.substantive = true;
        did.dedup();
        u.actions.splice(0..0, did);
        u.causes.insert(0, "Program".into());
    }
    Ok(Ok(u))
}

/// Puts archived versions behind the dead links if the task asks for it, and says what was checked.
async fn repair_links(t: &Task, u: &mut rules::Outcome) -> String {
    if !t.dead_links && !t.dead_links_plain {
        return String::new();
    }
    let local = cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some();
    let gone = links::Gone::of(&t.gone_site, &t.gone_until);
    let (text, n, m, looked) = links::repair(
        &t.host,
        &u.text,
        t.dead_links,
        t.dead_links_plain,
        gone.as_ref(),
        local,
    )
    .await;
    u.text = text;
    u.notes.extend(m);
    if n > 0 {
        u.actions.push(if n == 1 {
            "archive link for 1 dead link".into()
        } else {
            format!("archive links for {n} dead links")
        });
        u.causes.push("Dead links".into());
        u.substantive = true;
    }
    looked.says()
}

/// What the AI did on a page.
#[derive(Default)]
struct ByAi {
    comment: String,
    edits: Vec<Value>,
    /// For the edit summary.
    words: Vec<String>,
}
/// The instructions and the form of the answer. In a conversation the AI can do more, and knows the points to improve.
fn in_conversation(
    chat: Option<&crate::chat::Asked>,
    question: &mut serde_json::Value,
) -> (String, serde_json::Value) {
    let (mut system, mut schema) = (AI_SYSTEM.to_string(), ai_schema());
    let Some(chat) = chat else {
        return (system, schema);
    };
    system = format!(
        "{system}\n\n{NEW_TEXT}\n\n{}\n\n{}",
        chat.tools.rules(),
        crate::chat::proposals(chat.own_tasks.is_some())
    );
    schema["properties"]["proposals"] = crate::chat::proposal_schema(chat.own_tasks.is_some());
    if let Some(tasks) = &chat.own_tasks {
        question["your_tasks"] = json!(tasks);
    }
    if let Some(summary) = &chat.summary {
        question["edit_summary"] = json!(summary);
        system = format!("{system}\n\n{NEW_SUMMARY}");
        schema["properties"]["new_summary"] = json!({"type": "string"});
    }
    if let Some(points) = &chat.points {
        question["points_to_improve"] = json!(points);
        system = format!("{system}\n\n{POINTS}");
        schema["properties"]["points"] = points_schema();
        schema["properties"]["edits"]["items"]["properties"]["point"] = json!({"type": "integer"});
    }
    (system, schema)
}
/// Has the AI carry out the instruction of the task, and checks its answer before it changes the text in `u`.
async fn ask_ai(
    ai: &Assistant,
    t: &Task,
    p: &Page,
    problem: &str,
    r: &Round<'_>,
    u: &mut rules::Outcome,
) -> Res<ByAi> {
    let before_ai = u.actions.len();
    let mut question = json!({"instruction": t.ai_instruction, "page": p.title, "today": crate::days::today().to_string(), "wikitext": u.text, "summary_language": crate::assistant::language_name(&r.language), "earlier_reviews": r.earlier, "problem_from_list": problem});
    if !r.conversation.is_empty() {
        question["conversation_so_far"] = json!(r.conversation);
    }
    if let Some((removed, added)) = &r.so_far {
        question["changes_so_far"] = json!({"removed_lines": removed, "added_lines": added});
    }
    if let Some(h) = &r.history {
        question["page_history"] = h.clone();
    }
    let only = Toolbox::archives();
    let tools = r.chat.as_ref().map_or(&only, |c| &c.tools);
    let (system, schema) = in_conversation(r.chat.as_ref(), &mut question);
    let v = ai
        .question_with(
            &system,
            &format!("Carry out the instruction on this page:\n{question:#}"),
            &schema,
            tools,
        )
        .await?;
    let mut archives = tools.given();
    // Earlier edits were checked when they were made; what the AI said itself does not count.
    let earlier = r
        .conversation
        .iter()
        .flat_map(|c| {
            c["your_edits"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|e| &e["updated"])
                .chain([&c["editor"]])
        })
        .filter_map(|x| x.as_str());
    archives.extend(given_archives(
        &earlier
            .chain([t.ai_instruction.as_str(), problem])
            .collect::<Vec<_>>(),
    ));
    let local = cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some();
    let (kept, missing) = without_missing(
        &v,
        &u.text,
        &format!("{} {problem}", t.ai_instruction),
        local,
    )
    .await;
    if r.chat.is_some() {
        // The answer can have a text with a source in it, and so can a message.
        let said = format!(
            "{}\n{}",
            v["comment"].as_str().unwrap_or(""),
            proposed_text(&v["proposals"])
        );
        let known = format!(
            "{} {} {problem} {}",
            u.text,
            t.ai_instruction,
            missing.join(" ")
        );
        u.notes.extend(missing_notes(&said, &known, local).await);
    }
    u.notes.extend(missing);
    let mut written = format!(
        "{}\n{}",
        v["comment"].as_str().unwrap_or(""),
        proposed_text(&v["proposals"])
    );
    for e in kept["edits"].as_array().into_iter().flatten() {
        written += "\n";
        written += e["updated"].as_str().unwrap_or("");
    }
    let known = format!("{} {}", u.text, archives.join(" "));
    archives.extend(existing_archives(&written, &known, local).await);
    rules::at(&t.host);
    let mut ai_edits = process_ai(u, &kept, &archives);
    check_quotes(u, &mut ai_edits, &kept, local).await;
    check_links(u, &mut ai_edits, r.w).await;
    if let Some(c) = &r.chat {
        let given = format!("{} {}", t.ai_instruction, u.text);
        u.notes.extend(c.keep(&v["proposals"], &archives, &given));
        c.keep_points(&v["points"], &p.text);
        c.keep_summary(one_line(&v["new_summary"], 480));
    }
    let words = ai_summary(&v, ai_edits.len(), &u.actions[before_ai..]);
    Ok(ByAi {
        comment: v["comment"].as_str().unwrap_or("").trim().into(),
        edits: ai_edits,
        words,
    })
}

fn skipped(reason: String, u: rules::Outcome) -> Computed {
    Computed {
        status: "skipped",
        reason,
        u,
        summary: String::new(),
        dp: vec![],
        ai_edits: vec![],
    }
}
/// Why nothing changed: what the AI says about it, or else the first note, or else which links were checked and which hits were skipped.
pub(super) fn unchanged(comment: &str, notes: &[String], links: &str, hits: &str) -> String {
    if !comment.is_empty() {
        format!("No change. AI: {comment}")
    } else if let Some(m) = notes.first() {
        format!("No change. {m}")
    } else if !links.is_empty() && !hits.is_empty() {
        let end = if links.ends_with('.') { "" } else { "." };
        format!("No change. {links}{end} {hits}")
    } else if !links.is_empty() || !hits.is_empty() {
        format!("No change. {links}{hits}")
    } else {
        "No change needed".into()
    }
}
/// If the page is skipped because the rules did nothing, while something else did: also which hits they left alone.
fn along_hits(reason: String, t: &Task, p: &Page, u: &rules::Outcome) -> String {
    if !t.need_rule || u.causes.iter().any(|c| c.starts_with("Rule:")) {
        return reason;
    }
    match rules::replace::why(t, &p.title, &p.text, u) {
        hits if hits.is_empty() => reason,
        hits => format!("{reason}. {hits}"),
    }
}

/// Why a page is skipped without calculating anything.
fn before(t: &Task, p: &Page, r: &Round<'_>) -> Res<Option<String>> {
    if let Some(reason) = rules::skip::skip(t, &p.title, &p.text)? {
        return Ok(Some(reason));
    }
    if t.dp_skip && r.disambiguations.contains(&p.title) && !crate::scan::is_redirect(&p.text) {
        return Ok(Some("Disambiguation page".into()));
    }
    Ok(too_recent(t, p, &r.account).then(|| format!("Edited only recently by {}", p.author)))
}

/// Makes the proposal for one page: program, rules, dead links, AI, disambiguation pages, and then whether to skip it.
pub(super) async fn compute(
    t: &Task,
    p: &Page,
    problem: &str,
    source_row: &str,
    r: &Round<'_>,
) -> Res<Computed> {
    let t = filled_in(t, p, source_row, r);
    if let Some(reason) = before(&t, p, r)? {
        return Ok(skipped(reason, Default::default()));
    }
    let (t, note) = with_class(t, p, r).await?;
    let t = t.as_ref();
    let mut u = match along_program(t, &p.title, &p.text, &r.typos).await? {
        Ok(u) => u,
        Err(reason) => return Ok(skipped(reason, Default::default())),
    };
    let links = repair_links(t, &mut u).await;
    let before_ai = u.actions.len();
    let mut by_ai = ByAi::default();
    let ai = r.ai.as_ref();
    if let Some(ai) = ai.filter(|_| !t.ai_instruction.trim().is_empty()) {
        if u.text.len() > 120_000 {
            u.notes
                .push("The page is too long for the AI instruction.".into());
        } else {
            by_ai = ask_ai(ai, t, p, problem, r, &mut u).await?;
        }
    }
    let dp = if t.dp {
        let ai = ai.filter(|_| t.dp_ai);
        disambig::find(r.w, &u.text, &p.title, &t.dp_only, &r.choices, ai).await?
    } else {
        vec![]
    };
    if !dp.is_empty() {
        u.causes.push("Disambiguation pages".into());
    }
    if let Some(reason) = no_proposal(t, p, &u, &by_ai.comment, &links, &dp)? {
        return Ok(skipped(reason, u));
    }
    u.notes.extend(note);
    u.notes.extend(rules::summary::notes(&p.text, &u.text));
    u.notes.dedup();
    let actions = [&u.actions[..before_ai], &by_ai.words].concat();
    let mut summary = rules::summary::summary(t, &p.title, &actions, &r.language);
    if !by_ai.edits.is_empty() {
        summary = rules::summary::with_ai(&summary);
    }
    Ok(Computed {
        status: "ready",
        reason: by_ai.comment,
        u,
        summary,
        dp,
        ai_edits: by_ai.edits,
    })
}

/// The task with what Quarry and Wikidata say about this page filled in.
fn filled_in<'a>(t: &'a Task, p: &Page, source_row: &str, r: &Round<'_>) -> Cow<'a, Task> {
    let mut t = Cow::Borrowed(t);
    if quarry::used(&t) {
        t = Cow::Owned(quarry::task_along(&t, source_row));
    }
    if crate::wikidata::used(&t) {
        t = Cow::Owned(crate::wikidata::task_along(&t, r.wikidata.get(&p.title)));
    }
    t
}

/// The task with the quality class of the article filled in, and a note about that class for the user.
async fn with_class<'a>(
    t: Cow<'a, Task>,
    p: &Page,
    r: &Round<'_>,
) -> Res<(Cow<'a, Task>, Option<String>)> {
    if !crate::classes::used(&t) {
        return Ok((t, None));
    }
    let class = crate::classes::find(r.w, &t, &p.text, r.subjects.get(&p.title)).await?;
    let filled = crate::classes::task_along(&t, &class);
    Ok((Cow::Owned(filled), class.note()))
}

/// Why the result is not worth a proposal. A link to a disambiguation page always is: there you still have to choose.
fn no_proposal(
    t: &Task,
    p: &Page,
    u: &rules::Outcome,
    comment: &str,
    links: &str,
    dp: &[Dplink],
) -> Res<Option<String>> {
    if u.text == p.text && dp.is_empty() {
        let hits = rules::replace::why(t, &p.title, &p.text, u);
        return Ok(Some(unchanged(comment, &u.notes, links, &hits)));
    }
    // Also with links to choose, so that a mistake in the task is reported.
    let reason = rules::skip::skip_result(t, &p.title, &p.text, u)?;
    if !dp.is_empty() {
        return Ok(None);
    }
    if let Some(reason) = reason {
        return Ok(Some(along_hits(reason, t, p, u)));
    }
    let minor = t.only_minor_skip && !u.substantive;
    Ok(minor.then(|| "Only minor or cosmetic changes".into()))
}

pub(super) fn save_computed(
    state: &AppState,
    id: i64,
    t: &Task,
    p: &Page,
    b: &Computed,
) -> Res<()> {
    let ready = b.status == "ready";
    state.db().0.execute(
        "UPDATE page SET status=?2,reason=?3,page_id=?4,revision=?5,old=?6,updated=?7,actions=?8,notes=?9,summary=?10,minor=?11,dp=?12,causes=?13,adjusted=0,computed='',reject_reason='',draft='',changed=CURRENT_TIMESTAMP WHERE id=?1 AND status IN ('waiting','saving')",
        params![id, b.status, b.reason, p.id, p.revision, if ready { &p.text } else { "" }, if ready { &b.u.text } else { "" },
            json!(b.u.actions).to_string(), json!(b.u.notes).to_string(), b.summary, t.minor_edit, serde_json::to_string(&b.dp).map_err(db_error)?, json!(b.u.causes).to_string()],
    ).map_err(db_error)?;
    Ok(())
}

/// The rules of a task and its spelling list, for work without the wiki.
pub fn dry(state: &AppState, id: i64) -> Res<(Task, Vec<Rule>)> {
    let settings = settings_for_task(state, id)?;
    let t = fitting(task(state, id)?, &settings);
    let typos = if t.typo_page.trim().is_empty() {
        None
    } else {
        state
            .db()
            .0
            .query_row(
                "SELECT rules FROM typolist WHERE title=?1",
                [typokey(&settings, &t.typo_page)],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .map_err(db_error)?
    };
    Ok((
        t,
        typos
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default(),
    ))
}

/// The current text of a page, to try rules on.
#[tauri::command]
pub async fn page_text(
    state: State<'_, AppState>,
    wiki: String,
    title: String,
) -> Res<(String, String)> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let title = titles_from(&title)
        .into_iter()
        .next()
        .ok_or("Enter the title or address of a page.")?;
    let p = Wiki::new(&settings.api_url, &settings.user)?
        .pages(std::slice::from_ref(&title))
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| format!("The page {title} does not exist."))?
        .1;
    Ok((p.title, p.text))
}

/// What is wrong with a rule, while you are still writing it.
#[tauri::command]
pub fn rule_check(rule: Rule) -> Vec<String> {
    rules::pattern::errors(&rule, 0)
}

/// The examples with the rules that do not come out as they should, also before you save the task.
#[tauri::command(async)]
pub fn rule_examples(
    state: State<AppState>,
    wiki: String,
    config: Task,
) -> Res<Vec<rules::examples::Failing>> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    Ok(rules::examples::failing(&fitting(config, &settings)))
}

/// Applies a task that is not stored yet to an example text, without network or AI. A program of the user does run.
#[tauri::command]
pub async fn trial(
    state: State<'_, AppState>,
    wiki: String,
    config: Task,
    title: String,
    text: String,
) -> Res<Value> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let config = fitting(config, &settings);
    let title = if title.trim().is_empty() {
        "Preview"
    } else {
        title.trim()
    };
    let over = rules::skip::skip(&config, title, &text)?;
    let typos: Vec<Rule> = state
        .db()
        .0
        .query_row(
            "SELECT rules FROM typolist WHERE title=?1",
            [typokey(&settings, &config.typo_page)],
            |r| r.get::<_, String>(0),
        )
        .optional()
        .map_err(db_error)?
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default();
    let u = match along_program(&config, title, &text, &typos).await? {
        Ok(u) => u,
        Err(why) => {
            return Ok(
                json!({"text": text, "actions": [], "notes": [], "skip": why, "summary": ""}),
            )
        }
    };
    let over = if over.is_none() && u.text != text {
        rules::skip::skip_result(&config, title, &text, &u)?
    } else {
        over
    };
    Ok(
        json!({"text": u.text, "actions": u.actions, "notes": u.notes, "hits": rules::replace::why(&config, title, &text, &u), "skip": over, "summary": rules::summary::summary(&config, title, &u.actions, settings.wikilanguage())}),
    )
}

#[tauri::command]
pub async fn example(state: State<'_, AppState>, id: i64, text: String) -> Res<String> {
    let row = fetch(&state, id)?.row;
    let (i, title) = (settings_for_task(&state, row.task_id)?, row.title);
    Wiki::new(&i.api_url, &i.user)?.example(&title, &text).await
}
