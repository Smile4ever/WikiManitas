//! Connecting to OpenRouter through the browser, so that nobody has to make and copy a key, and testing that connection.
//! The questions themselves go through `openai.rs`.
use crate::oauth::Door;
use crate::preferences::{keychain_set, secret};
use crate::state::AppState;
use crate::{accounts, Res};
use serde::Serialize;
use serde_json::{json, Value};
use tauri::{AppHandle, State};
use url::Url;

const SITE: &str = "https://openrouter.ai";

/// Address of the API. A test can put a service of its own here.
pub fn base() -> String {
    std::env::var("WIKIMANITAS_OPENROUTER")
        .ok()
        .filter(|_| cfg!(debug_assertions))
        .unwrap_or_else(|| format!("{SITE}/api"))
}

/// What goes wrong most often, in words that say what to do. The second part is the page of OpenRouter where you do it.
fn problem(status: u16, said: &str) -> Option<(&'static str, &'static str)> {
    let said = said.to_lowercase();
    Some(match status {
        401 => ("OpenRouter no longer accepts your key. Connect to OpenRouter again in Settings.", ""),
        402 => ("You have no credit left at OpenRouter. Buy credit, or choose a free model in Settings.", "credits"),
        429 if said.contains("per-day") => ("You have used all free questions of today at OpenRouter. Continue tomorrow, or buy credit.", "credits"),
        404 if said.contains("data policy") || said.contains("privacy") => ("Your privacy settings at OpenRouter do not allow this model. Allow free models there, or choose another model.", "privacy"),
        404 => ("OpenRouter does not have this model any more. Choose another one in Settings.", ""),
        _ => return None,
    })
}
/// Every model runs at one or more companies, and a free one often at only one. If that one fails, so does the model.
const BUSY: &str = "The company that runs this model for OpenRouter is busy or has a problem. Try again later, or choose another model in Settings.";
pub fn explain(status: u16, said: &str) -> Option<String> {
    if let Some((error, _)) = problem(status, said) {
        return Some(error.into());
    }
    crate::ai::passes(status).then(|| format!("{BUSY} AI service: {said}"))
}

/// The page in the browser where you log in, or create an account, and give permission.
fn address(door: &Door) -> Res<Url> {
    let q = [
        ("callback_url", door.redirect.as_str()),
        ("code_challenge", &door.challenge()),
        ("code_challenge_method", "S256"),
        ("key_label", "WikiManitas"),
        ("state", &door.state),
    ];
    Url::parse_with_params(&format!("{SITE}/auth"), q).map_err(|e| e.to_string())
}

/// Trades the code of the browser for a key.
async fn trade(base: &str, code: &str, verifier: &str) -> Res<String> {
    let body = json!({ "code": code, "code_verifier": verifier, "code_challenge_method": "S256" });
    let http = crate::ai::client(60)?;
    let (status, v) = ask(http.post(format!("{base}/v1/auth/keys")).json(&body)).await?;
    match v["key"].as_str().filter(|k| !k.is_empty()) {
        Some(key) if status == 200 => Ok(key.into()),
        _ => Err(format!("Login failed: {}", message(status, &v))),
    }
}

async fn ask(request: reqwest::RequestBuilder) -> Res<(u16, Value)> {
    let r = request
        .send()
        .await
        .map_err(|e| format!("The AI service cannot be reached: {}", e.without_url()))?;
    Ok((r.status().as_u16(), r.json().await.unwrap_or_default()))
}
fn message(status: u16, v: &Value) -> String {
    crate::ai::said(v).unwrap_or_else(|| format!("HTTP {status}"))
}

#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Check {
    /// Whether you ever bought credit. Without it only the free models answer.
    credit: bool,
    /// Whether the model answered a question just now.
    answered: bool,
    error: String,
    /// The page in the settings of OpenRouter where you solve it: "credits" or "privacy".
    page: &'static str,
}
impl Check {
    fn failed(self, status: u16, v: &Value) -> Self {
        let said = message(status, v);
        let page = problem(status, &said).map_or("", |p| p.1);
        let error = explain(status, &said).unwrap_or_else(|| format!("AI service: {said}"));
        Self {
            error,
            page,
            ..self
        }
    }
}

