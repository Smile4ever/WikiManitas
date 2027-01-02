//! Lists of titles: categories, searches, links and other sources.
use super::{continuation, page, Page, Res, Wiki};
use serde_json::Value;
use std::collections::{HashSet, VecDeque};

/// The sources of a list: the name, where the titles are in the answer, and the question for the wiki.
/// `{item}` is the value or, for some sources, one category or namespace at a time. `fill` explains the others.
/// To add a source: a line here, and one in `SOURCES` in `src/List.svelte`.
#[rustfmt::skip]
const SOURCES: &[(&str, &str, &str)] = &[
    ("category", "categorymembers", "list=categorymembers&cmtitle={item}&cmnamespace={spaces}&cmtype=page|file&cmlimit=500"),
    ("whatlinkshere", "backlinks", "list=backlinks&bltitle={item}&blnamespace={spaces}&bllimit=500"),
    ("template", "embeddedin", "list=embeddedin&eititle={template}&einamespace={spaces}&eilimit=500"),
    ("search", "search", "list=search&srsearch={item}&srnamespace={spaces}&srlimit=500&srprop=&srinfo="),
    ("random_search", "search", "list=search&srsearch={item}&srnamespace={spaces}&srsort=random&srlimit=500&srprop=&srinfo="),
    ("contributions", "usercontribs", "list=usercontribs&ucuser={item}&ucnamespace={spaces}&uclimit=500&ucprop=title"),
    ("external_links", "exturlusage", "list=exturlusage&euquery={plain}&eunamespace={spaces}&eulimit=500&euprop=title"),
    ("prefix", "allpages", "list=allpages&apprefix={value}&aplimit=500&apnamespace={item}"),
    ("all", "allpages", "list=allpages&apfrom={value}&apfilterredir=nonredirects&aplimit=500&apnamespace={item}"),
    ("all_redirects", "allpages", "list=allpages&apfrom={value}&apfilterredir=redirects&aplimit=500&apnamespace={item}"),
    ("protected", "allpages", "list=allpages&apfrom={value}&apprtype=edit|move&aplimit=500&apnamespace={item}"),
    ("without_langlinks", "allpages", "list=allpages&apfrom={value}&apfilterredir=nonredirects&apfilterlanglinks=withoutlanglinks&aplimit=500&apnamespace={item}"),
    ("property", "pageswithprop", "list=pageswithprop&pwppropname={item}&pwpprop=title&pwplimit=500"),
    ("disambiguation", "pageswithprop", "list=pageswithprop&pwppropname=disambiguation&pwpprop=title&pwplimit=500"),
    ("new_files", "allimages", "list=allimages&aisort=timestamp&aidir=older&aiprop=&ailimit=500"),
    ("users", "allusers", "list=allusers&auprefix={value}&auwitheditsonly=1&aulimit=500"),
    ("random_redirects", "random", "list=random&rnnamespace={spaces}&rnfilterredir=redirects&rnlimit=500"),
    ("title_search", "search", "list=search&srsearch={intitle}&srnamespace={spaces}&srlimit=500&srprop=&srinfo="),
    ("here_redirects", "backlinks", "list=backlinks&bltitle={item}&blnamespace={spaces}&blredirect=1&bllimit=250"),
    ("page_categories", "categories", "prop=categories&titles={item}&cllimit=500"),
    ("page_visible", "categories", "prop=categories&titles={item}&clshow=!hidden&cllimit=500"),
    ("page_hidden", "categories", "prop=categories&titles={item}&clshow=hidden&cllimit=500"),
    ("page_files", "images", "prop=images&titles={item}&imlimit=500"),
    ("page_templates", "templates", "prop=templates&titles={item}&tllimit=500"),
    ("links_red", "pages", "generator=links&titles={item}&gplnamespace={spaces}&gpllimit=500&prop=info"),
    ("links_blue", "pages", "generator=links&titles={item}&gplnamespace={spaces}&gpllimit=500&prop=info"),
    ("updated", "recentchanges", "list=recentchanges&rctype=new&rcnamespace={spaces}&rclimit=500&rcprop=title"),
    ("recent", "recentchanges", "list=recentchanges&rctype=edit|new&rcnamespace={spaces}&rclimit=500&rcprop=title"),
    ("random", "random", "list=random&rnnamespace={spaces}&rnfilterredir=nonredirects&rnlimit=500"),
    ("special", "querypage", "list=querypage&qppage={item}&qplimit=500"),
    ("watchlist", "watchlistraw", "list=watchlistraw&wrnamespace={spaces}&wrlimit=500&assert=user"),
    ("redirects", "backlinks", "list=backlinks&bltitle={item}&blnamespace={spaces}&blfilterredir=redirects&bllimit=500"),
    ("fileusage", "imageusage", "list=imageusage&iutitle={file}&iunamespace={spaces}&iulimit=500"),
    ("links", "links", "prop=links&titles={item}&plnamespace={spaces}&pllimit=500"),
];
/// Sources that also work without a value.
#[rustfmt::skip]
const WITHOUT_VALUE: &[&str] = &[
    "updated", "recent", "watchlist", "random", "random_redirects", "all", "all_redirects", "protected",
    "without_langlinks", "disambiguation", "new_files", "users",
];
/// Sources for which the wiki takes one namespace at a time.
const ONE_SPACE: &[&str] = &[
    "prefix",
    "all",
    "all_redirects",
    "protected",
    "without_langlinks",
];

