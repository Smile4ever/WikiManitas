//! A rule to find and replace, written by the AI from a description in ordinary words. The app runs its examples
//! and tries it on pages from the list. It changes and saves nothing: the user takes the rule over with a click.
use crate::{
    assistant::Assistant,
    chat::stoppable,
    risk::{places, sampled},
    rules::{
        self,
        examples::{failing, only, Example, Failing},
        pattern, Rule, Task,
    },
    state::AppState,
    workbench::{fitting, settings_for_task},
    Res,
};
use serde_json::{json, Value};
use tauri::{AppHandle, State};

/// Changes shown to the user, and how many of one page.
const SHOWN: usize = 30;
const PER_PAGE: usize = 3;
const EXAMPLES: usize = 8;

const SYSTEM: &str = "You write one rule to find and replace for an experienced wiki editor, who may not know regular expressions. The rule runs over the wikitext of many pages, and the editor checks every change.\n\nHow a rule works:\n- find is plain text, or a regular expression if regex is true. Use plain text if that is enough, but it also matches inside longer words: use a regular expression with \\b where that would go wrong.\n- The syntax is that of Rust's fancy-regex: lookaround and \\b work. ^ and $ are the start and end of the whole page, unless the pattern starts with (?m). In replace, $1 or ${1} is a group, $& is everything that was found and $$ is a dollar sign. \\n is a new line in both.\n- An empty replace removes what was found.\n- case_sensitive: normally true. To also find a capital at the start of a sentence, keep it true and capture the letter, so that the capital stays.\n- only_first_match: only the first hit on the page, such as for adding a link.\n- only_in_template: the name of a template, if the change is only about that template; * is any template. Otherwise empty.\n- If protected is true in the question, the rule leaves templates, footnotes, link targets, files, quotes and URLs alone: a hit that touches one is skipped entirely. Set change_protected to true only if the editor asks for a change in exactly those parts. Comments and code are never changed.\n\nWrite the narrowest rule that does what the editor asks. Do not match what the editor did not ask for.\n\nFields:\n- find, replace, regex, case_sensitive, only_first_match, only_in_template, change_protected: the rule. Leave find empty if one rule cannot do this, for example because it needs knowledge of each page.\n- explanation: two or three short sentences in ordinary words: what the rule finds and changes, and what it leaves alone. If find is empty: why, and what the editor could do instead.\n- examples: two to four short pieces of ordinary wikitext, in the language of the wiki, each with text and with becomes: exactly what the whole piece is after the rule.\n- stays: one to three pieces of wikitext that look like it, and that the rule must not change.\nThe app runs the rule on all of them and compares every character.\n\nIf current_rule is given, the app tried that rule and something was wrong: errors, or examples with another result than you said. Repair the rule, or the example if that was the mistake.";

fn schema() -> Value {
    let (text, yes) = (json!({"type": "string"}), json!({"type": "boolean"}));
    json!({"type": "object", "properties": {
        "find": text, "replace": text, "regex": yes, "case_sensitive": yes, "only_first_match": yes, "only_in_template": text, "change_protected": yes, "explanation": text,
        "examples": {"type": "array", "items": {"type": "object", "properties": {"text": text, "becomes": text}, "required": ["text", "becomes"]}},
        "stays": {"type": "array", "items": text}
    }, "required": ["find", "replace", "regex", "case_sensitive", "only_first_match", "only_in_template", "change_protected", "explanation", "examples", "stays"]})
}

/// The rule in the answer, with its examples; nothing if the AI says that it cannot be done with a rule.
fn read(v: &Value) -> Option<Rule> {
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let yes = |k: &str| v[k].as_bool().unwrap_or(false);
    let list = |k: &str| v[k].as_array().cloned().unwrap_or_default();
    let changed = list("examples").into_iter().map(|e| Example {
        text: text(&e["text"]),
        becomes: text(&e["becomes"]),
        stays: false,
    });
    let stays = list("stays").into_iter().map(|e| Example {
        text: text(&e),
        stays: true,
        ..Default::default()
    });
    let examples = changed
        .filter(|e| e.text != e.becomes)
        .take(EXAMPLES)
        .chain(stays.take(EXAMPLES))
        .filter(|e| !e.text.trim().is_empty())
        .collect();
    Some(Rule {
        find: Some(text(&v["find"])).filter(|f| !f.is_empty())?,
        door: text(&v["replace"]),
        regex: yes("regex"),
        casesensitive: v["case_sensitive"].as_bool().unwrap_or(true),
        once: yes("only_first_match"),
        in_template: text(&v["only_in_template"]).trim().into(),
        protect: if yes("change_protected") { "no" } else { "" }.into(),
        on: true,
        repeat: 1,
        examples,
        ..Default::default()
    })
}

