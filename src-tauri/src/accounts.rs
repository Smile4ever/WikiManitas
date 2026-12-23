//! The Wikipedia accounts: logging in, switching and logging out. Passwords are only in the keychain.
use crate::db::{Db, Settings};
use crate::wiki::Wiki;
use crate::{keychain_set, AppState, Res};
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
pub struct Account {
    /// What you log in with, such as Name@app.
    login: String,
    name: String,
    /// In use for edits by hand, and for bot edits.
    hand: bool,
    bot: bool,
}

fn entry(login: &str) -> String {
    format!("account:{}", login.trim())
}
fn stored(name: &str) -> Result<String, keyring::Error> {
    keyring::Entry::new("wikimanitas", name)?.get_password()
}
/// Screen tests have no keychain.
fn testing() -> bool {
    cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some()
}

/// Password of the account these settings apply to.
pub fn password(i: &Settings) -> String {
    let (old, env) = if i.main { ("wikipedia_main", "WIKIMANITAS_WIKI_MAIN") } else { ("wikipedia", "WIKIMANITAS_WIKI_PASS") };
    if let Ok(p) = std::env::var(env) {
        return p;
    }
    match stored(&entry(&i.user)) {
        Ok(p) => p,
        // Not taken over yet, for example because the keychain was locked at startup.
        Err(_) if i.accounts.is_empty() => stored(old).unwrap_or_default(),
        Err(_) => String::new(),
    }
}

/// Up to 0.12.0 there was one password for the bot and one for the main account. Tries again at the next start if the keychain does not cooperate.
pub fn take_over(db: &Db) {
    // A test must never move the real passwords on this computer.
    if testing() {
        return;
    }
    let Ok(mut i) = db.settings() else { return };
    if !i.accounts.is_empty() {
        return;
    }
    let old = [("wikipedia", i.user.trim().to_string()), ("wikipedia_main", i.mainuser.trim().to_string())];
    for (name, login) in old.iter().filter(|x| !x.1.is_empty()) {
        match stored(name) {
            Ok(p) if keychain_set(&entry(login), &p).is_ok() => {}
            Err(keyring::Error::NoEntry) => {}
            _ => return,
        }
        if !i.accounts.contains(login) {
            i.accounts.push(login.clone());
        }
    }
    if !i.accounts.is_empty() && db.save_settings(&i).is_ok() {
        for (name, _) in old.iter().filter(|x| !x.1.is_empty()) {
            let _ = keychain_set(name, "");
        }
    }
}

fn logins(i: &Settings) -> Vec<String> {
    let mut out = i.accounts.clone();
    for u in [i.user.trim(), i.mainuser.trim()] {
        if !u.is_empty() && !out.iter().any(|x| x == u) {
            out.push(u.into());
        }
    }
    out
}
fn name(login: &str) -> String {
    crate::account(&Settings { user: login.into(), ..Default::default() })
}
fn rows(i: &Settings) -> Vec<Account> {
    let hand = i.as_main_account().user;
    logins(i).into_iter().map(|l| Account { name: name(&l), hand: l == hand.trim(), bot: l == i.user.trim(), login: l }).collect()
}

/// A new account is for edits by hand, unless its name says it is a bot. The first one does everything.
fn add(i: &mut Settings, login: &str) {
    i.accounts = logins(i);
    let known = i.accounts.iter().any(|x| x == login);
    if !known {
        i.accounts.push(login.into());
    }
    let bot = name(login).to_lowercase().ends_with("bot");
    if i.user.trim().is_empty() || (!known && bot) {
        // Without this, edits by hand would silently move along to the bot.
        if i.mainuser.trim().is_empty() {
            i.mainuser = if i.user.trim().is_empty() { login.into() } else { i.user.clone() };
        }
        i.user = login.into();
    }
    if !known && !bot {
        i.mainuser = login.into();
    }
}
fn remove(i: &mut Settings, login: &str) {
    i.accounts = logins(i);
    i.accounts.retain(|x| x != login);
    for u in [&mut i.user, &mut i.mainuser] {
        if u.trim() == login {
            u.clear();
        }
    }
}

#[tauri::command]
pub fn accounts(s: State<AppState>) -> Res<Vec<Account>> {
    Ok(rows(&s.db().settings()?))
}

