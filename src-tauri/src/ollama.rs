//! The route through Ollama: a model that runs on the computer of the user, or on another one of theirs.
//! Nothing leaves that computer, except what the AI reads with the tools of the app. Never publishes anything.
//! It uses the API of Ollama itself, because only there the app can say how much the model must be able to remember.
//! Without that, Ollama leaves out the beginning of a long question, and does not tell.
use crate::{ai, aitools::Toolbox};
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;

pub const NAME: &str = "Ollama";
const HOME: &str = "http://127.0.0.1:11434";
/// The longest answer, in tokens, with what a model thinks before it.
const ANSWER: u64 = 8_192;
/// A model on an ordinary computer can take a while.
const PATIENCE: Duration = Duration::from_secs(900);

pub struct Ollama {
    pub base: String,
    pub model: String,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Status {
    pub version: String,
    /// The models that are on that computer.
    pub models: Vec<String>,
}

/// The address as the user entered it; empty is this computer.
pub fn address(entered: &str) -> Result<String, String> {
    let entered = entered.trim();
    if entered.is_empty() {
        return Ok(HOME.into());
    }
    let whole = if entered.contains("://") {
        entered.into()
    } else {
        format!("http://{entered}")
    };
    let u = url::Url::parse(&whole)
        .ok()
        .filter(|u| matches!(u.scheme(), "http" | "https") && u.has_host())
        .ok_or("The address of Ollama is not valid.")?;
    Ok(u.origin().ascii_serialization())
}

/// Sends a question, or fetches something when there is no body.
async fn ask(
    http: &reqwest::Client,
    base: &str,
    path: &str,
    body: Option<&Value>,
) -> Result<Value, String> {
    let url = format!("{base}/api/{path}");
    let request = match body {
        Some(b) => http.post(url).json(b),
        None => http.get(url),
    };
    let r = request.send().await.map_err(|e| {
        if e.is_timeout() && !e.is_connect() {
            format!("{NAME} took longer than fifteen minutes")
        } else {
            format!("{NAME} does not answer")
        }
    })?;
    let ok = r.status().is_success();
    let v = r
        .json::<Value>()
        .await
        .map_err(|_| format!("{NAME} gave no usable answer"))?;
    match v["error"].as_str() {
        Some(e) => Err(format!("{NAME}: {e}")),
        None if ok => Ok(v),
        None => Err(format!("{NAME} gave no usable answer")),
    }
}
fn client(patience: Duration) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(5))
        .timeout(patience)
        .build()
        .map_err(|e| e.to_string())
}

pub async fn status(entered: &str) -> Result<Status, String> {
    let (base, http) = (address(entered)?, client(Duration::from_secs(10))?);
    let version = ask(&http, &base, "version", None).await?;
    let all = ask(&http, &base, "tags", None).await?;
    let names = all["models"].as_array().into_iter().flatten();
    Ok(Status {
        version: version["version"].as_str().unwrap_or("").into(),
        models: names
            .filter_map(|m| m["name"].as_str().map(String::from))
            .collect(),
    })
}

/// About how many tokens this is, rather too many than too few.
fn tokens(t: &str) -> u64 {
    let plain = t.chars().filter(char::is_ascii).count();
    (plain / 3 + (t.chars().count() - plain)) as u64
}
/// How much the model must remember: in steps, because Ollama loads the model again for each other number.
fn memory(needed: u64, most: u64) -> Option<u64> {
    let step = (needed + ANSWER).next_power_of_two().max(16_384);
    if step <= most {
        Some(step)
    } else {
        // Not a round number, but everything fits.
        (needed + ANSWER <= most).then_some(most)
    }
}

/// The JSON in an answer. Small models put words or a fence around it.
fn found(content: &str, schema: &Value) -> Option<Value> {
    let (from, until) = (content.find('{')?, content.rfind('}')?);
    let v: Value = serde_json::from_str(content.get(from..=until)?).ok()?;
    let mut required = schema["required"].as_array().into_iter().flatten();
    let whole = required.all(|k| k.as_str().is_some_and(|k| !v[k].is_null()));
    (v.is_object() && whole).then_some(v)
}