/// Looks whether the key works, and with a model also whether that answers.
async fn check(base: &str, key: &str, model: &str) -> Res<Check> {
    let http = crate::ai::client(90)?;
    let (status, v) = ask(http.get(format!("{base}/v1/key")).bearer_auth(key)).await?;
    let found = Check {
        credit: v["data"]["is_free_tier"] == false,
        ..Check::default()
    };
    if status != 200 {
        return Ok(found.failed(status, &v));
    }
    if model.is_empty() {
        return Ok(found);
    }
    let body =
        json!({ "model": model, "input": "Say OK.", "max_output_tokens": 200, "store": false });
    let mut attempt = 0;
    let (status, v) = loop {
        let request = http.post(format!("{base}/v1/responses"));
        let (status, v) = ask(request.bearer_auth(key).json(&body)).await?;
        let status = crate::ai::status_of(status, &v);
        // Often it works a moment later. When the questions of the day are used up, it does not.
        attempt += 1;
        if attempt == 3
            || !crate::ai::passes(status)
            || problem(status, &message(status, &v)).is_some()
        {
            break (status, v);
        }
        let pause = if cfg!(test) { 1 } else { 3000 * attempt };
        tokio::time::sleep(std::time::Duration::from_millis(pause)).await;
    };
    if status != 200 || !v["error"].is_null() || v["status"] == "failed" {
        return Ok(found.failed(status, &v));
    }
    Ok(Check {
        answered: true,
        ..found
    })
}

/// Connects through the browser. `ready` and `failed` are what you read there afterwards, in the language of the app.
#[tauri::command]
pub(crate) async fn openrouter_connect(
    app: AppHandle,
    state: State<'_, AppState>,
    ready: String,
    failed: String,
) -> Res<()> {
    // For this name OpenRouter accepts every port.
    let door = Door::new("localhost").await?;
    let address = address(&door)?;
    let texts = crate::oauth::Texts {
        ready: &ready,
        failed: &failed,
        refused: &failed,
    };
    let code = accounts::through_browser(&app, &state, &address, door.wait(&texts)).await?;
    let key = trade(&base(), &code, &door.verifier).await?;
    keychain_set("openrouter", &key)?;
    if let Some(v) = crate::main_window(&app) {
        let _ = v.set_focus();
    }
    Ok(())
}

