//! Lists of pages from two tools of Wikimedia volunteers: a query on PetScan, and a list that is kept on PagePile.
//! The tool decides the namespaces. Items on Wikidata become the pages of this wiki; a list for another wiki is refused,
//! because the same title is another page there.
use crate::db::Settings;
use crate::error::{Error, Kind};
use crate::{problemlist::title_on, scan, wiki::Wiki, wikidata, Res};
use serde_json::Value;
use std::collections::HashSet;
use std::time::Duration;
use url::Url;

const PETSCAN: &str = "https://petscan.toolforge.org/";
const PAGEPILE: &str = "https://pagepile.toolforge.org/api.php";
const WIKIDATA: &str = "wikidatawiki";
/// Of an answer, in bytes. That is more than a million titles.
const LARGEST: usize = 60_000_000;

fn number(s: &str) -> Option<String> {
    let s = s.trim();
    let n: u64 = s.parse().ok()?;
    (n > 0).then(|| n.to_string())
}
/// What an address asks for, if it is one of this tool.
fn asked(address: &str, tool: &str) -> Option<Vec<(String, String)>> {
    let u = Url::parse(address.trim()).ok()?;
    let host = u.host_str()?;
    // They had other addresses before, such as petscan.wmflabs.org and tools.wmflabs.org/pagepile.
    let ours = [".toolforge.org", ".wmcloud.org", ".wmflabs.org"]
        .iter()
        .any(|x| host.ends_with(x));
    let there = host.split('.').next() == Some(tool) || u.path().starts_with(&format!("/{tool}/"));
    (ours && there).then(|| u.query_pairs().into_owned().collect())
}
/// Parameters about the form of the answer, and not about which pages are in it.
const FORM: [&str; 7] = [
    "format",
    "doit",
    "callback",
    "sparse",
    "output_compatability",
    "interface_language",
    "active_tab",
];

/// How the source is kept: a number, or for PetScan the address of a query without one.
pub fn tidy(kind: &str, value: &str) -> Res<String> {
    if let Some(n) = number(value) {
        return Ok(n);
    }
    if kind == "pagepile" {
        return asked(value, "pagepile")
            .and_then(|q| number(&q.iter().find(|x| x.0 == "id")?.1))
            .ok_or("This is not the number or the address of a list on PagePile.".into());
    }
    let mut q = asked(value, "petscan").unwrap_or_default();
    q.retain(|(k, v)| !FORM.contains(&k.as_str()) && !v.is_empty());
    match &q[..] {
        [] => Err("This is not the PSID or the address of a query on PetScan.".into()),
        [(k, v)] if k == "psid" => {
            number(v).ok_or("This is not the PSID or the address of a query on PetScan.".into())
        }
        _ => {
            let mut u = Url::parse(PETSCAN).map_err(|e| e.to_string())?;
            u.query_pairs_mut().extend_pairs(&q);
            Ok(u.into())
        }
    }
}

