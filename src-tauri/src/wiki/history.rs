//! Revisions, recent changes and users.
use super::{Res, Version, Wiki};
use serde_json::Value;
use std::collections::HashSet;

/// Whether MediaWiki gave a revision one of these marks.
fn tagged(r: &Value, tags: &[&str]) -> bool {
    r["tags"].as_array().is_some_and(|t| {
        t.iter()
            .any(|x| x.as_str().is_some_and(|x| tags.contains(&x)))
    })
}

impl Wiki {
    /// Whether somebody imported the history of `from`, such as en:Ghent, into this page.
    pub async fn imported(&self, page: &str, from: &str) -> Res<Option<super::Imported>> {
        let v = self
            .query(&[
                ("action", "query"),
                ("list", "logevents"),
                ("letype", "import"),
                ("letitle", page),
                ("lelimit", "10"),
                ("leprop", "user|details"),
                ("titles", page),
                ("prop", "revisions"),
                ("rvprop", "ids|user"),
            ])
            .await?;
        let same = |e: &&Value| {
            // An import from a file does not say where it came from.
            let title = e["params"]["interwiki_title"].as_str();
            title.is_none_or(|t| t.replace('_', " ") == from)
        };
        let log = v["query"]["logevents"].as_array().into_iter().flatten();
        let Some(by) = log.filter(same).find_map(|e| e["user"].as_str()) else {
            return Ok(None);
        };
        let p = &v["query"]["pages"][0];
        let last = &p["revisions"][0];
        let (Some(page_id), Some(revision)) = (p["pageid"].as_i64(), last["revid"].as_i64()) else {
            return Ok(None);
        };
        Ok(Some(super::Imported {
            page_id,
            revision,
            untouched: last["user"] == by,
        }))
    }

    /// The summary this wiki itself suggests for undoing, in its own language.
    pub async fn undone(&self, rev: i64, user: &str) -> Res<Option<String>> {
        let args = format!("{rev}|{user}");
        let v = self
            .query(&[
                ("action", "query"),
                ("meta", "allmessages"),
                ("ammessages", "undo-summary"),
                ("amargs", &args),
                ("amlang", "content"),
            ])
            .await;
        // Not every version knows "content"; without amlang the content language applies to anyone not logged in.
        let v = match v {
            Ok(v) if v["query"]["allmessages"][0]["content"].is_string() => v,
            _ => {
                self.query(&[
                    ("action", "query"),
                    ("meta", "allmessages"),
                    ("ammessages", "undo-summary"),
                    ("amargs", &args),
                ])
                .await?
            }
        };
        Ok(v["query"]["allmessages"][0]["content"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .map(String::from))
    }

    /// Which of these edits were reverted since, by anybody. MediaWiki marks them itself.
    pub async fn reverted(&self, revs: &[i64]) -> Res<HashSet<i64>> {
        let mut out = HashSet::new();
        for part in revs.chunks(50) {
            let ids: Vec<String> = part.iter().map(|r| r.to_string()).collect();
            let v = self
                .query(&[
                    ("action", "query"),
                    ("prop", "revisions"),
                    ("rvprop", "ids|tags"),
                    ("revids", &ids.join("|")),
                ])
                .await?;
            let revisions = v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|p| p["revisions"].as_array().into_iter().flatten());
            out.extend(
                revisions
                    .filter(|r| {
                        r["tags"]
                            .as_array()
                            .is_some_and(|t| t.iter().any(|x| x == "mw-reverted"))
                    })
                    .filter_map(|r| r["revid"].as_i64()),
            );
        }
        Ok(out)
    }

    /// Whether each of these edits was reverted since. An edit whose page is gone is not in the answer.
    pub async fn fates(&self, revs: &[i64]) -> Res<std::collections::HashMap<i64, bool>> {
        let mut out = std::collections::HashMap::new();
        for part in revs.chunks(50) {
            let ids: Vec<String> = part.iter().map(|r| r.to_string()).collect();
            let v = self
                .query(&[
                    ("action", "query"),
                    ("prop", "revisions"),
                    ("rvprop", "ids|tags"),
                    ("revids", &ids.join("|")),
                ])
                .await?;
            let pages = v["query"]["pages"].as_array().into_iter().flatten();
            for r in pages.flat_map(|p| p["revisions"].as_array().into_iter().flatten()) {
                if let Some(rev) = r["revid"].as_i64() {
                    out.insert(rev, tagged(r, &["mw-reverted"]));
                }
            }
        }
        Ok(out)
    }
    /// Who reverted this edit, and what they wrote. Empty if the wiki does not say.
    pub async fn undone_by(&self, title: &str, rev: i64) -> Res<(String, String)> {
        let v = self
            .query(&[
                ("action", "query"),
                ("prop", "revisions"),
                ("titles", title),
                ("rvprop", "ids|user|comment|tags"),
                ("rvdir", "newer"),
                ("rvstartid", &rev.to_string()),
                ("rvlimit", "50"),
            ])
            .await?;
        let later = v["query"]["pages"][0]["revisions"]
            .as_array()
            .into_iter()
            .flatten();
        let by = later
            .filter(|r| r["revid"].as_i64() != Some(rev))
            .find(|r| tagged(r, &["mw-undo", "mw-rollback", "mw-manual-revert"]));
        let g = |k: &str| by.and_then(|r| r[k].as_str()).unwrap_or("").to_string();
        Ok((g("user"), g("comment")))
    }

