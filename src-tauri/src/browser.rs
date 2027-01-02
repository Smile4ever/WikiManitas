//! Opening pages in the user's browser.
use crate::state::AppState;
use crate::Res;
use crate::{quarry, update};
use tauri::webview::{NewWindowFeatures, NewWindowResponse};
use tauri::{AppHandle, Emitter, State};

pub const QUARRY: &str = "https://quarry.wmcloud.org";

#[tauri::command]
pub(crate) fn open_address(
    app: AppHandle,
    state: State<AppState>,
    what: String,
    wiki: Option<String>,
    source: Option<String>,
) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let wiki = wiki.filter(|_| what == "dumps").unwrap_or_default();
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let mut u = url::Url::parse(&settings.api_url.replace("api.php", "index.php"))
        .map_err(|_| "Invalid API address")?;
    match what.as_str() {
        "botpasswords" => {
            u.query_pairs_mut()
                .append_pair("title", &bot_passwords(source.as_deref().unwrap_or("")));
        }
        "dumps" => {
            u = url::Url::parse(&format!("https://dumps.wikimedia.org/{}/", settings.site()))
                .map_err(|_| "Unknown address")?
        }
        "release" => {
            u = url::Url::parse(&format!("{}/latest", update::RELEASES))
                .map_err(|_| "Unknown address")?
        }
        "quarry" => {
            u = url::Url::parse(
                &quarry::Source::parse(source.as_deref().unwrap_or(""))
                    .map_or(format!("{QUARRY}/query/new"), |b| b.address()),
            )
            .map_err(|_| "Unknown address")?
        }
        _ => return Err("Unknown address".into()),
    }
    app.opener()
        .open_url(u.as_str(), None::<&str>)
        .map_err(|e| e.to_string().into())
}

/// The page to make or change the password of one app; with its name behind it, that is filled in already.
fn bot_passwords(app: &str) -> String {
    // The wiki refuses a longer name.
    let app = Some(app.trim()).filter(|a| !a.is_empty() && a.len() <= 32);
    format!("Special:BotPasswords/{}", app.unwrap_or("WikiManitas"))
}

/// The address of an edit. The wiki only needs the number, but with the title you can see which page it is about.
pub(crate) fn diff_address(base: &str, title: &str, diff: i64, old: Option<i64>) -> Res<url::Url> {
    let mut u = url::Url::parse(base).map_err(|_| "Invalid API address")?;
    {
        let mut q = u.query_pairs_mut();
        if !title.is_empty() {
            q.append_pair("title", &title.replace(' ', "_"));
        }
        q.append_pair("diff", &diff.to_string());
        if let Some(o) = old {
            q.append_pair("oldid", &o.to_string());
        }
    }
    Ok(u)
}

/// Opens a page (view), history or diff of Wikipedia in the browser.
#[tauri::command]
pub(crate) fn open_wiki(
    app: AppHandle,
    state: State<AppState>,
    wiki: Option<String>,
    title: String,
    diff: Option<i64>,
    old: Option<i64>,
    view: Option<bool>,
) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let base = state
        .db()
        .settings()?
        .for_wiki(wiki.as_deref().unwrap_or(""))?
        .api_url
        .replace("api.php", "index.php");
    let u = if let Some(d) = diff {
        diff_address(&base, &title, d, old)?
    } else {
        let mut u = url::Url::parse(&base).map_err(|_| "Invalid API address")?;
        u.query_pairs_mut().append_pair("title", &title);
        if view != Some(true) {
            u.query_pairs_mut().append_pair("action", "history");
        }
        u
    };
    app.opener()
        .open_url(u.as_str(), None::<&str>)
        .map_err(|e| e.to_string().into())
}

/// Opens the translated source revision or the Wikidata item in the browser.
#[tauri::command]
pub(crate) fn open_source(
    app: AppHandle,
    state: State<AppState>,
    wiki: Option<String>,
    language: String,
    rev: i64,
    wikidata: String,
) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let ok = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let u = if ok(&wikidata) {
        format!("https://www.wikidata.org/wiki/{wikidata}")
    } else if ok(&language) {
        let db = state.db();
        let host = db.settings()?.for_wiki(wiki.as_deref().unwrap_or(""))?;
        let project = crate::translate::target::project(&host.real_host());
        let project = project.map_or("wikipedia", |p| p.0);
        format!("https://{language}.{project}.org/w/index.php?oldid={rev}")
    } else {
        return Err("Invalid link".into());
    };
    app.opener()
        .open_url(u, None::<&str>)
        .map_err(|e| e.to_string().into())
}

/// Opens a link from an AI answer in the browser; only ordinary web addresses.
#[tauri::command]
pub(crate) fn open_web(app: AppHandle, url: String) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let u = url::Url::parse(&url).map_err(|_| "Invalid link")?;
    if !matches!(u.scheme(), "http" | "https") {
        return Err("Invalid link".into());
    }
    app.opener()
        .open_url(u.as_str(), None::<&str>)
        .map_err(|e| e.to_string().into())
}

