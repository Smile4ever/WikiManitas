//! Logging in, and messages for the account.
use super::{Res, Wiki};
use crate::error::Error;

impl Wiki {
    /// Who the wiki thinks is asking.
    pub async fn whoami(&self) -> Res<String> {
        let v = self
            .query(&[("action", "query"), ("meta", "userinfo")])
            .await?;
        let u = &v["query"]["userinfo"];
        u["name"]
            .as_str()
            .filter(|_| u["anon"] != true)
            .map(String::from)
            .ok_or_else(Error::session_expired)
    }

    /// Does this wiki know the account as a bot? A bot password without that right still belongs to a bot.
    pub async fn is_bot(&self) -> Res<bool> {
        let v = self
            .query(&[
                ("action", "query"),
                ("meta", "userinfo"),
                ("uiprop", "groups|rights"),
            ])
            .await?;
        let has = |k: &str| {
            let all = v["query"]["userinfo"][k].as_array().into_iter().flatten();
            all.into_iter().any(|x| x == "bot")
        };
        Ok(has("groups") || has("rights"))
    }

    /// Is there a message on your talk page that you did not read yet?
    pub async fn has_message(&self) -> Res<bool> {
        let v = self
            .query(&[
                ("action", "query"),
                ("meta", "userinfo"),
                ("uiprop", "hasmsg"),
            ])
            .await?;
        Ok(v["query"]["userinfo"]["messages"] == true)
    }
    pub async fn message_read(&self) -> Res<()> {
        self.with_token(&[("action", "clearhasmsg")])
            .await
            .map(|_| ())
    }

    /// Logs in with a bot password (Special:BotPasswords).
    pub async fn login(&self, name: &str, password: &str) -> Res<String> {
        if name.trim().is_empty() || password.is_empty() {
            return Err(
                "First log in with your Wikipedia account in Settings, under Accounts.".into(),
            );
        }
        let t = self.token("login").await?;
        let v = self
            .question(
                &[
                    ("action", "login"),
                    ("lgname", name.trim()),
                    ("lgpassword", password),
                    ("lgtoken", &t),
                ],
                true,
            )
            .await?;
        if v["login"]["result"] == "Success" {
            return Ok(v["login"]["lgusername"].as_str().unwrap_or(name).into());
        }
        let reason = v["login"]["reason"]
            .as_str()
            .or(v["login"]["reason"]["text"].as_str())
            .or(v["error"]["info"].as_str())
            .unwrap_or("unknown reason");
        Err(format!("Login failed: {reason}").into())
    }
}