/// Puts the values in a question from `SOURCES`, and takes it apart.
fn fill(request: &str, value: &str, item: &str, spaces: &str) -> Vec<(String, String)> {
    let with = |prefix: &str| {
        if value.contains(':') {
            value.to_string()
        } else {
            format!("{prefix}:{value}")
        }
    };
    let filled = |v: &str| match v {
        "{item}" => item.into(),
        "{value}" => value.into(),
        "{spaces}" => spaces.into(),
        "{template}" => with("Sjabloon"),
        "{file}" => with("File"),
        "{intitle}" if !value.contains(':') => format!("intitle:\"{}\"", value.replace('"', "")),
        "{intitle}" => value.into(),
        // An address without https://
        "{plain}" => value.split_once("://").map_or(value, |x| x.1).into(),
        _ => v.into(),
    };
    let parts = request.split('&').filter_map(|p| p.split_once('='));
    parts.map(|(k, v)| (k.into(), filled(v))).collect()
}

/// Where the titles are in the answer.
fn rows<'a>(v: &'a Value, kind: &str, field: &str) -> &'a Value {
    match kind {
        "links" | "page_categories" | "page_visible" | "page_hidden" | "page_files"
        | "page_templates" => &v["query"]["pages"][0][field],
        "special" => &v["query"][field]["results"],
        // In MediaWiki, this list is outside "query".
        "watchlist" if v[field].is_array() => &v[field],
        _ => &v["query"][field],
    }
}

/// Does this row belong in the list? Some sources cannot choose by namespace themselves.
fn fits(row: &Value, kind: &str, value: &str, spaces: &str) -> bool {
    // A list of categories, templates or files has only one namespace.
    let one = ["ategories", "emplates", "mages", "files"]
        .iter()
        .any(|x| value.ends_with(x))
        && !matches!(value, "Mostcategories" | "Mostimages");
    let in_space = || {
        let space = row["ns"].as_i64().map(|n| n.to_string());
        space.is_some_and(|n| spaces.split('|').any(|x| x == n))
    };
    match kind {
        "links_red" => row["missing"] == true && row["known"] != true,
        "links_blue" => row["missing"] != true,
        "property" | "disambiguation" => in_space(),
        "special" if !one => in_space(),
        _ => true,
    }
}