/// What the app finds wrong with the rule, without any page.
struct Checked {
    errors: Vec<String>,
    failing: Vec<Failing>,
}
impl Checked {
    fn new(t: &Task, r: &Rule) -> Self {
        let errors = pattern::errors(r, 0);
        Self {
            failing: if errors.is_empty() {
                failing(&only(t, vec![r.clone()]))
            } else {
                vec![]
            },
            errors,
        }
    }
    fn good(&self, r: &Rule) -> bool {
        // Without an example that changes, nothing shows that the rule works.
        self.errors.is_empty() && self.failing.is_empty() && r.examples.iter().any(|e| !e.stays)
    }
    /// For the AI, to repair it.
    fn told(&self, r: &Rule) -> Value {
        let failed = self.failing.iter().map(|f| {
            let e = &r.examples[f.example];
            json!({"text": e.text, "expected": e.wanted(), "result": f.got, "why": f.why})
        });
        json!({"errors": self.errors, "examples_that_failed": failed.collect::<Vec<_>>(), "examples_given": r.examples.len()})
    }
}

/// The rule on pages from the list: on how many it changes something, the changes, and what went wrong.
fn tried(t: &Task, r: &Rule, pages: &[(String, String)]) -> (usize, Vec<Value>, Vec<String>) {
    let t = only(t, vec![r.clone()]);
    let (mut n, mut shown, mut notes) = (0, vec![], vec![]);
    for (title, text) in pages {
        let u = rules::apply(&t, title, text, &[]);
        let found = places(text, &u.text);
        n += !found.is_empty() as usize;
        for (a, b) in found.into_iter().take(PER_PAGE) {
            if shown.len() < SHOWN {
                shown.push(json!([title, a, b]));
            }
        }
        for e in u.notes {
            if !notes.contains(&e) {
                notes.push(e);
            }
        }
    }
    (n, shown, notes)
}

/// Writes a rule for this task from a description, and says what the app saw when it tried it.
#[tauri::command]
pub async fn rule_write(
    app: AppHandle,
    webview: tauri::Webview,
    state: State<'_, AppState>,
    id: i64,
    config: Task,
    wish: String,
    chat: String,
) -> Res<Value> {
    if wish.trim().is_empty() {
        return Err("Write an instruction for the AI first.".into());
    }
    let _work = crate::running::beside(crate::running::Kind::Ai, webview.label());
    let r = write(&state, id, config, wish.trim(), &chat).await;
    crate::progress::finished(&app);
    r
}
async fn write(state: &AppState, id: i64, config: Task, wish: &str, chat: &str) -> Res<Value> {
    let settings = settings_for_task(state, id)?;
    let t = fitting(config, &settings);
    // No web search: the description says it all.
    let ai = Assistant::new(
        &crate::db::Settings {
            searches: 0,
            ..settings.clone()
        },
        &state.workdir,
    )?;
    let asked = stoppable(chat, answer(state, &ai, &t, &settings.host(), wish)).await;
    // Also what was used until you stopped it.
    ai.book(state);
    let (v, found) = asked?;
    let mut out = json!({"explanation": v["explanation"].as_str().unwrap_or("").trim(), "usage": ai.usage_line(), "rule": null});
    let Some((rule, checked)) = found else {
        return Ok(out);
    };
    let (mut looked, mut n, mut shown, mut notes) = (0, 0, vec![], vec![]);
    if checked.errors.is_empty() {
        // Without the wiki, the rule and its examples are still there.
        match stoppable(chat, sampled(state, id, &settings, &t)).await {
            Ok(pages) => {
                looked = pages.len();
                (n, shown, notes) = tried(&t, &rule, &pages);
            }
            Err(e) => notes.push(e.to_string()),
        }
    }
    out["rule"] = json!(rule);
    out["errors"] = json!(checked.errors);
    out["failing"] = json!(checked.failing);
    out["looked"] = json!(looked);
    out["pages"] = json!(n);
    out["changes"] = json!(shown);
    out["notes"] = json!(notes);
    Ok(out)
}