/// With an empty `model` this asks no question, so it does not count for the limit of the day.
#[tauri::command]
pub(crate) async fn openrouter_check(model: String) -> Res<Check> {
    check(&base(), &secret("openrouter"), model.trim()).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// Gives these answers in order, and returns the requests.
    async fn service(answers: Vec<(u16, Value)>) -> (String, tokio::task::JoinHandle<Vec<String>>) {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let served = tokio::spawn(async move {
            let mut asked = vec![];
            for (status, body) in answers {
                let (mut c, _) = l.accept().await.unwrap();
                let (mut all, mut b) = (String::new(), [0; 4096]);
                loop {
                    let n = c.read(&mut b).await.unwrap();
                    all += &String::from_utf8_lossy(&b[..n]);
                    if let Some((head, rest)) = all.split_once("\r\n\r\n") {
                        if head.starts_with("GET") || serde_json::from_str::<Value>(rest).is_ok() {
                            break;
                        }
                    }
                }
                asked.push(all);
                let body = body.to_string();
                let head = format!(
                    "HTTP/1.1 {status} X\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                c.write_all((head + &body).as_bytes()).await.unwrap();
            }
            asked
        });
        (base, served)
    }

    #[tokio::test]
    async fn the_browser_brings_a_key() {
        let door = Door::new("localhost").await.unwrap();
        let u = address(&door).unwrap();
        let q: std::collections::HashMap<_, _> = u.query_pairs().into_owned().collect();
        assert!(u.as_str().starts_with("https://openrouter.ai/auth?"));
        assert!(q["callback_url"].starts_with("http://localhost:"));
        assert!(!u.as_str().contains(&door.verifier));
        let to = format!("{}?code=C1&state={}", q["callback_url"], q["state"]);
        let browser =
            tokio::spawn(async move { reqwest::get(to).await.unwrap().text().await.unwrap() });
        let texts = crate::oauth::Texts {
            ready: "Done",
            failed: "Not",
            refused: "Not",
        };
        let code = door.wait(&texts).await.unwrap();
        assert!(browser.await.unwrap().contains("Done"));
        let (base, served) = service(vec![
            (200, json!({ "key": "sk-or-1" })),
            (
                400,
                json!({ "error": { "message": "Invalid code", "code": 400 } }),
            ),
        ])
        .await;
        assert_eq!(
            trade(&base, &code, &door.verifier).await.unwrap(),
            "sk-or-1"
        );
        let e = trade(&base, &code, &door.verifier).await.unwrap_err();
        assert_eq!(e, "Login failed: Invalid code");
        let asked = served.await.unwrap();
        assert!(asked[0].contains(&door.verifier) && asked[0].contains("C1"));
    }

    #[tokio::test]
    async fn says_what_to_do() {
        let key = |free: bool| (200, json!({ "data": { "is_free_tier": free } }));
        let error = |code: u16, said: &str| json!({ "error": { "code": code, "message": said } });
        let policy = "No endpoints found matching your data policy (Free model publication).";
        let limit = "Rate limit exceeded: free-models-per-day.";
        for (answers, credit, answered, page) in [
            (
                vec![
                    key(true),
                    (200, json!({ "status": "completed", "error": null })),
                ],
                false,
                true,
                "",
            ),
            (
                vec![key(false), (404, error(404, policy))],
                true,
                false,
                "privacy",
            ),
            (
                vec![key(true), (402, error(402, "Insufficient credits"))],
                false,
                false,
                "credits",
            ),
            // Also when it comes with status 200.
            (
                vec![key(true), (200, error(429, limit))],
                false,
                false,
                "credits",
            ),
            (vec![(401, error(401, "User not found."))], false, false, ""),
        ] {
            let (base, _served) = service(answers).await;
            let c = check(&base, "k", "m").await.unwrap();
            assert_eq!(
                (c.credit, c.answered, c.page),
                (credit, answered, page),
                "{c:?}"
            );
            assert_eq!(c.error.is_empty(), answered);
        }
        // A company that fails for a moment is asked again, also when that comes with status 200.
        let down = json!({ "error": { "code": 502, "message": "Provider returned error", "metadata": { "provider_name": "Decart", "raw": "Overloaded" } } });
        let well = (200, json!({ "status": "completed", "error": null }));
        let answers = vec![key(true), (200, down.clone()), (502, down.clone()), well];
        let (base, _served) = service(answers).await;
        assert!(check(&base, "k", "m").await.unwrap().answered);
        let answers = vec![
            key(true),
            (502, down.clone()),
            (502, down.clone()),
            (502, down),
        ];
        let (base, _served) = service(answers).await;
        let c = check(&base, "k", "m").await.unwrap();
        assert!(c.error.starts_with(BUSY), "{c:?}");
        assert!(c.error.ends_with("(Decart: Overloaded)"), "{c:?}");
        // What is wrong with the question itself is not asked again.
        let wrong = json!({ "error": { "code": 400, "message": "Provider returned error", "metadata": { "raw": "Bad tool" } } });
        let (base, _served) = service(vec![key(true), (400, wrong)]).await;
        let c = check(&base, "k", "m").await.unwrap();
        assert_eq!(c.error, "AI service: Provider returned error (Bad tool)");
        // Without a model there is no question.
        let (base, served) = service(vec![key(true)]).await;
        assert_eq!(check(&base, "k", "").await.unwrap(), Check::default());
        assert!(served.await.unwrap()[0].contains("authorization: Bearer k"));
        assert!(explain(404, "No endpoints found for x")
            .unwrap()
            .contains("any more"));
        assert_eq!(explain(400, "x"), None);
    }
}
