//! Services next to the wiki: Wikidata queries, Quarry, Citoid and the risk model.
use super::{Res, Wiki};
use crate::error::{Error, Kind};
use serde_json::Value;
use std::time::Duration;

impl Wiki {
    pub async fn sparql(&self, address: &str, question: &str) -> Res<Value> {
        let r = self
            .http
            .post(address)
            .header("accept", "application/sparql-results+json")
            .form(&[("query", question)])
            .send()
            .await
            .map_err(|_| "The Wikidata query service cannot be reached.".to_string())?;
        match r.status().as_u16() {
            200..=299 => r.json().await.map_err(|_| "Unreadable answer from Wikidata's query service.".into()),
            400 => Err("Wikidata does not understand this query. Check the SPARQL.".into()),
            429 => Err("Wikidata's query service asks you to wait a moment.".into()),
            403 | 404 | 410 => Err("Wikidata's query service refuses the query. Check its address in Settings; Wikidata is moving that service in 2027.".into()),
            _ => Err("The query took too long or failed. Make it stricter or lower the maximum.".into()),
        }
    }

    /// Reads a public address on Quarry.
    pub async fn quarry(&self, path: &str) -> Res<Value> {
        let base = crate::quarry::home();
        let r = self
            .http
            .get(format!("{base}/{path}"))
            .send()
            .await
            .map_err(|_| Error::new(Kind::SourceAway, "Quarry cannot be reached."))?;
        match r.status().as_u16() {
            200..=299 => r
                .json()
                .await
                .map_err(|_| "Unreadable answer from Quarry.".into()),
            404 | 500 => Err("Quarry has no result for this query. Run it there first.".into()),
            n => {
                let text = format!("Quarry cannot be reached. (HTTP {n})");
                Err(Error::new(Kind::SourceAway, text))
            }
        }
    }

    /// What Wikimedia's Citoid service knows about a source. `None`: nothing, or it cannot be reached.
    pub async fn citoid(
        &self,
        what: &str,
        language: &str,
    ) -> Option<serde_json::Map<String, Value>> {
        let mut u = url::Url::parse(&self.api)
            .ok()?
            .join("/api/rest_v1/data/citation/mediawiki/")
            .ok()?;
        u.path_segments_mut().ok()?.pop_if_empty().push(what);
        let r = self
            .http
            .get(u)
            .header("accept-language", language)
            .send()
            .await
            .ok()
            .filter(|r| r.status().is_success())?;
        r.json::<Value>().await.ok()?.get(0)?.as_object().cloned()
    }

    /// Q-number per title, also through redirects.
    pub async fn wikidata_ids(
        &self,
        titles: &[String],
    ) -> Res<std::collections::HashMap<String, String>> {
        let mut out = std::collections::HashMap::new();
        for part in titles.chunks(50) {
            let v = self
                .query(&[
                    ("action", "query"),
                    ("prop", "pageprops"),
                    ("ppprop", "wikibase_item"),
                    ("redirects", "1"),
                    ("titles", &part.join("|")),
                ])
                .await?;
            let mut to: std::collections::HashMap<String, String> = Default::default();
            for k in ["normalized", "redirects"] {
                to.extend(
                    v["query"][k]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|n| {
                            Some((
                                n["from"].as_str()?.to_string(),
                                n["to"].as_str()?.to_string(),
                            ))
                        }),
                );
            }
            let per: std::collections::HashMap<&str, &str> = v["query"]["pages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| {
                    Some((
                        p["title"].as_str()?,
                        p["pageprops"]["wikibase_item"].as_str()?,
                    ))
                })
                .collect();
            for t in part {
                let mut n = t;
                for _ in 0..3 {
                    match to.get(n) {
                        Some(x) => n = x,
                        None => break,
                    }
                }
                if let Some(q) = per.get(n.as_str()) {
                    out.insert(t.clone(), q.to_string());
                }
            }
        }
        Ok(out)
    }

    /// Chance of a revert according to Lift Wing. `None` if the model cannot judge this revision.
    pub async fn risk(&self, address: &str, language: &str, rev: i64) -> Res<Option<f64>> {
        let r = self
            .http
            .post(address)
            .json(&serde_json::json!({"rev_id": rev, "lang": language}))
            .timeout(Duration::from_secs(20))
            .send()
            .await
            .map_err(|_| "The Wikimedia risk service cannot be reached.".to_string())?;
        match r.status().as_u16() {
            200..=299 => {}
            429 => return Err("Wikimedia's risk service asks you to wait a moment.".into()),
            401 | 403 | 404 | 410 => return Err(format!("Wikimedia's risk service refuses the request (HTTP {}). Wikimedia is changing these addresses step by step; check the address in Settings.", r.status().as_u16()).into()),
            _ => return Ok(None),
        }
        let v: Value = r.json().await.unwrap_or_default();
        Ok(v["output"]["probabilities"]["true"].as_f64())
    }

    /// The class that Wikimedia's model expects for a revision on the English Wikipedia. None if it cannot say.
    pub async fn predicted_class(&self, rev: i64) -> Res<Option<String>> {
        let test = if cfg!(debug_assertions) {
            std::env::var("WIKIMANITAS_MODELS").ok()
        } else {
            None
        };
        let base = test.unwrap_or_else(|| {
            "https://api.wikimedia.org/service/lw/inference/v1/models/".to_string()
        });
        let r = self
            .http
            .post(format!("{base}enwiki-articlequality:predict"))
            .json(&serde_json::json!({ "rev_id": rev }))
            .timeout(Duration::from_secs(20))
            .send()
            .await
            .map_err(|_| {
                "Wikimedia's model for classes does not answer. Try again later.".to_string()
            })?;
        match r.status().as_u16() {
            200..=299 => {}
            401 | 403 | 404 | 410 | 429 => {
                return Err(
                    "Wikimedia's model for classes does not answer. Try again later.".into(),
                )
            }
            _ => return Ok(None),
        }
        let v: serde_json::Value = r.json().await.unwrap_or_default();
        Ok(
            v["enwiki"]["scores"][rev.to_string()]["articlequality"]["score"]["prediction"]
                .as_str()
                .map(String::from),
        )
    }
}
