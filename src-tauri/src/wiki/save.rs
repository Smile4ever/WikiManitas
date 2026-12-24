//! Everything that changes something on the wiki.
use super::{Res, Storage, Wiki, SESSION_EXPIRED};

impl Wiki {
    pub async fn watch_page(&self, title: &str, on: bool) -> Res<()> {
        let token = self.token("watch").await?;
        let mut q = vec![
            ("action", "watch"),
            ("titles", title),
            ("assert", "user"),
            ("token", token.as_str()),
        ];
        if !on {
            q.push(("unwatch", "1"));
        }
        let v = self.question(&q, true).await?;
        match v.get("error") {
            None => Ok(()),
            Some(e) if e["code"] == "assertuserfailed" => Err(SESSION_EXPIRED.into()),
            Some(e) => Err(format!(
                "Not saved: {}",
                e["info"].as_str().unwrap_or("unknown error")
            )),
        }
    }

    /// Saves a full page, only if it did not change since `revision`.
    pub async fn edit_page(
        &self,
        page_id: i64,
        revision: i64,
        text: &str,
        summary: &str,
        minor: bool,
        botflag: bool,
    ) -> Res<Storage> {
        let pid = page_id.to_string();
        let v = self
            .read(&[
                ("action", "query"),
                ("pageids", &pid),
                ("prop", "revisions"),
                ("rvprop", "ids"),
                ("curtimestamp", "1"),
            ])
            .await?;
        match v["query"]["pages"][0]["revisions"][0]["revid"].as_i64() {
            Some(r) if r == revision => {}
            Some(_) => {
                return Ok(Storage::Conflict(
                    "The page has been changed in the meantime.".into(),
                ))
            }
            None => return Ok(Storage::Conflict("The page no longer exists.".into())),
        }
        self.saving(
            &pid,
            revision,
            v["curtimestamp"].as_str().unwrap_or("now"),
            text,
            summary,
            minor,
            botflag,
        )
        .await
    }