/// The answer of the AI, with the rule in it. One more try when the app sees that it does not do what the AI says.
async fn answer(
    state: &AppState,
    ai: &Assistant,
    t: &Task,
    wiki: &str,
    wish: &str,
) -> Res<(Value, Option<(Rule, Checked)>)> {
    let mut data = json!({"change": wish, "wiki": wiki, "protected": t.protecting, "archive_links_protected": t.archives});
    let mut best: Option<(Value, Option<(Rule, Checked)>)> = None;
    for _ in 0..2 {
        let text = format!("Write the rule:\n{data:#}");
        let v = match ai.question(SYSTEM, &text, &schema()).await {
            Ok(r) => r.0,
            // The first rule is still there, with what is wrong.
            Err(e) => return best.ok_or(e),
        };
        let limit = ai.book(state).is_some();
        let Some(rule) = read(&v) else {
            return Ok((v, None));
        };
        let checked = Checked::new(t, &rule);
        let done = limit || checked.good(&rule);
        data["current_rule"] = json!({"find": v["find"], "replace": v["replace"], "regex": v["regex"], "case_sensitive": v["case_sensitive"], "only_first_match": v["only_first_match"],
            "only_in_template": v["only_in_template"], "change_protected": v["change_protected"], "examples": v["examples"], "stays": v["stays"]});
        data["problems"] = checked.told(&rule);
        best = Some((v, Some((rule, checked))));
        if done {
            break;
        }
    }
    best.ok_or_else(|| "The AI gave no answer.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn answer(find: &str, regex: bool, text: &str, becomes: &str) -> Value {
        json!({"find": find, "replace": "the", "regex": regex, "case_sensitive": true, "only_first_match": false, "only_in_template": "", "change_protected": false,
            "explanation": "x", "examples": [{"text": text, "becomes": becomes}, {"text": "same", "becomes": "same"}], "stays": ["tehran", " "]})
    }
    #[test]
    fn the_app_runs_the_examples_of_the_ai() {
        let t = Task::default();
        let r = read(&answer(r"\bteh\b", true, "teh cat", "the cat")).unwrap();
        // An example in which nothing changes, or without a text, is none.
        assert_eq!(r.examples.len(), 2);
        assert!(r.on && r.protect.is_empty() && Checked::new(&t, &r).good(&r));
        // Without \b it also changes what must stay.
        let r = read(&answer("teh", false, "teh cat", "the cat")).unwrap();
        let c = Checked::new(&t, &r);
        assert!(!c.good(&r) && c.failing.len() == 1);
        let told = c.told(&r);
        assert_eq!(told["examples_that_failed"][0]["result"], "theran");
        assert_eq!(told["examples_that_failed"][0]["expected"], "tehran");
        // Not valid, and no example that shows a change.
        let r = read(&answer("(teh", true, "teh", "the")).unwrap();
        let c = Checked::new(&t, &r);
        assert!(!c.good(&r) && c.errors.len() == 1 && c.failing.is_empty());
        let r = read(&answer("teh", false, "x", "x")).unwrap();
        assert!(!Checked::new(&t, &r).good(&r));
        assert!(read(&answer("", false, "a", "b")).is_none());
    }
    #[test]
    fn protected_text_only_changes_if_the_rule_says_so() {
        let t = Task::default();
        let mut v = answer("teh", false, "{{A|teh}}", "{{A|the}}");
        v["stays"] = json!([]);
        let r = read(&v).unwrap();
        assert_eq!(Checked::new(&t, &r).failing.len(), 1);
        v["change_protected"] = json!(true);
        let r = read(&v).unwrap();
        assert!(Checked::new(&t, &r).good(&r));
    }
    #[test]
    fn shows_a_few_changes_of_each_page() {
        let r = read(&answer("teh", false, "teh", "the")).unwrap();
        let page = |t: &str, x: &str| (t.to_string(), x.to_string());
        let pages = [
            page("A", "teh\nteh\nteh\nteh\nb"),
            page("B", "x"),
            page("C", "y teh"),
        ];
        let (n, shown, notes) = tried(&Task::default(), &r, &pages);
        assert_eq!((n, shown.len(), notes.len()), (2, 4, 0));
        assert_eq!(shown[3], json!(["C", "y teh", "y the"]));
    }
}
