//! The AI routes together: picks Claude Code, the API of Anthropic or that of OpenAI, and keeps count of the usage.
use crate::aitools::Toolbox;
use crate::db::Settings;
use crate::preferences::{secret, UILANGUAGE};
use crate::state::AppState;
use crate::Res;
use crate::{ai, claude_code, db, openai};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Mutex;
use tauri::State;

#[tauri::command]
pub(crate) async fn claude_status(
    state: State<'_, AppState>,
    path: String,
) -> Res<claude_code::Status> {
    claude_code::status(&claude_code::locate(&path)?, &state.workdir).await
}

/// English name of a content language, for a question to the AI.
pub(crate) fn language_name(code: &str) -> String {
    let name = match code {
        "nl" => "Dutch",
        "en" => "English",
        "de" => "German",
        "fr" => "French",
        "es" => "Spanish",
        "it" => "Italian",
        "pt" => "Portuguese",
        "pl" => "Polish",
        "sv" => "Swedish",
        "ru" => "Russian",
        "ja" => "Japanese",
        "zh" => "Chinese",
        "ar" => "Arabic",
        "id" => "Indonesian",
        "uk" => "Ukrainian",
        "cs" => "Czech",
        "da" => "Danish",
        "fi" => "Finnish",
        "nb" | "no" => "Norwegian Bokmål",
        "hu" => "Hungarian",
        "ro" => "Romanian",
        "tr" => "Turkish",
        "ko" => "Korean",
        "vi" => "Vietnamese",
        "fa" => "Persian",
        "he" => "Hebrew",
        "ca" => "Catalan",
        "el" => "Greek",
        "hi" => "Hindi",
        "bn" => "Bengali",
        "ur" => "Urdu",
        "af" => "Afrikaans",
        "fy" => "West Frisian",
        _ => return format!("the language with code {code}"),
    };
    name.into()
}

pub(crate) fn langrule(language: &str, other: Option<&db::WikiChoice>) -> String {
    let name = match language {
        "" => "Dutch".into(),
        "zh" => "Chinese (simplified)".into(),
        _ => language_name(language),
    };
    if let Some(a) = other {
        return format!("\n\nThis instruction is about {}, not about the Dutch Wikipedia. Follow the layout and customs of that wiki. The editor reads {name}: write answer, explanation, comment, doubts, why and fix in {name}. Write everything that can end up on the wiki, such as wikitext, new sentences, reason, summary and message, in {} (language code {}), the language of that wiki. This goes before anything above that asks for Dutch.", a.host, language_name(&a.language), a.language);
    }
    if name == "Dutch" {
        return String::new();
    }
    format!("\n\nThe editor reads {name}. Write these fields in {name}: answer, explanation, comment, doubts and why. All other fields can end up on Wikipedia and stay Dutch, such as wikitext, translation, new sentences, reason, message and description.")
}

