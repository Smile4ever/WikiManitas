//! Everything that changes something on the wiki.
use super::{Res, Storage, Wiki};
use crate::error::{Error, Kind};
use serde_json::Value;

/// The error for an edit that the wiki refused, so that it is certain that nothing was saved.
pub(super) fn not_saved(why: &str) -> Error {
    Error::new(Kind::NotSaved, format!("Not saved: {why}"))
}

/// Why an edit was not saved. Without a real error the wiki only says "Failure", with the reason next to it.
pub(super) fn refusal(v: &Value) -> String {
    let edit = &v["edit"];
    // Wikidata says "The save has failed.", with the real reason in a list of messages.
    let more = v["error"]["messages"].as_array().into_iter().flatten();
    let more: Vec<&Value> = more
        .filter(|m| m["name"] != "wikibase-api-failed-save")
        .collect();
    let name = |m: &&Value| m["name"].as_str().is_some_and(|n| n.contains("captcha"));
    if edit["captcha"].is_object() || v["error"]["code"] == "captcha" || more.iter().any(name) {
        return "This wiki asks for a captcha, and the app cannot show that. Make this edit in your browser.".into();
    }
    lazy!(TAG, r"<[^>]*>");
    let html = more
        .iter()
        .find_map(|m| m["html"].as_str().or(m["html"]["*"].as_str()));
    let real = html.map(|h| TAG.replace_all(h, "").trim().to_string());
    if let Some(r) = real.filter(|r| !r.is_empty()) {
        return html_escape::decode_html_entities(&r).into();
    }
    let said = [&v["error"]["info"], &edit["info"], &edit["warning"]];
    if let Some(s) = said.iter().find_map(|x| x.as_str()) {
        return s.into();
    }
    let rest = edit.as_object().into_iter().flatten();
    let rest: Vec<String> = rest
        .filter(|(k, _)| *k != "result")
        .map(|(k, x)| format!("{k} {x}"))
        .collect();
    match rest.join(", ") {
        s if s.is_empty() => "Wikipedia refused the edit".into(),
        s => format!(
            "Wikipedia refused the edit: {}",
            crate::rules::summary::short(&s, 200)
        ),
    }
}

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
            Some(e) if e["code"] == "assertuserfailed" => Err(Error::session_expired()),
            Some(e) => Err(not_saved(e["info"].as_str().unwrap_or("unknown error"))),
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
            Some("assertuserfailed") => Err(Error::session_expired()),
            _ => Err(format!("Not reverted: {}", refusal(&v)).into()),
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
            Some("assertuserfailed") => Err(Error::session_expired()),
            _ => Err(format!("Not published: {}", refusal(&v)).into()),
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
            return Err(Error::session_expired());
        }
        Err(format!(
            "Not thanked: {}",
            v["error"]["info"]
                .as_str()
                .unwrap_or("Wikipedia did not confirm it")
        )
        .into())
    }

    /// Adds text at the end of a page that exists.
    pub async fn append(&self, title: &str, text: &str, summary: &str) -> Res<()> {
        let text = format!("\n\n{text}");
        let v = self
            .with_token(&[
                ("action", "edit"),
                ("title", title),
                ("appendtext", &text),
                ("summary", summary),
                ("nocreate", "1"),
                ("notminor", "1"),
            ])
            .await?;
        if v["edit"]["result"] == "Success" {
            return Ok(());
        }
        Err(not_saved(&refusal(&v)))
    }

    /// Gives a page another title, with its history. The old title leads to the new one.
    pub async fn move_page(&self, from: &str, to: &str, why: &str) -> Res<()> {
        let v = self
            .with_token(&[
                ("action", "move"),
                ("from", from),
                ("to", to),
                ("reason", why),
                ("movetalk", "1"),
                ("watchlist", self.watch.as_str()),
            ])
            .await?;
        if v["move"]["to"].is_string() {
            return Ok(());
        }
        Err(not_saved(&refusal(&v)))
    }

    /// New heading on somebody's talk page.
    pub async fn talk(&self, user: &str, heading: &str, text: &str) -> Res<()> {
        self.new_section(&format!("User talk:{user}"), heading, text)
            .await
    }
    /// New heading at the end of a page.
    /// The AI drafted the text: see `talk_post`.
    pub async fn new_section(&self, title: &str, heading: &str, text: &str) -> Res<()> {
        let summary = format!("/* {heading} */ {}", crate::rules::summary::AI_TAG);
        self.section(title, heading, text, Some(&summary)).await
    }
    /// The same. Without a summary the wiki writes its own, with the heading in it.
    pub async fn section(
        &self,
        title: &str,
        heading: &str,
        text: &str,
        summary: Option<&str>,
    ) -> Res<()> {
        let token = self.token("csrf").await?;
        let mut q = vec![
            ("action", "edit"),
            ("title", title),
            ("section", "new"),
            ("sectiontitle", heading),
            ("text", text),
        ];
        q.extend(summary.map(|s| ("summary", s)));
        q.extend([("assert", "user"), ("token", token.as_str())]);
        let v = self.question(&q, true).await?;
        if v["edit"]["result"] == "Success" {
            return Ok(());
        }
        if v["error"]["code"] == "assertuserfailed" {
            return Err(Error::session_expired());
        }
        Err(Error::new(
            Kind::NotSaved,
            format!("Message not placed: {}", refusal(&v)),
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
            return Err(Error::session_expired());
        }
        Err(not_saved(&refusal(&v)))
    }
}

#[cfg(test)]
mod tests {
    use super::refusal;
    use serde_json::json;
    #[test]
    fn says_why_an_edit_was_refused() {
        let captcha = json!({"edit": {"result": "Failure", "captcha": {"type": "image"}}});
        assert!(refusal(&captcha).contains("captcha"));
        let error = json!({"error": {"code": "protectedpage", "info": "This page is protected"}});
        assert_eq!(refusal(&error), "This page is protected");
        let other = json!({"edit": {"result": "Failure", "spamblacklist": "x.example"}});
        assert_eq!(
            refusal(&other),
            "Wikipedia refused the edit: spamblacklist \"x.example\""
        );
        let item = |name: &str| {
            json!({"error": {"code": "failed-save", "info": "The save has failed.", "messages": [
            {"name": "wikibase-api-failed-save", "html": "The save has failed."}, {"name": name, "html": "<b>Too</b> fast &amp; often"}]}})
        };
        assert_eq!(refusal(&item("actionthrottledtext")), "Too fast & often");
        assert!(refusal(&item("captcha-edit-fail")).contains("captcha"));
        let nothing = json!({"edit": {"result": "Failure"}});
        assert_eq!(refusal(&nothing), "Wikipedia refused the edit");
    }
}
