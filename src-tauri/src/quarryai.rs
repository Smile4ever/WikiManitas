//! A query for Quarry, written by the AI from a description in ordinary words. The app checks what it can;
//! the user reads the query, and is the one who runs it on Quarry.
use crate::aitools::{title, Reading, Toolbox};
use crate::assistant::Assistant;
use crate::chat::stoppable;
use crate::quarry::Source;
use crate::wiki::Wiki;
use crate::{state::AppState, Res};
use serde_json::{json, Value};
use tauri::State;

const SYSTEM: &str = "You write SQL for Quarry, where an experienced wiki editor searches a public copy of the MediaWiki database of one wiki (MariaDB, read only). The result becomes a list of pages to edit. The editor may not know SQL.\n\nThe query:\n- One statement that starts with SELECT or WITH. No USE, SET or variables, and no other database than the one given.\n- Return page_namespace and page_title of the pages to edit, under exactly those names, one row per page if possible. Add a few other columns only if they help the editor to judge or fill in something, with short names in lower case.\n- Only articles (page_namespace = 0) that are no redirect, unless the editor asks for something else.\n- Titles have underscores instead of spaces, begin with a capital on most wikis, have no namespace in front, and are compared case-sensitively. Double an apostrophe inside a string.\n- Times are strings such as '20260131000000', in UTC.\n- Quarry stops slow queries. Start from the smallest set, such as a category or template, use the indexes, prefer EXISTS and NOT EXISTS, and do not put a function around an indexed column. End with ORDER BY where useful and a LIMIT of at most 5000, unless the editor asks for another number.\n- For subcategories use WITH RECURSIVE with a depth of at most 5 and UNION, not UNION ALL. Only include them if the editor asks for them or if the category clearly has its articles there, and say so in explanation.\n\nThe tables, as they are now. Links go through linktarget; the old columns with a title no longer exist:\n- page(page_id, page_namespace, page_title, page_is_redirect, page_is_new, page_touched, page_latest, page_len)\n- linktarget(lt_id, lt_namespace, lt_title)\n- categorylinks(cl_from, cl_target_id, cl_type, cl_timestamp, cl_sortkey_prefix): cl_target_id = lt_id with lt_namespace 14; cl_type is page, subcat or file\n- templatelinks(tl_from, tl_from_namespace, tl_target_id): lt_namespace 10 for templates\n- pagelinks(pl_from, pl_from_namespace, pl_target_id)\n- imagelinks(il_from, il_from_namespace, il_target_id): lt_namespace 6\n- externallinks(el_from, el_to_domain_index, el_to_path): the domain is reversed and ends with a dot, such as https://org.example.www.\n- langlinks(ll_from, ll_lang, ll_title); redirect(rd_from, rd_namespace, rd_title); category(cat_title, cat_pages, cat_subcats, cat_files)\n- page_props(pp_page, pp_propname, pp_value): with wikibase_item, page_image, page_image_free, disambiguation, defaultsort\n- revision(rev_id, rev_page, rev_timestamp, rev_minor_edit, rev_len, rev_parent_id, rev_actor, rev_comment_id); revision_userindex is the same for searches by rev_actor; comment(comment_id, comment_text); actor(actor_id, actor_user, actor_name)\n- recentchanges(rc_timestamp, rc_actor, rc_namespace, rc_title, rc_cur_id, rc_type, rc_bot); logging(log_type, log_action, log_timestamp, log_actor, log_namespace, log_title); user(user_id, user_name, user_registration, user_editcount)\nThe text of pages is not in the database, and neither are the statements of Wikidata.\n\nLook up the exact names of categories and templates on the wiki with your tools before you use them; never guess them. Do not collect the list itself with the tools: the query does that.\n\nFields:\n- sql: the query, readable, with a line for each part. Empty if the database cannot answer this.\n- explanation: two or three sentences in ordinary words: what the query finds, and which choices you made. If sql is empty: why, and what the editor could use instead.\n- doubts: what may be wrong or missing in the result. Otherwise empty.\n- names: every page that the query names, such as its categories and templates, as full titles with their namespace.\n\nIf current_query is given, change that query as the editor asks and keep the rest. If error is given, Quarry refused current_query with that error: repair it.";

fn schema() -> Value {
    let t = json!({"type": "string"});
    json!({"type": "object", "properties": {"sql": t, "explanation": t, "doubts": t, "names": {"type": "array", "items": t}},
        "required": ["sql", "explanation", "doubts", "names"]})
}

