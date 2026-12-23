//! Optionele koppeling met een door de gebruiker geïnstalleerde, ongewijzigde Claude Code CLI.
//! De app leest, bewaart of wijzigt geen aanmeldgegevens; aanmelden gebeurt met `claude auth login`.
use crate::ai::{Fout, Verbruik};
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

pub struct ClaudeCode {
    pub pad: PathBuf,
    /// Lege map, zodat er geen projectbestanden in beeld komen.
    pub werkmap: PathBuf,
    pub model: String,
    pub zoekopdrachten: u32,
}

#[derive(Serialize)]
pub struct Status {
    pub pad: String,
    pub versie: String,
    pub aangemeld: bool,
    pub methode: String,
    /// `claude -p` gebruikt deze sleutel altijd, ook als er een abonnement is.
    pub sleutel_in_omgeving: bool,
}

const NIET_GEVONDEN: &str = "Claude Code is niet gevonden. Installeer het, of vul het pad in bij Instellingen.";
const NIET_AANGEMELD: &str = "Claude Code is niet aangemeld. Voer in een terminal 'claude auth login' uit.";

/// Zoekt het programma. Apps met een venster krijgen vaak een kortere PATH dan de terminal.
pub fn vind(ingesteld: &str) -> Result<PathBuf, String> {
    if !ingesteld.trim().is_empty() {
        let p = PathBuf::from(ingesteld.trim());
        return if p.is_file() { Ok(p) } else { Err(format!("Claude Code staat niet op {}.", p.display())) };
    }
    let mut mappen: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if let Some(h) = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from) {
        mappen.extend([".local/bin", ".claude/local", ".npm-global/bin"].map(|m| h.join(m)));
    }
    if !cfg!(windows) {
        mappen.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    }
    let namen: &[&str] = if cfg!(windows) { &["claude.exe", "claude.cmd"] } else { &["claude"] };
    namen.iter().flat_map(|n| mappen.iter().map(move |m| m.join(n))).find(|p| p.is_absolute() && p.is_file()).ok_or(NIET_GEVONDEN.into())
}

fn opdracht(pad: &Path, map: &Path) -> Command {
    let mut c = Command::new(pad);
    c.current_dir(map).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // geen los consolevenster
    c
}

async fn draai(mut c: Command, seconden: u64) -> Result<std::process::Output, String> {
    tokio::time::timeout(Duration::from_secs(seconden), c.output()).await
        .map_err(|_| "Claude Code antwoordt niet".to_string())?
        .map_err(|e| format!("Claude Code start niet: {e}"))
}

pub async fn status(pad: &Path, map: &Path) -> Result<Status, String> {
    let mut v = opdracht(pad, map);
    v.arg("--version");
    let mut a = opdracht(pad, map);
    a.args(["auth", "status"]);
    let (v, a) = tokio::join!(draai(v, 30), draai(a, 30));
    let j: Value = serde_json::from_slice(&a?.stdout).unwrap_or_default();
    Ok(Status {
        pad: pad.display().to_string(),
        versie: String::from_utf8_lossy(&v?.stdout).trim().into(),
        aangemeld: j["loggedIn"] == true,
        methode: j["authMethod"].as_str().unwrap_or("onbekend").into(),
        sleutel_in_omgeving: std::env::var_os("ANTHROPIC_API_KEY").is_some_and(|s| !s.is_empty()),
    })
}

