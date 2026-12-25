//! The class of an article in the quality scale of the English Wikipedia, for the templates of WikiProjects on its talk page.
use crate::rules::Task;
use crate::wiki::{Res, Wiki};
use crate::{scan, templates};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

static SPOT: LazyLock<Regex> = LazyLock::new(|| Regex::new("%%class(:estimate)?%%").unwrap());

/// The article that belongs to a talk page.
#[derive(Default)]
pub struct Subject {
    title: String,
    text: String,
    revision: i64,
    disambiguation: bool,
}

/// What is known about the class of one article.
#[derive(Default)]
pub struct Found {
    sure: Option<&'static str>,
    estimate: Option<&'static str>,
}
impl Found {
    /// For the reviewer. A page with a note is never saved automatically.
    pub fn note(&self) -> Option<String> {
        self.estimate
            .map(|c| format!("The class {c} is an estimate by a model of Wikimedia. Check it."))
    }
}

pub fn used(t: &Task) -> bool {
    serde_json::to_string(t).is_ok_and(|j| SPOT.is_match(&j))
}
fn wants_estimate(t: &Task) -> bool {
    serde_json::to_string(t).is_ok_and(|j| j.contains("%%class:estimate%%"))
}

fn known(value: &str) -> Option<&'static str> {
    Some(match value.trim().to_lowercase().as_str() {
        "stub" => "Stub",
        "start" => "Start",
        "c" => "C",
        "b" => "B",
        "ga" => "GA",
        "a" => "A",
        "fa" => "FA",
        "fl" => "FL",
        "list" => "List",
        "sia" => "SIA",
        "disambig" | "disambiguation" | "dab" => "Disambig",
        _ => return None,
    })
}

/// What the templates on the talk page say.
enum Given {
    /// The banner shell has a class, and the templates in it take that over.
    Shell,
    Class(&'static str),
    /// The templates do not agree.
    Divided,
    Nothing,
}
fn given(talk: &str) -> Given {
    let mut all = HashSet::new();
    for s in templates::every(talk) {
        let value = s
            .params
            .iter()
            .rev()
            .find(|p| p.name.eq_ignore_ascii_case("class"))
            .and_then(|p| Some(talk[p.after_is?..p.end].trim()))
            .filter(|v| !v.is_empty());
        let Some(value) = value else { continue };
        if templates::is_shell(&s) {
            return Given::Shell;
        }
        all.extend(known(value));
    }
    let mut all = all.into_iter();
    match (all.next(), all.next()) {
        (None, _) => Given::Nothing,
        (Some(c), None) => Given::Class(c),
        _ => Given::Divided,
    }
}

/// Words of the text itself, without templates, tables and footnotes.
fn words(t: &str) -> usize {
    static ASIDE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?s)<!--.*?-->|<ref\b[^>]*/>|<ref\b.*?</ref>|\{\|.*?\n\|\}|\[\[[^\[\]|]*:[^\[\]]*\]\]").unwrap()
    });
    let (mut plain, mut at) = (String::new(), 0);
    for s in templates::every(t) {
        if s.begin >= at {
            plain.push_str(&t[at..s.begin]);
            plain.push(' ');
            at = s.end;
        }
    }
    plain.push_str(&t[at..]);
    ASIDE
        .replace_all(&plain, " ")
        .split_whitespace()
        .filter(|w| w.contains(char::is_alphabetic))
        .count()
}

/// Only what the article itself shows without a doubt.
fn visible(a: &Subject) -> Option<&'static str> {
    // On the English Wikipedia an article with more words is rarely a stub; then the template was forgotten.
    const LONGEST_STUB: usize = 500;
    if a.disambiguation || templates::is_disambiguation(&a.text) {
        return Some("Disambig");
    }
    let title = a.title.to_lowercase();
    if ["list of ", "lists of ", "lijst van "]
        .iter()
        .any(|x| title.starts_with(x))
    {
        return Some("List");
    }
    let stub = templates::every(&a.text).iter().any(|s| {
        let n = s.name.to_lowercase();
        // {{Section stub}} is about one section.
        (n == "stub" || n.ends_with("-stub") || n.ends_with(" stub") || n == "beginnetje")
            && !n.starts_with("sect")
    });
    (stub && words(&a.text) <= LONGEST_STUB).then_some("Stub")
}

