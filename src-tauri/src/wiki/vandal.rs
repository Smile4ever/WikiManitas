//! What "Fighting vandalism" asks the wiki, apart from the revisions themselves.
use super::{Res, Wiki};
use crate::vandal::Edit;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// Which recent changes to ask for. What the wiki can filter itself is in the question.
#[derive(Default, Clone, Copy)]
pub struct Recent<'a> {
    /// Only pages you watch; you have to be logged in for that.
    pub watchlist: bool,
    /// Also ask which ones wait for a patroller, which only a patroller may know.
    pub patrol: bool,
    /// Only the ones that wait; needs `patrol`.
    pub waiting: bool,
    /// Only people without an account, with an IP address or a temporary account.
    pub without: bool,
    /// Only changes with this tag.
    pub tag: &'a str,
    /// Where the answer before this one stopped.
    pub from: &'a str,
}
/// What the wiki knows about an account.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Person {
    /// Empty if the wiki does not know it, as with the oldest accounts.
    pub since: String,
    pub edits: i64,
    pub bot: bool,
}
/// Of an edit: the revision before it, and how large the page is.
pub type Sizes = HashMap<i64, (i64, i64)>;

fn rows<'a>(v: &'a Value, list: &str) -> impl Iterator<Item = &'a Value> {
    v["query"][list].as_array().into_iter().flatten()
}
fn words(v: &Value) -> Vec<String> {
    let all = v.as_array().into_iter().flatten();
    all.filter_map(|t| t.as_str().map(String::from)).collect()
}
/// One edit, as all lists give it. Without a user it cannot be judged.
pub fn edit(title: &Value, r: &Value, diff: i64) -> Option<Edit> {
    let t = |k: &str| r[k].as_str().unwrap_or("").to_string();
    Some(Edit {
        title: title.as_str()?.into(),
        rev: r["revid"].as_i64()?,
        user: r["user"].as_str().filter(|u| !u.is_empty())?.into(),
        without_account: r["anon"] == true || r["temp"] == true,
        changes: None,
        time: t("timestamp"),
        summary: t("comment"),
        diff,
        risk: None,
        unpatrolled: r["unpatrolled"] == true,
        tags: words(&r["tags"]),
    })
}

impl Wiki {
    /// Newest edits in articles that are still at the top of the history, without bots, and where the next ones begin.
    pub async fn recent_edits(&self, which: &Recent<'_>) -> Res<(Vec<Edit>, Option<String>)> {
        let mut prop = "title|ids|sizes|flags|user|timestamp|comment".to_string();
        let mut show = "!bot".to_string();
        let v = if which.watchlist {
            prop += if which.patrol {
                "|tags|patrol"
            } else {
                "|tags"
            };
            self.own(
                &[
                    ("action", "query"),
                    ("list", "watchlist"),
                    ("wltype", "edit"),
                    ("wlnamespace", "0"),
                    ("wlshow", &show),
                    ("wlprop", &prop),
                    ("wllimit", "500"),
                ],
                crate::vandal::NO_WATCHLIST,
            )
            .await?
        } else {
            prop += if which.patrol { "|patrolled" } else { "" };
            show += if which.without { "|anon" } else { "" };
            show += if which.waiting && which.patrol {
                "|unpatrolled"
            } else {
                ""
            };
            let mut q = vec![
                ("action", "query"),
                ("list", "recentchanges"),
                ("rctype", "edit"),
                ("rcnamespace", "0"),
                ("rcshow", show.as_str()),
                ("rctoponly", "1"),
                ("rcprop", prop.as_str()),
                ("rclimit", "500"),
            ];
            if !which.tag.is_empty() {
                q.push(("rctag", which.tag));
            }
            if !which.from.is_empty() {
                q.push(("rccontinue", which.from));
            }
            self.read(&q).await?
        };
        let list = if which.watchlist {
            "watchlist"
        } else {
            "recentchanges"
        };
        let size = |r: &Value, k: &str| r[k].as_i64().unwrap_or(0);
        let edits = rows(&v, list)
            .filter_map(|r| edit(&r["title"], r, size(r, "newlen") - size(r, "oldlen")))
            .collect();
        let next = v["continue"]["rccontinue"].as_str().map(String::from);
        Ok((edits, next))
    }

    /// The last edit of the 50 articles that changed most recently among the results of a search, newest first.
    pub async fn latest_found(
        &self,
        search: &str,
        from: &str,
    ) -> Res<(Vec<Edit>, Sizes, Option<String>)> {
        let mut q = vec![
            ("action", "query"),
            ("generator", "search"),
            ("gsrsearch", search),
            ("gsrnamespace", "0"),
            ("gsrsort", "last_edit_desc"),
            ("gsrlimit", "50"),
            ("prop", "revisions"),
            ("rvprop", "ids|user|comment|timestamp|size|flags|tags"),
        ];
        if !from.is_empty() {
            q.push(("gsroffset", from));
        }
        let v = self.read(&q).await?;
        let (mut edits, mut sizes) = (vec![], Sizes::new());
        for p in rows(&v, "pages") {
            let r = &p["revisions"][0];
            // A new page is not a change, as in the list of recent changes.
            let parent = r["parentid"].as_i64().unwrap_or(0);
            if let Some(e) = edit(&p["title"], r, 0).filter(|_| parent > 0) {
                sizes.insert(e.rev, (parent, r["size"].as_i64().unwrap_or(0)));
                edits.push(e);
            }
        }
        edits.sort_by(|a, b| b.time.cmp(&a.time));
        let next = &v["continue"]["gsroffset"];
        Ok((edits, sizes, next.as_i64().map(|n| n.to_string())))
    }