impl Ollama {
    /// What the model can remember at most, whether it can use tools, and whether it can answer without thinking first.
    async fn abilities(&self, http: &reqwest::Client) -> Result<(u64, bool, bool), String> {
        let v = ask(
            http,
            &self.base,
            "show",
            Some(&json!({"model": self.model})),
        )
        .await?;
        let info = v["model_info"].as_object();
        let most = info
            .into_iter()
            .flatten()
            .find(|(k, _)| k.ends_with(".context_length"))
            .and_then(|(_, n)| n.as_u64())
            .unwrap_or(32_768);
        let has = |list: &Value, x: Value| list.as_array().is_some_and(|l| l.contains(&x));
        Ok((
            most,
            has(&v["capabilities"], json!("tools")),
            has(&v["thinking"]["values"], json!(false)),
        ))
    }

    /// Asks one question and returns the answer in the shape of `schema`. See `Ai::question`.
    pub async fn question(
        &self,
        system: &str,
        text: &str,
        schema: &Value,
        tally: &mut ai::Usage,
        own: Option<&Toolbox>,
    ) -> Result<Value, String> {
        if self.model.trim().is_empty() {
            return Err("First choose a model for Ollama in Settings.".into());
        }
        let http = client(PATIENCE)?;
        let (most, handy, quick) = self.abilities(&http).await?;
        let own = own.filter(|_| handy);
        let tools: Vec<Value> = own
            .map(Toolbox::definitions)
            .unwrap_or_default()
            .into_iter()
            .map(|(name, description, parameters)| json!({"type": "function", "function": {"name": name, "description": description, "parameters": parameters}}))
            .collect();
        let system = format!("{system}\n\n{}\n\nFinish with only a JSON object in the shape of this schema, without any text around it. Leave fields that do not apply empty.\n{schema}", ai::NO_SEARCH);
        let mut messages = vec![
            json!({"role": "system", "content": system}),
            json!({"role": "user", "content": text}),
        ];
        let mut room = 0;
        // Ollama can only force the shape of an answer when the model has no tools to choose from.
        let mut forced = tools.is_empty();
        for _ in 0..ai::rounds(own) {
            let needed = tokens(&json!([messages, tools]).to_string());
            room = memory(needed, most)
                .ok_or("This text is too long for this model.")?
                .max(room);
            let mut body = json!({"model": self.model, "messages": messages, "stream": false, "options": {"num_ctx": room, "num_predict": ANSWER}});
            if quick {
                // On an ordinary computer a small model can go on thinking for many minutes.
                body["think"] = false.into();
            }
            if forced {
                body["format"] = schema.clone();
            } else {
                body["tools"] = json!(tools);
            }
            let answer = ask(&http, &self.base, "chat", Some(&body)).await?;
            let count = |k: &str| answer[k].as_u64().unwrap_or(0);
            tally.added(&ai::Usage {
                input: count("prompt_eval_count"),
                output: count("eval_count"),
                ..Default::default()
            });
            let message = &answer["message"];
            let calls = message["tool_calls"].as_array().filter(|c| !c.is_empty());
            if let (Some(own), Some(calls), false) = (own, calls, forced) {
                messages.push(message.clone());
                for call in calls {
                    let name = call["function"]["name"].as_str().unwrap_or("");
                    let input = &call["function"]["arguments"];
                    let output = if own.has(name) {
                        own.call_within(name, input, tally).await
                    } else {
                        Err("There is no tool with this name.".into())
                    };
                    let output = output.unwrap_or_else(|e| format!("Error: {e}"));
                    messages.push(json!({"role": "tool", "tool_name": name, "content": output}));
                }
                continue;
            }
            let content = message["content"].as_str().unwrap_or("");
            if let Some(v) = found(content, schema) {
                return Ok(v);
            }
            if answer["done_reason"] == "length" {
                return Err("The AI's answer was too long".into());
            }
            if forced {
                break;
            }
            forced = true;
            if !content.trim().is_empty() {
                messages.push(json!({"role": "assistant", "content": content}));
            }
            messages.push(json!({"role": "user", "content": "Deliver your answer now, only as that JSON object."}));
        }
        Err("The AI did not reach an answer".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive;
    #[test]
    fn an_address() {
        for (entered, whole) in [
            (" ", HOME),
            ("localhost:11434", "http://localhost:11434"),
            ("http://192.168.1.5:11434/api/", "http://192.168.1.5:11434"),
            ("https://ai.example.org/v1", "https://ai.example.org"),
        ] {
            assert_eq!(address(entered).unwrap(), whole);
        }
        assert!(address("ftp://x").is_err() && address("http://").is_err());
    }
    #[test]
    fn enough_memory() {
        assert_eq!(memory(1_000, 131_072), Some(16_384));
        assert_eq!(memory(20_000, 131_072), Some(32_768));
        assert_eq!(memory(20_000, 30_000), Some(30_000));
        assert_eq!(memory(30_000, 30_000), None);
        assert_eq!((tokens("abcdef"), tokens("日本")), (2, 2));
    }
    #[test]
    fn finds_the_answer() {
        let schema = json!({"type": "object", "required": ["comment"]});
        let get = |t: &str| found(t, &schema);
        assert_eq!(
            get("Here:\n```json\n{\"comment\": \"a\"}\n```").unwrap()["comment"],
            "a"
        );
        assert!(get("{\"other\": 1}").is_none() && get("} no {").is_none() && get("é").is_none());
    }
    #[tokio::test]
    async fn uses_tools_and_then_answers() {
        let said = |content: &str| json!({"message": {"role": "assistant", "content": content}, "done_reason": "stop", "prompt_eval_count": 10, "eval_count": 5});
        let call = json!({"message": {"role": "assistant", "content": "", "tool_calls": [{"function": {"name": archive::TOOL, "arguments": {"url": "http://localhost/x"}}}]}, "prompt_eval_count": 10, "eval_count": 5});
        let (base, server) = ai::fake_service(vec![
            json!({"capabilities": ["completion", "tools"], "thinking": {"values": [false, true]}, "model_info": {"gemma4.context_length": 131_072}}),
            call,
            said("I am done."),
            said("{\"comment\": \"done\"}"),
        ])
        .await;
        let model = Ollama {
            base,
            model: "m".into(),
        };
        let schema = json!({"type": "object", "required": ["comment"]});
        let (own, mut tally) = (Toolbox::archives(), ai::Usage::default());
        let answer = model
            .question("s", "t", &schema, &mut tally, Some(&own))
            .await;
        assert_eq!(answer.unwrap()["comment"], "done");
        assert_eq!((tally.input, tally.output), (30, 15));
        let bodies = server.await.unwrap();
        assert_eq!(bodies[1]["tools"][0]["function"]["name"], archive::TOOL);
        assert_eq!(bodies[1]["options"]["num_ctx"], 16_384);
        assert_eq!(bodies[1]["think"], false);
        assert_eq!(bodies[2]["messages"][3]["tool_name"], archive::TOOL);
        // The shape is only forced once the tools are gone.
        assert!(bodies[2]["format"].is_null() && bodies[3]["tools"].is_null());
        assert_eq!(bodies[3]["format"], schema);
    }
    #[tokio::test]
    #[ignore = "needs Ollama: OLLAMA_TEST is its address, OLLAMA_MODEL a model there"]
    async fn real_ollama() {
        let base = std::env::var("OLLAMA_TEST").unwrap();
        let s = status(&base).await.unwrap();
        println!("{s:?}");
        let model = Ollama {
            base: address(&base).unwrap(),
            model: std::env::var("OLLAMA_MODEL").unwrap(),
        };
        let schema = json!({"type": "object", "properties": {"verdict": {"type": "string", "enum": ["outdated", "timeless"]}, "reason": {"type": "string"}}, "required": ["verdict", "reason"]});
        let own = Toolbox::archives();
        // Nobody can look at this address, so the tool answers with an error.
        let ask = "Is this sentence outdated? 'In 2009 the bridge will open.' First look for an archived copy of http://localhost/x with your tool.";
        for own in [None, Some(&own)] {
            let mut tally = ai::Usage::default();
            let system = "You help an editor of Wikipedia.";
            let answer = model.question(system, ask, &schema, &mut tally, own).await;
            println!("{answer:?} {tally:?}");
            assert!(answer.unwrap()["verdict"].is_string());
        }
        println!("{:?}", own.seen());
    }
    #[tokio::test]
    async fn says_what_is_wrong() {
        let (base, _server) = ai::fake_service(vec![json!({"error": "model 'm' not found"})]).await;
        let mut model = Ollama {
            base,
            model: "m".into(),
        };
        let schema = json!({"type": "object"});
        let mut tally = ai::Usage::default();
        let answer = model.question("s", "t", &schema, &mut tally, None).await;
        assert_eq!(answer.unwrap_err(), "Ollama: model 'm' not found");
        model.model.clear();
        let answer = model.question("s", "t", &schema, &mut tally, None).await;
        assert!(answer.unwrap_err().starts_with("First choose a model"));
    }
}
