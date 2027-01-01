//! The pieces of the map on which the user chooses coordinates. They come from OpenStreetMap: Wikimedia keeps its own map
//! for its own sites. What OpenStreetMap asks (operations.osmfoundation.org/policies/tiles) is why the app fetches them and
//! not the window: a name of our own, no referer, a copy that is kept for as long as the server says, and nothing in advance.
use crate::{days, state::AppState, wiki::Wiki, Res};
use base64::Engine;
use reqwest::header::{HeaderMap, CACHE_CONTROL, ETAG, IF_NONE_MATCH};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{LazyLock, Once},
    time::Duration,
};
use tauri::{AppHandle, Manager, State};
use tokio::sync::Semaphore;

const SITE: &str = "https://tile.openstreetmap.org";
pub const MOST_ZOOM: u32 = 19;
const WEEK: i64 = 7 * 24 * 3600;
/// A piece of 256 by 256 pixels is seldom more than 100 kB.
const MOST: usize = 1_000_000;
/// As many at once as a browser would fetch.
static AT_ONCE: Semaphore = Semaphore::const_new(6);

fn exists(z: u32, x: u32, y: u32) -> bool {
    z <= MOST_ZOOM && x < 1 << z && y < 1 << z
}
fn client() -> Res<&'static reqwest::Client> {
    static CLIENT: LazyLock<Option<reqwest::Client>> = LazyLock::new(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .https_only(true)
            .referer(false)
            .user_agent(concat!(
                "WikiManitas/",
                env!("CARGO_PKG_VERSION"),
                " (+",
                env!("CARGO_PKG_REPOSITORY"),
                ")"
            ))
            .build()
            .ok()
    });
    CLIENT.as_ref().ok_or("The map cannot be reached.".into())
}
/// Until when a piece may be used without asking again.
fn until(h: &HeaderMap, now: i64) -> i64 {
    let control = h.get(CACHE_CONTROL).and_then(|v| v.to_str().ok());
    let age = control
        .into_iter()
        .flat_map(|c| c.split(','))
        .find_map(|p| p.trim().strip_prefix("max-age=")?.parse::<i64>().ok());
    now + age.unwrap_or(WEEK).clamp(0, 60 * WEEK)
}
/// What is next to a kept piece: until when it is good, and the mark of the server for this version.
fn note(s: &str) -> Option<(i64, &str)> {
    let (until, etag) = s.split_once('\n')?;
    Some((until.parse().ok()?, etag))
}
/// Pieces nobody looked up for a month go away, once each time the app runs.
fn tidy(dir: &Path) {
    let old = |f: &fs::DirEntry| {
        let changed = f.metadata().and_then(|m| m.modified()).ok()?;
        Some(changed.elapsed().ok()? > Duration::from_secs(30 * 24 * 3600))
    };
    for f in fs::read_dir(dir).into_iter().flatten().flatten() {
        if old(&f) == Some(true) {
            let _ = fs::remove_file(f.path());
        }
    }
}
async fn fetch(file: &Path, address: &str) -> Res<Vec<u8>> {
    let about = file.with_extension("txt");
    let kept = fs::read(file).ok();
    let notes = fs::read_to_string(&about).unwrap_or_default();
    let known = note(&notes).filter(|_| kept.is_some());
    let now = days::seconds();
    if let (Some(kept), Some((until, _))) = (&kept, known) {
        if now < until {
            return Ok(kept.clone());
        }
    }
    let _slot = AT_ONCE.acquire().await.map_err(|e| e.to_string())?;
    let mut ask = client()?.get(address);
    if let Some((_, etag)) = known.filter(|n| !n.1.is_empty()) {
        ask = ask.header(IF_NONE_MATCH, etag);
    }
    let answer = async {
        let r = ask.send().await.ok()?;
        let same = r.status().as_u16() == 304;
        if !same && !r.status().is_success() {
            return None;
        }
        let etag = r.headers().get(ETAG).and_then(|e| e.to_str().ok());
        let etag = etag.or(known.map(|n| n.1)).unwrap_or("");
        let notes = format!("{}\n{etag}", until(r.headers(), now));
        let bytes = if same {
            kept.clone()?
        } else {
            r.bytes().await.ok()?.to_vec()
        };
        (bytes.starts_with(b"\x89PNG") && bytes.len() < MOST).then_some((bytes, notes))
    };
    let Some((bytes, notes)) = answer.await else {
        // An old map is better than none.
        return kept.ok_or("The map cannot be reached.".into());
    };
    // Without a copy on the disk it still works.
    if fs::write(file, &bytes).is_ok() {
        let _ = fs::write(&about, notes);
    }
    Ok(bytes)
}

/// One piece of the map, as an address for an image.
#[tauri::command]
pub async fn map_tile(app: AppHandle, z: u32, x: u32, y: u32) -> Res<String> {
    if !exists(z, x, y) {
        return Err("The map cannot be reached.".into());
    }
    let dir: PathBuf = app
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join("map");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    static TIDY: Once = Once::new();
    TIDY.call_once(|| tidy(&dir));
    let file = dir.join(format!("{z}-{x}-{y}.png"));
    let bytes = fetch(&file, &format!("{SITE}/{z}/{x}/{y}.png")).await?;
    let b = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:image/png;base64,{b}"))
}
/// Latitude and longitude of the place that an article is about.
#[tauri::command]
pub async fn map_place(
    state: State<'_, AppState>,
    wiki: String,
    title: String,
) -> Res<Option<(f64, f64)>> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let v = Wiki::new(&settings.api_url, &settings.user)?
        .query(&[
            ("action", "query"),
            ("prop", "coordinates"),
            ("titles", title.trim()),
            ("redirects", "1"),
        ])
        .await?;
    let pages = &v["query"]["pages"];
    let page = pages
        .as_array()
        .and_then(|a| a.first())
        .or_else(|| pages.as_object()?.values().next());
    let at = page.map(|p| &p["coordinates"][0]);
    Ok(at.and_then(|c| Some((c["lat"].as_f64()?, c["lon"].as_f64()?))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_pieces_that_exist() {
        assert!(exists(0, 0, 0) && exists(19, 524_287, 524_287));
        assert!(!exists(0, 1, 0) && !exists(3, 0, 8) && !exists(20, 0, 0) && !exists(99, 0, 0));
    }
    #[test]
    fn kept_as_long_as_the_server_says() {
        let mut h = HeaderMap::new();
        assert_eq!(until(&h, 100), 100 + WEEK);
        let control = "max-age=95267, stale-while-revalidate=604800";
        h.insert(CACHE_CONTROL, control.parse().unwrap());
        assert_eq!(until(&h, 100), 95_367);
        assert_eq!(note("12\n\"abc\""), Some((12, "\"abc\"")));
        assert_eq!((note(""), note("x\ny")), (None, None));
    }
}
