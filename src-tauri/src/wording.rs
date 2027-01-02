//! Your own words for the edit summaries that the app writes, per language. For a language that the app does not know,
//! and to improve one that it does. The AI can propose them; nothing counts before you save it.
use crate::{
    assistant::{language_name, Assistant},
    db::{Db, Settings},
    rules::phrases,
    state::AppState,
    translate::target,
    wdlang, Res,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::RwLock;
use tauri::State;

/// Per language: the English text and what you want instead.
pub type Own = BTreeMap<String, String>;
static OWN: RwLock<BTreeMap<String, &'static Own>> = RwLock::new(BTreeMap::new());

/// What the screens write themselves. The same texts are in `src/phrases.js`, with their translations.
const SCREENS: [&str; 4] = [
    "unlinked {0}",
    "disambiguated: {0}",
    "restored the version of {0} by {1}",
    "undid the edit of {0} by {1}",
];
/// MediaWiki cuts off a summary at 500 characters, and there is a list or a title in it too.
const LONGEST: usize = 200;

/// Your words for this English text.
pub fn own(language: &str, english: &str) -> Option<&'static str> {
    OWN.read()
        .unwrap_or_else(|e| e.into_inner())
        .get(wdlang::code(language))
        .and_then(|o| o.get(english))
        .map(String::as_str)
}
/// Makes them available to the rest of the app. Only when you save them, so they may stay in memory.
fn remember(language: &str, own: Own) {
    OWN.write()
        .unwrap_or_else(|e| e.into_inner())
        .insert(language.into(), Box::leak(Box::new(own)));
}
/// What you saved earlier, when the app starts.
pub fn load(db: &Db) -> Res<()> {
    for (key, value) in db.values("wording ")? {
        if let Ok(o) = serde_json::from_str(&value) {
            remember(key.trim_start_matches("wording "), o);
        }
    }
    Ok(())
}

/// One text, as the screens show it.
#[derive(Serialize)]
pub struct Line {
    english: String,
    /// What the app writes without your words. Empty for the texts of the screens, which know it themselves.
    standard: String,
    own: String,
}
#[derive(Serialize)]
pub struct Shown {
    language: String,
    /// The language that the app uses without your words.
    standard: String,
    lines: Vec<Line>,
}

/// Every text with the one that the app has for it. The same English text appears once.
fn texts(language: &str) -> Vec<(&'static str, &'static str)> {
    let mut out: Vec<(&str, &str)> = vec![];
    let all = phrases::all(language)
        .into_iter()
        .chain(
            target::summaries("en")
                .into_iter()
                .zip(target::summaries(language)),
        )
        .chain(SCREENS.map(|s| (s, "")));
    for (english, standard) in all {
        // The name of a magic word is the same everywhere.
        if english != "DEFAULTSORT" && !out.iter().any(|x| x.0 == english) {
            out.push((english, standard));
        }
    }
    out
}
fn shown(language: &str) -> Shown {
    let language = wdlang::code(language);
    Shown {
        language: language.into(),
        standard: phrases::known(language).into(),
        lines: texts(language)
            .into_iter()
            .map(|(english, standard)| Line {
                english: english.into(),
                standard: standard.into(),
                own: own(language, english).unwrap_or("").into(),
            })
            .collect(),
    }
}

/// The places {0}, {1}, {page} and {rev} in a text, in order.
fn places(text: &str) -> Vec<&str> {
    let mut out: Vec<&str> = text
        .split('{')
        .skip(1)
        .map(|p| p.split('}').next().unwrap_or(""))
        .collect();
    out.sort_unstable();
    out
}
/// Whether the app can fill in this text instead of the English one.
fn fits(english: &str, text: &str) -> bool {
    places(english) == places(text)
        && english.matches('}').count() == text.matches('}').count()
        && text.chars().count() <= LONGEST
        && !text.contains(['\n', '\r'])
        && english.contains("[[Special:Contributions/{1}|{1}]]") == text.contains("|{1}]]")
}
/// The text as it is kept: one that comes before a list ends like the English one.
fn tidy(english: &str, text: &str) -> String {
    let text = text.trim();
    if english.ends_with(' ') && !text.is_empty() {
        format!("{text} ")
    } else {
        text.into()
    }
}

/// Words from a file: only for texts that the app writes, and only what it can fill in.
pub fn checked(language: &str, lines: Own) -> Own {
    if language.len() > 20 || wdlang::code(language) != language {
        return Own::new();
    }
    texts(language)
        .into_iter()
        .filter_map(|(english, _)| {
            let text = tidy(english, lines.get(english)?);
            (!text.is_empty() && fits(english, &text)).then(|| (english.into(), text))
        })
        .collect()
}

fn settings(state: &AppState, wiki: &str) -> Res<Settings> {
    state.db().settings()?.for_wiki(wiki)
}

/// The summaries for the language of a wiki.
#[tauri::command]
pub fn wording(state: State<'_, AppState>, wiki: String) -> Res<Shown> {
    Ok(shown(settings(&state, &wiki)?.wikilanguage()))
}

/// Keeps your words. An empty text goes back to that of the app.
#[tauri::command]
pub fn wording_save(state: State<'_, AppState>, wiki: String, lines: Own) -> Res<Shown> {
    let settings = settings(&state, &wiki)?;
    let language = wdlang::code(settings.wikilanguage());
    let mut kept = Own::new();
    for (english, standard) in texts(language) {
        let text = tidy(english, lines.get(english).map_or("", String::as_str));
        if text.is_empty() || text == standard {
            continue;
        }
        if !fits(english, &text) {
            return Err(format!(
                "Keep the marks between braces, and at most 200 characters: {text}"
            )
            .into());
        }
        kept.insert(english.into(), text);
    }
    let value = serde_json::to_string(&kept).map_err(crate::db::db_error)?;
    state
        .db()
        .set_value(&format!("wording {language}"), &value)?;
    remember(language, kept);
    Ok(shown(language))
}

