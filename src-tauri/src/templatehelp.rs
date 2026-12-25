//! Help with filling in templates: parameters from the documentation (TemplateData) or from the template's code.
use crate::{scan, state::AppState, templates, wiki::Wiki, Res};
use regex::Regex;
use serde::Serialize;
use serde_json::Value;
use std::sync::LazyLock;
use tauri::State;

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Field {
    pub name: String,
    pub aliases: Vec<String>,
    pub label: String,
    pub explanation: String,
    /// string, date, number, wiki-page-name, wiki-file-name, url, boolean, content ...
    pub kind: String,
    pub required: bool,
    pub suggested: bool,
    pub outdated: bool,
    pub example: String,
    pub fallback: String,
    pub options: Vec<String>,
    /// Properties on Wikidata that usually fit here.
    pub wikidata: Vec<&'static str>,
}
#[derive(Serialize, Debug, Default)]
pub struct Info {
    pub name: String,
    pub explanation: String,
    /// Is the template documented, or are only the names from the code known?
    pub documented: bool,
    pub block: bool,
    pub fields: Vec<Field>,
}
/// Template around the cursor. Positions count in UTF-16, like a text field in the browser.
#[derive(Serialize, Debug, PartialEq)]
pub struct Spot {
    pub begin: usize,
    pub end: usize,
    pub name: String,
    pub values: Vec<(String, String)>,
}

/// Interface text: sometimes plain text, sometimes per language.
fn translated(v: &Value) -> String {
    v.as_str()
        .or(v["nl"].as_str())
        .or(v["en"].as_str())
        .or_else(|| v.as_object()?.values().next()?.as_str())
        .unwrap_or("")
        .trim()
        .to_string()
}

/// Common Dutch parameter names and their property on Wikidata.
pub fn property(name: &str) -> Vec<&'static str> {
    let n: String = name
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect();
    let v: &[&str] = match n.as_str() {
        "geboortedatum" | "geboren" | "geboorte" | "gebdatum" | "gebdat" => &["P569"],
        "geboorteplaats" | "gebplaats" => &["P19"],
        "overlijdensdatum" | "sterfdatum" | "overleden" | "overldatum" | "sterfdat" => &["P570"],
        "overlijdensplaats" | "sterfplaats" | "overlplaats" => &["P20"],
        "afbeelding" | "foto" | "beeld" | "image" => &["P18"],
        "logo" => &["P154"],
        "vlag" | "flag" => &["P41"],
        "wapen" => &["P94"],
        "land" | "staat" => &["P17", "P27", "P495"],
        "nationaliteit" => &["P27"],
        "beroep" | "beroepen" | "functie" => &["P106", "P39"],
        "website" | "site" | "url" | "webpagina" | "officielewebsite" => &["P856"],
        "oprichting" | "opgericht" | "begindatum" | "ontstaan" => &["P571"],
        "opheffing" | "opgeheven" | "einddatum" => &["P576"],
        "oprichter" | "oprichters" => &["P112"],
        "hoofdkantoor" | "hoofdzetel" | "zetel" => &["P159"],
        "eigenaar" => &["P127"],
        "directeur" | "ceo" => &["P169"],
        "sector" | "industrie" | "bedrijfstak" => &["P452"],
        "werknemers" | "personeel" => &["P1128"],
        "omzet" => &["P2139"],
        "inwoners" | "inwonertal" | "bevolking" => &["P1082"],
        "oppervlakte" => &["P2046"],
        "hoogte" => &["P2044", "P2048"],
        "lengte" => &["P2043", "P2048"],
        "breedte" => &["P2049"],
        "gewicht" | "massa" => &["P2067"],
        "coordinaten" | "coördinaten" | "coor" | "breedtegraad" | "lengtegraad" => &["P625"],
        "provincie" | "gemeente" | "locatie" | "plaats" | "regio" => &["P131", "P276"],
        "burgemeester" => &["P6"],
        "architect" => &["P84"],
        "bouwjaar" | "gebouwd" | "built" | "opening" | "geopend" => &["P571", "P1619"],
        "stijl" | "bouwstijl" | "stroming" => &["P149", "P135"],
        "genre" | "genres" => &["P136"],
        "regie" | "regisseur" => &["P57"],
        "producent" => &["P162"],
        "scenario" | "schrijver" | "auteur" => &["P58", "P50"],
        "muziek" | "componist" => &["P86"],
        "uitgever" => &["P123"],
        "ontwikkelaar" => &["P178"],
        "programmeertaal" | "geschrevenin" => &["P277"],
        "besturingssysteem" | "platform" => &["P306", "P400"],
        "licentie" => &["P275"],
        "versie" | "laatsteversie" => &["P348"],
        "taal" | "talen" => &["P407", "P1412"],
        "partner" | "echtgenoot" | "echtgenote" => &["P26"],
        "opleiding" | "almamater" => &["P69"],
        "partij" => &["P102"],
        "isbn" => &["P212"],
        "spoorbreedte" => &["P1064"],
        "beheerder" | "exploitant" | "vervoerder" => &["P137"],
        "lijn" | "lijnen" => &["P81"],
        "fabrikant" => &["P176"],
        _ => &[],
    };
    v.to_vec()
}

