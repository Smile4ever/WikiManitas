//! Adding, removing and reading categories.
use super::fixes::first_upper;
use super::HERE;
use crate::scan;
use regex::Regex;
use std::sync::LazyLock;

pub(super) fn cat_re() -> Regex {
    HERE.with(|h| h.borrow().as_ref().map(|x| x.0.clone()))
        .unwrap_or_else(|| CAT.clone())
}

pub(super) fn cat_link(rest: &str) -> String {
    HERE.with(|h| {
        format!(
            "[[{}:{rest}]]",
            h.borrow().as_ref().map_or("Categorie", |x| &x.1)
        )
    })
}

/// What files are called on this wiki.
pub(super) fn file_name() -> String {
    HERE.with(|h| {
        h.borrow()
            .as_ref()
            .map_or("Bestand".into(), |x| x.2.clone())
    })
}

/// A category link, in Dutch or English.
pub(super) static CAT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\[\[\s*(?:categorie|category)\s*:\s*([^\]|\n]+?)\s*(\|[^\]\n]*)?\]\]").unwrap()
});

pub(super) fn cat_name(s: &str) -> String {
    let s = s.trim().trim_start_matches("[[").trim_end_matches("]]");
    let heading = s.split_once(':').map(|(k, x)| {
        (
            cat_re().is_match(&format!("[[{k}:x]]")) || k.trim().eq_ignore_ascii_case("categorie"),
            x,
        )
    });
    let plain = heading.filter(|k| k.0).map_or(s, |x| x.1);
    first_upper(plain)
}

pub(super) fn categories(t: &str) -> Vec<String> {
    let m = scan::edit_mask(t, false);
    cat_re()
        .captures_iter(t)
        .filter(|c| !m[c.get(0).unwrap().start()])
        .map(|c| first_upper(&c[1]))
        .collect()
}

pub(super) fn category_removed(t: &str, name: &str) -> String {
    let m = scan::edit_mask(t, false);
    let (mut out, mut l) = (String::new(), 0);
    for c in cat_re().captures_iter(t) {
        let g = c.get(0).unwrap();
        if m[g.start()] || first_upper(&c[1]) != name {
            continue;
        }
        out.push_str(&t[l..g.start()]);
        l = g.end();
        if (out.is_empty() || out.ends_with('\n')) && t[l..].starts_with('\n') {
            l += 1;
        }
    }
    out.push_str(&t[l..]);
    out
}

pub(super) fn category_added(t: &str, name: &str) -> String {
    lazy!(REMARK, r"^[ \t]*<!--[^\n]*?-->");
    let m = scan::edit_mask(t, false);
    let rule = cat_link(name);
    match cat_re().find_iter(t).filter(|g| !m[g.start()]).last() {
        Some(g) => {
            // A comment behind a category belongs to that category.
            let at = g.end() + REMARK.find(&t[g.end()..]).map_or(0, |c| c.end());
            format!("{}\n{rule}{}", &t[..at], &t[at..])
        }
        None => {
            let (text, below) = t.split_at(crate::tidy::personal_data(t));
            let gap = if below.is_empty() { "" } else { "\n\n" };
            format!("{}\n\n{rule}{gap}{below}", text.trim_end())
        }
    }
}