/// The form on GitHub for a new report, filled in with what the makers need to know. Nothing about the user or the pages,
/// except what is in the message on the screen; the user reads it there before sending.
fn report(text: &str, wiki: &str, home: Option<&str>) -> Res<url::Url> {
    let mut text: String = text.trim().chars().take(1500).collect();
    // A path can have the name of the user in it.
    if let Some(home) = home.filter(|h| h.len() > 3) {
        text = text.replace(home, "~");
    }
    let title: String = text
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .take(100)
        .collect();
    // A block of code keeps wikitext as it is; the marks around it may not be in the message.
    let message = match text.replace("```", "` ` `") {
        t if t.is_empty() => String::new(),
        t => format!("### Message in the app\n\n```\n{t}\n```\n\n"),
    };
    let wiki = if wiki.is_empty() { "default" } else { wiki };
    let body = format!(
        "### What did you do?\n\n\n\n### What went wrong?\n\n\n\n{message}### Version\n\nWikiManitas {}, {} ({}), wiki: {wiki}\n\n<!-- This report is public. Leave out passwords and keys. -->\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
    let address = update::RELEASES.replace("/releases", "/issues/new");
    url::Url::parse_with_params(&address, [("title", title), ("body", body)])
        .map_err(|_| "Unknown address".into())
}

/// Opens that form in the browser. Works without the database, because that can be the problem.
#[tauri::command]
pub(crate) fn report_problem(app: AppHandle, text: String, wiki: String) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME"));
    let u = report(&text, &wiki, home.ok().as_deref())?;
    app.opener()
        .open_url(u.as_str(), None::<&str>)
        .map_err(|e| e.to_string().into())
}

/// For "Open link in new window" in the ordinary menu of a window of the app, which does nothing by itself. The interface opens the link,
/// because an address in a preview can be one within the wiki, and only the interface knows which wiki that is.
pub(crate) fn from_app(
    app: &AppHandle,
    label: String,
) -> impl Fn(url::Url, NewWindowFeatures) -> NewWindowResponse<tauri::Wry> + Send + 'static {
    let app = app.clone();
    move |u, _| {
        let _ = app.emit_to(label.as_str(), "new-window", u.as_str());
        NewWindowResponse::Deny
    }
}

/// The same for a window with a website: the link opens in the browser.
#[cfg(desktop)]
pub(crate) fn from_site(
    app: &AppHandle,
) -> impl Fn(url::Url, NewWindowFeatures) -> NewWindowResponse<tauri::Wry> + Send + 'static {
    let app = app.clone();
    move |u, _| {
        let _ = open_web(app.clone(), u.into());
        NewWindowResponse::Deny
    }
}

pub(crate) fn stays(u: &url::Url) -> bool {
    match (u.scheme(), u.host_str()) {
        ("tauri", Some("localhost")) | ("http" | "https", Some("tauri.localhost")) => true,
        // The frames of extensions, that have a sandbox. On Windows this only sees the window itself.
        ("wmext", _) => !cfg!(windows),
        // The previews, that have no scripts.
        ("about", _) => matches!(u.path(), "blank" | "srcdoc"),
        ("http", Some("localhost")) => cfg!(debug_assertions),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_address_of_an_edit_has_the_title() {
        let base = "https://nl.wikipedia.org/w/index.php";
        let u = |t: &str, old| super::diff_address(base, t, 12, old).unwrap().to_string();
        assert_eq!(
            u("Brussel & omgeving", None),
            format!("{base}?title=Brussel_%26_omgeving&diff=12")
        );
        assert_eq!(
            u("Gent", Some(9)),
            format!("{base}?title=Gent&diff=12&oldid=9")
        );
        assert_eq!(u("", None), format!("{base}?diff=12"));
    }
    #[test]
    fn the_page_for_a_bot_password_has_the_name_of_the_app() {
        assert_eq!(super::bot_passwords(""), "Special:BotPasswords/WikiManitas");
        assert_eq!(
            super::bot_passwords("my app"),
            "Special:BotPasswords/my app"
        );
        assert_eq!(
            super::bot_passwords(&"x".repeat(33)),
            "Special:BotPasswords/WikiManitas"
        );
    }
    #[test]
    fn a_report_has_the_message_and_no_path_of_the_user() {
        let u = super::report(
            "Failed: /home/jan/x.db\n```& more",
            "fi.wikipedia.org",
            Some("/home/jan"),
        )
        .unwrap();
        assert!(u
            .as_str()
            .starts_with("https://github.com/Smile4ever/WikiManitas/issues/new?title="));
        let q: std::collections::HashMap<_, _> = u.query_pairs().collect();
        assert_eq!(q["title"], "Failed: ~/x.db");
        assert!(
            q["body"].contains("```\nFailed: ~/x.db\n` ` `& more\n```"),
            "{}",
            q["body"]
        );
        assert!(q["body"].contains("wiki: fi.wikipedia.org") && !u.as_str().contains("jan"));
        let empty = super::report("", "", None).unwrap();
        assert!(!empty.as_str().contains("Message"));
    }
}
