//! The Wikipedia accounts: logging in, switching and logging out. Passwords are only in the keychain.
use crate::db::{Db, Settings};
use crate::error::Kind;
use crate::wiki::Wiki;
use crate::{keychain, oauth, preferences::keychain_set, state::AppState, Res};
use serde::Serialize;
use tauri::{AppHandle, State};

#[derive(Serialize)]
pub struct Account {
    /// What you log in with, such as Name@app.
    login: String,
    name: String,
    /// Logged in through the browser, without a bot password.
    browser: bool,
    /// In use for edits by hand, and for bot edits.
    hand: bool,
    bot: bool,
    /// Its name says it is a bot.
    robot: bool,
}

fn entry(login: &str) -> String {
    format!("account:{}", login.trim())
}
fn stored(name: &str) -> Result<String, keychain::Error> {
    keychain::entry(name)?.get_password()
}
/// Screen tests have no keychain.
fn testing() -> bool {
    cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some()
}

/// The permissions during a screen test.
static TRIAL: std::sync::Mutex<Vec<(String, oauth::Permission)>> = std::sync::Mutex::new(vec![]);

/// What the browser gave this account. As bytes: Windows takes 2560 of them, and only half as many letters.
pub fn permission(login: &str) -> Res<oauth::Permission> {
    if testing() {
        return TRIAL
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .rev()
            .find(|x| x.0 == login)
            .map(|x| x.1.clone())
            .ok_or_else(oauth::expired);
    }
    match keychain::entry(&entry(login)).and_then(|e| e.get_secret()) {
        Ok(b) => serde_json::from_slice(&b).map_err(|_| oauth::expired()),
        Err(keychain::Error::NoEntry) => Err(oauth::expired()),
        Err(e) => Err(format!("Keychain: {e}").into()),
    }
}
fn permission_set(login: &str, p: &oauth::Permission) -> Res<()> {
    if testing() {
        TRIAL
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((login.into(), p.clone()));
        return Ok(());
    }
    let b = serde_json::to_vec(p).map_err(|e| e.to_string())?;
    keychain::entry(&entry(login))
        .and_then(|e| e.set_secret(&b))
        .map_err(|e| format!("Keychain: {e}").into())
}
/// A new access token for this account.
pub async fn renew(login: &str) -> Res<oauth::Token> {
    let old = permission(login)?;
    let (p, t) = match oauth::renew(&old).await {
        // A second window of the app may have renewed it just now; then its new permission is in the keychain.
        Err(e) if e.is(Kind::PermissionExpired) => match permission(login)? {
            p if p != old => oauth::renew(&p).await?,
            _ => return Err(e),
        },
        r => r?,
    };
    permission_set(login, &p)?;
    Ok(t)
}