/// The articles that belong to these talk pages. Other pages are not in the answer.
pub async fn subjects(w: &Wiki, titles: &[String]) -> Res<HashMap<String, Subject>> {
    let mut out = HashMap::new();
    for part in titles.chunks(50) {
        let v = w
            .query(&[
                ("action", "query"),
                ("prop", "info"),
                ("inprop", "associatedpage"),
                ("titles", &part.join("|")),
            ])
            .await?;
        let list = |v: &serde_json::Value, what: &str| -> Vec<serde_json::Value> {
            v["query"][what].as_array().cloned().unwrap_or_default()
        };
        let mut talk: HashMap<String, String> = list(&v, "pages")
            .iter()
            .filter(|p| p["ns"] == 1)
            .filter_map(|p| {
                Some((
                    p["title"].as_str()?.into(),
                    p["associatedpage"].as_str()?.into(),
                ))
            })
            .collect();
        for n in list(&v, "normalized") {
            if let (Some(from), Some(to)) = (n["from"].as_str(), n["to"].as_str()) {
                if let Some(a) = talk.get(to).cloned() {
                    talk.insert(from.into(), a);
                }
            }
        }
        let articles: Vec<String> = talk
            .values()
            .cloned()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        if articles.is_empty() {
            continue;
        }
        let v = w
            .query(&[
                ("action", "query"),
                ("prop", "pageprops"),
                ("ppprop", "disambiguation"),
                ("titles", &articles.join("|")),
            ])
            .await?;
        let vague: HashSet<String> = list(&v, "pages")
            .iter()
            .filter(|p| p["pageprops"].get("disambiguation").is_some())
            .filter_map(|p| p["title"].as_str().map(String::from))
            .collect();
        let pages: HashMap<_, _> = w.pages(&articles).await?.into_iter().collect();
        for (talk, article) in talk {
            if let Some(p) = pages.get(&article) {
                out.insert(
                    talk,
                    Subject {
                        text: p.text.clone(),
                        revision: p.revision,
                        disambiguation: vague.contains(&article),
                        title: article,
                    },
                );
            }
        }
    }
    Ok(out)
}

/// The class for the templates on this talk page, if there is one to fill in.
pub async fn find(w: &Wiki, t: &Task, talk: &str, article: Option<&Subject>) -> Res<Found> {
    let sure = |c| Found {
        sure: Some(c),
        estimate: None,
    };
    let Some(a) = article.filter(|a| !scan::is_redirect(&a.text)) else {
        return Ok(Found::default());
    };
    match given(talk) {
        Given::Shell | Given::Divided => return Ok(Found::default()),
        Given::Class(c) => return Ok(sure(c)),
        Given::Nothing => {}
    }
    if let Some(c) = visible(a) {
        return Ok(sure(c));
    }
    // Other Wikipedias have a scale of their own.
    if !wants_estimate(t) || t.host != "en.wikipedia.org" {
        return Ok(Found::default());
    }
    Ok(Found {
        sure: None,
        estimate: w.predicted_class(a.revision).await?.as_deref().map(capped),
    })
}
/// Above B, people decide on Wikipedia after a review.
fn capped(c: &str) -> &'static str {
    known(c)
        .filter(|c| ["Stub", "Start", "C"].contains(c))
        .unwrap_or("B")
}

