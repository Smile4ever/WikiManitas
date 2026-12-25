//! Subjects for a new article: links to missing articles on a wish list, and articles that other languages have.
use crate::disambig::{plain, LINK};
use crate::problemlist::title_from;
use crate::translate::{source_for, source_url, target::Target};
use crate::{db::Settings, state::AppState, wiki::Wiki, Res};
use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;
use tauri::State;

#[derive(Serialize, Default, Clone, Debug, PartialEq)]
pub struct Idea {
    pub title: String,
    /// Heading it is under, or what the article is about.
    pub about: String,
    /// The article in another language, if known.
    pub language: String,
    pub source: String,
    /// In how many languages it exists; zero is unknown.
    pub languages: i64,
    /// How many pages link to it; zero is unknown.
    pub links: i64,
    /// A page with this title exists: a redirect, or an article that is not linked to the other language yet.
    pub taken: bool,
}
#[derive(Serialize)]
pub struct Places {
    page: String,
    topics: Vec<String>,
}

/// Your wish list, as a title in the settings table. Every wiki other than the Dutch Wikipedia has its own.
fn key(settings: &Settings) -> String {
    match &settings.other {
        None => "idea_page".into(),
        Some(o) => format!("idea_page {}", o.host),
    }
}
/// The page of a Wikipedia with the articles people ask for. Empty if it is not known.
fn wanted(settings: &Settings) -> &'static str {
    match settings.real_host().strip_suffix(".wikipedia.org") {
        Some("nl") => "Wikipedia:Gewenste artikelen",
        Some("en") => "Wikipedia:Requested articles",
        Some("de") => "Wikipedia:Artikelwünsche",
        Some("fr") => "Wikipédia:Articles à créer",
        Some("es") => "Wikipedia:Artículos solicitados",
        Some("it") => "Wikipedia:Voci richieste",
        Some("pt") => "Wikipédia:Artigos pedidos",
        Some("sv") => "Wikipedia:Önskelista",
        Some("ru") => "Википедия:К созданию",
        Some("ja") => "Wikipedia:執筆依頼",
        _ => "",
    }
}
/// How people call a list of articles they want.
const OWN: [&str; 6] = [
    "gewenst",
    "Gewenst",
    "Gewenste artikelen",
    "gewenste artikelen",
    "wishlist",
    "Wishlist",
];
const MOST: usize = 2000;

/// `:en:Title`, as a link to another language.
fn foreign(link: &str) -> Option<(String, String)> {
    let (language, title) = link.strip_prefix(':')?.split_once(':')?;
    let language = language.trim();
    // "en", "simple" or "zh-min-nan", but not "category" or "wikisource".
    let first = language.split('-').next().unwrap_or("");
    let code = ((2..=3).contains(&first.len()) || first == "simple")
        && language
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b == b'-');
    // "d" and "w" are other projects; these are too, and have more letters.
    let ok = code
        && !["mw", "wp", "voy"].contains(&language)
        && !title.trim().is_empty()
        && !title.trim_start().starts_with(':');
    ok.then(|| (language.to_string(), title_from(title)))
}
/// Links to files, users and other projects are no articles. A title such as "Alien: Isolation" is.
fn is_article(link: &str) -> bool {
    let before = link
        .trim()
        .split_once(':')
        .map_or(String::new(), |x| x.0.trim().to_lowercase());
    !link.trim().is_empty()
        && !link.starts_with([':', '/'])
        && (before.is_empty()
            || !(crate::problemlist::elsewhere(link)
                || crate::problemlist::is_namespace(&before)
                || [
                    "afbeelding",
                    "image",
                    "speciaal",
                    "special",
                    "wp",
                    "h",
                    "d",
                    "s",
                    "b",
                    "n",
                    "q",
                    "v",
                    "w",
                    "c",
                    "wikt",
                    "commons",
                    "meta",
                    "species",
                    "gebruikster",
                    "phab",
                    "mw",
                ]
                .contains(&before.as_str())))
}

