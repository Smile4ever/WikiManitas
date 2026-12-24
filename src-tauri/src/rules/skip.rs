//! Reasons to skip a page, before and after the rules.
use super::pattern::compile;
use super::{at, Outcome, Rule, Task, Title};
use crate::{scan, templates};

/// Why a page is not eligible, or None.
pub fn skip(t: &Task, title: &str, text: &str) -> Result<Option<String>, String> {
    let n = text.chars().count();
    if t.min_chars > 0 && n < t.min_chars {
        return Ok(Some("Shorter than the minimum".into()));
    }
    if t.max_chars > 0 && n > t.max_chars {
        return Ok(Some("Longer than the maximum".into()));
    }
    if scan::is_redirect(text) && t.redirects_skip {
        return Ok(Some("Redirect".into()));
    }
    if t.dp_skip && templates::is_disambiguation(text) {
        return Ok(Some("Disambiguation page".into()));
    }
    if if t.ignore_nobots {
        scan::in_use(text).is_some()
    } else {
        scan::blocked(text)
    } {
        return Ok(Some("Contains {{nobots}} or {{meebezig}}".into()));
    }
    let avoid: Vec<String> = t
        .skip_templates_over
        .iter()
        .map(|s| templates::name_from(s))
        .filter(|s| !s.is_empty())
        .collect();
    if let Some(s) = templates::every(text)
        .into_iter()
        .find(|s| avoid.contains(&s.name))
    {
        return Ok(Some(format!("Contains the template {}", s.name)));
    }
    if t.skip_no_links && !text.contains("[[") {
        return Ok(Some("Contains no links".into()));
    }
    if t.need_remark && crate::check::check(text).errors.is_empty() {
        return Ok(Some("Check text finds no mistakes".into()));
    }
    if t.condition_after {
        Ok(None)
    } else {
        texts(t, title, text)
    }
}

/// The texts a page must or may not contain.
pub fn texts(t: &Task, title: &str, text: &str) -> Result<Option<String>, String> {
    at(&t.host);
    let contains = |p: &str| -> Result<bool, String> {
        let r = Rule {
            find: p.into(),
            regex: t.condition_regex,
            casesensitive: t.condition_case,
            ..Default::default()
        };
        compile(&r, &Title(title))?
            .is_match(text)
            .map_err(|_| "The condition is too heavy for this page".into())
    };
    if !t.must_containing.is_empty() && !contains(&t.must_containing)? {
        return Ok(Some("Does not contain the required text".into()));
    }
    if !t.mag_not_containing.is_empty() && contains(&t.mag_not_containing)? {
        return Ok(Some("Contains excluded text".into()));
    }
    Ok(None)
}

/// Corrections that depend on the page or on taste: not in the button that cleans up everything.
pub const BY_CHOICE: &[&str] = &[
    "bold_title",
    "hard_spaces",
    "dashes",
    "english_dates",
    "order",
    "ref_list",
    "cat_space",
];

/// Why the result is not worth an edit, or None.
pub fn skip_result(
    t: &Task,
    title: &str,
    old: &str,
    u: &Outcome,
) -> Result<Option<String>, String> {
    let bare = |s: &str| s.split_whitespace().collect::<String>();
    let why = if t.need_rule && !u.causes.iter().any(|c| c.starts_with("Rule:")) {
        "Find and replace changed nothing"
    } else if t.need_typo && !u.causes.iter().any(|c| c == "Spelling list") {
        "The spelling list changed nothing"
    } else if t.skip_fixes && u.causes.iter().all(|c| c.starts_with("Correction:")) {
        "Only standard corrections"
    } else if t.skip_space && bare(old) == bare(&u.text) {
        "Only spaces and line breaks would change"
    } else if t.skip_case && old.to_lowercase() == u.text.to_lowercase() {
        "Only capitals would change"
    } else {
        return if t.condition_after {
            texts(t, title, &u.text)
        } else {
            Ok(None)
        };
    };
    Ok(Some(why.into()))
}