/// The chosen AI route, optionally with the API as a follow-up when Claude Code reaches its limit.
pub struct Assistant {
    pub(crate) claude: Option<claude_code::ClaudeCode>,
    pub(crate) api: Option<ai::Ai>,
    pub(crate) openai: Option<openai::OpenAi>,
    pub(crate) quota: AtomicBool,
    pub(crate) model: String,
    pub(crate) max_tokens: u64,
    pub(crate) max_cost: f64,
    pub(crate) round: Mutex<ai::Usage>,
    pub(crate) other: Option<db::WikiChoice>,
    /// Usage that still has to go into the database.
    pub(crate) open: Mutex<Vec<(&'static str, ai::Usage)>>,
}

impl Assistant {
    pub(crate) fn tally(&self, route: &'static str, v: ai::Usage) {
        self.round
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .added(&v);
        self.open
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((route, v));
    }
    pub(crate) fn usage_line(&self) -> String {
        self.round.lock().unwrap_or_else(|e| e.into_inner()).text()
    }
    /// Writes the usage away and says whether the run must stop.
    pub(crate) fn book(&self, state: &AppState) -> Option<String> {
        let rows = std::mem::take(&mut *self.open.lock().unwrap_or_else(|e| e.into_inner()));
        for (route, v) in rows.iter().filter(|r| r.1.tokens() > 0) {
            let _ = state.db().0.execute(
                "INSERT INTO usage(route,model,input,output,find,cost) VALUES(?1,?2,?3,?4,?5,?6)",
                rusqlite::params![
                    route,
                    self.model,
                    v.input as i64,
                    v.output as i64,
                    v.find as i64,
                    v.cost
                ],
            );
        }
        let r = *self.round.lock().unwrap_or_else(|e| e.into_inner());
        if (self.max_tokens > 0 && r.tokens() >= self.max_tokens)
            || (self.max_cost > 0.0 && r.cost >= self.max_cost)
        {
            return Some(format!(
                "Your limit per round has been reached ({}).",
                r.text()
            ));
        }
        None
    }
    pub(crate) fn new(i: &Settings, workdir: &std::path::Path) -> Res<Self> {
        if i.ai_route == "none" {
            return Err("AI is turned off. You can turn it on in Settings.".into());
        }
        let via_openai = i.ai_route == "openai";
        let via_claude = i.ai_route == "claude_code" && !cfg!(mobile);
        let via_api = !via_openai && (!via_claude || i.fallback_api);
        if i.max_cost > 0.0 && (via_api || via_openai) && (i.price_in <= 0.0 || i.price_out <= 0.0)
        {
            return Err("Enter the price per million tokens in Settings; without a price the cost limit cannot work.".into());
        }
        let claude = via_claude
            .then(|| claude_code::locate(&i.claude_path))
            .transpose()?
            .map(|path| claude_code::ClaudeCode {
                path,
                workdir: workdir.into(),
                model: i.model.clone(),
                searches: i.searches,
            });
        let api = via_api.then(|| ai::Ai {
            base: std::env::var("ANTHROPIC_BASE_URL")
                .unwrap_or_else(|_| "https://api.anthropic.com".into()),
            key: secret("anthropic"),
            model: i.model.clone(),
            searches: i.searches,
            price_in: i.price_in,
            price_out: i.price_out,
        });
        let openai = via_openai.then(|| openai::OpenAi {
            // The screen tests have a service of their own.
            base: std::env::var("WIKIMANITAS_OPENAI")
                .ok()
                .filter(|_| cfg!(debug_assertions))
                .unwrap_or_else(|| "https://api.openai.com".into()),
            key: secret("openai"),
            model: i.model.clone(),
            searches: i.searches,
            price_in: i.price_in,
            price_out: i.price_out,
        });
        Ok(Self {
            openai,
            other: i.other.clone(),
            claude,
            api,
            quota: false.into(),
            model: i.model.clone(),
            max_tokens: i.max_tokens,
            max_cost: i.max_cost,
            round: Default::default(),
            open: Default::default(),
        })
    }
    pub(crate) async fn question(
        &self,
        system: &str,
        text: &str,
        schema: &serde_json::Value,
    ) -> Res<(serde_json::Value, &'static str)> {
        self.ask(system, text, schema, None).await
    }
    /// Like question, but the AI can also use these tools of the app.
    pub(crate) async fn question_with(
        &self,
        system: &str,
        text: &str,
        schema: &serde_json::Value,
        own: &Toolbox,
    ) -> Res<serde_json::Value> {
        Ok(self.ask(system, text, schema, Some(own)).await?.0)
    }
    pub(crate) async fn ask(
        &self,
        system: &str,
        text: &str,
        schema: &serde_json::Value,
        own: Option<&Toolbox>,
    ) -> Res<(serde_json::Value, &'static str)> {
        let system = &format!(
            "{system}{}",
            langrule(
                &UILANGUAGE.lock().unwrap_or_else(|e| e.into_inner()),
                self.other.as_ref()
            )
        );
        if let (Some(c), false) = (&self.claude, self.quota.load(SeqCst)) {
            match c.question(system, text, schema, own).await {
                Ok((o, t)) => {
                    self.tally("Claude Code", t);
                    return Ok((o, "Claude Code"));
                }
                Err(ai::Failure::Quota(_)) if self.api.is_some() => self.quota.store(true, SeqCst),
                Err(ai::Failure::Quota(m) | ai::Failure::Different(m)) => return Err(m),
            }
        }
        // Also counted when the user stops halfway.
        let route = if self.openai.is_some() {
            "OpenAI API"
        } else {
            "Anthropic API"
        };
        let mut t = Counting {
            assistant: self,
            route,
            used: ai::Usage::default(),
        };
        if let Some(service) = &self.openai {
            let answer = service.question(system, text, schema, &mut t.used, own);
            return Ok((answer.await?, route));
        }
        let o = self
            .api
            .as_ref()
            .ok_or("No AI route set up")?
            .question(system, text, schema, &mut t.used, own)
            .await;
        Ok((o?, route))
    }
}

/// What one question uses. It goes to the count when this disappears.
struct Counting<'a> {
    assistant: &'a Assistant,
    route: &'static str,
    used: ai::Usage,
}
impl Drop for Counting<'_> {
    fn drop(&mut self) {
        self.assistant.tally(self.route, self.used);
    }
}

#[cfg(test)]
mod language_tests {
    #[test]
    fn language_before_ai() {
        assert_eq!(super::language_name("pl"), "Polish");
        assert_eq!(super::language_name("xx"), "the language with code xx");
        assert_eq!(super::langrule("nl", None), "");
        assert_eq!(super::langrule("", None), "");
        assert!(super::langrule("uk", None).contains("in Ukrainian"));
        assert!(
            super::langrule("ur", None).contains("in Urdu")
                && super::langrule("ur", None).contains("stay Dutch")
        );
        let a = crate::db::WikiChoice {
            host: "fr.wikipedia.org".into(),
            language: "fr".into(),
            ..Default::default()
        };
        let r = super::langrule("nl", Some(&a));
        assert!(
            r.contains("fr.wikipedia.org")
                && r.contains("in Dutch")
                && r.contains("in French (language code fr)")
        );
    }
}
