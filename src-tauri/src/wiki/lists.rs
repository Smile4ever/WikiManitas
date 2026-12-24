//! Lists of titles: categories, searches, links and other sources.
use super::{continuation, page, Page, Res, Wiki};
use serde_json::Value;
use std::collections::{HashSet, VecDeque};

impl Wiki {
    /// Which of these titles no article links to, apart from redirects. What stays unknown is left out.
    pub async fn orphans(&self, titles: &[String]) -> Res<Vec<String>> {
        let mut left = titles.to_vec();
        // One popular article can fill a whole answer: ask again about those without a link so far.
        for _ in 0..6 {
            if left.is_empty() {
                break;
            }
            let v = self
                .query(&[
                    ("action", "query"),
                    ("prop", "linkshere"),
                    ("lhnamespace", "0"),
                    ("lhshow", "!redirect"),
                    ("lhprop", "title"),
                    ("lhlimit", "500"),
                    ("titles", &left.join("|")),
                ])
                .await?;
            let linked: std::collections::HashSet<&str> = v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|p| {
                    p["linkshere"]
                        .as_array()
                        .is_some_and(|l| l.iter().any(|x| x["title"] != p["title"]))
                })
                .filter_map(|p| p["title"].as_str())
                .collect();
            let before = left.len();
            left.retain(|t| !linked.contains(t.as_str()));
            if v["continue"].is_null() {
                return Ok(left);
            }
            if left.len() == before {
                break;
            }
        }
        Ok(vec![])
    }

    /// Categories up to `depth`, without duplicates or loops.
    pub async fn categories(&self, start: &str, depth: u32, max: usize) -> Res<Vec<String>> {
        let start = if start.starts_with("Category:") {
            start.to_string()
        } else {
            format!(
                "Categorie:{}",
                start.trim().trim_start_matches("Categorie:")
            )
        };
        let v = self
            .read(&[
                ("action", "query"),
                ("prop", "categoryinfo"),
                ("titles", &start),
            ])
            .await?;
        let p = &v["query"]["pages"][0];
        if p["categoryinfo"]["size"].as_i64().unwrap_or(0) == 0 {
            return Err(format!(
                "{start} does not exist or is empty. Change the name in Settings."
            ));
        }
        let start = p["title"].as_str().unwrap_or(&start).to_string();
        let mut seen = HashSet::from([start.clone()]);
        let mut row = VecDeque::from([(start, 0)]);
        let mut out = vec![];
        while let Some((cat, d)) = row.pop_front() {
            out.push(cat.clone());
            if out.len() >= max {
                break;
            }
            if d >= depth {
                continue;
            }
            let mut further = String::new();
            loop {
                let mut q = vec![
                    ("action", "query"),
                    ("list", "categorymembers"),
                    ("cmtype", "subcat"),
                    ("cmlimit", "500"),
                    ("cmtitle", cat.as_str()),
                ];
                if !further.is_empty() {
                    q.push(("cmcontinue", &further));
                }
                let v = self.read(&q).await?;
                for s in v["query"]["categorymembers"]
                    .as_array()
                    .into_iter()
                    .flatten()
                {
                    if let Some(t) = s["title"].as_str() {
                        if seen.insert(t.into()) {
                            row.push_back((t.into(), d + 1));
                        }
                    }
                }
                match v["continue"]["cmcontinue"].as_str() {
                    Some(c) => further = c.into(),
                    None => break,
                }
            }
        }
        Ok(out)
    }

    /// One batch of articles from a category; `further` holds the continuation.
    pub async fn articles(&self, cat: &str, further: &mut Vec<(String, String)>) -> Res<Vec<Page>> {
        let mut q = vec![
            ("action", "query"),
            ("generator", "categorymembers"),
            ("gcmtitle", cat),
            ("gcmnamespace", "0"),
            ("gcmlimit", "50"),
            ("prop", "revisions"),
            ("rvprop", "ids|content"),
            ("rvslots", "main"),
        ];
        q.extend(further.iter().map(|(a, b)| (a.as_str(), b.as_str())));
        let v = self.read(&q).await?;
        *further = continuation(&v);
        Ok(v["query"]["pages"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(page)
            .collect())
    }

    /// Titles from an AWB-like source: `kind` decides what `value` means.
    pub async fn list(
        &self,
        kind: &str,
        value: &str,
        spaces: &str,
        max: usize,
        depth: u32,
        stop: impl Fn() -> bool,
    ) -> Res<Vec<String>> {
        let w = value.trim();
        if w.is_empty()
            && !matches!(
                kind,
                "updated"
                    | "recent"
                    | "watchlist"
                    | "random"
                    | "random_redirects"
                    | "all"
                    | "all_redirects"
                    | "protected"
                    | "without_langlinks"
                    | "disambiguation"
                    | "new_files"
                    | "users"
            )
        {
            return Err("Enter a value first.".into());
        }
        // These lists take one namespace at a time.
        let per_space = matches!(
            kind,
            "prefix" | "all" | "all_redirects" | "protected" | "without_langlinks"
        );
        let sources = if kind == "category" {
            self.categories(w, depth, 2000).await?
        } else if per_space {
            spaces.split('|').map(String::from).collect()
        } else {
            vec![w.to_string()]
        };
        let intitle = if w.contains(':') {
            w.to_string()
        } else {
            format!("intitle:\"{}\"", w.replace('"', ""))
        };
        let template = if w.contains(':') {
            w.to_string()
        } else {
            format!("Sjabloon:{w}")
        };
        let file = if w.contains(':') {
            w.to_string()
        } else {
            format!("File:{w}")
        };
        let plain = w.split_once("://").map_or(w, |x| x.1);
        let (mut seen, mut out) = (HashSet::new(), vec![]);
        for b in &sources {
            let (field, mut q): (&str, Vec<(&str, &str)>) = match kind {
                "category" => (
                    "categorymembers",
                    vec![
                        ("list", "categorymembers"),
                        ("cmtitle", b),
                        ("cmnamespace", spaces),
                        ("cmtype", "page|file"),
                        ("cmlimit", "500"),
                    ],
                ),
                "whatlinkshere" => (
                    "backlinks",
                    vec![
                        ("list", "backlinks"),
                        ("bltitle", b),
                        ("blnamespace", spaces),
                        ("bllimit", "500"),
                    ],
                ),
                "template" => (
                    "embeddedin",
                    vec![
                        ("list", "embeddedin"),
                        ("eititle", &template),
                        ("einamespace", spaces),
                        ("eilimit", "500"),
                    ],
                ),
                "search" => (
                    "search",
                    vec![
                        ("list", "search"),
                        ("srsearch", b),
                        ("srnamespace", spaces),
                        ("srlimit", "500"),
                        ("srprop", ""),
                        ("srinfo", ""),
                    ],
                ),
                "contributions" => (
                    "usercontribs",
                    vec![
                        ("list", "usercontribs"),
                        ("ucuser", b),
                        ("ucnamespace", spaces),
                        ("uclimit", "500"),
                        ("ucprop", "title"),
                    ],
                ),
                "external_links" => (
                    "exturlusage",
                    vec![
                        ("list", "exturlusage"),
                        ("euquery", plain),
                        ("eunamespace", spaces),
                        ("eulimit", "500"),
                        ("euprop", "title"),
                    ],
                ),
                "prefix" => (
                    "allpages",
                    vec![
                        ("list", "allpages"),
                        ("apprefix", w),
                        ("aplimit", "500"),
                        ("apnamespace", b),
                    ],
                ),
                "all" => (
                    "allpages",
                    vec![
                        ("list", "allpages"),
                        ("apfrom", w),
                        ("apfilterredir", "nonredirects"),
                        ("aplimit", "500"),
                        ("apnamespace", b),
                    ],
                ),
                "all_redirects" => (
                    "allpages",
                    vec![
                        ("list", "allpages"),
                        ("apfrom", w),
                        ("apfilterredir", "redirects"),
                        ("aplimit", "500"),
                        ("apnamespace", b),
                    ],
                ),
                "protected" => (
                    "allpages",
                    vec![
                        ("list", "allpages"),
                        ("apfrom", w),
                        ("apprtype", "edit|move"),
                        ("aplimit", "500"),
                        ("apnamespace", b),
                    ],
                ),
                "without_langlinks" => (
                    "allpages",
                    vec![
                        ("list", "allpages"),
                        ("apfrom", w),
                        ("apfilterredir", "nonredirects"),
                        ("apfilterlanglinks", "withoutlanglinks"),
                        ("aplimit", "500"),
                        ("apnamespace", b),
                    ],
                ),
                "property" => (
                    "pageswithprop",
                    vec![
                        ("list", "pageswithprop"),
                        ("pwppropname", b),
                        ("pwpprop", "title"),
                        ("pwplimit", "500"),
                    ],
                ),
                "disambiguation" => (
                    "pageswithprop",
                    vec![
                        ("list", "pageswithprop"),
                        ("pwppropname", "disambiguation"),
                        ("pwpprop", "title"),
                        ("pwplimit", "500"),
                    ],
                ),
                "new_files" => (
                    "allimages",
                    vec![
                        ("list", "allimages"),
                        ("aisort", "timestamp"),
                        ("aidir", "older"),
                        ("aiprop", ""),
                        ("ailimit", "500"),
                    ],
                ),
                "users" => (
                    "allusers",
                    vec![
                        ("list", "allusers"),
                        ("auprefix", w),
                        ("auwitheditsonly", "1"),
                        ("aulimit", "500"),
                    ],
                ),
                "random_redirects" => (
                    "random",
                    vec![
                        ("list", "random"),
                        ("rnnamespace", spaces),
                        ("rnfilterredir", "redirects"),
                        ("rnlimit", "500"),
                    ],
                ),
                "title_search" => (
                    "search",
                    vec![
                        ("list", "search"),
                        ("srsearch", &intitle),
                        ("srnamespace", spaces),
                        ("srlimit", "500"),
                        ("srprop", ""),
                        ("srinfo", ""),
                    ],
                ),
                "here_redirects" => (
                    "backlinks",
                    vec![
                        ("list", "backlinks"),
                        ("bltitle", b),
                        ("blnamespace", spaces),
                        ("blredirect", "1"),
                        ("bllimit", "250"),
                    ],
                ),
                "page_categories" => (
                    "categories",
                    vec![("prop", "categories"), ("titles", b), ("cllimit", "500")],
                ),
                "page_visible" => (
                    "categories",
                    vec![
                        ("prop", "categories"),
                        ("titles", b),
                        ("clshow", "!hidden"),
                        ("cllimit", "500"),
                    ],
                ),
                "page_hidden" => (
                    "categories",
                    vec![
                        ("prop", "categories"),
                        ("titles", b),
                        ("clshow", "hidden"),
                        ("cllimit", "500"),
                    ],
                ),
                "page_files" => (
                    "images",
                    vec![("prop", "images"), ("titles", b), ("imlimit", "500")],
                ),
                "page_templates" => (
                    "templates",
                    vec![("prop", "templates"), ("titles", b), ("tllimit", "500")],
                ),
                "links_red" | "links_blue" => (
                    "pages",
                    vec![
                        ("generator", "links"),
                        ("titles", b),
                        ("gplnamespace", spaces),
                        ("gpllimit", "500"),
                        ("prop", "info"),
                    ],
                ),
                "updated" => (
                    "recentchanges",
                    vec![
                        ("list", "recentchanges"),
                        ("rctype", "new"),
                        ("rcnamespace", spaces),
                        ("rclimit", "500"),
                        ("rcprop", "title"),
                    ],
                ),
                "recent" => (
                    "recentchanges",
                    vec![
                        ("list", "recentchanges"),
                        ("rctype", "edit|new"),
                        ("rcnamespace", spaces),
                        ("rclimit", "500"),
                        ("rcprop", "title"),
                    ],
                ),
                "random" => (
                    "random",
                    vec![
                        ("list", "random"),
                        ("rnnamespace", spaces),
                        ("rnfilterredir", "nonredirects"),
                        ("rnlimit", "500"),
                    ],
                ),
                "special" => (
                    "querypage",
                    vec![("list", "querypage"), ("qppage", b), ("qplimit", "500")],
                ),
                "watchlist" => (
                    "watchlistraw",
                    vec![
                        ("list", "watchlistraw"),
                        ("wrnamespace", spaces),
                        ("wrlimit", "500"),
                        ("assert", "user"),
                    ],
                ),
                "redirects" => (
                    "backlinks",
                    vec![
                        ("list", "backlinks"),
                        ("bltitle", b),
                        ("blnamespace", spaces),
                        ("blfilterredir", "redirects"),
                        ("bllimit", "500"),
                    ],
                ),
                "fileusage" => (
                    "imageusage",
                    vec![
                        ("list", "imageusage"),
                        ("iutitle", &file),
                        ("iunamespace", spaces),
                        ("iulimit", "500"),
                    ],
                ),
                "links" => (
                    "links",
                    vec![
                        ("prop", "links"),
                        ("titles", b),
                        ("plnamespace", spaces),
                        ("pllimit", "500"),
                    ],
                ),
                _ => return Err("Unknown source".into()),
            };
            q.push(("action", "query"));
            let mut further: Vec<(String, String)> = vec![];
            loop {
                if stop() {
                    return Ok(out);
                }
                let mut p = q.clone();
                p.extend(further.iter().map(|(a, b)| (a.as_str(), b.as_str())));
                let v = self.read(&p).await?;
                let before = out.len();
                let rows = match kind {
                    "links" | "page_categories" | "page_visible" | "page_hidden" | "page_files"
                    | "page_templates" => &v["query"]["pages"][0][field],
                    "special" => &v["query"][field]["results"],
                    // In MediaWiki, this list is outside "query".
                    "watchlist" if v[field].is_array() => &v[field],
                    _ => &v["query"][field],
                };
                // A list of categories, templates or files has only one namespace.
                let one = ["ategories", "emplates", "mages", "files"]
                    .iter()
                    .any(|x| w.ends_with(x))
                    && !matches!(w, "Mostcategories" | "Mostimages");
                let by_space =
                    matches!(kind, "property" | "disambiguation") || (kind == "special" && !one);
                let fits = |r: &Value| match kind {
                    "links_red" => r["missing"] == true && r["known"] != true,
                    "links_blue" => r["missing"] != true,
                    _ => {
                        !by_space
                            || r["ns"]
                                .as_i64()
                                .is_some_and(|n| spaces.split('|').any(|x| x == n.to_string()))
                    }
                };
                let found = rows
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|r| fits(r))
                    .flat_map(|r| {
                        let user = r["name"]
                            .as_str()
                            .filter(|_| kind == "users")
                            .map(|n| format!("User:{n}"));
                        // Pages that link through a redirect stand below that redirect.
                        let through = r["redirlinks"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|x| x["title"].as_str().map(String::from));
                        user.or_else(|| r["title"].as_str().map(String::from))
                            .into_iter()
                            .chain(through.collect::<Vec<_>>())
                    });
                for t in found {
                    if seen.insert(t.clone()) {
                        out.push(t);
                        if out.len() >= max {
                            return Ok(out);
                        }
                    }
                }
                further = continuation(&v);
                // Random pages never run out, so on a small wiki it ends when nothing new comes.
                if further.is_empty() || (kind.starts_with("random") && out.len() == before) {
                    break;
                }
            }
        }
        Ok(out)
    }

    /// Articles about a subject that have no Dutch counterpart, out of the first `max` that the search finds.
    pub async fn without_dutch(&self, subject: &str, max: usize) -> Res<Vec<crate::ideas::Idea>> {
        let mut out: Vec<crate::ideas::Idea> = vec![];
        let mut further: Vec<(String, String)> = vec![];
        for _ in 0..max.div_ceil(50) {
            let mut q = vec![
                ("action", "query"),
                ("generator", "search"),
                ("gsrsearch", subject),
                ("gsrnamespace", "0"),
                ("gsrlimit", "50"),
                ("prop", "langlinks|langlinkscount|description|pageprops"),
                ("lllang", "nl"),
                ("lllimit", "500"),
                ("ppprop", "disambiguation"),
            ];
            q.extend(further.iter().map(|(a, b)| (a.as_str(), b.as_str())));
            let v = self.read(&q).await?;
            let t = |x: &Value| x.as_str().unwrap_or("").to_string();
            out.extend(
                v["query"]["pages"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|p| {
                        p["langlinks"].get(0).is_none()
                            && p["pageprops"]["disambiguation"].is_null()
                            && p["title"].is_string()
                    })
                    .map(|p| crate::ideas::Idea {
                        title: t(&p["title"]),
                        source: t(&p["title"]),
                        about: t(&p["description"]),
                        language: String::new(),
                        languages: p["langlinkscount"].as_i64().unwrap_or(0) + 1,
                        ..Default::default()
                    }),
            );
            further = continuation(&v);
            if further.is_empty() {
                break;
            }
        }
        let mut seen = HashSet::new();
        out.retain(|x| seen.insert(x.title.clone()));
        Ok(out)
    }

    /// Special:WantedPages: articles that do not exist, with the number of links to them.
    pub async fn wanted(&self, max: usize) -> Res<Vec<(String, i64)>> {
        let mut out = vec![];
        let mut further: Vec<(String, String)> = vec![];
        while out.len() < max {
            let mut q = vec![
                ("action", "query"),
                ("list", "querypage"),
                ("qppage", "Wantedpages"),
                ("qplimit", "500"),
            ];
            q.extend(further.iter().map(|(a, b)| (a.as_str(), b.as_str())));
            let v = self.read(&q).await?;
            // The number is a text in some versions of MediaWiki.
            let number = |x: &Value| x.as_i64().or_else(|| x.as_str()?.parse().ok()).unwrap_or(0);
            out.extend(
                v["query"]["querypage"]["results"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|r| r["ns"] == 0)
                    .filter_map(|r| Some((r["title"].as_str()?.to_string(), number(&r["value"])))),
            );
            further = continuation(&v);
            if further.is_empty() {
                break;
            }
        }
        Ok(out)
    }

    /// Per title: does the page exist, and is it a disambiguation page? Titles of other wikis are not in the answer.
    pub async fn targets(
        &self,
        titles: &[String],
    ) -> Res<std::collections::BTreeMap<String, crate::check::Target>> {
        let mut out = std::collections::BTreeMap::new();
        for part in titles.chunks(50) {
            let v = self
                .query(&[
                    ("action", "query"),
                    ("prop", "pageprops"),
                    ("ppprop", "disambiguation"),
                    ("redirects", "1"),
                    ("titles", &part.join("|")),
                ])
                .await?;
            let q = &v["query"];
            let to: std::collections::HashMap<&str, &str> = ["normalized", "redirects"]
                .iter()
                .flat_map(|k| q[k].as_array().into_iter().flatten())
                .filter_map(|n| Some((n["from"].as_str()?, n["to"].as_str()?)))
                .collect();
            let pages: std::collections::HashMap<&str, &Value> = q["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| Some((p["title"].as_str()?, p)))
                .collect();
            for t in part {
                let mut n = t.as_str();
                for _ in 0..3 {
                    match to.get(n) {
                        Some(x) => n = x,
                        None => break,
                    }
                }
                let Some(p) = pages.get(n) else { continue };
                // A file on Commons is missing here, but known.
                let missing = p["missing"] == true && p["known"] != true;
                let disambiguation = if p["pageprops"].get("disambiguation").is_some() {
                    n.to_string()
                } else {
                    String::new()
                };
                out.insert(
                    t.clone(),
                    crate::check::Target {
                        missing,
                        space: p["ns"].as_i64().unwrap_or(0),
                        disambiguation,
                        choices: vec![],
                    },
                );
            }
        }
        Ok(out)
    }

    /// The talk page of each page, or the other way round. Pages that are already of the wanted kind stay as they are.
    pub async fn counterparts(
        &self,
        titles: &[String],
        talk: bool,
    ) -> Res<std::collections::HashMap<String, String>> {
        let mut out = std::collections::HashMap::new();
        for part in titles.chunks(50) {
            let v = self
                .query(&[
                    ("action", "query"),
                    ("prop", "info"),
                    ("inprop", "associatedpage"),
                    ("titles", &part.join("|")),
                ])
                .await?;
            let from: std::collections::HashMap<&str, &str> = v["query"]["normalized"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|n| Some((n["from"].as_str()?, n["to"].as_str()?)))
                .collect();
            let per: std::collections::HashMap<&str, &str> = v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|p| {
                    p["ns"]
                        .as_i64()
                        .is_some_and(|n| n >= 0 && (n % 2 == 1) != talk)
                })
                .filter_map(|p| Some((p["title"].as_str()?, p["associatedpage"].as_str()?)))
                .collect();
            for t in part {
                if let Some(x) = per.get(from.get(t.as_str()).copied().unwrap_or(t)) {
                    out.insert(t.clone(), x.to_string());
                }
            }
        }
        Ok(out)
    }
    /// Where redirects lead to. Only titles that are redirects are in the answer.
    pub async fn redirect_targets(
        &self,
        titles: &[String],
    ) -> Res<std::collections::HashMap<String, String>> {
        let mut out = std::collections::HashMap::new();
        for part in titles.chunks(50) {
            let v = self
                .query(&[
                    ("action", "query"),
                    ("redirects", "1"),
                    ("titles", &part.join("|")),
                ])
                .await?;
            let map = |k: &str| -> std::collections::HashMap<String, String> {
                v["query"][k]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|n| {
                        Some((
                            n["from"].as_str()?.to_string(),
                            n["to"].as_str()?.to_string(),
                        ))
                    })
                    .collect()
            };
            let (from, to) = (map("normalized"), map("redirects"));
            for t in part {
                let mut n = from.get(t).unwrap_or(t);
                let begin = n;
                for _ in 0..5 {
                    match to.get(n) {
                        Some(x) => n = x,
                        None => break,
                    }
                }
                if n != begin {
                    out.insert(t.clone(), n.clone());
                }
            }
        }
        Ok(out)
    }

    /// Which titles are disambiguation pages, also through a redirect. The value is the title of that page.
    pub async fn disambigpages(
        &self,
        titles: &[String],
    ) -> Res<std::collections::HashMap<String, String>> {
        let mut out = std::collections::HashMap::new();
        for part in titles.chunks(50) {
            let v = self
                .question(
                    &[
                        ("action", "query"),
                        ("prop", "pageprops"),
                        ("ppprop", "disambiguation"),
                        ("redirects", "1"),
                        ("titles", &part.join("|")),
                    ],
                    true,
                )
                .await?;
            if let Some(e) = v.get("error") {
                return Err(format!(
                    "Wikipedia: {}",
                    e["info"].as_str().unwrap_or("unknown error")
                ));
            }
            let map = |k: &str| -> std::collections::HashMap<String, String> {
                v["query"][k]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|n| Some((n["from"].as_str()?.into(), n["to"].as_str()?.into())))
                    .collect()
            };
            let (normal, door) = (map("normalized"), map("redirects"));
            let dp: HashSet<&str> = v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|p| p["pageprops"].get("disambiguation").is_some())
                .filter_map(|p| p["title"].as_str())
                .collect();
            for t in part {
                let n = normal.get(t).unwrap_or(t);
                let e = door.get(n).unwrap_or(n);
                if dp.contains(e.as_str()) {
                    out.insert(t.clone(), e.clone());
                }
            }
        }
        Ok(out)
    }

    /// Dutch title per title, also through redirects. Titles without a Dutch page are missing.
    pub async fn in_dutch(&self, titles: &[String]) -> Res<Vec<(String, String)>> {
        let mut out = vec![];
        for part in titles.chunks(50) {
            let together = part.join("|");
            let (mut per, mut to): (
                std::collections::HashMap<String, String>,
                std::collections::HashMap<String, String>,
            ) = Default::default();
            let mut further: Vec<(String, String)> = vec![];
            loop {
                let mut q = vec![
                    ("action", "query"),
                    ("prop", "langlinks"),
                    ("lllang", "nl"),
                    ("lllimit", "500"),
                    ("redirects", "1"),
                    ("titles", together.as_str()),
                ];
                q.extend(further.iter().map(|(a, b)| (a.as_str(), b.as_str())));
                let v = self.question(&q, true).await?;
                if let Some(e) = v.get("error") {
                    return Err(format!(
                        "Wikipedia: {}",
                        e["info"].as_str().unwrap_or("unknown error")
                    ));
                }
                for k in ["normalized", "redirects"] {
                    to.extend(
                        v["query"][k]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|n| {
                                Some((
                                    n["from"].as_str()?.to_string(),
                                    n["to"].as_str()?.to_string(),
                                ))
                            }),
                    );
                }
                per.extend(
                    v["query"]["pages"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|p| {
                            Some((
                                p["title"].as_str()?.to_string(),
                                p["langlinks"][0]["title"].as_str()?.to_string(),
                            ))
                        }),
                );
                further = continuation(&v);
                if further.is_empty() {
                    break;
                }
            }
            for t in part {
                let mut n = t;
                for _ in 0..3 {
                    match to.get(n) {
                        Some(x) => n = x,
                        None => break,
                    }
                }
                if let Some(x) = per.get(n) {
                    out.push((t.clone(), x.clone()));
                }
            }
        }
        Ok(out)
    }
}