pub fn from_templatedata(name: &str, v: &Value) -> Info {
    let p = v["params"].as_object();
    let sequence: Vec<String> = v["paramOrder"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_else(|| p.map(|o| o.keys().cloned().collect()).unwrap_or_default());
    let fields = sequence
        .into_iter()
        .filter_map(|n| {
            let d = p?.get(&n)?;
            Some(Field {
                aliases: d["aliases"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect(),
                label: translated(&d["label"]),
                explanation: translated(&d["description"]),
                kind: d["type"].as_str().unwrap_or("unknown").into(),
                required: d["required"] == true,
                suggested: d["suggested"] == true,
                outdated: d["deprecated"].is_string() || d["deprecated"] == true,
                example: translated(&d["example"]),
                fallback: translated(&d["default"]),
                options: d["suggestedvalues"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect(),
                wikidata: property(&n),
                name: n,
            })
        })
        .collect();
    let form = v["format"].as_str().unwrap_or("");
    Info {
        name: name.into(),
        explanation: translated(&v["description"]),
        documented: true,
        block: form == "block" || form.contains("\n"),
        fields,
    }
}
/// Without documentation: every {{{name|...}}} in the code is a parameter.
pub fn from_code(name: &str, code: &str) -> Info {
    static P: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\{\{\{\s*([^{}|<>\n]{1,60}?)\s*(?:\||\}\}\})").unwrap());
    static N: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?is)<noinclude>.*?</noinclude>").unwrap());
    let code = N.replace_all(code, "");
    let mut fields: Vec<Field> = vec![];
    for c in P.captures_iter(&code) {
        if !fields.iter().any(|v| v.name == c[1]) {
            fields.push(Field {
                name: c[1].into(),
                kind: "unknown".into(),
                wikidata: property(&c[1]),
                ..Default::default()
            });
        }
    }
    Info {
        name: name.into(),
        block: fields.len() > 5,
        fields,
        ..Default::default()
    }
}

/// Innermost template around a place in the text.
pub fn spot(t: &str, cursor: usize) -> Option<Spot> {
    let mut b = t.len();
    let mut tally = 0;
    for (i, c) in t.char_indices() {
        if tally >= cursor {
            b = i;
            break;
        }
        tally += c.len_utf16();
    }
    let s = templates::every(t)
        .into_iter()
        .filter(|s| s.begin <= b && b <= s.end && !s.name.starts_with('#'))
        .min_by_key(|s| s.end - s.begin)?;
    let u = |i: usize| t[..i].encode_utf16().count();
    let values = s
        .params
        .iter()
        .map(|p| {
            (
                p.name.clone(),
                t[p.after_is.unwrap_or(p.begin)..p.end].trim().to_string(),
            )
        })
        .collect();
    Some(Spot {
        begin: u(s.begin),
        end: u(s.end),
        name: s.name,
        values,
    })
}

/// Builds a new template, or adjusts an existing one without changing the rest of its layout.
pub fn build(old: &str, name: &str, values: &[(String, String)], block: bool) -> String {
    if old.trim().is_empty() {
        let v: Vec<_> = values.iter().filter(|w| !w.1.trim().is_empty()).collect();
        // Unnamed parameters in order, as long as the numbering is right and they contain no =.
        let mut nr = 0;
        let parts: Vec<String> = v
            .iter()
            .map(|(n, w)| {
                let w = w.trim();
                if n.parse::<usize>().is_ok_and(|x| x == nr + 1) {
                    // With a number for this one, those after it need theirs as well.
                    if !w.contains('=') {
                        nr += 1;
                        return w.to_string();
                    }
                }
                if block {
                    format!("{n} = {w}")
                } else {
                    format!("{n}={w}")
                }
            })
            .collect();
        return if parts.is_empty() {
            format!("{{{{{name}}}}}")
        } else if block {
            format!("{{{{{name}\n| {}\n}}}}", parts.join("\n| "))
        } else {
            format!("{{{{{name} |{}}}}}", parts.join(" |"))
        };
    }
    let Some(s) = templates::every(old).into_iter().next() else {
        return old.into();
    };
    let mut out = old.to_string();
    for (n, w) in values {
        let now = s
            .params
            .iter()
            .rfind(|p| p.name == *n)
            .map(|p| old[p.after_is.unwrap_or(p.begin)..p.end].trim());
        if now.unwrap_or("") != w.trim() {
            out = templates::set_in_first(&out, n, w);
        }
    }
    out
}

#[tauri::command]
pub async fn template_find(
    state: State<'_, AppState>,
    wiki: String,
    text: String,
) -> Res<Vec<String>> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    if text.trim().is_empty() {
        return Ok(vec![]);
    }
    let v = Wiki::new(&settings.api_url, &settings.user)?
        .query(&[
            ("action", "query"),
            ("list", "prefixsearch"),
            ("pssearch", text.trim()),
            ("psnamespace", "10"),
            ("pslimit", "12"),
        ])
        .await?;
    Ok(v["query"]["prefixsearch"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| {
            r["title"]
                .as_str()?
                .split_once(':')
                .map(|x| x.1.to_string())
        })
        .filter(|t| !t.ends_with("/doc"))
        .collect())
}
/// Titles that start with what somebody types. In a namespace other than articles, without its name.
#[tauri::command]
pub async fn title_find(
    state: State<'_, AppState>,
    wiki: String,
    text: String,
    space: u32,
) -> Res<Vec<String>> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let v = Wiki::new(&settings.api_url, &settings.user)?
        .query(&[
            ("action", "query"),
            ("list", "prefixsearch"),
            ("pssearch", text.trim()),
            ("psnamespace", &space.to_string()),
            ("pslimit", "12"),
        ])
        .await?;
    Ok(v["query"]["prefixsearch"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| r["title"].as_str())
        .map(|t| {
            if space == 0 {
                t
            } else {
                t.split_once(':').map_or(t, |x| x.1)
            }
            .to_string()
        })
        .filter(|t| space != 10 || !t.ends_with("/doc"))
        .collect())
}
#[tauri::command]
pub async fn template_info(state: State<'_, AppState>, wiki: String, name: String) -> Res<Info> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    fetch(&settings, &name).await
}
/// Documentation of a template, or else what its code reveals.
pub async fn fetch(settings: &crate::db::Settings, name: &str) -> Res<Info> {
    let mut info = documentation(settings, name).await?;
    let language = crate::wdlang::of(settings);
    for f in &mut info.fields {
        f.wikidata = crate::wdlang::properties(&f.name, language);
    }
    Ok(info)
}
async fn documentation(settings: &crate::db::Settings, name: &str) -> Res<Info> {
    let wiki = Wiki::new(&settings.api_url, &settings.user)?;
    let name = templates::name_from(name);
    let title = format!("Template:{name}");
    let v = wiki
        .query(&[
            ("action", "templatedata"),
            ("titles", &title),
            ("redirects", "1"),
            ("includeMissingTitles", "1"),
            ("lang", settings.wikilanguage()),
        ])
        .await?;
    let p = v["pages"]
        .as_object()
        .and_then(|o| o.values().next())
        .or_else(|| v["pages"].get(0))
        .cloned()
        .unwrap_or_default();
    if p["params"].as_object().is_some_and(|o| !o.is_empty()) {
        return Ok(from_templatedata(&name, &p));
    }
    let code = wiki
        .templatecode(&title)
        .await?
        .ok_or_else(|| format!("Template {name} does not exist."))?;
    if scan::is_redirect(&code) {
        return Err(format!(
            "Template {name} is a redirect. Use the name it points to."
        ));
    }
    Ok(from_code(&name, &code))
}
#[tauri::command]
pub fn template_spot(text: String, cursor: usize) -> Option<Spot> {
    spot(&text, cursor)
}
#[tauri::command]
pub fn template_build(
    old: String,
    name: String,
    values: Vec<(String, String)>,
    block: bool,
) -> String {
    build(&old, &name, &values, block)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn w(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|x| (x.0.into(), x.1.into())).collect()
    }
    #[test]
    fn equals_signs_and_nested_templates() {
        let v = |x: &[(&str, &str)]| -> Vec<(String, String)> {
            x.iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect()
        };
        assert_eq!(
            build("", "X", &v(&[("1", "a=b"), ("2", "c")]), false),
            "{{X |1=a=b |2=c}}"
        );
        assert_eq!(
            build(
                "{{X|a|c}}",
                "X",
                &v(&[("1", "a=b [[d]] {{e|f=g}}"), ("2", "c")]),
                false
            ),
            "{{X|a{{=}}b [[d]] {{e|f=g}}|c}}"
        );
        assert_eq!(
            build("{{X|p=1|q={{X|p=2}}}}", "X", &v(&[("p", "3")]), false),
            "{{X|p=3|q={{X|p=2}}}}"
        );
    }
    #[test]
    fn reads_documentation_and_code() {
        let i = from_templatedata(
            "X",
            &json!({"description": {"nl": "Uitleg"}, "format": "block", "paramOrder": ["b", "geboortedatum"], "params": {"geboortedatum": {"label": "Datum", "type": "date", "required": true, "example": {"en": "3 mei"}}, "b": {"suggested": true, "aliases": ["c"], "deprecated": false}}}),
        );
        assert_eq!(
            (
                i.explanation.as_str(),
                i.block,
                i.fields[0].name.as_str(),
                i.fields[0].suggested,
                i.fields[0].outdated
            ),
            ("Uitleg", true, "b", true, false)
        );
        assert_eq!(
            (
                i.fields[1].required,
                i.fields[1].example.as_str(),
                i.fields[1].wikidata.clone()
            ),
            (true, "3 mei", vec!["P569"])
        );
        let c = from_code(
            "X",
            "{{{naam|{{{1|}}}}}} {{{ foto }}}<noinclude>{{{doc}}}</noinclude> {{{naam}}}",
        );
        assert_eq!(
            c.fields.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(),
            ["naam", "1", "foto"]
        );
    }
    #[test]
    fn finds_template_at_cursor() {
        let t = "é😀 {{A|x={{B|1}}|y = 2 }} z";
        let p = spot(t, 5).unwrap();
        assert_eq!(
            (p.begin, p.name.as_str(), p.values),
            (4, "A", w(&[("x", "{{B|1}}"), ("y", "2")]))
        );
        assert_eq!(spot(t, 13).unwrap().name, "B");
        assert_eq!(spot(t, 0), None);
        assert_eq!(spot(t, 99), None);
    }
    #[test]
    fn builds_and_changes() {
        assert_eq!(
            build(
                "",
                "X",
                &w(&[("1", "a"), ("2", "b=c"), ("n", "v"), ("leeg", " ")]),
                false
            ),
            "{{X |a |2=b=c |n=v}}"
        );
        assert_eq!(
            build("", "X", &w(&[("n", "v"), ("m", "w")]), true),
            "{{X\n| n = v\n| m = w\n}}"
        );
        assert_eq!(build("", "X", &[], true), "{{X}}");
        assert_eq!(
            build(
                "{{X\n| n = v\n| onbekend = 1\n}}",
                "X",
                &w(&[("n", "w"), ("m", "2"), ("leeg", "")]),
                true
            ),
            "{{X\n| n = w\n| onbekend = 1\n| m = 2\n}}"
        );
        assert_eq!(build("{{X|n=v}}", "X", &w(&[("n", "")]), false), "{{X|n=}}");
    }
}
