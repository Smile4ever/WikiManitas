//! The route through the API of OpenAI, with the models behind ChatGPT. Never publishes anything.
//! It does the same as `ai.rs`, in the words of OpenAI: see "Responses" in their documentation.
//! OpenRouter speaks the same language, for the models of many makers.
use crate::Res;
use crate::{ai, aitools::Toolbox};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

pub struct OpenAi {
    /// Dollars per million tokens, as the user entered them; zero is unknown.
    pub price_in: f64,
    pub price_out: f64,
    pub base: String,
    pub key: String,
    pub model: String,
    pub searches: u32,
    pub service: Service,
    /// Which of `openrouter::in_turn` answers: after a busy model, the next one stays for the rest of the round.
    pub turn: AtomicUsize,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Service {
    OpenAi,
    OpenRouter,
}

/// Whether a model of OpenRouter costs nothing. Searching the web does cost something, also with such a model.
pub fn is_free(model: &str) -> bool {
    model.ends_with(":free") || model == "openrouter/free"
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
/// OpenRouter counts the searches itself, and says what the answer cost.
fn usage_of_router(answer: &Value) -> ai::Usage {
    let u = &answer["usage"];
    let searches = &u["server_tool_use_details"]["web_search_requests"];
    ai::Usage {
        find: searches.as_u64().unwrap_or(0),
        cost: u["cost"].as_f64().unwrap_or(0.0),
        ..usage(answer)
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
    fn body(
        &self,
        model: &str,
        system: &str,
        schema: &Value,
        input: &[Value],
        own: Option<&Toolbox>,
    ) -> Value {
        let function = |name: &str, description: &str, parameters: Value| json!({ "type": "function", "name": name, "description": description, "parameters": parameters, "strict": false });
        let mut tools = vec![function(
            "deliver_answer",
            "Deliver the final answer.",
            schema.clone(),
        )];
        for (name, description, schema) in own.map(Toolbox::definitions).unwrap_or_default() {
            tools.push(function(name, description, schema));
        }
        // OpenAI does not keep the question. The reasoning then has to travel along, encrypted.
        let alone = if self.searches == 0 {
            ai::NO_SEARCH
        } else {
            ""
        };
        let mut body = json!({ "model": model, "instructions": format!("{system}\n\n{alone}\n\n{}", ai::SLOT), "input": input,
            "max_output_tokens": 30000, "store": false, "include": ["reasoning.encrypted_content"] });
        if self.searches > 0 {
            tools.push(match self.service {
                Service::OpenAi => json!({ "type": "web_search" }),
                Service::OpenRouter => json!({ "type": "openrouter:web_search", "parameters": { "max_uses": self.searches } }),
            });
            body["max_tool_calls"] = json!(self.searches);
        }
        if self.service == Service::OpenRouter {
            // Many models there think as long as they can unless you say something else.
            body["reasoning"] = json!({ "effort": "high" });
        }
        body["tools"] = json!(tools);
        body
    }

    /// The model that gave the last answer.
    pub fn answered(&self) -> String {
        if self.service == Service::OpenAi {
            return self.model.clone();
        }
        let mut models = crate::openrouter::in_turn(&self.model);
        let at = self.turn.load(SeqCst).min(models.len() - 1);
        models.swap_remove(at)
    }
    /// Asks OpenRouter. When a free model is too busy, the next one gets the question.
    async fn ask_router(
        &self,
        http: &reqwest::Client,
        body: &mut Value,
        input: &mut Vec<Value>,
    ) -> Res<Value> {
        let models = crate::openrouter::in_turn(&self.model);
        let mut first = None;
        loop {
            let at = self.turn.load(SeqCst).min(models.len() - 1);
            let last = at + 1 == models.len();
            body["model"] = json!(models[at]);
            let request = || self.request(http, body);
            let tries = if last { 4 } else { 1 };
            let explain = crate::openrouter::explain;
            let e = match ai::send_explained(request, explain, tries).await {
                Ok(answer) => return Ok(answer),
                Err(e) => e,
            };
            // Something else can be wrong with a model that you did not choose, so then the next one gets a chance too.
            let go_on = e.busy || first.is_some();
            let said = first.get_or_insert(e.message);
            if last || !go_on {
                // The next question starts with the chosen model again.
                self.turn.store(0, SeqCst);
                return Err(said.clone().into());
            }
            self.turn.store(at + 1, SeqCst);
            // One model cannot read the reasoning of another.
            input.retain(|i| i["type"] != "reasoning");
            body["input"] = json!(input);
        }
    }
    fn request(&self, http: &reqwest::Client, body: &Value) -> reqwest::RequestBuilder {
        http.post(format!("{}/v1/responses", self.base.trim_end_matches('/')))
            .bearer_auth(&self.key)
            .json(body)
    }

    /// Asks one question and returns the answer in the shape of `schema`. See `Ai::question`.
    pub async fn question(
        &self,
        system: &str,
        text: &str,
        schema: &Value,
        tally: &mut ai::Usage,
        own: Option<&Toolbox>,
    ) -> Res<Value> {
        if self.key.is_empty() {
            return Err(match self.service {
                Service::OpenAi => "First enter your OpenAI API key in Settings.",
                Service::OpenRouter => "First connect to OpenRouter in Settings.",
            }
            .into());
        }
        // The free models can be slow.
        let http = ai::client(match self.service {
            Service::OpenAi => 240,
            Service::OpenRouter => 600,
        })?;
        let mut input = vec![json!({"role": "user", "content": text})];
        for _ in 0..ai::rounds(own) {
            let mut body = self.body(&self.model, system, schema, &input, own);
            let answer = match self.service {
                Service::OpenAi => ai::send(|| self.request(&http, &body)).await?,
                Service::OpenRouter => self.ask_router(&http, &mut body, &mut input).await?,
            };
            let used = match self.service {
                Service::OpenAi => {
                    let mut used = usage(&answer);
                    used.price(self.price_in, self.price_out);
                    used
                }
                Service::OpenRouter => usage_of_router(&answer),
            };
            tally.added(&used);
            match answer["status"].as_str() {
                Some("incomplete") => {
                    return Err(match answer["incomplete_details"]["reason"].as_str() {
                        Some("max_output_tokens") => "The AI's answer was too long".into(),
                        Some("content_filter") => "The AI refused this instruction".into(),
                        x => format!(
                            "The AI stopped without an answer ({})",
                            x.unwrap_or("unknown")
                        )
                        .into(),
                    })
                }
                Some("failed") => {
                    return Err(format!(
                        "AI service: {}",
                        ai::said(&answer).unwrap_or_else(|| "unknown error".into())
                    )
                    .into())
                }
                _ => {}
            }
            // Everything of the answer goes back, also the reasoning, or OpenAI refuses the next question.
            input.extend(answer["output"].as_array().into_iter().flatten().cloned());
            let asked: Vec<&Value> = items(&answer, "function_call").collect();
            let is_own = |own: &Toolbox, c: &Value| c["name"].as_str().is_some_and(|n| own.has(n));
            let busy = own.filter(|o| asked.iter().any(|c| is_own(o, c)));
            if busy.is_none() {
                if let Some(call) = asked.iter().find(|c| c["name"] == "deliver_answer") {
                    if let Some(found) = arguments(call).filter(Value::is_object) {
                        return Ok(found);
                    }
                }
            }
            for call in &asked {
                let output = match busy {
                    Some(own) if is_own(own, call) => {
                        let name = call["name"].as_str().unwrap_or("");
                        own.call_within(name, &arguments(call).unwrap_or_default(), tally)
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
    use crate::archive;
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
            service: Service::OpenAi,
            turn: 0.into(),
        };
        let (found, mut tally) = (Toolbox::archives(), ai::Usage::default());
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
        assert!(found.given().is_empty());
    }
    #[tokio::test]
    async fn openrouter_says_what_it_cost() {
        let answer = json!({ "status": "completed", "output": [{ "type": "function_call", "call_id": "c", "name": "deliver_answer", "arguments": "{\"comment\":\"done\"}" }],
            "usage": { "input_tokens": 1000, "output_tokens": 100, "cost": 0.5, "server_tool_use_details": { "web_search_requests": 2 } } });
        for searches in [0, 3] {
            let (base, server) = ai::fake_service(vec![answer.clone()]).await;
            let ai = OpenAi {
                price_in: 9.0,
                price_out: 9.0,
                base,
                key: "k".into(),
                model: "z-ai/glm-5.3:free".into(),
                searches,
                service: Service::OpenRouter,
                turn: 0.into(),
            };
            let mut tally = ai::Usage::default();
            let found = ai.question("s", "t", &json!({}), &mut tally, None).await;
            assert_eq!(found.unwrap()["comment"], "done");
            assert_eq!((tally.input, tally.find, tally.cost), (1000, 2, 0.5));
            let body = &server.await.unwrap()[0];
            let last = body["tools"].as_array().unwrap().last().unwrap();
            assert_eq!(last["type"] == "openrouter:web_search", searches > 0);
            let said = body["instructions"].as_str().unwrap();
            assert_eq!(said.contains(ai::NO_SEARCH), searches == 0);
        }
        assert!(is_free("z-ai/glm-5.3:free") && !is_free("z-ai/glm-5.3"));
    }
    #[tokio::test]
    async fn a_busy_free_model_makes_way_for_the_next() {
        let done = |output: Value| json!({ "status": "completed", "output": output });
        let answer = json!({ "type": "function_call", "call_id": "c", "name": "deliver_answer", "arguments": "{\"comment\":\"done\"}" });
        let busy = json!({ "error": { "code": 429, "message": "Provider returned error", "metadata": { "provider_name": "Decart", "raw": "z-ai/glm-5.3:free is temporarily rate-limited upstream." } } });
        let reasoning = json!({ "type": "reasoning", "id": "r1", "encrypted_content": "x" });
        let (base, server) = ai::fake_service(vec![
            done(json!([reasoning, { "type": "message", "content": [] }])),
            busy,
            done(json!([answer])),
            done(json!([answer])),
        ])
        .await;
        let ai = OpenAi {
            price_in: 0.0,
            price_out: 0.0,
            base,
            key: "k".into(),
            model: "z-ai/glm-5.3:free".into(),
            searches: 0,
            service: Service::OpenRouter,
            turn: 0.into(),
        };
        for _ in 0..2 {
            let found = ai
                .question("s", "t", &json!({}), &mut Default::default(), None)
                .await;
            assert_eq!(found.unwrap()["comment"], "done");
        }
        let bodies = server.await.unwrap();
        let models: Vec<&str> = bodies.iter().filter_map(|b| b["model"].as_str()).collect();
        let (glm, flint) = ("z-ai/glm-5.3:free", "~recursive/flint-latest:free");
        assert_eq!(models, [glm, glm, flint, flint]);
        assert_eq!(ai.answered(), flint);
        let thought = |b: &Value| b["input"].as_array().unwrap().contains(&reasoning);
        assert!(thought(&bodies[1]) && !thought(&bodies[2]));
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
                service: Service::OpenAi,
                turn: 0.into(),
            };
            let answer = ai
                .question("s", "t", &json!({}), &mut Default::default(), None)
                .await;
            assert_eq!(answer.unwrap_err(), expected);
        }
    }
}