    /// Newest edits in articles that are still at the top of the history, without bots.
    /// With `watchlist` only pages you watch; you have to be logged in for that.
    /// `patrol` also asks which ones wait for a patroller, which only a patroller may know.
    pub async fn recent_edits(
        &self,
        max: usize,
        watchlist: bool,
        patrol: bool,
    ) -> Res<Vec<crate::vandal::Edit>> {
        let max = max.to_string();
        let prop = "title|ids|sizes|flags|user|timestamp|comment".to_string();
        let v = if watchlist {
            let prop = prop + if patrol { "|patrol" } else { "" };
            self.own(
                &[
                    ("action", "query"),
                    ("list", "watchlist"),
                    ("wltype", "edit"),
                    ("wlnamespace", "0"),
                    ("wlshow", "!bot"),
                    ("wlprop", &prop),
                    ("wllimit", &max),
                ],
                crate::vandal::NO_WATCHLIST,
            )
            .await?
        } else {
            let prop = prop + if patrol { "|patrolled" } else { "" };
            self.read(&[
                ("action", "query"),
                ("list", "recentchanges"),
                ("rctype", "edit"),
                ("rcnamespace", "0"),
                ("rcshow", "!bot"),
                ("rctoponly", "1"),
                ("rcprop", &prop),
                ("rclimit", &max),
            ])
            .await?
        };
        Ok(v["query"][if watchlist {
            "watchlist"
        } else {
            "recentchanges"
        }]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| {
            let t = |k: &str| r[k].as_str().unwrap_or("").to_string();
            Some(crate::vandal::Edit {
                title: r["title"].as_str()?.into(),
                rev: r["revid"].as_i64()?,
                user: r["user"].as_str().filter(|u| !u.is_empty())?.into(),
                without_account: r["anon"].as_bool().unwrap_or(false)
                    || r["temp"].as_bool().unwrap_or(false),
                changes: None,
                time: t("timestamp"),
                summary: t("comment"),
                diff: r["newlen"].as_i64().unwrap_or(0) - r["oldlen"].as_i64().unwrap_or(0),
                risk: None,
                unpatrolled: r["unpatrolled"] == true,
            })
        })
        .collect())
    }

    pub async fn editcounts(
        &self,
        names: &[String],
    ) -> Res<std::collections::HashMap<String, i64>> {
        let mut out = std::collections::HashMap::new();
        let names: Vec<String> = names
            .iter()
            .cloned()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        for part in names.chunks(50) {
            let v = self
                .question(
                    &[
                        ("action", "query"),
                        ("list", "users"),
                        ("usprop", "editcount"),
                        ("ususers", &part.join("|")),
                    ],
                    true,
                )
                .await?;
            out.extend(
                v["query"]["users"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|u| {
                        Some((u["name"].as_str()?.to_string(), u["editcount"].as_i64()?))
                    }),
            );
        }
        Ok(out)
    }

    /// Last article edits by a user.
    pub async fn contributions(&self, who: &str) -> Res<Vec<crate::vandal::Contribution>> {
        let v = self
            .read(&[
                ("action", "query"),
                ("list", "usercontribs"),
                ("ucuser", who),
                ("ucnamespace", "0"),
                ("uclimit", "15"),
                ("ucprop", "title|ids|timestamp|comment|sizediff|tags|flags"),
            ])
            .await?;
        Ok(v["query"]["usercontribs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| {
                Some(crate::vandal::Contribution {
                    title: r["title"].as_str()?.into(),
                    rev: r["revid"].as_i64()?,
                    time: r["timestamp"].as_str().unwrap_or("").into(),
                    summary: r["comment"].as_str().unwrap_or("").into(),
                    diff: r["sizediff"].as_i64().unwrap_or(0),
                    last: r["top"].as_bool().unwrap_or(false),
                    reverted: r["tags"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|t| t == "mw-reverted"),
                })
            })
            .collect())
    }

    /// What helps to judge a user: age of the account, a block, reverted edits and subjects on the talk page.
    pub async fn about_user(&self, who: &str) -> Res<crate::vandal::About> {
        let v = self
            .read(&[
                ("action", "query"),
                ("list", "users|usercontribs"),
                ("ususers", who),
                ("usprop", "registration|blockinfo"),
                ("ucuser", who),
                ("uclimit", "50"),
                ("ucprop", "tags"),
            ])
            .await?;
        let (u, edits) = (
            &v["query"]["users"][0],
            v["query"]["usercontribs"]
                .as_array()
                .cloned()
                .unwrap_or_default(),
        );
        let talk = format!("User talk:{who}");
        let page = self.pages(&[talk]).await?.into_iter().next().map(|x| x.1);
        Ok(crate::vandal::About {
            since: u["registration"].as_str().unwrap_or("").into(),
            // A partial block only covers some pages.
            blocked: u["blockid"].is_i64() && !u["blockpartial"].as_bool().unwrap_or(false),
            recent: edits.len(),
            reverted: edits
                .iter()
                .filter(|r| {
                    r["tags"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|t| t == "mw-reverted")
                })
                .count(),
            talk: page.map(|p| crate::vandal::subjects(&p.text)),
        })
    }

    /// Page number and the newest revisions with their user; a hidden user is empty.
    pub async fn history(&self, title: &str, max: usize) -> Res<(i64, Vec<(i64, String)>)> {
        let v = self
            .read(&[
                ("action", "query"),
                ("prop", "revisions"),
                ("titles", title),
                ("rvprop", "ids|user"),
                ("rvlimit", &max.to_string()),
            ])
            .await?;
        let p = &v["query"]["pages"][0];
        let revs = p["revisions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| {
                Some((
                    r["revid"].as_i64()?,
                    r["user"].as_str().unwrap_or("").to_string(),
                ))
            })
            .collect();
        Ok((p["pageid"].as_i64().unwrap_or(0), revs))
    }

    /// The newest versions with their text, newest first. Empty if the page does not exist.
    pub async fn versions(&self, title: &str, max: usize) -> Res<Vec<Version>> {
        let v = self
            .read(&[
                ("action", "query"),
                ("prop", "revisions"),
                ("titles", title),
                ("rvprop", "ids|user|comment|timestamp|content"),
                ("rvslots", "main"),
                ("rvlimit", &max.to_string()),
            ])
            .await?;
        Ok(v["query"]["pages"][0]["revisions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| {
                let t = |k: &str| r[k].as_str().unwrap_or("").to_string();
                Some(Version {
                    rev: r["revid"].as_i64()?,
                    first: r["parentid"].as_i64() == Some(0),
                    user: t("user"),
                    time: t("timestamp"),
                    summary: t("comment"),
                    text: r["slots"]["main"]["content"].as_str().map(String::from),
                })
            })
            .collect())
    }

    /// The last 50 revisions with all details, newest first. Empty if the page does not exist.
    pub async fn latest_edits(&self, title: &str) -> Res<Vec<crate::vandal::Edit>> {
        self.edits_from(title, 0).await
    }
    /// The same, from a revision; 0 begins at the newest.
    pub async fn edits_from(&self, title: &str, from: i64) -> Res<Vec<crate::vandal::Edit>> {
        let from = from.to_string();
        let mut q = vec![
            ("action", "query"),
            ("prop", "revisions"),
            ("titles", title),
            ("rvprop", "ids|user|comment|timestamp|size|flags"),
            ("rvlimit", "50"),
        ];
        if from != "0" {
            q.push(("rvstartid", from.as_str()));
        }
        let v = self.read(&q).await?;
        let revs: Vec<&Value> = v["query"]["pages"][0]["revisions"]
            .as_array()
            .into_iter()
            .flatten()
            .collect();
        let size = |n: usize| revs.get(n).and_then(|r| r["size"].as_i64()).unwrap_or(0);
        Ok(revs
            .iter()
            .enumerate()
            .filter_map(|(n, r)| {
                let t = |k: &str| r[k].as_str().unwrap_or("").to_string();
                Some(crate::vandal::Edit {
                    title: title.into(),
                    rev: r["revid"].as_i64()?,
                    user: t("user"),
                    without_account: r["anon"].as_bool().unwrap_or(false)
                        || r["temp"].as_bool().unwrap_or(false),
                    changes: None,
                    time: t("timestamp"),
                    summary: t("comment"),
                    diff: size(n) - size(n + 1),
                    risk: None,
                    unpatrolled: false,
                })
            })
            .collect())
    }

    /// Last revision per existing title: number, user and summary.
    pub async fn revisions(
        &self,
        titles: &[String],
    ) -> Res<std::collections::HashMap<String, (i64, String, String)>> {
        let mut out = std::collections::HashMap::new();
        for part in titles.chunks(50) {
            let v = self
                .question(
                    &[
                        ("action", "query"),
                        ("prop", "revisions"),
                        ("rvprop", "ids|user|comment"),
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
                .filter_map(|p| Some((p["title"].as_str()?, p["revisions"].get(0)?)))
                .collect();
            for t in part {
                if let Some(r) = per.get(from.get(t.as_str()).copied().unwrap_or(t)) {
                    let s = |k: &str| r[k].as_str().unwrap_or("").to_string();
                    out.insert(
                        t.clone(),
                        (r["revid"].as_i64().unwrap_or(0), s("user"), s("comment")),
                    );
                }
            }
        }
        Ok(out)
    }
}