    /// Titles of the articles among the results of a search that changed since a time; false if there are more than could be asked.
    pub async fn found_since(&self, search: &str, since: &str) -> Res<(HashSet<String>, bool)> {
        let (mut out, mut from) = (HashSet::new(), String::new());
        for _ in 0..4 {
            let mut q = vec![
                ("action", "query"),
                ("list", "search"),
                ("srsearch", search),
                ("srnamespace", "0"),
                ("srsort", "last_edit_desc"),
                ("srlimit", "500"),
                ("srprop", "timestamp"),
            ];
            if !from.is_empty() {
                q.push(("sroffset", &from));
            }
            let v = self.read(&q).await?;
            let mut old = false;
            for r in rows(&v, "search") {
                old |= r["timestamp"].as_str().is_some_and(|t| t < since);
                out.extend(r["title"].as_str().map(String::from));
            }
            match v["continue"]["sroffset"].as_i64() {
                Some(n) if !old => from = n.to_string(),
                _ => return Ok((out, true)),
            }
        }
        Ok((out, false))
    }

    /// The size of revisions.
    pub async fn sizes(&self, revs: &[i64]) -> Res<HashMap<i64, i64>> {
        let mut out = HashMap::new();
        for part in revs.chunks(50) {
            let ids: Vec<String> = part.iter().map(i64::to_string).collect();
            let v = self
                .query(&[
                    ("action", "query"),
                    ("prop", "revisions"),
                    ("rvprop", "ids|size"),
                    ("revids", &ids.join("|")),
                ])
                .await?;
            let revisions = rows(&v, "pages").flat_map(|p| p["revisions"].as_array());
            out.extend(
                revisions
                    .flatten()
                    .filter_map(|r| Some((r["revid"].as_i64()?, r["size"].as_i64()?))),
            );
        }
        Ok(out)
    }

    /// Age and number of edits of accounts, also temporary ones.
    pub async fn people(&self, names: &HashSet<String>) -> Res<HashMap<String, Person>> {
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut out = HashMap::new();
        for part in names.chunks(50) {
            let v = self
                .query(&[
                    ("action", "query"),
                    ("list", "users"),
                    ("usprop", "editcount|registration|groups"),
                    ("ususers", &part.join("|")),
                ])
                .await?;
            out.extend(rows(&v, "users").filter_map(|u| {
                Some((
                    u["name"].as_str()?.to_string(),
                    Person {
                        since: u["registration"].as_str().unwrap_or("").into(),
                        edits: u["editcount"].as_i64()?,
                        bot: words(&u["groups"]).iter().any(|g| g == "bot"),
                    },
                ))
            }));
        }
        Ok(out)
    }

    /// The tags of this wiki that are in use, with their names in a language. The names are HTML.
    pub async fn tags(&self, language: &str) -> Res<Vec<(String, String)>> {
        let (mut out, mut from) = (vec![], String::new());
        // A wiki has a few hundred of them.
        for _ in 0..6 {
            let mut q = vec![
                ("action", "query"),
                ("list", "tags"),
                ("tgprop", "displayname|active"),
                ("tglimit", "500"),
                ("uselang", language),
            ];
            if !from.is_empty() {
                q.push(("tgcontinue", &from));
            }
            let v = self.read(&q).await?;
            let t = |r: &Value, k: &str| r[k].as_str().unwrap_or("").to_string();
            out.extend(
                rows(&v, "tags")
                    .filter(|r| r["active"] == true)
                    .map(|r| (t(r, "name"), t(r, "displayname"))),
            );
            match v["continue"]["tgcontinue"].as_str() {
                Some(c) => from = c.into(),
                None => break,
            }
        }
        Ok(out)
    }

    /// The last edits by a user on all pages, newest first, in the answer of the wiki, with the account itself.
    pub async fn edits_by(&self, user: &str, max: usize) -> Res<Value> {
        self.read(&[
            ("action", "query"),
            ("list", "users|usercontribs"),
            ("ususers", user),
            ("usprop", "editcount"),
            ("ucuser", user),
            ("uclimit", &max.to_string()),
            ("ucprop", "title|ids|timestamp|comment|sizediff|tags|flags"),
        ])
        .await
    }
    /// Which recent edits by a user wait for a patroller. Only a patroller may know.
    pub async fn waiting_by(&self, user: &str) -> Res<HashSet<i64>> {
        let v = self
            .read(&[
                ("action", "query"),
                ("list", "recentchanges"),
                ("rctype", "edit|new"),
                ("rcuser", user),
                ("rcprop", "ids|patrolled"),
                ("rclimit", "500"),
            ])
            .await?;
        Ok(rows(&v, "recentchanges")
            .filter(|r| r["unpatrolled"] == true)
            .filter_map(|r| r["revid"].as_i64())
            .collect())
    }
}