/// Task with the class of this article. Without a class, a template is added without that parameter; other edits are dropped.
pub fn task_along(t: &Task, f: &Found) -> Task {
    static PARAM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?:^|\|)[^|{}=]*=\s*%%class(:estimate)?%%\s*(\||$)").unwrap()
    });
    let class = |c: &regex::Captures| {
        f.sure
            .or(f.estimate.filter(|_| c.get(1).is_some()))
            .map(String::from)
    };
    let mut t = t.clone();
    for a in t.templates.iter_mut().filter(|a| a.action == "add") {
        a.value = PARAM
            .replace_all(&a.value, |c: &regex::Captures| {
                if class(c).is_some() {
                    c[0].to_string()
                } else {
                    c[2].to_string()
                }
            })
            .into_owned();
    }
    crate::rules::fill_in(&t, &SPOT, &class)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::templates::Action;

    fn article(title: &str, text: &str) -> Subject {
        Subject {
            title: title.into(),
            text: text.into(),
            ..Default::default()
        }
    }
    #[test]
    fn class_from_the_article() {
        let stub = "'''X''' is a village.\n\n{{Belgium-geo-stub}}";
        assert_eq!(visible(&article("X", stub)), Some("Stub"));
        assert_eq!(visible(&article("X", "Text. {{Stub}}")), Some("Stub"));
        assert_eq!(visible(&article("X", "Text. {{Section stub}}")), None);
        assert_eq!(visible(&article("X", "Text.")), None);
        // A long article with a forgotten stub template; words in footnotes and templates do not count.
        let long = "word ".repeat(501);
        assert_eq!(visible(&article("X", &format!("{long}{{{{stub}}}}"))), None);
        let aside = format!("Text.<ref>{long}</ref> {{{{Infobox|a={long}}}}} {{{{stub}}}}");
        assert_eq!(visible(&article("X", &aside)), Some("Stub"));
        assert_eq!(visible(&article("List of rivers", "x")), Some("List"));
        assert_eq!(
            visible(&article("Mercury", "{{Disambiguation}}")),
            Some("Disambig")
        );
    }
    #[test]
    fn class_from_the_talk_page() {
        let is = |t: &str| match given(t) {
            Given::Shell => "shell",
            Given::Class(c) => c,
            Given::Divided => "divided",
            Given::Nothing => "",
        };
        assert_eq!(
            is("{{WikiProject A|class=start}}\n{{WikiProject B|class= }}"),
            "Start"
        );
        assert_eq!(
            is("{{WikiProject A|class=B}}{{WikiProject B|class=C}}"),
            "divided"
        );
        assert_eq!(
            is("{{WPBS|class=C|1=\n{{WikiProject A|class=B}}\n}}"),
            "shell"
        );
        assert_eq!(is("{{WPBS|1=\n{{WikiProject A|class=dab}}\n}}"), "Disambig");
        assert_eq!(is("{{Box|class=wikitable}} {{WikiProject A|class=}}"), "");
    }
    #[test]
    fn fills_in_or_leaves_out() {
        let t = Task {
            templates: vec![
                Action {
                    template: "WikiProject A".into(),
                    action: "add".into(),
                    value: "class=%%class%%|importance=low".into(),
                    ..Default::default()
                },
                Action {
                    template: "WikiProject A".into(),
                    action: "param_fill".into(),
                    param: "class".into(),
                    value: "%%class:estimate%%".into(),
                },
            ],
            ..Default::default()
        };
        assert!(used(&t) && wants_estimate(&t));
        let values = |sure, estimate| {
            let t = task_along(&t, &Found { sure, estimate });
            assert!(!used(&t));
            t.templates.into_iter().map(|a| a.value).collect::<Vec<_>>()
        };
        assert_eq!(
            values(Some("Stub"), None),
            ["class=Stub|importance=low", "Stub"]
        );
        assert_eq!(values(None, Some("C")), ["|importance=low", "C"]);
        assert_eq!(values(None, None), ["|importance=low"]);
        assert_eq!(
            (capped("GA"), capped("FA"), capped("Start")),
            ("B", "B", "Start")
        );
    }
}
