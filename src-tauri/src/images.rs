//! Finds images on Wikimedia Commons to put in an article.
use crate::error::Error;
use crate::{db::Settings, state::AppState, wiki::Wiki, Res};
use regex::Regex;
use serde::Serialize;
use serde_json::Value;
use std::sync::{Arc, LazyLock};
use tauri::State;

#[derive(Serialize, Debug, PartialEq)]
pub struct Image {
    /// Without "File:".
    pub name: String,
    pub thumb: String,
    pub page: String,
    pub description: String,
    pub author: String,
    pub license: String,
    pub year: String,
    pub width: i64,
    pub height: i64,
}
#[derive(Serialize)]
pub struct Images {
    pub images: Vec<Image>,
    /// Where the next page of results starts, or null.
    pub next: Option<i64>,
}

fn address() -> String {
    let test = if cfg!(debug_assertions) {
        std::env::var("WIKIMANITAS_COMMONS").ok()
    } else {
        None
    };
    test.unwrap_or_else(|| "https://commons.wikimedia.org/w/api.php".into())
}

/// Descriptions on Commons are HTML.
fn plain(v: &Value) -> String {
    static TAG: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?s)<style\b.*?</style>|<[^>]*>").unwrap());
    let t = TAG
        .replace_all(v["value"].as_str().unwrap_or(""), " ")
        .into_owned();
    html_escape::decode_html_entities(&t)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(300)
        .collect()
}

fn image(p: &Value) -> Option<Image> {
    let i = &p["imageinfo"][0];
    let m = &i["extmetadata"];
    let date = plain(&m["DateTimeOriginal"]);
    static YEAR: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b1[4-9]\d\d\b|\b20\d\d\b").unwrap());
    Some(Image {
        name: p["title"].as_str()?.split_once(':')?.1.to_string(),
        thumb: i["thumburl"].as_str()?.split('?').next()?.to_string(),
        page: i["descriptionurl"].as_str()?.to_string(),
        description: plain(&m["ImageDescription"]),
        author: plain(&m["Artist"]).chars().take(80).collect(),
        license: plain(&m["LicenseShortName"]),
        year: YEAR
            .find(&date)
            .map_or(String::new(), |y| y.as_str().into()),
        width: i["width"].as_i64().unwrap_or(0),
        height: i["height"].as_i64().unwrap_or(0),
    })
}

/// This sentence is not ours: Wikimedia gives it, and `Wiki::query` passes it on.
fn too_busy(e: &Error) -> bool {
    e.to_string().contains("too busy")
}

#[tauri::command]
pub async fn images_find(
    state: State<'_, AppState>,
    wiki: String,
    text: String,
    from: i64,
) -> Res<Images> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let search = format!("{} filetype:bitmap|drawing", text.trim());
    // With an account the wiki allows many more requests; without one it also works.
    let there = Settings {
        api_url: address(),
        ..settings.as_main_account()
    };
    let commons = match state.logged_in(&there).await {
        Ok(w) => w,
        Err(_) => Arc::new(Wiki::new(&there.api_url, &there.user)?),
    };
    let about = [
        ("action", "query"),
        ("prop", "imageinfo"),
        ("iiprop", "url|size|extmetadata"),
        ("iiurlwidth", "250"),
        (
            "iiextmetadatafilter",
            "ImageDescription|Artist|LicenseShortName|DateTimeOriginal",
        ),
        ("iiextmetadatalanguage", settings.wikilanguage()),
    ];
    let from = from.to_string();
    let mut q = about.to_vec();
    q.extend([
        ("generator", "search"),
        ("gsrnamespace", "6"),
        ("gsrsearch", search.as_str()),
        ("gsrlimit", "24"),
        ("gsroffset", from.as_str()),
    ]);
    let mut found = commons.query(&q).await;
    if found.as_ref().is_err_and(too_busy) {
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        found = commons.query(&q).await;
    }
    let v = match found {
        // The search of Commons is overloaded now and then. Many subjects have a category with the same name.
        Err(e) if too_busy(&e) => {
            let category = format!("Category:{}", text.trim());
            let mut q = about.to_vec();
            q.extend([
                ("generator", "categorymembers"),
                ("gcmtitle", category.as_str()),
                ("gcmtype", "file"),
                ("gcmlimit", "24"),
            ]);
            let v = commons.query(&q).await.unwrap_or_default();
            if from != "0" || v["query"]["pages"].as_array().is_none_or(|p| p.is_empty()) {
                return Err("Searching on Wikimedia Commons is too busy at the moment. Try again in a minute.".into());
            }
            v
        }
        v => v?,
    };
    let mut pages: Vec<&Value> = v["query"]["pages"]
        .as_array()
        .into_iter()
        .flatten()
        .collect();
    pages.sort_by_key(|p| p["index"].as_i64());
    Ok(Images {
        images: pages.into_iter().filter_map(image).collect(),
        next: v["continue"]["gsroffset"].as_i64(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn knows_when_the_search_is_too_busy() {
        assert!(too_busy(&"Wikimedia: Search is currently too busy.".into()));
        assert!(!too_busy(&Error::no_connection()));
    }
    #[test]
    fn what_is_shown_of_an_image() {
        let p = json!({"title": "File:A: b.jpg", "imageinfo": [{"thumburl": "https://thumb.wikimedia.org/a.jpg?utm_source=x", "descriptionurl": "https://commons.wikimedia.org/wiki/File:A", "width": 10, "height": 5,
            "extmetadata": {"ImageDescription": {"value": "<p>Een <b>dorp</b> &amp; kerk</p>"}, "Artist": {"value": "<a href=\"x\">Jan</a>"}, "LicenseShortName": {"value": "CC0"}, "DateTimeOriginal": {"value": "31 July 2011"}}}]});
        let i = image(&p).unwrap();
        assert_eq!(
            (
                i.name.as_str(),
                i.thumb.as_str(),
                i.description.as_str(),
                i.author.as_str(),
                i.year.as_str()
            ),
            (
                "A: b.jpg",
                "https://thumb.wikimedia.org/a.jpg",
                "Een dorp & kerk",
                "Jan",
                "2011"
            )
        );
        assert_eq!(image(&json!({"title": "File:X.webm"})), None);
    }
}