/// The title in a row, and the pages that link through that redirect, which stand below it.
fn titles(row: &Value, kind: &str) -> Vec<String> {
    let title = match row["name"].as_str() {
        Some(name) if kind == "users" => Some(format!("User:{name}")),
        _ => row["title"].as_str().map(String::from),
    };
    let through = row["redirlinks"].as_array().into_iter().flatten();
    let through = through.filter_map(|x| x["title"].as_str().map(String::from));
    title.into_iter().chain(through).collect()
}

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
        let start = match start.trim().split_once(':') {
            Some((space, name)) if space.trim().eq_ignore_ascii_case("category") => {
                format!("Category:{}", name.trim())
            }
            Some((space, name)) if space.trim().eq_ignore_ascii_case("categorie") => {
                format!("Categorie:{}", name.trim())
            }
            _ => format!("Categorie:{}", start.trim()),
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
            return Err(format!("{start} does not exist or is empty. Check the name.").into());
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

    /// How many pages stand in this category itself.
    pub async fn category_size(&self, title: &str) -> Res<i64> {
        let v = self
            .read(&[
                ("action", "query"),
                ("prop", "categoryinfo"),
                ("titles", title),
            ])
            .await?;
        Ok(v["query"]["pages"][0]["categoryinfo"]["pages"]
            .as_i64()
            .unwrap_or(0))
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

    /// Titles from an AWB-like source: `kind` is a name from `SOURCES`, and decides what `value` means.
    pub async fn list(
        &self,
        kind: &str,
        value: &str,
        spaces: &str,
        max: usize,
        depth: u32,
        stop: impl Fn() -> bool,
    ) -> Res<Vec<String>> {
        let value = value.trim();
        if value.is_empty() && !WITHOUT_VALUE.contains(&kind) {
            return Err("Enter a value first.".into());
        }
        let items = match kind {
            "category" => self.categories(value, depth, 2000).await?,
            _ if ONE_SPACE.contains(&kind) => spaces.split('|').map(String::from).collect(),
            _ => vec![value.to_string()],
        };
        let source = SOURCES.iter().find(|s| s.0 == kind);
        let (_, field, request) = source.ok_or("Unknown source")?;
        let (mut seen, mut out) = (HashSet::new(), vec![]);
        for item in &items {
            let question = fill(request, value, item, spaces);
            let mut further: Vec<(String, String)> = vec![];
            loop {
                if stop() {
                    return Ok(out);
                }
                let all = question.iter().chain(&further);
                let mut q: Vec<(&str, &str)> = all.map(|(a, b)| (&**a, &**b)).collect();
                q.push(("action", "query"));
                let v = self.read(&q).await?;
                let before = out.len();
                let rows = rows(&v, kind, field).as_array().into_iter().flatten();
                for t in rows
                    .filter(|r| fits(r, kind, value, spaces))
                    .flat_map(|r| titles(r, kind))
                {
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

    /// Pages with one of these addresses, each page once. The wiki gives every address that starts with it; `wanted` chooses.
    pub async fn with_address(
        &self,
        addresses: &[String],
        protocol: &str,
        spaces: &str,
        wanted: impl Fn(&str) -> bool,
        stop: impl Fn() -> bool,
    ) -> Res<Vec<String>> {
        let (mut seen, mut out) = (HashSet::new(), vec![]);
        for address in addresses {
            let mut further: Vec<(String, String)> = vec![];
            while !stop() {
                let mut q = vec![
                    ("action", "query"),
                    ("list", "exturlusage"),
                    ("euquery", address),
                    ("eunamespace", spaces),
                    ("eulimit", "500"),
                    ("euprop", "title|url"),
                ];
                if !protocol.is_empty() {
                    q.push(("euprotocol", protocol));
                }
                q.extend(further.iter().map(|(a, b)| (a.as_str(), b.as_str())));
                let v = self.read(&q).await?;
                let rows = v["query"]["exturlusage"].as_array().into_iter().flatten();
                for r in rows.filter(|r| r["url"].as_str().is_none_or(&wanted)) {
                    if let Some(t) = r["title"].as_str() {
                        if seen.insert(t.to_string()) {
                            out.push(t.to_string());
                        }
                    }
                }
                further = continuation(&v);
                if further.is_empty() {
                    break;
                }
            }
        }
        Ok(out)
    }

    /// Articles about a subject without a counterpart in the language `to`, out of the first `max` that the search finds.
    pub async fn without_counterpart(
        &self,
        subject: &str,
        to: &str,
        max: usize,
    ) -> Res<Vec<crate::ideas::Idea>> {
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
                ("lllang", to),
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
                )
                .into());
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

    /// Title on the Wikipedia in the language `to` per title, also through redirects. Titles without a page there are missing.
    pub async fn in_language(&self, titles: &[String], to: &str) -> Res<Vec<(String, String)>> {
        let mut out = vec![];
        for part in titles.chunks(50) {
            let together = part.join("|");
            let (mut per, mut door): (
                std::collections::HashMap<String, String>,
                std::collections::HashMap<String, String>,
            ) = Default::default();
            let mut further: Vec<(String, String)> = vec![];
            loop {
                let mut q = vec![
                    ("action", "query"),
                    ("prop", "langlinks"),
                    ("lllang", to),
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
                    )
                    .into());
                }
                for k in ["normalized", "redirects"] {
                    door.extend(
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
                    match door.get(n) {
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
