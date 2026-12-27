//! Where link maintenance can start on a wiki: its mark for a dead link, its category, and the work list of its project.
use crate::disambig::{plain, LINK};
use crate::{db::Settings, problemlist, state::AppState, wiki::Wiki, wikidata, Res};
use serde::Serialize;
use tauri::State;

/// The items on Wikidata that say how a wiki calls these pages.
const TEMPLATE: &str = "Q5909236";
const CATEGORY: &str = "Q7045997";
const HELP: &str = "Q10638362";
/// Projects with a work list: the wiki, the page, and its heading above articles with many links.
/// These pages have no item on Wikidata. To add one: a line here.
const PROJECTS: &[(&str, &str, &str)] = &[(
    "nl.wikipedia.org",
    "Wikipedia:Wikiproject/Linkonderhoud",
    "Grote pagina's",
)];

/// A website of which the project says that many links are dead.
#[derive(Debug, PartialEq, Serialize)]
pub struct Site {
    pub site: String,
    /// What the project says about it, such as "deels, 453 · 404".
    pub note: String,
    /// The heading it stands under.
    pub part: String,
}

#[derive(Default, Serialize)]
pub struct Starts {
    pub template: Option<String>,
    pub category: Option<String>,
    /// Pages in the category itself.
    pub count: Option<i64>,
    pub help: Option<String>,
    pub project: Option<String>,
    pub sites: Vec<Site>,
    pub pages: Vec<String>,
}

/// The heading in this line, without its signs.
fn heading(line: &str) -> Option<String> {
    let l = line.trim();
    let inside = l.strip_prefix("==")?.strip_suffix("==")?;
    Some(plain(inside.trim_matches('='))).filter(|h| !h.is_empty())
}

fn without_comments(text: &str) -> String {
    lazy!(COMMENT, r"(?s)<!--.*?-->");
    COMMENT.replace_all(text, "").into_owned()
}

/// The websites in a work list: every line with a link to the search for external links.
fn sites(text: &str) -> Vec<Site> {
    lazy!(TARGET, r"https?://[^\s\]]*[?&]target=([^&\s\]]+)");
    lazy!(ADDRESS, r"https?://[^\s\]|]+");
    let (mut part, mut out) = (String::new(), Vec::<Site>::new());
    for line in without_comments(text).lines() {
        if let Some(h) = heading(line) {
            part = h;
            continue;
        }
        for c in TARGET.captures_iter(line) {
            let site = percent_encoding::percent_decode_str(&c[1]).decode_utf8_lossy();
            let site = site.split_once("://").map_or(&*site, |x| x.1);
            let site = site.trim_end_matches('/').to_string();
            // "http://http" is a report of mistakes, not a website.
            if !site.split('/').next().is_some_and(|h| h.contains('.'))
                || out.iter().any(|s| s.site == site)
            {
                continue;
            }
            let bare = ADDRESS.replace_all(line, "").replace(['[', ']'], "");
            let mut cells = bare.trim_start_matches(['|', '*', ' ']).split("||");
            // The first cell is the name of the site, with a count between brackets.
            let first = cells.next().unwrap_or("");
            let first = first.find('(').map_or("", |i| &first[i..]).trim();
            let first = first
                .strip_prefix('(')
                .and_then(|x| x.strip_suffix(')'))
                .filter(|x| !x.contains(['(', ')']))
                .unwrap_or(first);
            // The address inside the brackets, or the other bracket, can be gone.
            let first = if first.contains(')') {
                first
            } else {
                first.trim_start_matches('(')
            };
            let note = std::iter::once(plain(first))
                .chain(cells.map(plain))
                .filter(|x| !x.is_empty() && x != "?")
                .collect::<Vec<_>>()
                .join(" · ");
            let note = if note.chars().count() > 90 {
                format!("{}…", note.chars().take(89).collect::<String>().trim_end())
            } else {
                note
            };
            out.push(Site {
                site,
                note,
                part: part.clone(),
            });
        }
    }
    out
}

/// The first link of every list line under this heading.
fn pages_below(text: &str, below: &str) -> Vec<String> {
    let (mut inside, mut out) = (false, vec![]);
    for line in without_comments(text).lines() {
        if let Some(h) = heading(line) {
            inside = h == below;
        } else if inside && line.starts_with('*') {
            let Some(c) = LINK.captures(line) else {
                continue;
            };
            let title = problemlist::title_from(c[1].split('#').next().unwrap_or(""));
            if !title.is_empty() && !problemlist::elsewhere(&c[1]) && !out.contains(&title) {
                out.push(title);
            }
        }
    }
    out
}

/// An address as the wiki searches for it. A site without a path stands for all its subdomains.
pub fn search_address(value: &str) -> String {
    let v = value.trim();
    let v = v.split_once("://").map_or(v, |x| x.1);
    let (host, path) = v.split_once('/').unwrap_or((v, ""));
    let host = host.to_lowercase();
    if path.is_empty() {
        let host = host.trim_start_matches("*.").trim_start_matches("www.");
        return format!("*.{host}");
    }
    format!("{host}/{path}")
}

