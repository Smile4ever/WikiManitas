//! What you follow: your watchlist and your notifications, and marking edits as patrolled.
use super::{Res, Wiki};
use crate::error::Error;
use crate::follow::{Notice, Watched};
use serde_json::Value;

/// So many changes at most; a longer list nobody reads.
const MOST: usize = 1000;

impl Wiki {
    /// What this login may do: that of the account, limited to what the bot password or the browser login allows.
    pub async fn may(&self, right: &str) -> Res<bool> {
        let v = self
            .read(&[
                ("action", "query"),
                ("meta", "userinfo"),
                ("uiprop", "rights"),
            ])
            .await?;
        Ok(v["query"]["userinfo"]["rights"]
            .as_array()
            .is_some_and(|r| r.iter().any(|x| x == right)))
    }

    /// A question about your own account. `missing` is what to say if this login has no right to that:
    /// first for a login through the browser, then for a bot password.
    pub(super) async fn own(&self, params: &[(&str, &str)], missing: [&str; 2]) -> Res<Value> {
        let mut q = params.to_vec();
        q.push(("assert", "user"));
        let v = self.question(&q, false).await?;
        match v["error"]["code"].as_str() {
            None => Ok(v),
            Some("assertuserfailed") => Err(Error::session_expired()),
            Some("permissiondenied") => Err(missing[usize::from(self.bearer.is_none())].into()),
            Some(_) => Err(format!(
                "Wikipedia: {}",
                v["error"]["info"].as_str().unwrap_or("unknown error")
            )
            .into()),
        }
    }

    /// The last change of every page on the watchlist since `from`, newest first.
    pub async fn watchlist(&self, from: &str, patrol: bool) -> Res<Vec<Watched>> {
        let prop = format!(
            "title|ids|sizes|flags|user|timestamp|comment|loginfo|notificationtimestamp{}",
            if patrol { "|patrol" } else { "" }
        );
        let mut further = String::new();
        let mut out = vec![];
        loop {
            let mut q = vec![
                ("action", "query"),
                ("list", "watchlist"),
                ("wltype", "edit|new|log"),
                ("wlprop", prop.as_str()),
                ("wllimit", "500"),
                ("wlend", from),
            ];
            if !further.is_empty() {
                q.push(("wlcontinue", &further));
            }
            let v = self.own(&q, crate::vandal::NO_WATCHLIST).await?;
            out.extend(crate::follow::watched(&v));
            match v["continue"]["wlcontinue"].as_str() {
                Some(c) if out.len() < MOST => further = c.into(),
                _ => return Ok(out),
            }
        }
    }

    /// How many pages on the watchlist have a change that you did not see yet; 100 is the most it counts.
    pub async fn unseen(&self) -> Res<usize> {
        let q = [
            ("action", "query"),
            ("list", "watchlist"),
            ("wlshow", "unread"),
            ("wlprop", "title"),
            ("wllimit", "100"),
        ];
        let v = self.own(&q, crate::vandal::NO_WATCHLIST).await?;
        Ok(v["query"]["watchlist"].as_array().map_or(0, Vec::len))
    }

    /// Everything on the watchlist. A talk page always comes along with its page, so it is left out.
    pub async fn watched_titles(&self) -> Res<Vec<String>> {
        let mut further = String::new();
        let mut out = vec![];
        loop {
            let mut q = vec![
                ("action", "query"),
                ("list", "watchlistraw"),
                ("wrlimit", "500"),
            ];
            if !further.is_empty() {
                q.push(("wrcontinue", &further));
            }
            let v = self.own(&q, crate::vandal::NO_WATCHLIST).await?;
            let rows = v["watchlistraw"].as_array().into_iter().flatten();
            out.extend(
                rows.filter(|r| r["ns"].as_i64().is_some_and(|n| n % 2 == 0))
                    .filter_map(|r| r["title"].as_str().map(String::from)),
            );
            match v["continue"]["wrcontinue"].as_str() {
                Some(c) => further = c.into(),
                None => return Ok(out),
            }
        }
    }

