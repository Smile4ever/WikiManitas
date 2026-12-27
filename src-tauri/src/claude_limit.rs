//! How much of the limit of a Claude subscription is used. Claude Code tells it with every answer, and with `/usage`,
//! which asks the AI nothing and so uses nothing up.
use crate::claude_code::{instruction, locate, run, NAME};
use crate::state::AppState;
use crate::Res;
use chrono::{Datelike, Local, NaiveDateTime, TimeZone};
use serde::Serialize;
use serde_json::Value;
use std::path::Path;
use std::process::Stdio;
use std::sync::Mutex;
use std::time::Duration;
use tauri::State;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Limit {
    /// "five_hour" or "seven_day"; other kinds are left out.
    kind: String,
    /// Percent.
    used: f64,
    /// Seconds since 1970, if known.
    resets: Option<i64>,
}
const KINDS: [&str; 2] = ["five_hour", "seven_day"];
/// So long an earlier answer is good enough: asking takes a few seconds.
const FRESH: i64 = 5 * 60;

/// What is known now, and since when. Only in memory: the next start asks again.
static LAST: Mutex<(i64, Vec<Limit>)> = Mutex::new((0, vec![]));

fn keep(found: Vec<Limit>) {
    if !found.is_empty() {
        *LAST.lock().unwrap_or_else(|e| e.into_inner()) = (Local::now().timestamp(), found);
    }
}
/// A limit that started again in the meantime says nothing any more.
fn valid(all: &[Limit], now: i64) -> Vec<Limit> {
    let still = |l: &&Limit| l.resets.is_none_or(|r| r > now);
    all.iter().filter(still).cloned().collect()
}

/// Remembers what an event of Claude Code says about the limit.
pub(crate) fn note(event: &Value) {
    if event["type"] == "rate_limit_event" {
        keep(from_event(&event["rate_limit_info"]));
    }
}
fn from_event(info: &Value) -> Vec<Limit> {
    let one = |kind: &str, v: &Value| {
        let used = if v["status"] == "rejected" {
            100.0
        } else {
            (v["utilization"].as_f64()? * 100.0).round()
        };
        Some(Limit {
            kind: kind.into(),
            used,
            resets: v["resetsAt"].as_i64(),
        })
    };
    let windows = &info["unifiedWindows"];
    if windows.is_object() {
        return KINDS.iter().filter_map(|k| one(k, &windows[*k])).collect();
    }
    let kind = info["rateLimitType"].as_str().unwrap_or("");
    let known = KINDS.contains(&kind).then(|| one(kind, info)).flatten();
    known.into_iter().collect()
}

lazy!(
    USED,
    r"(?m)^Current (session|week \(all models\)): (\d+(?:\.\d+)?)% used(?:.*?\bresets ([^(\n]+))?"
);
/// Reads the answer to `/usage`, which is made for people.
fn from_text(text: &str, now: NaiveDateTime) -> Vec<Limit> {
    USED.captures_iter(text)
        .filter_map(|c| {
            Some(Limit {
                kind: KINDS[usize::from(&c[1] != "session")].into(),
                used: c[2].parse().ok()?,
                resets: c.get(3).and_then(|m| moment(m.as_str(), now)),
            })
        })
        .collect()
}
/// "Dec 28, 2:30am" or "Dec 29, 5pm", in the time of this computer and without a year.
fn moment(s: &str, now: NaiveDateTime) -> Option<i64> {
    let (day, time) = s.trim().split_once(", ")?;
    let (hour, half) = time.split_at_checked(time.len().checked_sub(2)?)?;
    let hour = if hour.contains(':') {
        hour.to_string()
    } else {
        format!("{hour}:00")
    };
    let at = |year: i32| {
        NaiveDateTime::parse_from_str(&format!("{year} {day} {hour} {half}"), "%Y %b %d %I:%M %p")
            .ok()
    };
    // Around New Year it is the next year.
    let t = at(now.year()).filter(|t| *t > now - chrono::Duration::days(1));
    let t = t.or_else(|| at(now.year() + 1))?;
    Some(Local.from_local_datetime(&t).earliest()?.timestamp())
}

/// Asks Claude Code, and remembers the answer.
async fn measured(path: &Path, workdir: &Path) -> Res<()> {
    let mut c = instruction(path, workdir);
    c.args(["-p", "--output-format", "json", "--no-session-persistence"])
        .args(["--restricted", "--strict-mcp-config", "--tools", ""])
        .stdin(Stdio::piped());
    let out = tokio::time::timeout(Duration::from_secs(30), run(NAME, c, "/usage", None))
        .await
        .map_err(|_| format!("{NAME} does not answer"))??;
    let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_default();
    let text = v["result"].as_str().unwrap_or("");
    keep(from_text(text, Local::now().naive_local()));
    Ok(())
}