/// Which wiki a list is for, such as enwiki, and its titles as the tool gives them.
#[derive(Debug, PartialEq, Default)]
struct Found {
    wiki: String,
    titles: Vec<String>,
    /// How many there are, when the answer has only some of them.
    total: usize,
}
fn titles(v: &Value) -> Vec<String> {
    v["pages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(String::from))
        .collect()
}
fn from_petscan(v: &Value) -> Res<Found> {
    if let Some(e) = v["error"].as_str() {
        return Err(if e.contains("internal server error") {
            "PetScan could not run this query. Try it there, or try again later.".into()
        } else {
            format!("PetScan could not run this query: {e}").into()
        });
    }
    if !v["pages"].is_array() {
        return Err("PetScan could not run this query. Try it there, or try again later.".into());
    }
    // It names the wiki of the categories, also when the pages come from somewhere else.
    let asked = v["query"]
        .as_str()
        .and_then(|a| asked(a, "petscan"))
        .unwrap_or_default();
    let get = |k: &str| {
        asked
            .iter()
            .find(|x| x.0 == k)
            .map(|x| x.1.trim())
            .filter(|x| !x.is_empty())
    };
    let wiki = if v["namespaces"]["4"] == "Wikidata" {
        Some(WIKIDATA)
    } else {
        match get("common_wiki") {
            Some("other") => get("common_wiki_other"),
            Some("manual") => get("manual_list_wiki"),
            _ => None,
        }
        .or(v["wiki"].as_str())
    };
    let titles = titles(v);
    Ok(Found {
        wiki: wiki.unwrap_or("").into(),
        total: titles.len(),
        titles,
    })
}
fn from_pagepile(v: &Value, nr: &str) -> Res<Found> {
    if v["status"].as_str().is_some_and(|s| s.starts_with("ERROR")) {
        return Err(format!(
            "PagePile has no list with the number {nr}, or its pages are no longer there."
        )
        .into());
    }
    if !v["pages"].is_array() {
        return Err(Error::new(Kind::SourceAway, "PagePile cannot be reached."));
    }
    let titles = titles(v);
    Ok(Found {
        wiki: v["wiki"].as_str().unwrap_or("").into(),
        total: v["pages_total"]
            .as_u64()
            .map_or(0, |n| n as usize)
            .max(titles.len()),
        titles,
    })
}

/// Errors of these tools also come as JSON, so only an answer without JSON means that the tool is not there.
async fn ask(tool: &str, address: &str, form: &[(String, String)]) -> Res<Value> {
    let away = || Error::new(Kind::SourceAway, format!("{tool} cannot be reached."));
    let mut r = reqwest::Client::builder()
        // A heavy query on PetScan takes minutes.
        .timeout(Duration::from_secs(300))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("WikiManitas/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| e.to_string())?
        .post(address)
        .form(form)
        .send()
        .await
        .map_err(|_| away())?;
    let status = r.status();
    let mut b = vec![];
    while let Some(c) = r.chunk().await.map_err(|_| away())? {
        b.extend_from_slice(&c);
        if b.len() > LARGEST {
            return Err("This list is too large. Make the query stricter.".into());
        }
    }
    serde_json::from_slice(&b).map_err(|_| {
        if status.is_success() {
            away()
        } else {
            let code = status.as_u16();
            away().with_text(|e| format!("{e} (HTTP {code})"))
        }
    })
}
async fn fetch(kind: &str, value: &str, most: usize) -> Res<Found> {
    let value = tidy(kind, value)?;
    let pair = |k: &str, v: &str| (k.to_string(), v.to_string());
    if kind == "pagepile" {
        let form = [
            pair("action", "get_data"),
            pair("format", "json"),
            pair("id", &value),
            pair("limit", &most.to_string()),
        ];
        return from_pagepile(&ask("PagePile", PAGEPILE, &form).await?, &value);
    }
    let mut form = asked(&value, "petscan").unwrap_or_else(|| vec![pair("psid", &value)]);
    form.extend([
        pair("doit", "1"),
        pair("format", "json"),
        // Only the full titles, and the name of the wiki.
        pair("output_compatability", "quick-intersection"),
        pair("sparse", "1"),
    ]);
    from_petscan(&ask("PetScan", PETSCAN, &form).await?)
}

/// The pages for a task.
pub struct Pages {
    pub titles: Vec<String>,
    /// The source has more than were taken.
    pub more: bool,
    /// Items on Wikidata without a page on this wiki.
    without: usize,
}
impl Pages {
    /// What to tell next to the number of pages; empty if there is nothing.
    pub fn says(&self) -> String {
        let mut s = String::new();
        if self.more {
            s.push_str(&format!(
                " The source has more; the app took the first {}.",
                self.titles.len()
            ));
        }
        if self.without > 0 {
            s.push_str(&format!(
                " Left out {} items on Wikidata without a page on this wiki.",
                self.without
            ));
        }
        s
    }
}

/// Are these titles of this wiki? `Err`: of another one, and then nothing can be done with them.
fn of_this_wiki(wiki: &str, site: &str) -> Res<bool> {
    if wiki == site {
        return Ok(true);
    }
    if wiki == WIKIDATA {
        return Ok(false);
    }
    Err(format!("This list is for {wiki}, and this task works on {site}. Make a list for {site}, or one with items on Wikidata.").into())
}
fn clean(titles: Vec<String>, host: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    titles
        .iter()
        .map(|t| title_on(host, t))
        .filter(|t| !t.is_empty() && !scan::is_special(t) && seen.insert(t.clone()))
        .collect()
}

/// The pages of a query on PetScan or a list on PagePile, at most `most`. After a stop there can be fewer.
pub async fn get(
    settings: &Settings,
    kind: &str,
    value: &str,
    most: usize,
    stop: impl Fn() -> bool,
) -> Res<Pages> {
    let mut work = std::pin::pin!(fetch(kind, value, most));
    let found = loop {
        match tokio::time::timeout(Duration::from_millis(300), &mut work).await {
            Ok(r) => break r?,
            Err(_) if stop() => break Found::default(),
            Err(_) => {}
        }
    };
    let mut p = Pages {
        titles: vec![],
        more: found.total > found.titles.len(),
        without: 0,
    };
    // An empty list is for every wiki.
    if found.titles.is_empty() {
        return Ok(p);
    }
    let own = of_this_wiki(&found.wiki, &settings.site())?;
    let host = settings.real_host();
    if own {
        p.titles = clean(found.titles, &host);
    } else {
        let ids: Vec<String> = found
            .titles
            .into_iter()
            .filter(|t| wikidata::is_item(t))
            .collect();
        let w = Wiki::new(&wikidata::api(), &settings.user)?;
        let mut seen = 0;
        for part in ids.chunks(500) {
            if stop() || p.titles.len() > most {
                break;
            }
            let t = wikidata::on_site(&w, part, &settings.site()).await?;
            p.without += part.len() - t.len();
            p.titles.extend(t);
            seen += part.len();
        }
        p.more |= seen < ids.len();
        p.titles = clean(p.titles, &host);
    }
    p.more |= p.titles.len() > most;
    p.titles.truncate(most);
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn numbers_and_addresses() {
        for (kind, given, kept) in [
            ("petscan", " 123 ", "123"),
            ("petscan", "https://petscan.wmcloud.org/?psid=123", "123"),
            ("petscan", "https://petscan.wmflabs.org/?psid=123&format=json&doit=1&negcats=", "123"),
            (
                "petscan",
                "https://petscan.toolforge.org/?language=en&categories=Coffee%20beans&ns%5B14%5D=1&format=html&doit=Do%20it!&negcats=",
                "https://petscan.toolforge.org/?language=en&categories=Coffee+beans&ns%5B14%5D=1",
            ),
            ("pagepile", "60000", "60000"),
            ("pagepile", "https://pagepile.toolforge.org/api.php?id=60000&action=get_data", "60000"),
            ("pagepile", "https://tools.wmflabs.org/pagepile/api.php?action=get_data&id=7", "7"),
        ] {
            let r = tidy(kind, given).unwrap();
            assert_eq!(r, kept, "{given}");
            // What is kept can be read again.
            assert_eq!(tidy(kind, &r).unwrap(), r);
        }
        for (kind, wrong) in [
            ("petscan", "0"),
            ("petscan", "Coffee"),
            ("petscan", "https://petscan.toolforge.org/"),
            ("petscan", "https://petscan.example.org/?psid=1"),
            (
                "petscan",
                "https://petscan.toolforge.org.example.com/?psid=1",
            ),
            ("petscan", "https://pagepile.toolforge.org/?id=1"),
            ("pagepile", "-5"),
            ("pagepile", "https://pagepile.toolforge.org/?menu=new"),
        ] {
            assert!(tidy(kind, wrong).is_err(), "{wrong}");
        }
    }
    /// Shortened answers of 1 January 2027.
    #[test]
    fn answers_of_petscan() {
        let de = json!({"namespaces": {"4": "Wikipedia", "14": "Kategorie"}, "pagecount": 2, "pages": ["Kategorie:Kaffeezubereitung", "Arabica-Kaffee"], "query": "https://petscan.toolforge.org/?categories=Kaffee&language=de", "status": "OK", "wiki": "dewiki"});
        let f = from_petscan(&de).unwrap();
        assert_eq!((f.wiki.as_str(), f.titles.len(), f.total), ("dewiki", 2, 2));
        // With only SPARQL it names the English Wikipedia, but the pages are items.
        let items = json!({"namespaces": {"4": "Wikidata"}, "pages": ["Q100451536"], "query": "https://petscan.toolforge.org/?sparql=x", "wiki": "enwiki"});
        assert_eq!(from_petscan(&items).unwrap().wiki, WIKIDATA);
        let other = json!({"namespaces": {"4": "Wikipedia"}, "pages": [], "query": "https://petscan.toolforge.org/?common%5Fwiki=other&common%5Fwiki%5Fother=dewiki&sparql=x", "wiki": "enwiki"});
        assert_eq!(from_petscan(&other).unwrap().wiki, "dewiki");
        let error = |e: &str| from_petscan(&json!({ "error": e })).unwrap_err();
        assert!(
            error("An internal server error occurred. Please try again later.")
                .ends_with("try again later.")
        );
        assert!(error("No possible data source found in parameters").contains("No possible"));
        assert!(from_petscan(&json!({})).is_err());
    }
    #[test]
    fn answers_of_pagepile() {
        let ca = json!({"pages": ["Abba_Ahimeir", "Dons_(cantant)"], "wiki": "cawiki", "id": 60000, "pages_returned": 2, "pages_total": 115, "sort_order": "ns_title", "language": "ca", "project": "wikipedia"});
        let f = from_pagepile(&ca, "60000").unwrap();
        assert_eq!(
            (f.wiki.as_str(), f.titles.len(), f.total),
            ("cawiki", 2, 115)
        );
        let gone = json!({"status": "ERROR: This pile's data is no longer available."});
        assert!(from_pagepile(&gone, "1").unwrap_err().contains("number 1,"));
        assert!(from_pagepile(&json!({}), "1").is_err());
    }
    #[test]
    fn a_tool_that_is_away_is_not_a_wrong_list() {
        let away = from_pagepile(&json!({}), "1").unwrap_err();
        assert!(away.is(Kind::SourceAway));
        assert_eq!(away, "PagePile cannot be reached.");
        let wrong = from_pagepile(&json!({"status": "ERROR"}), "1").unwrap_err();
        assert!(wrong.is(Kind::Message));
    }
    #[test]
    fn only_pages_of_this_wiki() {
        assert_eq!(of_this_wiki("enwiki", "enwiki"), Ok(true));
        assert_eq!(of_this_wiki(WIKIDATA, "enwiki"), Ok(false));
        assert_eq!(of_this_wiki(WIKIDATA, WIKIDATA), Ok(true));
        assert!(of_this_wiki("dewiki", "enwiki")
            .unwrap_err()
            .contains("dewiki"));
        let t = [
            "coffee_bean",
            "Coffee bean",
            "Special:Search",
            "",
            "Category:Coffee",
        ];
        let t = || t.map(String::from).to_vec();
        assert_eq!(
            clean(t(), "en.wikipedia.org"),
            ["Coffee bean", "Category:Coffee"]
        );
        assert_eq!(clean(t(), "en.wiktionary.org").len(), 3);
    }
    #[test]
    fn tells_what_is_missing() {
        let p = |more, without| Pages {
            titles: vec!["A".into()],
            more,
            without,
        };
        assert_eq!(p(false, 0).says(), "");
        assert!(p(true, 2).says().contains("first 1. Left out 2 items"));
    }
}
