//! Looks on GitHub for a newer version. Only reads; installing is up to the user.
use crate::{state::AppState, Res};
use serde_json::Value;
use std::time::Duration;
use tauri::State;

pub const RELEASES: &str = "https://github.com/Smile4ever/WikiManitas/releases";

/// Is version `a` newer than `b`? Anything that is not a plain version number never is.
fn newer(a: &str, b: &str) -> bool {
    let p = |s: &str| -> Option<Vec<u64>> {
        s.trim_start_matches('v')
            .split('.')
            .map(|x| x.parse().ok())
            .collect::<Option<Vec<u64>>>()
            .filter(|v| v.len() == 3)
    };
    matches!((p(a), p(b)), (Some(a), Some(b)) if a > b)
}
async fn latest() -> Res<String> {
    let base = if cfg!(debug_assertions) {
        std::env::var("WIKIMANITAS_RELEASES").ok()
    } else {
        None
    };
    let url = base
        .unwrap_or("https://api.github.com/repos/Smile4ever/WikiManitas/releases/latest".into());
    let c = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent(concat!("WikiManitas/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| e.to_string())?;
    let r = c
        .get(url)
        .header("accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|_| "GitHub cannot be reached.")?;
    // There is no release yet.
    if r.status().as_u16() == 404 {
        return Ok(String::new());
    }
    if !r.status().is_success() {
        return Err(format!("GitHub returned HTTP {}", r.status().as_u16()));
    }
    let v: Value = r
        .json()
        .await
        .map_err(|_| "Unreadable answer from GitHub.")?;
    Ok(v["tag_name"]
        .as_str()
        .unwrap_or("")
        .chars()
        .take(20)
        .collect())
}

/// The version of a newer release, or empty. Without `now` it asks GitHub at most once a day, and only if the setting is on.
#[tauri::command]
pub async fn update_check(state: State<'_, AppState>, now: bool) -> Res<String> {
    let today = chrono::Local::now().date_naive().to_string();
    let last = {
        let db = state.db();
        if !now && !db.settings()?.updates {
            return Ok(String::new());
        }
        db.value("update_check")?.unwrap_or_default()
    };
    let version = match last.split_once(' ') {
        Some((day, v)) if !now && day == today => v.to_string(),
        _ => {
            let v = latest().await?;
            state
                .db()
                .set_value("update_check", &format!("{today} {v}"))?;
            v
        }
    };
    Ok(if newer(&version, env!("CARGO_PKG_VERSION")) {
        version
    } else {
        String::new()
    })
}
#[tauri::command]
pub fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::newer;
    #[test]
    fn compares_versions() {
        assert!(newer("0.10.0", "0.9.9") && newer("v1.0.0", "0.12.0") && newer("0.12.1", "0.12.0"));
        for a in ["0.12.0", "0.11.9", "", "latest", "1.0", "1.0.0-beta", "9"] {
            assert!(!newer(a, "0.12.0"), "{a}");
        }
    }
}
