//! Reading pages: wikitext, HTML and facts about them.
use super::{
    continuation, full_addresses, page, style_address, with_categories, Facts, Marks, Page, Res,
    Sourcearticle, Wiki,
};
use crate::scan::normal;
use serde_json::Value;
use std::time::Duration;

impl Wiki {
    /// Wikitext of a template, following redirects.
    pub async fn templatecode(&self, title: &str) -> Res<Option<String>> {
        let v = self
            .query(&[
                ("action", "query"),
                ("prop", "revisions"),
                ("titles", title),
                ("redirects", "1"),
                ("rvprop", "content"),
                ("rvslots", "main"),
            ])
            .await?;
        Ok(
            v["query"]["pages"][0]["revisions"][0]["slots"]["main"]["content"]
                .as_str()
                .map(String::from),
        )
    }

    /// Language and namespaces of a wiki. Fails if no MediaWiki answers.
    pub async fn wikifacts(&self) -> Res<crate::db::WikiChoice> {
        let v = self
            .query(&[
                ("action", "query"),
                ("meta", "siteinfo"),
                ("siprop", "general|namespaces|namespacealiases"),
            ])
            .await?;
        let q = &v["query"];
        let language = q["general"]["lang"]
            .as_str()
            .ok_or_else(super::unreadable)?
            .to_string();
        let names = |n: i64| {
            let r = &q["namespaces"][n.to_string().as_str()];
            let mut u: Vec<String> = [&r["name"], &r["canonical"]]
                .into_iter()
                .filter_map(|x| x.as_str())
                .map(String::from)
                .collect();
            u.extend(
                q["namespacealiases"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|a| a["id"] == n)
                    .filter_map(|a| a["alias"].as_str())
                    .map(String::from),
            );
            u.dedup();
            u
        };
        Ok(crate::db::WikiChoice {
            language,
            cat: names(14),
            file: names(6),
            ..Default::default()
        })
    }

    /// Fifty random articles with footnotes, to count the customs of the wiki in.
    pub async fn sample(&self) -> Res<Vec<String>> {
        let v = self
            .query(&[
                ("action", "query"),
                ("generator", "search"),
                ("gsrsearch", "insource:\"/ref\""),
                ("gsrsort", "random"),
                ("gsrnamespace", "0"),
                ("gsrlimit", "50"),
                ("prop", "revisions"),
                ("rvprop", "content"),
                ("rvslots", "main"),
            ])
            .await?;
        let pages = v["query"]["pages"].as_array().into_iter().flatten();
        Ok(pages
            .filter_map(|p| p["revisions"][0]["slots"]["main"]["content"].as_str())
            .map(String::from)
            .collect())
    }