/// Logs in and only then stores the account.
#[tauri::command]
pub async fn account_login(s: State<'_, AppState>, login: String, password: String) -> Res<String> {
    let (login, password) = (login.trim(), password.trim());
    // Your normal password does not belong here.
    if !login.contains('@') && !password.contains('@') {
        return Err("Use a bot password: the username then looks like Name@app.".into());
    }
    let api = s.db().settings()?.api_url;
    let who = Wiki::new(&api, login)?.login(login, password).await?;
    if !testing() {
        keychain_set(&entry(login), password)?;
    }
    s.session.lock().await.clear();
    let db = s.db();
    let mut i = db.settings()?;
    add(&mut i, login);
    db.save_settings(&i)?;
    Ok(format!("Logged in as {who}."))
}

/// Can the app log in with this account right now?
#[tauri::command]
pub async fn account_check(s: State<'_, AppState>, login: String) -> Res<()> {
    let i = s.db().settings()?;
    let i = Settings { main: login == i.mainuser.trim(), user: login, ..i };
    s.logged_in(&i).await.map(|_| ())
}

/// Chooses the account for edits by hand, or for bot edits.
#[tauri::command]
pub fn account_use(s: State<AppState>, login: String, bot: bool) -> Res<()> {
    let db = s.db();
    let mut i = db.settings()?;
    if !logins(&i).contains(&login) {
        return Err("Unknown account".into());
    }
    if bot {
        if i.mainuser.trim().is_empty() {
            i.mainuser = i.user.clone();
        }
        i.user = login;
    } else {
        i.mainuser = login;
    }
    db.save_settings(&i)
}

/// Forgets an account and its password.
#[tauri::command]
pub async fn account_remove(s: State<'_, AppState>, login: String) -> Res<()> {
    if !testing() {
        keychain_set(&entry(&login), "")?;
    }
    s.session.lock().await.clear();
    let db = s.db();
    let mut i = db.settings()?;
    remove(&mut i, &login);
    db.save_settings(&i)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn roles(i: &Settings) -> (String, String) {
        let r = rows(i);
        let f = |g: fn(&Account) -> bool| r.iter().find(|a| g(a)).map(|a| a.name.clone()).unwrap_or_default();
        (f(|a| a.hand), f(|a| a.bot))
    }
    #[test]
    fn each_account_gets_its_role() {
        let mut i = Settings::default();
        add(&mut i, "Jan@app");
        assert_eq!(roles(&i), ("Jan".into(), "Jan".into()));
        add(&mut i, "JanBot@app");
        assert_eq!(roles(&i), ("Jan".into(), "JanBot".into()));
        add(&mut i, "Piet@app");
        assert_eq!(roles(&i), ("Piet".into(), "JanBot".into()));
        // Logging in again, for example with a new password, changes no roles.
        add(&mut i, "Jan@app");
        assert_eq!((roles(&i), i.accounts.len()), (("Piet".into(), "JanBot".into()), 3));
        remove(&mut i, "JanBot@app");
        assert_eq!(roles(&i), ("Piet".into(), "".into()));
        // Bot first: the main account then takes over the edits by hand.
        let mut i = Settings::default();
        add(&mut i, "JanBot@app");
        add(&mut i, "Jan@app");
        assert_eq!(roles(&i), ("Jan".into(), "JanBot".into()));
        // Settings of an older version: only a bot account, which also did the edits by hand.
        let mut i = Settings { user: "JanBot@x".into(), ..Default::default() };
        assert_eq!(roles(&i), ("JanBot".into(), "JanBot".into()));
        add(&mut i, "Jan@app");
        assert_eq!(roles(&i), ("Jan".into(), "JanBot".into()));
    }
    #[test]
    fn a_screen_only_changes_its_own_settings() {
        let i = Settings { user: "Jan@app".into(), testmode: false, ..Default::default() };
        let n = i.changed(serde_json::from_str(r#"{"language":"nl"}"#).unwrap()).unwrap();
        assert_eq!((n.language.as_str(), n.user.as_str(), n.testmode), ("nl", "Jan@app", false));
        assert!(i.changed(serde_json::from_str(r#"{"pause":null}"#).unwrap()).is_err());
    }
}