/// For tests: on the Dutch Wikipedia.
#[cfg(test)]
pub fn from_page(text: &str) -> Vec<Idea> {
    from_page_on(text, "nl")
}
/// Every article on the page, in order and with what the line says about it. Whether it exists is not known yet.
/// `to` is the language of the wiki.
fn from_page_on(text: &str, to: &str) -> Vec<Idea> {
    static OUT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?is)<!--.*?-->|<nowiki>.*?</nowiki>").unwrap());
    static URL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"https?://[a-z-]+\.(?:m\.)?wikipedia\.org/wiki/[^\s\]|<>]+").unwrap()
    });
    let text = OUT.replace_all(text, "");
    let (mut heading, mut seen, mut out) =
        (String::new(), std::collections::HashSet::new(), vec![]);
    for line in text.lines() {
        let l = line.trim();
        if l.len() > 2 && l.starts_with('=') && l.ends_with('=') {
            heading = plain(l.trim_matches('='));
            continue;
        }
        let mut wanted: Vec<(usize, String)> = vec![];
        let mut others: Vec<(usize, (String, String))> = vec![];
        for c in LINK.captures_iter(l) {
            let at = c.get(0).unwrap().start();
            if let Some(x) = foreign(&c[1]) {
                others.push((at, x))
            } else if is_article(&c[1]) {
                wanted.push((at, title_from(&c[1])))
            }
        }
        others.extend(
            URL.find_iter(l)
                .filter_map(|m| Some((m.start(), source_for(m.as_str(), "", to).ok()?))),
        );
        others.sort_by_key(|x| x.0);
        // Only the article in another language: that title is the best guess.
        if wanted.is_empty() {
            wanted.extend(others.first().map(|(at, x)| (*at, x.1.clone())));
        }
        for (n, (at, title)) in wanted.iter().enumerate() {
            if out.len() >= MOST {
                return out;
            }
            if !seen.insert(title.clone()) {
                continue;
            }
            let until = wanted.get(n + 1).map_or(usize::MAX, |x| x.0);
            // The other language is after the title; on a line of its own it can also be before it.
            let other = others
                .iter()
                .find(|x| x.0 >= *at && x.0 < until)
                .or(others.first().filter(|_| wanted.len() == 1));
            let (language, source) = other.map(|x| x.1.clone()).unwrap_or_default();
            out.push(Idea {
                title: title.clone(),
                about: heading.clone(),
                language,
                source,
                ..Default::default()
            });
        }
    }
    out
}

/// Where to look for ideas: your own list, if there is one, and the lists per subject.
#[tauri::command]
pub async fn idea_places(state: State<'_, AppState>, wiki: String) -> Res<Places> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let (wanted, to) = (wanted(&settings), Target::of(&state.db(), &settings)?);
    let wiki = Wiki::new(&settings.api_url, &settings.user)?;
    let kept = state.db().value(&key(&settings))?.filter(|p| !p.is_empty());
    let name = crate::preferences::account(&settings.as_main_account());
    let page = match kept {
        Some(p) => p,
        None if name.is_empty() => wanted.into(),
        None => {
            let own: Vec<String> = OWN
                .iter()
                .map(|x| format!("{}:{name}/{x}", to.words.user))
                .collect();
            let there = wiki.revisions(&own).await?;
            own.into_iter()
                .find(|t| there.contains_key(t))
                .unwrap_or(wanted.into())
        }
    };
    let topics = match wanted.split_once(':') {
        Some((_, name)) => wiki
            .list("prefix", name, "4", 1000, 0, || false)
            .await
            .unwrap_or_default(),
        None => vec![],
    };
    Ok(Places { page, topics })
}

/// The articles on a page that do not exist yet. Works for a wish list, but also for an ordinary article.
#[tauri::command]
pub async fn ideas_page(state: State<'_, AppState>, wiki: String, title: String) -> Res<Vec<Idea>> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let to = Target::of(&state.db(), &settings)?;
    let title = crate::workbench::list::titles_from(&title)
        .into_iter()
        .next()
        .ok_or("Enter the title or address of a wiki page.")?;
    let wiki = Wiki::new(&settings.api_url, &settings.user)?;
    let p = wiki
        .pages(std::slice::from_ref(&title))
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| format!("The page {title} does not exist."))?
        .1;
    // A page such as the start of the wanted articles only points to other lists; that is no reason to forget your own.
    let mut out = from_page_on(&p.text, &to.code);
    let there = wiki
        .revisions(&out.iter().map(|x| x.title.clone()).collect::<Vec<_>>())
        .await?;
    out.retain(|x| !there.contains_key(&x.title));
    if !out.is_empty() {
        state.db().set_value(&key(&settings), &title)?;
    }
    Ok(out)
}