    pub async fn is_watched(&self, title: &str) -> Res<bool> {
        let q = [
            ("action", "query"),
            ("prop", "info"),
            ("inprop", "watched"),
            ("titles", title),
        ];
        let v = self.own(&q, crate::vandal::NO_WATCHLIST).await?;
        Ok(v["query"]["pages"][0]["watched"] == true)
    }

    /// Marks a page as seen up to and including `rev`; without a page the whole watchlist.
    pub async fn seen_page(&self, page: Option<(&str, i64)>) -> Res<()> {
        let mut q = vec![("action", "setnotificationtimestamp")];
        let rev;
        match page {
            Some((title, 0)) => q.push(("titles", title)),
            Some((title, r)) => {
                rev = r.to_string();
                q.extend([("titles", title), ("newerthanrevid", rev.as_str())]);
            }
            None => q.push(("entirewatchlist", "1")),
        }
        self.with_token(&q).await.map(|_| ())
    }

    /// The edits of a page that are still in the recent changes, newest first: number, user, and whether they wait for a patroller.
    pub async fn waiting_edits(&self, title: &str) -> Res<Vec<(i64, String, bool)>> {
        let v = self
            .read(&[
                ("action", "query"),
                ("list", "recentchanges"),
                ("rctitle", title),
                ("rctype", "edit|new"),
                ("rcprop", "ids|user|patrolled"),
                ("rclimit", "100"),
            ])
            .await?;
        Ok(v["query"]["recentchanges"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| {
                Some((
                    r["revid"].as_i64()?,
                    r["user"].as_str().unwrap_or("").into(),
                    r["unpatrolled"] == true,
                ))
            })
            .collect())
    }

    /// Marks one edit as patrolled. Everybody can see that in the log of the wiki, and it cannot be undone.
    pub async fn patrol(&self, rev: i64) -> Res<()> {
        let token = self.token("patrol").await?;
        let q = [
            ("action", "patrol"),
            ("revid", &rev.to_string()),
            ("assert", "user"),
            ("token", &token),
        ];
        let v = self.question(&q, true).await?;
        match v.get("error") {
            None => Ok(()),
            Some(e) if e["code"] == "assertuserfailed" => Err(Error::session_expired()),
            Some(e) => Err(super::save::not_saved(
                e["info"].as_str().unwrap_or("unknown error"),
            )),
        }
    }

    /// Your last notifications on this wiki, newest first.
    pub async fn notices(&self) -> Res<Vec<Notice>> {
        let q = [
            ("action", "query"),
            ("meta", "notifications"),
            ("notprop", "list"),
            ("notformat", "model"),
            ("notlimit", "50"),
        ];
        let v = self.own(&q, NO_NOTICES).await?;
        // Without the extension the wiki only gives a warning.
        if v["query"]["notifications"].is_null() {
            return Err("This wiki has no notifications.".into());
        }
        Ok(crate::follow::notices(&v))
    }

    pub async fn unread(&self) -> Res<usize> {
        let q = [
            ("action", "query"),
            ("meta", "notifications"),
            ("notprop", "count"),
        ];
        let v = self.own(&q, NO_NOTICES).await?;
        Ok(v["query"]["notifications"]["rawcount"]
            .as_u64()
            .unwrap_or(0) as usize)
    }

    /// Marks notifications as read; without numbers all of them.
    pub async fn read_notices(&self, ids: &[String]) -> Res<()> {
        let list = ids.join("|");
        let what = if ids.is_empty() {
            ("all", "1")
        } else {
            ("list", list.as_str())
        };
        self.with_token(&[("action", "echomarkread"), what])
            .await
            .map(|_| ())
    }
}

const NO_NOTICES: [&str; 2] = [
    "WikiManitas has no permission to read your notifications.",
    "Your bot password may not read your notifications. Give it that right on Special:BotPasswords.",
];