/// Password of the account these settings apply to.
pub fn password(settings: &Settings) -> String {
    let (old, env) = if settings.main {
        ("wikipedia_main", "WIKIMANITAS_WIKI_MAIN")
    } else {
        ("wikipedia", "WIKIMANITAS_WIKI_PASS")
    };
    if let Ok(p) = std::env::var(env) {
        return p;
    }
    match stored(&entry(&settings.user)) {
        Ok(p) => p,
        // Not taken over yet, for example because the keychain was locked at startup.
        Err(_) if settings.accounts.is_empty() => stored(old).unwrap_or_default(),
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
    let old = [
        ("wikipedia", i.user.trim().to_string()),
        ("wikipedia_main", i.mainuser.trim().to_string()),
    ];
    for (name, login) in old.iter().filter(|x| !x.1.is_empty()) {
        match stored(name) {
            Ok(p) if keychain_set(&entry(login), &p).is_ok() => {}
            Err(keychain::Error::NoEntry) => {}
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

fn logins(settings: &Settings) -> Vec<String> {
    let mut out = settings.accounts.clone();
    for u in [settings.user.trim(), settings.mainuser.trim()] {
        if !u.is_empty() && !out.iter().any(|x| x == u) {
            out.push(u.into());
        }
    }
    out
}
fn name(login: &str) -> String {
    crate::preferences::account(&Settings {
        user: login.into(),
        ..Default::default()
    })
}
/// The names of all accounts of the user, each one once.
pub(crate) fn names(settings: &Settings) -> std::collections::BTreeSet<String> {
    let names = logins(settings).into_iter().map(|l| name(&l));
    names.filter(|n| !n.is_empty()).collect()
}
/// Does the name say that it is a bot?
fn robot(login: &str) -> bool {
    name(login).to_lowercase().ends_with("bot")
}
fn rows(settings: &Settings) -> Vec<Account> {
    let hand = settings.as_main_account().user;
    logins(settings)
        .into_iter()
        .map(|l| Account {
            name: name(&l),
            browser: oauth::is(&l),
            hand: l == hand.trim(),
            bot: l == settings.user.trim(),
            robot: robot(&l),
            login: l,
        })
        .collect()
}

/// A new account is for edits by hand, unless its name says it is a bot. The first one does everything.
fn add(settings: &mut Settings, login: &str) {
    settings.accounts = logins(settings);
    let known = settings.accounts.iter().any(|x| x == login);
    if !known {
        settings.accounts.push(login.into());
    }
    let bot = robot(login);
    if settings.user.trim().is_empty() || (!known && bot) {
        // Without this, edits by hand would silently move along to the bot.
        if settings.mainuser.trim().is_empty() {
            settings.mainuser = if settings.user.trim().is_empty() {
                login.into()
            } else {
                settings.user.clone()
            };
        }
        settings.user = login.into();
    }
    if !known && !bot {
        settings.mainuser = login.into();
    }
}
/// The same person who switches from a bot password to the browser, or back, keeps their roles.
fn take_roles(settings: &mut Settings, login: &str) {
    let same = |u: &str| !u.trim().is_empty() && u.trim() != login && name(u) == name(login);
    for u in [&mut settings.user, &mut settings.mainuser] {
        if same(u) {
            *u = login.into();
        }
    }
}
fn remove(settings: &mut Settings, login: &str) {
    settings.accounts = logins(settings);
    settings.accounts.retain(|x| x != login);
    for u in [&mut settings.user, &mut settings.mainuser] {
        if u.trim() == login {
            u.clear();
        }
    }
}

#[tauri::command]
pub fn accounts(state: State<AppState>) -> Res<Vec<Account>> {
    Ok(rows(&state.db().settings()?))
}

/// Logs in and only then stores the account.
#[tauri::command]
pub async fn account_login(
    state: State<'_, AppState>,
    login: String,
    password: String,
) -> Res<String> {
    let (login, password) = (login.trim(), password.trim());
    // Your normal password does not belong here.
    if !login.contains('@') && !password.contains('@') {
        return Err("Use a bot password: the username then looks like Name@app.".into());
    }
    let api = state.db().settings()?.api_url;
    let who = Wiki::new(&api, login)?.login(login, password).await?;
    if !testing() {
        keychain_set(&entry(login), password)?;
    }
    state.session.lock().await.clear();
    let db = state.db();
    let mut settings = db.settings()?;
    take_roles(&mut settings, login);
    add(&mut settings, login);
    db.save_settings(&settings)?;
    Ok(format!("Logged in as {who}."))
}

/// Is logging in through the browser possible?
#[tauri::command]
pub fn account_browser(state: State<AppState>) -> Res<bool> {
    Ok(!oauth::client(&state.db().settings()?).is_empty())
}

/// Opens a page to log in and waits for the answer, until `account_oauth_stop`.
pub(crate) async fn through_browser<T>(
    app: &AppHandle,
    state: &AppState,
    address: &url::Url,
    answer: impl std::future::Future<Output = Res<T>>,
) -> Res<T> {
    let (send, stopped) = tokio::sync::oneshot::channel();
    // Dropping the previous one stops an attempt that was still waiting.
    *state.login.lock().unwrap_or_else(|e| e.into_inner()) = Some(send);
    if testing() {
        println!("OAUTH {address}");
    } else {
        use tauri_plugin_opener::OpenerExt;
        app.opener()
            .open_url(address.as_str(), None::<&str>)
            .map_err(|e| e.to_string())?;
    }
    tokio::select! {
        r = answer => r,
        _ = stopped => Err(STOPPED.into()),
    }
}

/// Logs in through the browser. `ready`, `failed`, `refused`, `logout` and `back` are what you read there afterwards, in the language of the app.
#[tauri::command]
pub async fn account_oauth(
    app: AppHandle,
    state: State<'_, AppState>,
    ready: String,
    failed: String,
    refused: String,
    logout: String,
    back: String,
) -> Res<String> {
    let settings = state.db().settings()?;
    let a =
        oauth::Attempt::new(&oauth::base(&settings.api_url)?, &oauth::client(&settings)).await?;
    let address = a.address()?;
    let texts = oauth::Texts {
        ready: &ready,
        failed: &failed,
        refused: &refused,
        logout: Some((&logout, oauth::logout(&oauth::base(&settings.api_url)?))),
        back: &back,
    };
    let (p, t) = through_browser(&app, &state, &address, a.wait(&texts)).await?;
    // Which account it is becomes clear only now: it is the one that was logged in in the browser.
    let who = Wiki::allowed(&settings.api_url, "", t.access.clone())?
        .whoami()
        .await?;
    let login = oauth::login_for(&who);
    permission_set(&login, &p)?;
    {
        let mut x = state.session.lock().await;
        x.clear();
        x.tokens.insert(login.clone(), t);
    }
    {
        let db = state.db();
        let mut settings = db.settings()?;
        take_roles(&mut settings, &login);
        add(&mut settings, &login);
        db.save_settings(&settings)?;
    }
    if let Some(v) = crate::main_window(&app) {
        let _ = v.set_focus();
    }
    Ok(format!("Logged in as {who}."))
}
const STOPPED: &str = "Logging in was stopped.";
#[tauri::command]
pub fn account_oauth_stop(state: State<AppState>) {
    state.login.lock().unwrap_or_else(|e| e.into_inner()).take();
}

/// The settings, but for work with this account.
pub(crate) fn as_account(settings: Settings, login: String) -> Settings {
    Settings {
        main: login == settings.mainuser.trim(),
        user: login,
        ..settings
    }
}
/// Can the app log in with this account right now?
#[tauri::command]
pub async fn account_check(state: State<'_, AppState>, login: String) -> Res<()> {
    let settings = as_account(state.db().settings()?, login);
    state.logged_in(&settings).await.map(|_| ())
}

/// Chooses the account for edits by hand, or for bot edits.
#[tauri::command]
pub fn account_use(state: State<AppState>, login: String, bot: bool) -> Res<()> {
    let db = state.db();
    let mut settings = db.settings()?;
    if !logins(&settings).contains(&login) {
        return Err("Unknown account".into());
    }
    if bot {
        if settings.mainuser.trim().is_empty() {
            settings.mainuser = settings.user.clone();
        }
        settings.user = login;
    } else {
        settings.mainuser = login;
    }
    db.save_settings(&settings)
}

/// Forgets an account and its password.
#[tauri::command]
pub async fn account_remove(state: State<'_, AppState>, login: String) -> Res<()> {
    if !testing() {
        keychain_set(&entry(&login), "")?;
    }
    state.session.lock().await.clear();
    let db = state.db();
    let mut settings = db.settings()?;
    remove(&mut settings, &login);
    db.save_settings(&settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn roles(i: &Settings) -> (String, String) {
        let r = rows(i);
        let f = |g: fn(&Account) -> bool| {
            r.iter()
                .find(|a| g(a))
                .map(|a| a.name.clone())
                .unwrap_or_default()
        };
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
        assert_eq!(
            (roles(&i), i.accounts.len()),
            (("Piet".into(), "JanBot".into()), 3)
        );
        remove(&mut i, "JanBot@app");
        assert_eq!(roles(&i), ("Piet".into(), "".into()));
        // Bot first: the main account then takes over the edits by hand.
        let mut i = Settings::default();
        add(&mut i, "JanBot@app");
        assert!(rows(&i)[0].robot);
        add(&mut i, "Jan@app");
        assert!(!rows(&i)[1].robot);
        assert_eq!(roles(&i), ("Jan".into(), "JanBot".into()));
        // Settings of an older version: only a bot account, which also did the edits by hand.
        let mut i = Settings {
            user: "JanBot@x".into(),
            ..Default::default()
        };
        assert_eq!(roles(&i), ("JanBot".into(), "JanBot".into()));
        add(&mut i, "Jan@app");
        assert_eq!(roles(&i), ("Jan".into(), "JanBot".into()));
    }
    #[test]
    fn the_browser_takes_over_from_the_bot_password() {
        let mut i = Settings {
            user: "JanBot@app".into(),
            mainuser: "Jan@app".into(),
            accounts: vec!["JanBot@app".into(), "Jan@app".into()],
            ..Default::default()
        };
        let l = oauth::login_for("Jan");
        take_roles(&mut i, &l);
        add(&mut i, &l);
        assert_eq!(
            (i.user.as_str(), i.mainuser.as_str(), i.accounts.len()),
            ("JanBot@app", l.as_str(), 3)
        );
        assert_eq!(roles(&i), ("Jan".into(), "JanBot".into()));
        // One account for everything stays that.
        let mut i = Settings {
            user: "Jan@app".into(),
            ..Default::default()
        };
        take_roles(&mut i, &l);
        add(&mut i, &l);
        assert_eq!(i.as_main_account().user, l);
        assert_eq!(i.user, l);
    }
    #[test]
    fn a_screen_only_changes_its_own_settings() {
        let i = Settings {
            user: "Jan@app".into(),
            testmode: false,
            ..Default::default()
        };
        let n = i
            .changed(serde_json::from_str(r#"{"language":"nl"}"#).unwrap())
            .unwrap();
        assert_eq!(
            (n.language.as_str(), n.user.as_str(), n.testmode),
            ("nl", "Jan@app", false)
        );
        assert!(i
            .changed(serde_json::from_str(r#"{"pause":null}"#).unwrap())
            .is_err());
    }
}