/// Only the code: a word in a string or a comment says nothing about the query.
fn code(sql: &str) -> String {
    lazy!(
        TEXT,
        r#"(?s)'(?:[^'\\]|\\.|'')*'|"(?:[^"\\]|\\.|"")*"|/\*.*?\*/|--[^\n]*|#[^\n]*"#
    );
    TEXT.replace_all(sql, " ").trim().to_string()
}
/// What makes a query useless for certain. The AI still knows columns that Wikimedia took away.
fn wrong(sql: &str) -> Option<String> {
    lazy!(START, r"(?i)^\(*\s*(select|with)\b");
    lazy!(
        GONE,
        r"(?i)\b(cl_to|cl_collation|il_to|tl_title|tl_namespace|pl_title|pl_namespace|el_to|el_index|rev_user|rev_user_text|rev_comment|rc_user|rc_user_text|rc_comment|log_user|log_user_text|log_comment)\b"
    );
    let code = code(sql);
    if !START.is_match(&code) || code.trim_end_matches([';', ' ', '\n', '\r']).contains(';') {
        return Some(
            "The AI did not give one query that only reads. Describe it in another way.".into(),
        );
    }
    GONE.find(&code).map(|m| {
        format!(
            "The query uses {}, which is no longer in the database.",
            m.as_str()
        )
    })
}

/// Writes a query from a description. With `sql` it changes that one; with `source` it repairs what failed there.
#[tauri::command]
pub async fn quarry_write(
    webview: tauri::Webview,
    state: State<'_, AppState>,
    wiki: String,
    chat: String,
    wish: String,
    sql: String,
    source: String,
) -> Res<Value> {
    if wish.trim().is_empty() {
        return Err("Describe what you are looking for first.".into());
    }
    let home = state.db().settings()?;
    let settings = home.for_wiki(&wiki)?;
    let ai = Assistant::new(&settings, &state.workdir)?;
    let _work = crate::running::beside(crate::running::Kind::Ai, webview.label());
    let reader = Wiki::new(&settings.api_url, &settings.user)?;
    let database = format!("{}_p", settings.site());
    let tools = Toolbox::reading(Reading::of(&home, &settings)).limited(&settings);
    let mut data = json!({"looking_for": wish.trim(), "wiki": settings.real_host(), "database": database, "today": crate::days::utc().to_string()});
    if !sql.trim().is_empty() {
        data["current_query"] = json!(sql);
    }
    if let Some(s) = Source::parse(&source) {
        // Quarry tells what was wrong as an error.
        if let Err(e) = s.info(&reader, &settings).await {
            data["error"] = json!(e);
        }
    }
    let system = format!("{SYSTEM}\n\n{}", tools.rules());
    let schema = schema();
    let work = async {
        let mut v = Value::Null;
        // One more try when the app sees that it cannot work.
        for _ in 0..2 {
            let text = format!("Write the query for Quarry:\n{data:#}");
            v = ai.question_with(&system, &text, &schema, &tools).await?;
            let new = v["sql"].as_str().unwrap_or("").trim();
            let Some(e) = Some(new).filter(|s| !s.is_empty()).and_then(wrong) else {
                return Ok(v);
            };
            data["current_query"] = json!(new);
            data["error"] = json!(e);
            if tools.spent(&ai.round.lock().unwrap_or_else(|e| e.into_inner())) {
                break;
            }
        }
        // The user sees the query anyway, with what is wrong.
        v["wrong"] = data["error"].clone();
        Ok(v)
    };
    let r = stoppable(&chat, work).await;
    ai.book(&state);
    let v = r?;
    let new = v["sql"].as_str().unwrap_or("").trim();
    let mut notes: Vec<String> = v["wrong"].as_str().map(String::from).into_iter().collect();
    if !new.is_empty() {
        if !code(new).to_lowercase().contains("page_title") {
            notes.push("The query has no column page_title. After running it, choose the column with the page yourself.".into());
        }
        let names: Vec<String> = v["names"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|n| title(&json!({ "t": n }), "t").ok())
            .take(50)
            .collect();
        // Without an answer from the wiki the query is still there.
        let facts = stoppable(&chat, reader.facts(&names))
            .await
            .unwrap_or_default();
        notes.extend(
            names
                .iter()
                .filter(|n| facts.get(*n).is_some_and(|f| f.missing))
                .map(|n| format!("{n} does not exist on this wiki. Check that name in the query.")),
        );
    }
    Ok(
        json!({"database": database, "sql": new, "explanation": v["explanation"], "doubts": v["doubts"], "notes": notes, "usage": ai.usage_line()}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sees_what_cannot_work() {
        for good in [
            "SELECT page_title FROM page LIMIT 5;",
            "-- cl_to; is gone\nWITH RECURSIVE t AS (SELECT 1) SELECT * FROM t;\n",
            "SELECT page_title FROM page WHERE page_title = 'It''s;_cl_to' /* ; */",
            "(SELECT 1) UNION (SELECT 2)",
            "SELECT rev_comment_id, cl_collation_id, el_to_path FROM x",
        ] {
            assert_eq!(wrong(good), None, "{good}");
        }
        for bad in [
            "",
            "DROP TABLE page",
            "USE nlwiki_p; SELECT 1",
            "SELECT 1; DELETE FROM page",
            "Here is the query: SELECT 1",
        ] {
            assert!(wrong(bad).unwrap().contains("only reads"), "{bad}");
        }
        assert!(
            wrong("SELECT cl_from FROM categorylinks WHERE CL_TO = 'Trams'")
                .unwrap()
                .contains("CL_TO")
        );
    }
}