    /// Estimates when a sentence was added, with a binary search in the history.
    pub async fn redate(&self, title: &str, anchor: &str) -> Res<Option<String>> {
        let mut revs: Vec<(i64, String)> = vec![];
        let mut further = String::new();
        for _ in 0..10 {
            let mut q = vec![
                ("action", "query"),
                ("prop", "revisions"),
                ("titles", title),
                ("rvprop", "ids|timestamp"),
                ("rvlimit", "500"),
                ("rvdir", "newer"),
            ];
            if !further.is_empty() {
                q.push(("rvcontinue", &further));
            }
            let v = self.read(&q).await?;
            for r in v["query"]["pages"][0]["revisions"]
                .as_array()
                .into_iter()
                .flatten()
            {
                if let (Some(i), Some(t)) = (r["revid"].as_i64(), r["timestamp"].as_str()) {
                    revs.push((i, t.into()));
                }
            }
            match v["continue"]["rvcontinue"].as_str() {
                Some(c) => further = c.into(),
                None => {
                    further.clear();
                    break;
                }
            }
        }
        if revs.is_empty() || !further.is_empty() {
            return Ok(None);
        }
        let (mut lo, mut hi) = (0, revs.len() - 1);
        if !self.contains(revs[hi].0, anchor).await? {
            return Ok(None);
        }
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.contains(revs[mid].0, anchor).await? {
                hi = mid
            } else {
                lo = mid + 1
            }
        }
        Ok(Some(revs[lo].1.clone()))
    }

    pub(super) async fn token(&self, kind: &str) -> Res<String> {
        let v = self
            .read(&[("action", "query"), ("meta", "tokens"), ("type", kind)])
            .await?;
        v["query"]["tokens"][format!("{kind}token")]
            .as_str()
            .map(String::from)
            .ok_or("No token received from Wikipedia".into())
    }

    /// Replaces exactly one sentence. Requires that `login` succeeded.
    pub async fn edit(
        &self,
        page_id: i64,
        old: &str,
        updated: &str,
        summary: &str,
        botflag: bool,
    ) -> Res<Storage> {
        let pid = page_id.to_string();
        let v = self
            .read(&[
                ("action", "query"),
                ("pageids", &pid),
                ("prop", "revisions"),
                ("rvprop", "ids|content"),
                ("rvslots", "main"),
                ("curtimestamp", "1"),
            ])
            .await?;
        let r = &v["query"]["pages"][0]["revisions"][0];
        let (Some(text), Some(rev)) = (r["slots"]["main"]["content"].as_str(), r["revid"].as_i64())
        else {
            return Ok(Storage::Conflict("The article no longer exists.".into()));
        };
        match text.matches(old).count() {
            1 => {}
            0 => {
                return Ok(Storage::Conflict(
                    "This sentence is no longer like this in the article.".into(),
                ))
            }
            _ => {
                return Ok(Storage::Conflict(
                    "This sentence is in the article more than once.".into(),
                ))
            }
        }
        let updated = text.replacen(old, updated, 1);
        self.saving(
            &pid,
            rev,
            v["curtimestamp"].as_str().unwrap_or("now"),
            &updated,
            summary,
            false,
            botflag,
        )
        .await
    }

    /// Reverts one of your own edits. Later edits by others stay, or it fails.
    pub async fn revert_edit(
        &self,
        page_id: i64,
        revision: i64,
        summary: &str,
        botflag: bool,
    ) -> Res<Storage> {
        self.undo(page_id, revision, None, summary, botflag).await
    }

    pub(super) async fn undo(
        &self,
        page_id: i64,
        revision: i64,
        after: Option<i64>,
        summary: &str,
        botflag: bool,
    ) -> Res<Storage> {
        let after = after.map(|n| n.to_string());
        let (pid, rev, token) = (
            page_id.to_string(),
            revision.to_string(),
            self.token("csrf").await?,
        );
        let mut q = vec![
            ("action", "edit"),
            ("pageid", pid.as_str()),
            ("undo", rev.as_str()),
            ("summary", summary),
            ("nocreate", "1"),
            ("assert", "user"),
        ];
        if botflag {
            q.push(("bot", "1"));
        }
        if let Some(n) = &after {
            // With baserevid, Wikipedia refuses if somebody just got in between.
            q.extend([("undoafter", n.as_str()), ("baserevid", rev.as_str())]);
        }
        q.push(("token", &token));
        let v = self.question(&q, true).await?;
        if v["edit"]["result"] == "Success" {
            return Ok(match v["edit"]["newrevid"].as_i64() {
                Some(r) => Storage::Succeeded(r),
                None => Storage::Conflict("This edit had already been reverted.".into()),
            });
        }
        match v["error"]["code"].as_str() {
            Some("undofailure" | "undo-failure" | "editconflict") => Ok(Storage::Conflict(
                "Later edits make automatic reverting impossible. Do it on Wikipedia itself."
                    .into(),
            )),
            Some("assertuserfailed") => Err(SESSION_EXPIRED.into()),
            _ => Err(format!(
                "Not reverted: {}",
                v["error"]["info"]
                    .as_str()
                    .unwrap_or("Wikipedia refused the edit")
            )),
        }
    }

    /// Creates a new page. If it already exists, nothing happens.
    pub async fn make_page(
        &self,
        title: &str,
        text: &str,
        summary: &str,
        bot: bool,
    ) -> Res<(i64, Storage)> {
        let token = self.token("csrf").await?;
        let mut p = vec![
            ("action", "edit"),
            ("title", title),
            ("text", text),
            ("summary", summary),
            ("createonly", "1"),
            ("notminor", "1"),
            ("watchlist", self.watch.as_str()),
            ("assert", "user"),
            ("token", &token),
        ];
        if bot {
            p.push(("bot", "1"));
        }
        let v = self.question(&p, true).await?;
        if v["edit"]["result"] == "Success" {
            return Ok((
                v["edit"]["pageid"].as_i64().unwrap_or(0),
                Storage::Succeeded(v["edit"]["newrevid"].as_i64().unwrap_or(0)),
            ));
        }
        match v["error"]["code"].as_str() {
            Some("articleexists") => Ok((
                0,
                Storage::Conflict(
                    "This page already exists. Choose another title, or update the existing page."
                        .into(),
                ),
            )),
            Some("assertuserfailed") => Err(SESSION_EXPIRED.into()),
            _ => Err(format!(
                "Not published: {}",
                v["error"]["info"]
                    .as_str()
                    .or(v["edit"]["info"].as_str())
                    .unwrap_or("Wikipedia refused the edit")
            )),
        }
    }

    /// Puts a page back to `base`, if `rev` is still the latest revision.
    pub async fn revert_series(
        &self,
        page_id: i64,
        rev: i64,
        base: i64,
        summary: &str,
    ) -> Res<Storage> {
        self.undo(page_id, rev, Some(base), summary, false).await
    }

    /// Thanks the author of a revision. Everybody can see that in the log of the wiki, and it cannot be undone.
    pub async fn thank(&self, rev: i64) -> Res<()> {
        let token = self.token("csrf").await?;
        let v = self
            .question(
                &[
                    ("action", "thank"),
                    ("rev", &rev.to_string()),
                    ("source", "wikimanitas"),
                    ("assert", "user"),
                    ("token", &token),
                ],
                true,
            )
            .await?;
        if v["result"]["success"] == 1 {
            return Ok(());
        }
        if v["error"]["code"] == "assertuserfailed" {
            return Err(SESSION_EXPIRED.into());
        }
        Err(format!(
            "Not thanked: {}",
            v["error"]["info"]
                .as_str()
                .unwrap_or("Wikipedia did not confirm it")
        ))
    }

    /// New heading on somebody's talk page.
    pub async fn talk(&self, user: &str, heading: &str, text: &str) -> Res<()> {
        let token = self.token("csrf").await?;
        let v = self
            .question(
                &[
                    ("action", "edit"),
                    ("title", &format!("User talk:{user}")),
                    ("section", "new"),
                    ("sectiontitle", heading),
                    ("text", text),
                    ("assert", "user"),
                    ("token", &token),
                ],
                true,
            )
            .await?;
        if v["edit"]["result"] == "Success" {
            return Ok(());
        }
        if v["error"]["code"] == "assertuserfailed" {
            return Err(SESSION_EXPIRED.into());
        }
        Err(format!(
            "Message not placed: {}",
            v["error"]["info"]
                .as_str()
                .unwrap_or("Wikipedia refused the edit")
        ))
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) async fn saving(
        &self,
        pid: &str,
        rev: i64,
        started: &str,
        updated: &str,
        summary: &str,
        minor: bool,
        botflag: bool,
    ) -> Res<Storage> {
        let (rev, token) = (rev.to_string(), self.token("csrf").await?);
        let mut q = vec![
            ("action", "edit"),
            ("pageid", pid),
            ("text", updated),
            ("summary", summary),
            ("baserevid", rev.as_str()),
            ("starttimestamp", started),
            ("nocreate", "1"),
            ("assert", "user"),
            ("watchlist", self.watch.as_str()),
        ];
        if botflag {
            q.push(("bot", "1"));
        }
        q.push(if minor {
            ("minor", "1")
        } else {
            ("notminor", "1")
        });
        q.push(("token", &token));
        let v = self.question(&q, true).await?;
        if v["edit"]["result"] == "Success" {
            return Ok(Storage::Succeeded(
                v["edit"]["newrevid"].as_i64().unwrap_or(0),
            ));
        }
        if v["error"]["code"] == "editconflict" {
            return Ok(Storage::Conflict(
                "Somebody else just edited the article. Try again.".into(),
            ));
        }
        if v["error"]["code"] == "assertuserfailed" {
            return Err(SESSION_EXPIRED.into());
        }
        Err(format!(
            "Not saved: {}",
            v["error"]["info"]
                .as_str()
                .or(v["edit"]["info"].as_str())
                .unwrap_or("Wikipedia refused the edit")
        ))
    }
}