const SYSTEM: &str = "You translate the standard edit summaries of a wiki editing tool into the language of a wiki. An experienced editor reads your translations before they are used.\n\n- Write as experienced editors of that wiki do in edit summaries: short, in lower case where the English is, with the usual words of that wiki for template, category, footnote, reference, redirect and so on.\n- Use the script and the spelling that the wiki uses.\n- Keep every mark between braces, such as {0}, {1}, {page} and {rev}, exactly once and unchanged; put it where the grammar wants it. Choose a wording that is right for any title or number, for example 'pages done: {0}'.\n- Keep links such as [[Special:Contributions/{1}|{1}]] as they are.\n- If you do not know this language well enough for a correct text, leave text empty. An English summary is better than a wrong one.";

/// The answer of the AI, without what the app could not fill in.
fn proposed(texts: &[&str], answer: &Value) -> Own {
    let lines = answer["texts"].as_array().map_or(&[][..], Vec::as_slice);
    lines
        .iter()
        .filter_map(|v| {
            let nr = usize::try_from(v["nr"].as_u64()?).ok()?;
            let english = *texts.get(nr.checked_sub(1)?)?;
            let text = tidy(english, v["text"].as_str()?);
            (!text.is_empty() && fits(english, &text)).then(|| (english.into(), text))
        })
        .collect()
}

/// Asks the AI for a translation of every summary. Saves nothing.
#[tauri::command]
pub async fn wording_ask(
    webview: tauri::Webview,
    state: State<'_, AppState>,
    wiki: String,
) -> Res<Value> {
    let _work = crate::running::beside(crate::running::Kind::Ai, webview.label());
    let settings = settings(&state, &wiki)?;
    let language = wdlang::code(settings.wikilanguage());
    let ai = Assistant::new(
        &Settings {
            searches: 0,
            ..settings.clone()
        },
        &state.workdir,
    )?;
    let texts: Vec<&str> = texts(language).into_iter().map(|x| x.0).collect();
    let list: Vec<Value> = texts
        .iter()
        .enumerate()
        .map(|(n, t)| json!({"nr": n + 1, "english": t}))
        .collect();
    let question = json!({"wiki": settings.real_host(), "language": language_name(language), "code": language, "texts": list});
    let schema = json!({"type": "object", "properties": {"texts": {"type": "array", "items": {"type": "object", "properties": {
        "nr": {"type": "integer"}, "text": {"type": "string"}}, "required": ["nr", "text"]}}}, "required": ["texts"]});
    let r = ai
        .question(
            SYSTEM,
            &format!("Translate these edit summaries.\n{question:#}"),
            &schema,
        )
        .await;
    ai.book(&state);
    let lines = proposed(&texts, &r?.0);
    if lines.is_empty() {
        return Err("The AI does not know this language well enough.".into());
    }
    Ok(json!({"missing": texts.len() - lines.len(), "lines": lines, "usage": ai.usage_line()}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn your_own_words_come_first() {
        let own = |words: &[(&str, &str)]| {
            words
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect()
        };
        // Languages that no other test uses: the words count for the whole app.
        remember(
            "mt",
            own(&[("category {0} removed", "kategorija {0} mneħħija")]),
        );
        remember("ia", own(&[("new article", "nove articulo")]));
        let t = phrases::translate;
        assert_eq!(t("categorie A verwijderd", "mt"), "kategorija A mneħħija");
        assert_eq!(
            t("categorie A verwijderd (2×)", "mt"),
            "kategorija A mneħħija (2×)"
        );
        assert_eq!(t("categorie A toegevoegd", "mt"), "category A added");
        assert_eq!(target::Target::named("ia").new_summary(), "nove articulo");
        let line = |l: &str, e: &str| {
            let mut all = shown(l).lines.into_iter();
            all.find(|x| x.english == e).map(|x| (x.standard, x.own))
        };
        assert_eq!(
            line("mt", "category {0} removed"),
            Some((
                "category {0} removed".into(),
                "kategorija {0} mneħħija".into()
            ))
        );
        assert_eq!(
            line("sr", "new article"),
            Some(("нови чланак".into(), String::new()))
        );
    }

    #[test]
    fn a_text_that_the_app_cannot_fill_in_is_left_out() {
        let undone = "Undid revision {0} by [[Special:Contributions/{1}|{1}]]";
        let texts = [
            "category {0} removed",
            undone,
            "spelling: ",
            "title in bold",
        ];
        let answer = json!({"texts": [{"nr": 1, "text": "kategorija mneħħija"}, {"nr": 2, "text": "{0}: [[Special:Contributions/{1}|{1}]]"},
            {"nr": 3, "text": "ortografija:"}, {"nr": 4, "text": ""}, {"nr": 9, "text": "x"}, {"nr": 0, "text": "x"}]});
        let p = proposed(&texts, &answer);
        assert_eq!(p.len(), 2, "{p:?}");
        assert_eq!(p["spelling: "], "ortografija: ");
        assert!(!fits(undone, "{0}, {1}, {1}"));
        assert!(!fits("title in bold", "a\nb"));
    }

    #[test]
    fn the_screens_have_the_same_texts() {
        let screens = include_str!("../../src/phrases.js");
        for s in SCREENS {
            assert!(screens.contains(&format!("'{s}'")), "{s}");
        }
        assert_eq!(texts("mt").len(), 67);
    }
}