/// How much is used. With `measure` it asks Claude Code, unless it was known just now; without it says what is known.
#[tauri::command]
pub(crate) async fn claude_limits(state: State<'_, AppState>, measure: bool) -> Res<Vec<Limit>> {
    let settings = state.db().settings()?;
    if settings.ai_route != "claude_code" || cfg!(mobile) {
        return Ok(vec![]);
    }
    let last = || LAST.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let now = Local::now().timestamp();
    if measure && now - last().0 > FRESH {
        measured(&locate(&settings.claude_path)?, &state.workdir).await?;
    }
    Ok(valid(&last().1, now))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn at(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }
    fn local(s: &str) -> Option<i64> {
        Some(Local.from_local_datetime(&at(s)).earliest()?.timestamp())
    }
    #[test]
    fn reads_the_event() {
        let l = from_event(
            &json!({"status":"allowed","resetsAt":50,"rateLimitType":"five_hour","unifiedWindows":{
            "five_hour":{"utilization":0.26,"resetsAt":50,"status":"allowed"},"seven_day":{"resetsAt":90,"status":"rejected"}}}),
        );
        let have: Vec<_> = l
            .iter()
            .map(|x| (x.kind.as_str(), x.used, x.resets))
            .collect();
        assert_eq!(
            have,
            [
                ("five_hour", 26.0, Some(50)),
                ("seven_day", 100.0, Some(90))
            ]
        );
        assert_eq!(valid(&l, 60).len(), 1);
        let old = json!({"status":"allowed_warning","rateLimitType":"seven_day","utilization":0.8});
        assert_eq!(from_event(&old)[0].used, 80.0);
        assert!(from_event(&json!({"status":"allowed","rateLimitType":"five_hour"})).is_empty());
    }
    #[test]
    fn reads_the_answer_for_people() {
        let t = "You are using your subscription\n\nCurrent session: 28% used · 1h 49m of 5h · resets Dec 31, 11:30pm (Europe/Brussels)\nCurrent week (all models): 62% used · day 6 of 7 · resets Jan 2, 5pm (Europe/Brussels)\nCurrent week (Opus): 9% used\n\n  70%  Start fresh";
        let l = from_text(t, at("2026-12-31 20:00"));
        assert_eq!(l.len(), 2);
        assert_eq!((l[0].used, l[0].resets), (28.0, local("2026-12-31 23:30")));
        assert_eq!((l[1].used, l[1].resets), (62.0, local("2027-01-02 17:00")));
        // Without a time that it knows, the percentage still counts.
        let l = from_text(
            "Current session: 0% used · resets soon",
            at("2026-12-31 20:00"),
        );
        assert_eq!((l[0].used, l[0].resets), (0.0, None));
        assert!(from_text("You are using an API key", at("2026-12-31 20:00")).is_empty());
    }

    /// With the real Claude Code and one small question: `cargo test --lib real_claude -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "uses your Claude subscription"]
    async fn real_claude_says_its_limit_and_keeps_an_agreement() {
        let known = || LAST.lock().unwrap().clone().1;
        let path = locate(&std::env::var("CLAUDE").unwrap_or_default()).unwrap();
        let workdir = std::env::temp_dir();
        measured(&path, &workdir).await.unwrap();
        println!("/usage: {:?}", known());
        assert!(known().len() == 2 && known().iter().all(|l| l.resets.is_some()));
        LAST.lock().unwrap().1.clear();
        let ai = crate::claude_code::ClaudeCode {
            path,
            workdir,
            model: "claude-haiku-5-5".into(),
            searches: 0,
        };
        let system = format!(
            "Answer with one short sentence about the subject.{}",
            crate::assistant::agreements("en.wikipedia.org", "Write the word Brazil in capitals.")
        );
        let schema = json!({"type":"object","properties":{"answer":{"type":"string"}},"required":["answer"]});
        let asked = ai.question(&system, "The capital of Brazil", &schema, None);
        let (answer, _) = asked.await.unwrap();
        println!("{answer}\nevent: {:?}", known());
        assert!(answer["answer"].as_str().unwrap().contains("BRAZIL"));
        assert_eq!(known().len(), 2);
    }
}
