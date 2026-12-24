//! The route through the API of OpenAI, with the models behind ChatGPT. Never publishes anything.
//! It does the same as `ai.rs`, in the words of OpenAI: see "Responses" in their documentation.
use crate::{ai, archive};
use serde_json::{json, Value};
use std::sync::Mutex;

pub struct OpenAi {
    /// Dollars per million tokens, as the user entered them; zero is unknown.
    pub price_in: f64,
    pub price_out: f64,
    pub base: String,
    pub key: String,
    pub model: String,
    pub searches: u32,
}

fn usage(answer: &Value) -> ai::Usage {
    let tokens = |k: &str| answer["usage"][k].as_u64().unwrap_or(0);
    let searches = items(answer, "web_search_call").filter(|i| i["action"]["type"] == "search");
    ai::Usage {
        input: tokens("input_tokens"),
        output: tokens("output_tokens"),
        find: searches.count() as u64,
        cost: 0.0,
    }
}
fn items<'a>(answer: &'a Value, kind: &'a str) -> impl Iterator<Item = &'a Value> {
    let all = answer["output"].as_array().into_iter().flatten();
    all.filter(move |i| i["type"] == kind)
}
/// The arguments of a function come as text with JSON in it.
fn arguments(call: &Value) -> Option<Value> {
    serde_json::from_str(call["arguments"].as_str()?).ok()
}

impl OpenAi {
    fn body(&self, system: &str, schema: &Value, input: &[Value], archived: bool) -> Value {
        let function = |name: &str, description: &str, parameters: Value| json!({ "type": "function", "name": name, "description": description, "parameters": parameters, "strict": false });
        let mut tools = vec![function(
            "deliver_answer",
            "Deliver the final answer.",
            schema.clone(),
        )];
        if archived {
            tools.push(function(
                archive::TOOL,
                archive::description(),
                archive::input_schema(),
            ));
        }
        // OpenAI does not keep the question. The reasoning then has to travel along, encrypted.
        let mut body = json!({ "model": self.model, "instructions": format!("{system}\n\n{}", ai::SLOT), "input": input,
            "max_output_tokens": 30000, "store": false, "include": ["reasoning.encrypted_content"] });
        if self.searches > 0 {
            tools.push(json!({ "type": "web_search" }));
            body["max_tool_calls"] = json!(self.searches);
        }
        body["tools"] = json!(tools);
        body
    }