/// Vertaalt de JSON van `claude -p`. Let op: `subtype` is ook bij fouten "success".
fn lees(stdout: &[u8], stderr: &[u8]) -> Result<(Value, Verbruik), Fout> {
    let Ok(v) = serde_json::from_slice::<Value>(stdout) else {
        let e = String::from_utf8_lossy(if stderr.is_empty() { stdout } else { stderr });
        return Err(Fout::Anders(format!("Claude Code: {}", e.lines().next().unwrap_or("geen antwoord").chars().take(300).collect::<String>())));
    };
    let tekst = v["result"].as_str().unwrap_or("onbekende fout");
    if v["is_error"] != false {
        if v["api_error"] == "no_credential" || v["api_error_status"] == 401 || tekst.starts_with("Not logged in") {
            return Err(Fout::Anders(NIET_AANGEMELD.into()));
        }
        let laag = tekst.to_lowercase();
        if v["api_error_status"] == 429 || laag.contains("hit your") || laag.contains("usage limit") {
            return Err(Fout::Limiet(format!("De limiet van Claude Code is bereikt. {tekst}")));
        }
        return Err(Fout::Anders(format!("Claude Code: {}", tekst.chars().take(300).collect::<String>())));
    }
    let o = v["structured_output"].clone();
    if !o.is_object() {
        return Err(Fout::Anders("Claude Code gaf geen bruikbaar antwoord".into()));
    }
    let mut u = Verbruik::uit(&v["usage"]);
    u.kosten = v["total_cost_usd"].as_f64().unwrap_or(0.0);
    Ok((o, u))
}

impl ClaudeCode {
    pub async fn vraag(&self, systeem: &str, tekst: &str, schema: &Value) -> Result<(Value, Verbruik), Fout> {
        let zoek = if self.zoekopdrachten > 0 { "WebSearch" } else { "" };
        let systeem = format!("{systeem}\n\nGebruik WebSearch hoogstens {} keer. Laat velden die niet van toepassing zijn leeg.", self.zoekopdrachten);
        let mut c = opdracht(&self.pad, &self.werkmap);
        c.args(["-p", "--output-format", "json", "--json-schema", &schema.to_string(), "--system-prompt", &systeem, "--model", &self.model]);
        // Alleen webzoeken: geen bestanden, opdrachten, eigen instellingen, hooks of MCP-servers.
        c.args(["--restricted", "--strict-mcp-config", "--disable-slash-commands", "--no-session-persistence", "--permission-mode", "dontAsk", "--tools", zoek]);
        if !zoek.is_empty() {
            c.args(["--allowedTools", zoek]);
        }
        c.stdin(Stdio::piped());
        let mut kind = c.spawn().map_err(|e| format!("Claude Code start niet: {e}"))?;
        if let Some(mut i) = kind.stdin.take() {
            // Mislukt schrijven betekent dat het programma al stopte; de uitvoer zegt waarom.
            let _ = i.write_all(tekst.as_bytes()).await;
        }
        let uit = tokio::time::timeout(Duration::from_secs(300), kind.wait_with_output()).await
            .map_err(|_| "Claude Code deed er langer dan vijf minuten over".to_string())?
            .map_err(|e| format!("Claude Code: {e}"))?;
        lees(&uit.stdout, &uit.stderr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn l(s: &str) -> Result<(Value, Verbruik), Fout> {
        lees(s.as_bytes(), b"")
    }
    #[test]
    fn leest_antwoord_en_fouten() {
        let (o, t) = l(r#"{"is_error":false,"structured_output":{"oordeel":"tijdloos","reden":"r","soort":"geen"},"usage":{"input_tokens":3,"output_tokens":2}}"#).unwrap();
        assert_eq!((o["oordeel"].as_str(), t.tokens()), (Some("tijdloos"), 5));
        assert!(matches!(l(r#"{"is_error":true,"subtype":"success","api_error_status":429,"result":"x"}"#), Err(Fout::Limiet(_))));
        assert!(matches!(l(r#"{"is_error":true,"api_error_status":null,"result":"You've hit your session limit"}"#), Err(Fout::Limiet(_))));
        assert!(matches!(l(r#"{"is_error":true,"api_error":"no_credential","result":"Not logged in"}"#), Err(Fout::Anders(m)) if m == NIET_AANGEMELD));
        assert!(matches!(l(r#"{"is_error":false,"result":"tekst"}"#), Err(Fout::Anders(_))));
        assert!(matches!(lees(b"", b"error: unknown option"), Err(Fout::Anders(m)) if m.contains("unknown option")));
    }
}