/// Random pages with this mark: a template or a category. `about` limits them to a subject.
pub async fn marked(
    wiki: &Wiki,
    category: bool,
    title: &str,
    about: &str,
    stop: impl Fn() -> bool + Copy,
) -> Res<Vec<String>> {
    const MOST: usize = 500;
    let name = title.replace('"', "");
    let ways: &[&str] = if category {
        // The second one also looks in subcategories, but only on wikis that know them.
        &["incategory", "deepcat"]
    } else {
        &["hastemplate"]
    };
    let name = if category {
        name.split_once(':').map_or(&*name, |x| x.1)
    } else {
        &name
    };
    for way in ways {
        let q = format!("{way}:\"{name}\" {}", about.trim());
        match wiki.list("random_search", &q, "0", MOST, 0, stop).await {
            Ok(r) if r.is_empty() => {}
            Ok(r) => return Ok(r),
            Err(e) if !about.trim().is_empty() => return Err(e),
            Err(_) => {}
        }
    }
    if !about.trim().is_empty() {
        return Ok(vec![]);
    }
    // A wiki without this search still has the lists themselves, always from the same beginning.
    let kind = if category { "category" } else { "template" };
    wiki.list(kind, title, "0", MOST, 1, stop).await
}

async fn known(settings: &Settings) -> Res<Starts> {
    let site = settings.site();
    let data = Wiki::new(&wikidata::api(), &settings.user)?;
    let ids = [TEMPLATE, CATEGORY, HELP].map(String::from);
    let found = wikidata::entities(&data, &ids, "sitelinks", &site, "en").await?;
    let title = |id: &str| {
        found
            .get(id)
            .and_then(|e| e["sitelinks"][&site]["title"].as_str())
            .map(String::from)
    };
    Ok(Starts {
        template: title(TEMPLATE),
        category: title(CATEGORY),
        help: title(HELP),
        ..Starts::default()
    })
}

/// The starting points of a wiki. What cannot be fetched is left out: every part is useful without the others.
#[tauri::command]
pub async fn link_starts(state: State<'_, AppState>, wiki: String) -> Res<Starts> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let here = Wiki::new(&settings.api_url, &settings.user)?;
    let host = settings.real_host();
    let project = PROJECTS.iter().find(|p| p.0 == host);
    let work = async {
        let p = project?;
        let r = here.pages(&[p.1.to_string()]).await.ok()?;
        Some((p, r.into_iter().next()?.1.text))
    };
    let (known, work) = tokio::join!(known(&settings), work);
    let mut out = known.unwrap_or_default();
    if let Some((p, text)) = work {
        out.project = Some(p.1.into());
        out.sites = sites(&text);
        out.pages = pages_below(&text, p.2);
    }
    if let Some(c) = &out.category {
        out.count = here.category_size(c).await.ok().filter(|n| *n > 0);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn work_list_of_a_project() {
        let t = "== Te controleren websites ==\n{|\n! Website\n|-\n\
| [https://nl.wikipedia.org/w/index.php?title=Speciaal:VerwijzingenZoeken&limit=500&target=http%3A%2F%2F*.nusport.nl%2F nusport.nl (deels, 453)] || 404 || \n|-\n\
| [https://nl.wikipedia.org/w/index.php?title=Speciaal%3AVerwijzingenZoeken&target=http%3A%2F%2Fwww.fctwente.nl%2Fnieuws%2Fstat FC twente statisch] (4) || ? || Vaak via [http://a.be Google]\n|}\n\
=== Volledig ===\n\
* https://nl.wikipedia.org/w/index.php?target=http%3A%2F%2F%2A.rkk.nl&title=Speciaal%3AVerwijzingenZoeken (100+)\n\
* https://nl.wikipedia.org/w/index.php?target=http%3A%2F%2F%2A.rkk.nl (again)\n\
* https://nl.wikipedia.org/w/index.php?target=http%3A%2F%2Fa.be%2Fx (90+\n\
* https://nl.wikipedia.org/wiki/Speciaal:VerwijzingenZoeken?target=http%3A%2F%2Fhttp (mistakes)\n\
<!-- Voorbeeld: https://nl.wikipedia.org/w/index.php?target=http%3A%2F%2Fwww.routes.co.za -->\n\
== Grote pagina's ==\n* [[Expo 2015]] (79)\n* [[taxi (vervoer)|Taxi]] (75)\n* [[:en:Ghent]]\n== Zie ook ==\n* [[Gent]]";
        let s = |site: &str, note: &str, part: &str| Site {
            site: site.into(),
            note: note.into(),
            part: part.into(),
        };
        assert_eq!(
            sites(t),
            [
                s(
                    "*.nusport.nl",
                    "deels, 453 · 404",
                    "Te controleren websites"
                ),
                s(
                    "www.fctwente.nl/nieuws/stat",
                    "4 · Vaak via Google",
                    "Te controleren websites"
                ),
                s("*.rkk.nl", "100+", "Volledig"),
                s("a.be/x", "90+", "Volledig"),
            ]
        );
        assert_eq!(
            pages_below(t, "Grote pagina's"),
            ["Expo 2015", "Taxi (vervoer)"]
        );
    }
    /// The real page, to see whether its form still fits: `PROJECT` is a file with its wikitext.
    #[test]
    #[ignore = "needs a file with the page"]
    fn real_work_list() {
        let t = std::fs::read_to_string(std::env::var("PROJECT").expect("PROJECT")).unwrap();
        for s in sites(&t) {
            println!("{}\t{}\t{}", s.part, s.site, s.note);
        }
        println!("{:?}", pages_below(&t, PROJECTS[0].2));
    }
    #[test]
    fn address_to_search_for() {
        for (a, b) in [
            ("nu.nl", "*.nu.nl"),
            ("https://www.Nu.nl/", "*.nu.nl"),
            ("*.rkk.nl", "*.rkk.nl"),
            ("http://www.nu.nl/News/1", "www.nu.nl/News/1"),
        ] {
            assert_eq!(search_address(a), b);
        }
    }
}