    /// Asks one question and returns the answer in the shape of `schema`. See `Ai::question`.
    pub async fn question(
        &self,
        system: &str,
        text: &str,
        schema: &Value,
        tally: &mut ai::Usage,
        archived: Option<&Mutex<Vec<String>>>,
    ) -> Result<Value, String> {
        if self.key.is_empty() {
            return Err("First enter your OpenAI API key in Settings.".into());
        }
        let http = ai::client()?;
        let mut input = vec![json!({"role": "user", "content": text})];
        let mut calls = 0;
        for _ in 0..ai::rounds(archived.is_some()) {
            let body = self.body(system, schema, &input, archived.is_some());
            let answer = ai::send(|| {
                http.post(format!("{}/v1/responses", self.base.trim_end_matches('/')))
                    .bearer_auth(&self.key)
                    .json(&body)
            })
            .await?;
            let mut used = usage(&answer);
            used.price(self.price_in, self.price_out);
            tally.added(&used);
            match answer["status"].as_str() {
                Some("incomplete") => {
                    return Err(match answer["incomplete_details"]["reason"].as_str() {
                        Some("max_output_tokens") => "The AI's answer was too long".into(),
                        Some("content_filter") => "The AI refused this instruction".into(),
                        x => format!(
                            "The AI stopped without an answer ({})",
                            x.unwrap_or("unknown")
                        ),
                    })
                }
                Some("failed") => {
                    return Err(format!(
                        "AI service: {}",
                        answer["error"]["message"]
                            .as_str()
                            .unwrap_or("unknown error")
                    ))
                }
                _ => {}
            }
            // Everything of the answer goes back, also the reasoning, or OpenAI refuses the next question.
            input.extend(answer["output"].as_array().into_iter().flatten().cloned());
            let asked: Vec<&Value> = items(&answer, "function_call").collect();
            let links = archived.filter(|_| asked.iter().any(|c| c["name"] == archive::TOOL));
            if links.is_none() {
                if let Some(call) = asked.iter().find(|c| c["name"] == "deliver_answer") {
                    if let Some(found) = arguments(call).filter(Value::is_object) {
                        return Ok(found);
                    }
                }
            }
            for call in &asked {
                let output = match links {
                    Some(found) if call["name"] == archive::TOOL => {
                        let url = arguments(call).and_then(|a| Some(a["url"].as_str()?.to_owned()));
                        ai::archive_link(url.as_deref().unwrap_or(""), &mut calls, found)
                            .await
                            .unwrap_or_else(|e| format!("Error: {e}"))
                    }
                    Some(_) => ai::WAIT.into(),
                    None => "Error: this is not valid. Deliver your answer again.".into(),
                };
                input.push(json!({ "type": "function_call_output", "call_id": call["call_id"], "output": output }));
            }
            if asked.is_empty() {
                let refused = items(&answer, "message")
                    .flat_map(|m| m["content"].as_array().into_iter().flatten())
                    .any(|p| p["type"] == "refusal");
                if refused {
                    return Err("The AI refused this instruction".into());
                }
                input.push(json!({"role": "user", "content": "Deliver your answer now with deliver_answer."}));
            }
        }
        Err("The AI did not reach an answer".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn sends_everything_back_and_reads_the_answer() {
        let call = |id: &str, name: &str, arguments: Value| json!({ "type": "function_call", "call_id": id, "name": name, "arguments": arguments.to_string() });
        let reasoning =
            json!({ "type": "reasoning", "id": "r1", "summary": [], "encrypted_content": "x" });
        let search = json!({ "type": "web_search_call", "id": "w1", "action": { "type": "search", "queries": ["a"] } });
        let done = |output: Value| json!({ "status": "completed", "output": output, "usage": { "input_tokens": 1000, "output_tokens": 100 } });
        let (base, server) = ai::fake_service(vec![
            // An answer given together with the question for a link was written without that link.
            done(json!([
                reasoning,
                search,
                call("c1", archive::TOOL, json!({"url": "http://localhost/x"})),
                call("c2", "deliver_answer", json!({"comment": "early"}))
            ])),
            done(
                json!([{ "type": "message", "role": "assistant", "content": [{ "type": "output_text", "text": "Hm" }] }]),
            ),
            done(json!([call(
                "c3",
                "deliver_answer",
                json!({"comment": "done"})
            )])),
        ])
        .await;
        let ai = OpenAi {
            price_in: 1.0,
            price_out: 10.0,
            base,
            key: "k".into(),
            model: "m".into(),
            searches: 3,
        };
        let (found, mut tally) = (Mutex::new(vec![]), ai::Usage::default());
        let schema = json!({"type": "object"});
        let answer = ai
            .question("s", "t", &schema, &mut tally, Some(&found))
            .await;
        assert_eq!(answer.unwrap()["comment"], "done");
        assert_eq!((tally.input, tally.output, tally.find), (3000, 300, 1));
        assert!((tally.cost - 0.016).abs() < 1e-9, "{}", tally.cost);
        let bodies = server.await.unwrap();
        assert_eq!(
            (&bodies[0]["store"], &bodies[0]["max_tool_calls"]),
            (&json!(false), &json!(3))
        );
        let second = bodies[1]["input"].as_array().unwrap();
        assert_eq!((second.len(), &second[1]), (7, &reasoning));
        assert_eq!(
            (&second[5]["call_id"], &second[6]["call_id"]),
            (&json!("c1"), &json!("c2"))
        );
        assert_eq!(bodies[2]["input"].as_array().unwrap().len(), 9);
        assert!(found.lock().unwrap().is_empty());
    }
    #[tokio::test]
    async fn says_why_there_is_no_answer() {
        for (answer, expected) in [
            (
                json!({ "status": "incomplete", "incomplete_details": { "reason": "max_output_tokens" } }),
                "The AI's answer was too long",
            ),
            (
                json!({ "status": "completed", "output": [{ "type": "message", "content": [{ "type": "refusal", "refusal": "No" }] }] }),
                "The AI refused this instruction",
            ),
        ] {
            let (base, _server) = ai::fake_service(vec![answer]).await;
            let ai = OpenAi {
                price_in: 0.0,
                price_out: 0.0,
                base,
                key: "k".into(),
                model: "m".into(),
                searches: 0,
            };
            let answer = ai
                .question("s", "t", &json!({}), &mut Default::default(), None)
                .await;
            assert_eq!(answer.unwrap_err(), expected);
        }
    }
}