    /// Per title as given: its namespace, whether it is missing and whether it is a redirect. Titles of other wikis are not in the answer.
    pub async fn facts(&self, titles: &[String]) -> Res<std::collections::HashMap<String, Facts>> {
        let mut out = std::collections::HashMap::new();
        for part in titles.chunks(50) {
            let v = self
                .query(&[
                    ("action", "query"),
                    ("prop", "info"),
                    ("titles", &part.join("|")),
                ])
                .await?;
            let from: std::collections::HashMap<&str, &str> = v["query"]["normalized"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|n| Some((n["from"].as_str()?, n["to"].as_str()?)))
                .collect();
            let per: std::collections::HashMap<&str, &Value> = v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| Some((p["title"].as_str()?, p)))
                .collect();
            for t in part {
                if let Some(p) = per.get(from.get(t.as_str()).copied().unwrap_or(t)) {
                    out.insert(
                        t.clone(),
                        Facts {
                            title: p["title"].as_str().unwrap_or(t).into(),
                            space: p["ns"].as_i64().unwrap_or(0),
                            missing: p["missing"] == true && p["known"] != true,
                            redirect: p["redirect"] == true,
                        },
                    );
                }
            }
        }
        Ok(out)
    }

    /// Which of these pages not everybody may edit, by the title as the wiki writes it. For at most 50 titles.
    pub async fn locked(&self, titles: &[String]) -> Res<std::collections::HashSet<String>> {
        let v = self
            .query(&[
                ("action", "query"),
                ("prop", "info"),
                ("inprop", "protection"),
                ("titles", &titles.join("|")),
            ])
            .await?;
        let pages = v["query"]["pages"].as_array().into_iter().flatten();
        let locked = pages.filter(|p| {
            let mut all = p["protection"].as_array().into_iter().flatten();
            all.any(|x| x["type"] == "edit")
        });
        Ok(locked
            .filter_map(|p| p["title"].as_str().map(String::from))
            .collect())
    }

    /// Per title, as the wiki writes it: is it a disambiguation page, and does it have an image and a visible category,
    /// also when a template adds them? For at most 50 titles.
    pub async fn page_marks(
        &self,
        titles: &[String],
    ) -> Res<std::collections::HashMap<String, Marks>> {
        let together = titles.join("|");
        let mut out: std::collections::HashMap<String, Marks> = Default::default();
        let mut further: Vec<(String, String)> = vec![];
        loop {
            let mut q = vec![
                ("action", "query"),
                ("prop", "pageprops|categories"),
                ("ppprop", "disambiguation|page_image|page_image_free"),
                ("clshow", "!hidden"),
                ("cllimit", "500"),
                ("titles", together.as_str()),
            ];
            q.extend(further.iter().map(|(a, b)| (a.as_str(), b.as_str())));
            let v = self.query(&q).await?;
            for p in v["query"]["pages"].as_array().into_iter().flatten() {
                let props = &p["pageprops"];
                let m = out
                    .entry(p["title"].as_str().unwrap_or("").into())
                    .or_default();
                m.disambiguation |= props.get("disambiguation").is_some();
                m.image |=
                    props.get("page_image").is_some() || props.get("page_image_free").is_some();
                m.category |= p["categories"].as_array().is_some_and(|c| !c.is_empty());
            }
            further = continuation(&v);
            if further.is_empty() {
                return Ok(out);
            }
        }
    }

    /// Text of at most 50 titles. Missing pages are not in the answer.
    /// The first value is the title as requested, even if Wikipedia writes it differently.
    pub async fn pages(&self, titles: &[String]) -> Res<Vec<(String, Page)>> {
        let together = titles.join("|");
        let mut out = vec![];
        let mut further: Vec<(String, String)> = vec![];
        loop {
            let mut q = vec![
                ("action", "query"),
                ("prop", "revisions"),
                ("rvprop", "ids|content|timestamp|user"),
                ("rvslots", "main"),
                ("titles", together.as_str()),
            ];
            q.extend(further.iter().map(|(a, b)| (a.as_str(), b.as_str())));
            // POST, because 50 titles do not always fit in a URL.
            let v = self.question(&q, true).await?;
            if let Some(e) = v.get("error") {
                return Err(format!(
                    "Wikipedia: {}",
                    e["info"].as_str().unwrap_or("unknown error")
                )
                .into());
            }
            // "gent" and "Gent" can both be asked for, and are the same page.
            let normalized = || v["query"]["normalized"].as_array().into_iter().flatten();
            for p in v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(page)
            {
                let mut asked: Vec<String> = normalized()
                    .filter(|n| n["to"] == p.title.as_str())
                    .filter_map(|n| n["from"].as_str().map(String::from))
                    .collect();
                if asked.is_empty() || titles.contains(&p.title) {
                    asked.push(p.title.clone());
                }
                out.extend(asked.into_iter().map(|t| (t, p.clone())));
            }
            further = continuation(&v);
            if further.is_empty() {
                return Ok(out);
            }
        }
    }

    /// Last revision of a page: number, author and summary. Zero if it does not exist.
    pub async fn last_revision(&self, title: &str) -> Res<(i64, String, String)> {
        let v = self
            .read(&[
                ("action", "query"),
                ("prop", "revisions"),
                ("titles", title),
                ("rvprop", "ids|user|comment"),
                ("rvlimit", "1"),
            ])
            .await?;
        let r = &v["query"]["pages"][0]["revisions"][0];
        let s = |k: &str| r[k].as_str().unwrap_or("").to_string();
        Ok((r["revid"].as_i64().unwrap_or(0), s("user"), s("comment")))
    }

    /// HTML of a text that is not saved yet.
    pub async fn example(&self, title: &str, text: &str) -> Res<String> {
        let v = self
            .question(
                &[
                    ("action", "parse"),
                    ("title", title),
                    ("text", text),
                    ("contentmodel", "wikitext"),
                    ("prop", "text|modules|categorieshtml"),
                    ("pst", "1"),
                    ("disableeditsection", "1"),
                    ("disablelimitreport", "1"),
                    ("preview", "1"),
                ],
                true,
            )
            .await?;
        let html = with_categories(&v["parse"]).ok_or_else(|| {
            format!(
                "No preview: {}",
                v["error"]["info"].as_str().unwrap_or("unknown error")
            )
        })?;
        Ok(self.styled(&html, &v["parse"]["modulestyles"]).await)
    }

    /// How a template looks. With `own`, the title and the code of a template, the wiki uses that code instead of what it has.
    /// `call` is wikitext on the page `title`; without it you get that whole page.
    pub async fn with_template(
        &self,
        title: &str,
        call: Option<&str>,
        own: Option<(&str, &str)>,
    ) -> Res<String> {
        let mut p = vec![
            ("action", "parse"),
            ("prop", "text|modules|categorieshtml"),
            ("disableeditsection", "1"),
            ("disablelimitreport", "1"),
        ];
        match call {
            Some(text) => p.extend([
                ("title", title),
                ("text", text),
                ("contentmodel", "wikitext"),
                ("pst", "1"),
                ("preview", "1"),
            ]),
            None => p.push(("page", title)),
        }
        if let Some((template, code)) = own {
            p.extend([
                ("templatesandboxtitle", template),
                ("templatesandboxtext", code),
                ("templatesandboxcontentmodel", "wikitext"),
            ]);
        }
        let v = self.question(&p, true).await?;
        let html = with_categories(&v["parse"]).ok_or_else(|| {
            format!(
                "No preview: {}",
                v["error"]["info"].as_str().unwrap_or("unknown error")
            )
        })?;
        Ok(self.styled(&html, &v["parse"]["modulestyles"]).await)
    }

    /// HTML of a revision that is on the wiki.
    pub async fn revision_html(&self, rev: i64) -> Res<String> {
        self.html_of("oldid", &rev.to_string()).await
    }
    /// HTML of the newest version of a page.
    pub async fn page_html(&self, title: &str) -> Res<String> {
        self.html_of("page", title).await
    }
    pub(super) async fn html_of(&self, what: &str, which: &str) -> Res<String> {
        let v = self
            .read(&[
                ("action", "parse"),
                (what, which),
                ("prop", "text|modules|categorieshtml"),
                ("disableeditsection", "1"),
                ("disablelimitreport", "1"),
            ])
            .await?;
        let html = with_categories(&v["parse"])
            .ok_or("This revision can no longer be read on Wikipedia.")?;
        Ok(self.styled(&html, &v["parse"]["modulestyles"]).await)
    }

    /// Puts the wiki's own layout in front of page HTML, so that a preview looks like the article. Without it the interface uses a simple layout.
    /// The page with the layout of the wiki in front of it, or without it if that cannot be fetched.
    pub(super) async fn styled(&self, html: &str, modules: &Value) -> String {
        let Some(address) = style_address(&self.api, html, modules) else {
            return html.into();
        };
        match self.style(&address).await {
            Some(css) => format!("<style data-wiki>{css}</style>{html}"),
            None => html.into(),
        }
    }
    /// The layout at this address. If that fails, an earlier one of the same wiki comes closest; otherwise it tries once more.
    async fn style(&self, address: &str) -> Option<String> {
        static KNOWN: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());
        let known = |fits: &dyn Fn(&str) -> bool| {
            let k = KNOWN.lock().ok()?;
            k.iter()
                .rev()
                .find(|(a, _)| fits(a))
                .map(|(_, c)| c.clone())
        };
        if let Some(c) = known(&|a| a == address) {
            return Some(c);
        }
        let mut css = self.fetch_style(address).await;
        if css.is_none() {
            let wiki = address.split("&modules=").next().unwrap_or(address);
            if let Some(c) = known(&|a| a.split("&modules=").next() == Some(wiki)) {
                return Some(c);
            }
            css = self.fetch_style(address).await;
        }
        let css = css?;
        if let Ok(mut k) = KNOWN.lock() {
            if k.len() >= 20 {
                k.remove(0);
            }
            k.push((address.into(), css.clone()));
        }
        Some(css)
    }
    async fn fetch_style(&self, address: &str) -> Option<String> {
        let r = self
            .http
            .get(address)
            .timeout(Duration::from_secs(10))
            .send()
            .await
            .ok()?;
        let is_css = r
            .headers()
            .get("content-type")
            .and_then(|h| h.to_str().ok())
            .is_some_and(|h| h.starts_with("text/css"));
        if !r.status().is_success() || !is_css {
            return None;
        }
        Some(full_addresses(&r.text().await.ok()?, address))
    }

    pub(super) async fn contains(&self, rev: i64, anchor: &str) -> Res<bool> {
        let id = rev.to_string();
        let v = self
            .read(&[
                ("action", "query"),
                ("prop", "revisions"),
                ("revids", &id),
                ("rvprop", "content"),
                ("rvslots", "main"),
            ])
            .await?;
        Ok(
            v["query"]["pages"][0]["revisions"][0]["slots"]["main"]["content"]
                .as_str()
                .is_some_and(|t| normal(t).contains(anchor)),
        )
    }

    /// Source article with its counterpart in the language `to` and its Wikidata item, if they exist.
    pub async fn sourcearticle(&self, title: &str, to: &str) -> Res<Sourcearticle> {
        let v = self
            .read(&[
                ("action", "query"),
                ("prop", "revisions|langlinks|pageprops"),
                ("titles", title),
                ("redirects", "1"),
                ("rvprop", "ids|content|timestamp|user"),
                ("rvslots", "main"),
                ("lllang", to),
                ("ppprop", "wikibase_item"),
            ])
            .await?;
        let p = &v["query"]["pages"][0];
        let t = |x: &Value| x.as_str().unwrap_or("").to_string();
        Ok(Sourcearticle {
            existing: t(&p["langlinks"][0]["title"]),
            wikidata: t(&p["pageprops"]["wikibase_item"]),
            page: page(p)
                .ok_or_else(|| format!("The article {title} does not exist in that language."))?,
        })
    }

    /// Files that exist neither here nor on Commons.
    pub async fn unknown_files(&self, names: &[String]) -> Res<std::collections::BTreeSet<String>> {
        let mut out = std::collections::BTreeSet::new();
        for part in names.chunks(50) {
            let t: Vec<String> = part.iter().map(|n| format!("File:{n}")).collect();
            let v = self
                .question(
                    &[
                        ("action", "query"),
                        ("prop", "imageinfo"),
                        ("titles", &t.join("|")),
                    ],
                    true,
                )
                .await?;
            // The app compares by name without namespace.
            out.extend(
                v["query"]["pages"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|p| p.get("imageinfo").is_none())
                    .filter_map(|p| {
                        p["title"]
                            .as_str()?
                            .split_once(':')
                            .map(|x| x.1.to_string())
                    }),
            );
        }
        Ok(out)
    }

    pub async fn revisiontext(&self, rev: i64) -> Res<String> {
        let v = self
            .read(&[
                ("action", "query"),
                ("prop", "revisions"),
                ("revids", &rev.to_string()),
                ("rvprop", "content"),
                ("rvslots", "main"),
            ])
            .await?;
        v["query"]["pages"][0]["revisions"][0]["slots"]["main"]["content"]
            .as_str()
            .map(String::from)
            .ok_or("This revision can no longer be read on Wikipedia.".into())
    }
}
