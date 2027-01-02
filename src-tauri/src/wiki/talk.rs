//! Talk pages: reading them with DiscussionTools, the extension that wikis of Wikimedia have for this, and posting.
use super::save::refusal;
use super::{Res, Wiki};
use crate::error::{Error, Kind};
use serde_json::{json, Value};

/// What is known of a talk page before its text is read.
pub struct TalkPage {
    /// The title as the wiki writes it, after a redirect.
    pub title: String,
    pub space: i64,
    pub missing: bool,
    /// Ordinary wikitext. Some wikis have talk pages of another kind.
    pub wikitext: bool,
    /// Whether the account may edit it; without an account, whether anybody may.
    pub open: bool,
}

/// What came of an answer.
#[derive(Debug, PartialEq)]
pub enum Placed {
    Yes,
    /// The comment is not on the page any more. Nothing was placed.
    Gone,
    /// The comment is on another page, which is shown here. Nothing was placed.
    Elsewhere,
}

fn without_module(v: &Value) -> bool {
    v["error"]["code"] == "badvalue"
}
/// Reads the answer to an `addcomment`.
fn placed(v: &Value) -> Res<Placed> {
    let code = v["error"]["code"].as_str().unwrap_or("");
    if code == "assertuserfailed" {
        return Err(Error::session_expired());
    }
    if code.contains("discussiontools") && code.ends_with("-notfound") {
        return Ok(Placed::Gone);
    }
    if code == "comment-became-transcluded" {
        return Ok(Placed::Elsewhere);
    }
    let r = &v["discussiontoolsedit"];
    if r["result"] == "success" {
        return Ok(Placed::Yes);
    }
    let why = json!({"error": v["error"], "edit": r["edit"]});
    Err(Error::new(
        Kind::NotSaved,
        format!("Message not placed: {}", refusal(&why)),
    ))
}

impl Wiki {
    /// The talk page with this title, or the one that belongs to the page with this title.
    pub async fn talk_page(&self, title: &str) -> Res<TalkPage> {
        let mut title = title.to_string();
        // A talk page can lead back to its article, so not without end.
        for _ in 0..3 {
            let v = self
                .read(&[
                    ("action", "query"),
                    ("prop", "info"),
                    ("inprop", "associatedpage"),
                    ("intestactions", "edit"),
                    ("redirects", "1"),
                    ("titles", &title),
                ])
                .await?;
            let p = &v["query"]["pages"][0];
            let space = p["ns"].as_i64().unwrap_or(-1);
            if space % 2 == 0 && space != 4 {
                match p["associatedpage"].as_str() {
                    Some(t) if t != title => {
                        title = t.into();
                        continue;
                    }
                    _ => return Err("This is not a talk page.".into()),
                }
            }
            if space < 0 || p["invalid"] == true {
                return Err("This is not a talk page.".into());
            }
            return Ok(TalkPage {
                title: p["title"].as_str().unwrap_or(&title).into(),
                space,
                missing: p["missing"] == true,
                wikitext: p["contentmodel"].as_str().is_none_or(|m| m == "wikitext"),
                open: p["actions"]["edit"] != false,
            });
        }
        Err("This is not a talk page.".into())
    }

    /// The topics and comments of a page. Nothing if this wiki, or this page, has no DiscussionTools.
    pub async fn threads(&self, title: &str) -> Res<Option<Value>> {
        let v = self
            .question(
                &[
                    ("action", "discussiontoolspageinfo"),
                    ("page", title),
                    ("prop", "threaditemshtml|transcludedfrom"),
                    ("threaditemsflags", "excludesignatures"),
                ],
                false,
            )
            .await?;
        if without_module(&v) {
            return Ok(None);
        }
        if let Some(e) = v.get("error") {
            let info = e["info"].as_str().unwrap_or("unknown error");
            return Err(format!("Wikipedia: {info}").into());
        }
        let mut info = v["discussiontoolspageinfo"].clone();
        let any = info["threaditemshtml"]
            .as_array()
            .is_some_and(|t| !t.is_empty());
        Ok(any.then(|| info.take()))
    }

    /// The pages below this one, such as its archives.
    pub async fn below(&self, title: &str, space: i64) -> Res<Vec<String>> {
        let name = title.split_once(':').map_or(title, |(_, n)| n);
        let (begin, space) = (format!("{name}/"), space.to_string());
        let v = self
            .read(&[
                ("action", "query"),
                ("list", "allpages"),
                ("apprefix", &begin),
                ("apnamespace", &space),
                ("aplimit", "200"),
            ])
            .await?;
        let all = v["query"]["allpages"].as_array().into_iter().flatten();
        Ok(all
            .filter_map(|p| p["title"].as_str().map(String::from))
            .collect())
    }

    /// What this wiki calls the namespaces for users and their talk pages.
    pub async fn user_spaces(&self) -> Res<Vec<String>> {
        let v = self
            .read(&[
                ("action", "query"),
                ("meta", "siteinfo"),
                ("siprop", "namespaces|namespacealiases"),
            ])
            .await?;
        let of = |n: &Value| [2, 3].contains(&n["id"].as_i64().unwrap_or(0));
        let named = v["query"]["namespaces"].as_object().into_iter().flatten();
        let other = v["query"]["namespacealiases"]
            .as_array()
            .into_iter()
            .flatten();
        let all = named.map(|(_, n)| n).chain(other).filter(|n| of(n));
        Ok(all
            .flat_map(|n| [&n["name"], &n["alias"]])
            .filter_map(|s| s.as_str().map(String::from))
            .collect())
    }

    /// Answers a comment. The wiki finds the place itself, in the newest version of the page, and signs.
    pub async fn answer(&self, title: &str, comment: &str, text: &str) -> Res<Placed> {
        let token = self.token("csrf").await?;
        let q = [
            ("action", "discussiontoolsedit"),
            ("paction", "addcomment"),
            ("page", title),
            ("commentid", comment),
            ("wikitext", text),
            ("watchlist", self.watch.as_str()),
            ("assert", "user"),
            ("token", &token),
        ];
        let mut v = self.question(&q, true).await?;
        // Somebody was just ahead. Nothing was saved, and the wiki begins with the newest version again.
        if v["error"]["code"] == "editconflict" {
            v = self.question(&q, true).await?;
        }
        placed(&v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_came_of_an_answer() {
        let error = |code: &str| json!({"error": {"code": code, "info": "Why"}});
        let ok = json!({"discussiontoolsedit": {"result": "success", "newrevid": 5}});
        assert_eq!(placed(&ok), Ok(Placed::Yes));
        assert_eq!(
            placed(&error("discussiontools-commentid-notfound")),
            Ok(Placed::Gone)
        );
        assert_eq!(
            placed(&error("comment-became-transcluded")),
            Ok(Placed::Elsewhere)
        );
        assert_eq!(
            placed(&error("assertuserfailed")),
            Err(Error::session_expired())
        );
        assert_eq!(
            placed(&error("protectedpage")),
            Err(Error::new(Kind::NotSaved, "Message not placed: Why"))
        );
        let filter = json!({"discussiontoolsedit": {"result": "error", "edit": {"result": "Failure", "info": "Filter"}}});
        assert_eq!(
            placed(&filter),
            Err(Error::new(Kind::NotSaved, "Message not placed: Filter"))
        );
    }
}