/// Articles about a subject in another language, without a counterpart here. Those in the most languages come first,
/// and titles that are already in use last.
#[tauri::command]
pub async fn ideas_abroad(
    state: State<'_, AppState>,
    wiki: String,
    language: String,
    subject: String,
) -> Res<Vec<Idea>> {
    let (language, subject) = (language.trim().to_lowercase(), subject.trim().to_string());
    if subject.is_empty()
        || !language
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b == b'-')
    {
        return Err("Enter a subject first.".into());
    }
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let to = Target::of(&state.db(), &settings)?;
    let mut out = Wiki::new(&source_url(&settings, &language), &settings.user)?
        .without_counterpart(&subject, &to.code, 400)
        .await?;
    let there = Wiki::new(&settings.api_url, &settings.user)?
        .revisions(&out.iter().map(|x| x.title.clone()).collect::<Vec<_>>())
        .await?;
    out.iter_mut()
        .for_each(|x| (x.language, x.taken) = (language.clone(), there.contains_key(&x.title)));
    out.sort_by_key(|x| (x.taken, std::cmp::Reverse(x.languages)));
    Ok(out)
}

/// Missing articles with the most links to them. Wikipedia makes that list a few times a month, so see what was written since.
#[tauri::command]
pub async fn ideas_linked(state: State<'_, AppState>, wiki: String) -> Res<Vec<Idea>> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let wiki = Wiki::new(&settings.api_url, &settings.user)?;
    let mut out: Vec<Idea> = wiki
        .wanted(1000)
        .await?
        .into_iter()
        .map(|(title, links)| Idea {
            title,
            links,
            ..Default::default()
        })
        .collect();
    let there = wiki
        .revisions(&out.iter().map(|x| x.title.clone()).collect::<Vec<_>>())
        .await?;
    out.retain(|x| !there.contains_key(&x.title));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_wish_list_on_another_wiki() {
        let t = "* https://nl.wikipedia.org/wiki/Fiets\n* https://de.wikipedia.org/wiki/Fahrrad";
        let r = from_page_on(t, "de");
        assert_eq!(r.len(), 1);
        assert_eq!(
            (r[0].language.as_str(), r[0].source.as_str()),
            ("nl", "Fiets")
        );
    }
    #[test]
    fn reads_a_wish_list() {
        let t = "[[Wikipedia:Gewenste artikelen/Vrije software|Lijst]]\n== Muziek<ref>x</ref> ==\n* [[Hector Acosta]] ([[Los Acosta]])\n* [[Yuri (zangeres)]]: [[:es:Yuri (cantante)]]\n* [[Silvana Ibarra]] - https://en.wikipedia.org/wiki/Silvana_Ibarra\n<!-- [[Verborgen]] -->\n== Algemeen ==\n* [[:en:Pusheen]] als [[pusheen (kat)|Pusheen]]\n* [[:en:Great Oxidation Event]] (titel?)\n[[Automake]]&nbsp;([[:en:Automake|en]])&nbsp;- [[Belsafe]] - [[chroot]] [[:d:Q175297]]\n* [[Alien: Isolation]] [[:categorie:Muziek]] [[:wikisource:X]] [[wikiquote:X]] [[Bestand:X.jpg]] [[Hector Acosta]]";
        let r = from_page(t);
        let short: Vec<String> = r
            .iter()
            .map(|x| format!("{}|{}|{}:{}", x.title, x.about, x.language, x.source))
            .collect();
        assert_eq!(
            short,
            [
                "Hector Acosta|Muziek|:",
                "Los Acosta|Muziek|:",
                "Yuri (zangeres)|Muziek|es:Yuri (cantante)",
                "Silvana Ibarra|Muziek|en:Silvana Ibarra",
                "Pusheen (kat)|Algemeen|en:Pusheen",
                "Great Oxidation Event|Algemeen|en:Great Oxidation Event",
                "Automake|Algemeen|en:Automake",
                "Belsafe|Algemeen|:",
                "Chroot|Algemeen|:",
                "Alien: Isolation|Algemeen|:",
            ]
        );
    }
}
