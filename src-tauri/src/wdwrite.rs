//! Writing to Wikidata, each time after a click, and comparing an infobox with the item.
use crate::{
    db::Settings,
    scan,
    state::AppState,
    templatehelp, templates, translate, wditem,
    wiki::{self, Wiki},
    wikidata::{self, Candidate, Fact},
    Res,
};
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap};
use std::sync::LazyLock;
use tauri::State;

async fn saving(state: &AppState, settings: &Settings, params: &[(&str, &str)]) -> Res<Value> {
    // Bot passwords apply to all Wikimedia wikis, so the same account works here too.
    let j = Settings {
        api_url: wikidata::api(),
        ..settings.clone()
    };
    let mut r = state.logged_in(&j).await?.with_token(params).await;
    if matches!(&r, Err(e) if e == wiki::SESSION_EXPIRED) {
        state.session.lock().await.clear();
        r = state.logged_in(&j).await?.with_token(params).await;
    }
    r
}
fn log(state: &AppState, id: &str, summary: &str, rev: Option<i64>) -> Res<()> {
    state
        .db()
        .0
        .execute(
            "INSERT INTO publication(translation,title,summary,rev) VALUES(-1,?1,?2,?3)",
            rusqlite::params![id, summary, rev],
        )
        .map(|_| ())
        .map_err(|e| format!("Database: {e}"))
}
/// One edit of an existing item. `rev` is the revision it is based on, so that Wikidata notices a conflict.
pub(crate) async fn edit(
    state: &AppState,
    settings: &Settings,
    id: &str,
    rev: i64,
    data: &Value,
    what: &str,
    summary: &str,
) -> Res<()> {
    let v = saving(
        state,
        settings,
        &[
            ("action", "wbeditentity"),
            ("id", id),
            ("baserevid", &rev.to_string()),
            ("data", &data.to_string()),
            ("summary", summary),
        ],
    )
    .await?;
    log(
        state,
        id,
        what,
        v["entity"]["lastrevid"].as_i64().filter(|r| *r != rev),
    )
}
pub(crate) async fn read(settings: &Settings, id: &str, props: &str) -> Res<Value> {
    let v = wikidata::client(settings)?
        .query(&[
            ("action", "wbgetentities"),
            ("ids", id),
            ("props", props),
            ("languages", "nl|en|mul"),
        ])
        .await?;
    let e = v["entities"][id].clone();
    if e.get("missing").is_some() || !e.is_object() {
        Err(format!("Item {id} does not exist on Wikidata."))
    } else {
        Ok(e)
    }
}

/// One edit on Wikidata, after a click: `label`, `description` or `connection` (the title of the article).
/// `was` is what the user saw; if something else is there by now, nothing is overwritten.
#[tauri::command]
pub async fn wd_set(
    state: State<'_, AppState>,
    id: String,
    what: String,
    value: String,
    was: String,
) -> Res<String> {
    let settings = state.db().settings()?.as_main_account();
    let w = value.trim();
    if !wikidata::is_item(&id) || w.is_empty() {
        return Err("Enter a value first.".into());
    }
    if w.chars().count() > 250 {
        return Err("Wikidata accepts at most 250 characters.".into());
    }
    if settings.testmode {
        return Ok(format!("Test mode: {id} was not changed."));
    }
    let site = settings.site();
    let _slot = state.saving.lock().await;
    let e = read(&settings, &id, "info|labels|descriptions|sitelinks").await?;
    let (now, data, name) = match what.as_str() {
        "label" => (
            wikidata::label_nl(&e),
            json!({"labels": {"nl": {"language": "nl", "value": w}}}),
            "Dutch label",
        ),
        "description" => (
            wikidata::text(&e, "descriptions", "nl"),
            json!({"descriptions": {"nl": {"language": "nl", "value": w}}}),
            "Dutch description",
        ),
        "connection" => (
            e["sitelinks"][&site]["title"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            json!({"sitelinks": {site.as_str(): {"site": site, "title": w}}}),
            "link to",
        ),
        _ => return Err("Unknown edit".into()),
    };
    if now == w {
        return Err(format!("This is already on Wikidata: {w}"));
    }
    if now != was {
        return Err(format!("Wikidata now shows something else: {now}. Nothing was overwritten; check the article again."));
    }
    edit(
        &state,
        &settings,
        &id,
        e["lastrevid"].as_i64().unwrap_or(0),
        &data,
        &format!("{name}: {w}"),
        "via WikiManitas",
    )
    .await?;
    Ok(format!("{id}: saved on Wikidata."))
}

/// Possible existing items for an article without a link: by name in two languages, and through the same title on other Wikipedias.
#[tauri::command]
pub async fn wd_candidates(state: State<'_, AppState>, title: String) -> Res<Vec<Candidate>> {
    let settings = state.db().settings()?;
    let c = wikidata::client(&settings)?;
    let name = crate::tidy::plain_name(&title).to_string();
    let mut out: Vec<Candidate> = vec![];
    let v = c
        .query(&[
            ("action", "wbgetentities"),
            ("sites", "enwiki|dewiki|frwiki|eswiki"),
            ("titles", &title),
            ("props", "labels|descriptions|sitelinks"),
            ("languages", "nl|en|mul"),
            ("sitefilter", &format!("{}|enwiki", settings.site())),
        ])
        .await;
    // This is an extra check; if it fails, the search by name remains.
    for e in v
        .iter()
        .flat_map(|v| v["entities"].as_object().into_iter().flatten())
        .map(|x| x.1)
        .filter(|e| e.get("missing").is_none())
    {
        let k = |a: String, b: String| if a.is_empty() { b } else { a };
        // If it is already linked to another Dutch article, this cannot be the one.
        if e["sitelinks"].get(settings.site().as_str()).is_some() {
            continue;
        }
        out.push(Candidate {
            id: e["id"].as_str().unwrap_or("").into(),
            label: k(wikidata::label_nl(e), wikidata::text(e, "labels", "en")),
            description: k(
                wikidata::text(e, "descriptions", "nl"),
                wikidata::text(e, "descriptions", "en"),
            ),
        });
    }
    for language in ["nl", "en"] {
        let v = c
            .query(&[
                ("action", "wbsearchentities"),
                ("search", &name),
                ("language", language),
                ("uselang", "nl"),
                ("type", "item"),
                ("limit", "8"),
            ])
            .await?;
        let t = |x: &Value| x.as_str().unwrap_or("").to_string();
        out.extend(
            v["search"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|r| Candidate {
                    id: t(&r["id"]),
                    label: t(&r["label"]),
                    description: t(&r["description"]),
                }),
        );
    }
    let mut seen = BTreeSet::new();
    out.retain(|k| !k.id.is_empty() && seen.insert(k.id.clone()));
    Ok(out)
}

/// New item for an article that is not linked to anything yet. `instance_of` is required: without P31 an item can hardly be found.
#[tauri::command]
pub async fn wd_new(
    state: State<'_, AppState>,
    title: String,
    description: String,
    instance_of: String,
) -> Res<String> {
    let settings = state.db().settings()?.as_main_account();
    if !wikidata::is_item(&instance_of) {
        return Err(
            "First choose what kind of subject this is, for example human or municipality.".into(),
        );
    }
    if settings.testmode {
        return Ok("Test mode: no item was created.".into());
    }
    let wiki = Wiki::new(&settings.api_url, &settings.user)?;
    if wiki
        .revisions(std::slice::from_ref(&title))
        .await?
        .is_empty()
    {
        return Err(format!("The page {title} does not exist."));
    }
    if wiki
        .wikidata_ids(std::slice::from_ref(&title))
        .await?
        .contains_key(&title)
    {
        return Err("This article has been linked in the meantime.".into());
    }
    read(&settings, &instance_of, "info").await?;
    // The addition in brackets belongs in the title, not in the label.
    let label = crate::tidy::plain_name(&title);
    let site = settings.site();
    let mut d = json!({"labels": {"nl": {"language": "nl", "value": label}}, "sitelinks": {site.as_str(): {"site": site, "title": title}}, "claims": [statement("P31", &entity(&instance_of), None, None)]});
    if !description.trim().is_empty() {
        d["descriptions"] = json!({"nl": {"language": "nl", "value": description.trim()}});
    }
    let _slot = state.saving.lock().await;
    let v = saving(
        &state,
        &settings,
        &[
            ("action", "wbeditentity"),
            ("new", "item"),
            ("data", &d.to_string()),
            ("summary", "via WikiManitas"),
        ],
    )
    .await?;
    let id = v["entity"]["id"].as_str().unwrap_or("").to_string();
    // Without a number in the log: a new item cannot be reverted, only deleted on request.
    log(&state, &id, &format!("new item for {title}"), None)?;
    Ok(format!("{id}: new item created for {title}."))
}

/// Undoes one of your own edits on Wikidata.
#[tauri::command]
pub async fn wd_revert(state: State<'_, AppState>, id: i64) -> Res<String> {
    let settings = state.db().settings()?.as_main_account();
    if settings.testmode {
        return Err("Turn off test mode first to revert an edit.".into());
    }
    let (q, rev): (String, Option<i64>) = state
        .db()
        .0
        .query_row(
            "SELECT title,rev FROM publication WHERE id=?1 AND translation=-1 AND reverted=0",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|_| "This edit had already been reverted.")?;
    let rev = rev.ok_or("You cannot revert this edit here. Do it on Wikidata itself.")?;
    let _slot = state.saving.lock().await;
    let r = saving(
        &state,
        &settings,
        &[
            ("action", "edit"),
            ("title", &q),
            ("undo", &rev.to_string()),
            ("nocreate", "1"),
            ("summary", "Reverted own edit, via WikiManitas"),
        ],
    )
    .await;
    match r {
        Ok(v) if v["edit"]["result"] == "Success" => {}
        Ok(_) => {
            return Err(
                "Wikidata did not confirm the revert. Check the history of the item.".into(),
            )
        }
        Err(e) => {
            return Err(format!(
                "{q}: the revert failed, perhaps because of later edits. {e}"
            ))
        }
    }
    state
        .db()
        .0
        .execute("UPDATE publication SET reverted=1 WHERE id=?1", [id])
        .map_err(|e| e.to_string())?;
    Ok(format!("{q}: reverted."))
}

// ---------------------------------------------------------------- reading and building values

/// The first match in which group `n` is the name of a month, and which month that is.
fn in_words<'a>(r: &Regex, s: &'a str, n: usize) -> Option<(regex::Captures<'a>, u32)> {
    r.captures_iter(s)
        .find_map(|c| translate::month(&c[n]).map(|m| (c, m)))
}
/// First date in a text: year, month and day; zero is unknown.
pub(crate) fn date(s: &str) -> Option<(i32, u32, u32)> {
    static ISO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(\d{4})-(\d{2})-(\d{2})\b").unwrap());
    static FULL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?:\b(\d{1,2})(?:\.|er)?\s+(?:de\s+)?)?\b(\p{L}{3,})\s+(?:de\s+)?(\d{3,4})\b")
            .unwrap()
    });
    // May 3, 1950
    static AMERICAN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(\p{L}{3,})\s+(\d{1,2}),?\s+(\d{4})\b").unwrap());
    static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(\d{4})\b").unwrap());
    // "753 v.Chr." is not the year 753.
    static BEFORE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\d\s*(?:v\.?\s*chr\b|v\.?\s*c\.|b\.?\s*c\b|bce\b|voor christus|before christ)",
        )
        .unwrap()
    });
    if BEFORE.is_match(s) {
        return None;
    }
    let g = |c: &regex::Captures, n: usize| {
        c.get(n)
            .and_then(|x| x.as_str().parse::<u32>().ok())
            .unwrap_or(0)
    };
    let d = if let Some(c) = ISO.captures(s) {
        (g(&c, 1) as i32, g(&c, 2), g(&c, 3))
    } else if let Some((c, m)) = in_words(&FULL, s, 2) {
        (g(&c, 3) as i32, m, g(&c, 1))
    } else if let Some((c, m)) = in_words(&AMERICAN, s, 1) {
        (g(&c, 3) as i32, m, g(&c, 2))
    } else {
        (g(&YEAR.captures(s)?, 1) as i32, 0, 0)
    };
    chrono::NaiveDate::from_ymd_opt(d.0, d.1.max(1), d.2.max(1)).map(|_| d)
}
fn timevalue(s: &str) -> Res<Value> {
    let (j, m, d) = wditem::day(s)
        .or_else(|| date(s))
        .ok_or("This date is unreadable. Write for example 1950-05-03, 1950-05 or 1950.")?;
    // Before 1583 it is uncertain which calendar is meant.
    if j < 1583 {
        return Err(
            "Dates before 1583 are better added on Wikidata itself, with the right calendar."
                .into(),
        );
    }
    let p = if d > 0 {
        11
    } else if m > 0 {
        10
    } else {
        9
    };
    Ok(
        json!({"type": "time", "value": {"time": format!("+{j:04}-{m:02}-{d:02}T00:00:00Z"), "timezone": 0, "before": 0, "after": 0, "precision": p, "calendarmodel": "http://www.wikidata.org/entity/Q1985727"}}),
    )
}
/// Dutch number: 265.086 is a whole number, 12,5 has a decimal. An error when in doubt.
fn number(s: &str) -> Res<String> {
    static R: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(-?)(\d{1,3}(?:[. \u{a0}]\d{3})+|\d+)(?:,(\d+))?$").unwrap()
    });
    let c = R
        .captures(s.trim())
        .ok_or("This number is unreadable. Write for example 265.086 or 12,5.")?;
    let whole: String = c[2].chars().filter(char::is_ascii_digit).collect();
    Ok(format!(
        "{}{whole}{}",
        if &c[1] == "-" { "-" } else { "+" },
        c.get(3)
            .map_or(String::new(), |d| format!(".{}", d.as_str()))
    ))
}
/// A number that the user typed. To an English reader 265,086 is a whole number, so that is not guessed.
fn typed(s: &str) -> Res<String> {
    static DOUBT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^-?[1-9]\d{0,2},\d{3}$").unwrap());
    if DOUBT.is_match(s) {
        return wditem::amount(s);
    }
    number(s).or_else(|_| wditem::amount(s))
}
pub(crate) fn entity(q: &str) -> Value {
    json!({"type": "wikibase-entityid", "value": {"entity-type": "item", "id": q}})
}
/// Properties with a number without a unit; for others a missing unit would be a mistake.
const WITHOUT_UNIT: &[&str] = &[
    "P1082", "P1083", "P1092", "P1098", "P1101", "P1103", "P1104", "P1113", "P1114", "P1120",
    "P1128", "P1132", "P1174", "P1350", "P1351", "P1436", "P1538", "P2124", "P2196",
];
const UNIT: &[(&str, &str, &str)] = &[
    ("P2046", "Q712226", "km²"),
    ("P2044", "Q11573", "m"),
    ("P2048", "Q11573", "m"),
];
/// Images, a classification, an official website and identifiers speak for themselves and need no separate source.
pub(crate) fn without_source(p: &str, datatype: &str) -> bool {
    datatype == "external-id" || datatype == "commonsMedia" || ["P31", "P856", "P373"].contains(&p)
}

fn build_value(p: &str, datatype: &str, s: &str) -> Res<Value> {
    let s = s.trim();
    if s.is_empty() {
        return Err("Enter a value first.".into());
    }
    match datatype {
        "wikibase-item" if wikidata::is_item(s) => Ok(entity(s)),
        "wikibase-item" => Err("Choose an item from the list.".into()),
        "time" => timevalue(s),
        "quantity" => {
            let unit = if WITHOUT_UNIT.contains(&p) {
                "1".to_string()
            } else {
                UNIT.iter()
                    .find(|e| e.0 == p)
                    .map(|e| format!("http://www.wikidata.org/entity/{}", e.1))
                    .ok_or("This property needs a unit. Add it on Wikidata itself.")?
            };
            Ok(json!({"type": "quantity", "value": {"amount": typed(s)?, "unit": unit}}))
        }
        "url" if url::Url::parse(s).is_ok_and(|u| matches!(u.scheme(), "http" | "https")) => {
            Ok(json!({"type": "string", "value": s}))
        }
        "url" => Err("This is not a web address.".into()),
        "commonsMedia" => Ok(
            json!({"type": "string", "value": s.split_once(':').filter(|x| ["bestand", "file", "afbeelding", "image"].contains(&x.0.trim().to_lowercase().as_str())).map_or(s, |x| x.1).trim().replace('_', " ")}),
        ),
        "string" | "external-id" => Ok(json!({"type": "string", "value": s})),
        "monolingualtext" => {
            Ok(json!({"type": "monolingualtext", "value": {"text": s, "language": "nl"}}))
        }
        _ => Err("The app cannot add this kind of value. Do it on Wikidata itself.".into()),
    }
}
pub(crate) fn snak(p: &str, w: &Value) -> Value {
    json!({"snaktype": "value", "property": p, "datavalue": w})
}
/// Statement with an optional date and source (address and title).
fn statement(p: &str, w: &Value, when: Option<&Value>, source: Option<(&str, &str)>) -> Value {
    let mut c = json!({"mainsnak": snak(p, w), "type": "statement", "rank": "normal"});
    if let Some(d) = when {
        c["qualifiers"] = json!({"P585": [snak("P585", d)]});
    }
    if let Some((url, title)) = source {
        let mut s = json!({"P854": [snak("P854", &json!({"type": "string", "value": url}))]});
        if !title.trim().is_empty() {
            // The language of the source is unknown; "und" says so honestly.
            s["P1476"] = json!([snak(
                "P1476",
                &json!({"type": "monolingualtext", "value": {"text": title.trim().chars().take(250).collect::<String>(), "language": "und"}})
            )]);
        }
        c["references"] = json!([{"snaks": s}]);
    }
    c
}

#[derive(Serialize)]
pub struct Property {
    p: String,
    name: String,
    datatype: String,
    /// Unit the app adds, or empty.
    unit: String,
    source_needed: bool,
}
async fn property(settings: &Settings, p: &str, language: &str) -> Res<Property> {
    if !(p.len() > 1 && p.starts_with('P') && p[1..].bytes().all(|b| b.is_ascii_digit())) {
        return Err("First choose a property.".into());
    }
    let e = wikidata::entities(
        &wikidata::client(settings)?,
        &[p.to_string()],
        "labels|datatype",
        "",
        language,
    )
    .await?
    .remove(p)
    .ok_or("First choose a property.")?;
    let datatype = e["datatype"].as_str().unwrap_or("").to_string();
    let name = crate::wditem::best(&e, "labels", language);
    Ok(Property {
        name,
        unit: UNIT.iter().find(|e| e.0 == p).map_or("", |e| e.2).into(),
        source_needed: !without_source(p, &datatype),
        p: p.into(),
        datatype,
    })
}
#[tauri::command]
pub async fn wd_property(
    state: State<'_, AppState>,
    p: String,
    language: Option<String>,
) -> Res<Property> {
    let settings = state.db().settings()?;
    property(&settings, &p, language.as_deref().unwrap_or("nl")).await
}

/// A source has to be a web address, and not a wiki of Wikimedia itself. Without an address there is nothing to check.
pub(crate) fn check_source(url: &str) -> Res<()> {
    if !url.is_empty() {
        let u = url::Url::parse(url)
            .ok()
            .filter(|u| matches!(u.scheme(), "http" | "https"))
            .ok_or("The source is not a web address.")?;
        let h = u.host_str().unwrap_or("").to_lowercase();
        if ["wikipedia.org", "wikidata.org"]
            .iter()
            .any(|x| h == *x || h.ends_with(&format!(".{x}")))
        {
            return Err(
                "Wikipedia and Wikidata are not sources. Use the source given in the article."
                    .into(),
            );
        }
    }
    Ok(())
}
/// The date that a statement on Wikidata holds for, or empty.
fn day_from(c: &Value) -> String {
    c["qualifiers"]["P585"][0]["datavalue"]
        .get("value")
        .map(wikidata::time_raw)
        .unwrap_or_default()
}
/// The first values that are on Wikidata already, to show.
async fn existing(settings: &Settings, er: &[&Value]) -> Res<Vec<String>> {
    let ids: Vec<String> = er
        .iter()
        .map(|c| wikidata::raw(&c["mainsnak"]["datavalue"]))
        .filter(|r| wikidata::is_item(r))
        .take(50)
        .collect();
    let names = if ids.is_empty() {
        HashMap::new()
    } else {
        wikidata::entities(&wikidata::client(settings)?, &ids, "labels", "", "nl").await?
    };
    Ok(er
        .iter()
        .take(5)
        .map(|c| {
            let r = wikidata::raw(&c["mainsnak"]["datavalue"]);
            let n = names
                .get(&r)
                .map(|x| wditem::best(x, "labels", "nl"))
                .filter(|n| !n.is_empty())
                .unwrap_or(r);
            let d = day_from(c);
            if d.is_empty() {
                n
            } else {
                format!("{n} ({d})")
            }
        })
        .collect())
}

const AL_EEN: &str = "There is already another value: ";
/// Adds one statement, with a source. Existing statements stay.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn wd_add(
    state: State<'_, AppState>,
    id: String,
    p: String,
    value: String,
    when: String,
    source_url: String,
    source_title: String,
    also: bool,
    priority: bool,
) -> Res<String> {
    let settings = state.db().settings()?.as_main_account();
    if !wikidata::is_item(&id) {
        return Err("First choose an item.".into());
    }
    let e = property(&settings, &p, "nl").await?;
    let w = build_value(&p, &e.datatype, &value)?;
    let point = if when.trim().is_empty() {
        None
    } else {
        Some(timevalue(&when)?)
    };
    let url = source_url.trim();
    if url.is_empty() && e.source_needed {
        return Err("Give a source. Without a source nobody can check this value.".into());
    }
    check_source(url)?;
    if priority && point.is_none() {
        return Err("Enter from when the value applies before giving it priority.".into());
    }
    let _slot = state.saving.lock().await;
    let item = read(&settings, &id, "info|claims").await?;
    let er: Vec<&Value> = item["claims"][&p]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["rank"] != "deprecated" && c["mainsnak"]["snaktype"] == "value")
        .collect();
    let (updated, day) = (
        wikidata::raw(&w),
        point
            .as_ref()
            .map(|d| wikidata::time_raw(&d["value"]))
            .unwrap_or_default(),
    );
    if er.iter().any(|c| {
        equal(&updated, &wikidata::raw(&c["mainsnak"]["datavalue"]))
            && (day.is_empty() || day_from(c) == day)
    }) {
        return Err("This value is already on Wikidata.".into());
    }
    if !er.is_empty() && !also {
        let show = existing(&settings, &er).await?;
        return Err(format!(
            "{AL_EEN}{}. Only add one if both are correct.",
            show.join(", ")
        ));
    }
    if settings.testmode {
        return Ok(format!("Test mode: {id} was not changed."));
    }
    let c = statement(
        &p,
        &w,
        point.as_ref(),
        (!url.is_empty()).then_some((url, source_title.as_str())),
    );
    let claims = if priority {
        with_priority(c, &er)
    } else {
        vec![c]
    };
    edit(
        &state,
        &settings,
        &id,
        item["lastrevid"].as_i64().unwrap_or(0),
        &json!({"claims": claims}),
        &format!("{} ({p}): {value}", e.name),
        "via WikiManitas",
    )
    .await?;
    if !priority && er.iter().any(|c| c["rank"] == "preferred") {
        return Ok(format!("{id}: saved on Wikidata. Another value still has priority there; change the rank on Wikidata itself if the new one applies."));
    }
    Ok(format!("{id}: saved on Wikidata."))
}
/// The new value gets priority; whatever had it becomes normal again. The old values, with their sources, stay.
fn with_priority(mut c: Value, er: &[&Value]) -> Vec<Value> {
    c["rank"] = json!("preferred");
    er.iter()
        .filter(|x| x["rank"] == "preferred")
        .map(|x| {
            let mut x = (*x).clone();
            x["rank"] = json!("normal");
            x
        })
        .chain([c])
        .collect()
}
pub(crate) fn equal(a: &str, b: &str) -> bool {
    a == b
        || matches!((a.parse::<f64>(), b.parse::<f64>()), (Ok(x), Ok(y)) if x == y && a.len() < 16)
}

// ---------------------------------------------------------------- comparing an infobox

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SourceUrl {
    pub url: String,
    pub title: String,
}
#[derive(Serialize)]
pub struct ListRow {
    param: String,
    label: String,
    p: String,
    name: String,
    datatype: String,
    /// Readable value from the article.
    article: String,
    /// Item of the first link, if the property asks for an item.
    q: String,
    sources: Vec<SourceUrl>,
    values: Vec<Fact>,
    choice: Vec<usize>,
    /// same, different, only_article, only_wikidata or unreadable
    outcome: String,
}
#[derive(Serialize)]
pub struct Comparison {
    id: String,
    /// Place of the infobox in the text, in UTF-16. Both zero: no infobox.
    begin: usize,
    end: usize,
    template: String,
    rows: Vec<ListRow>,
    sources: Vec<SourceUrl>,
}

/// Web sources from footnotes, without duplicates.
pub fn sources(t: &str) -> Vec<SourceUrl> {
    static REF: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?is)<ref\b[^>/]*(?:/[^>/]+)*>(.*?)</ref\s*>").unwrap());
    static LINK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"\[?(https?://[^\s\]|<>"{}]+)(?: ([^\]\n]+)\])?"#).unwrap());
    let mut seen = BTreeSet::new();
    REF.captures_iter(t)
        .filter_map(|c| {
            let r = c.get(1)?.as_str();
            let s = templates::every(r).into_iter().next();
            let field = |names: &[&str]| {
                s.as_ref()
                    .and_then(|s| {
                        s.params.iter().rfind(|p| {
                            names.contains(&p.name.to_lowercase().as_str())
                                && !r[p.after_is.unwrap_or(p.begin)..p.end].trim().is_empty()
                        })
                    })
                    .map(|p| r[p.after_is.unwrap_or(p.begin)..p.end].trim().to_string())
                    .unwrap_or_default()
            };
            let (url, title) = match field(&["url"]) {
                u if u.starts_with("http") => (u, field(&["titel", "title"])),
                _ => {
                    let l = LINK.captures(r)?;
                    (
                        l[1].to_string(),
                        l.get(2).map_or(String::new(), |x| x.as_str().into()),
                    )
                }
            };
            (!url.contains(".wikipedia.org") && seen.insert(url.clone())).then(|| SourceUrl {
                url,
                title: readable(&title),
            })
        })
        .take(60)
        .collect()
}
/// Wikitext as plain text: without footnotes, templates and markup.
fn readable(t: &str) -> String {
    static LINK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\[\[(?:[^\]|]*\|)?([^\]|]*)\]\]").unwrap());
    static BR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<br\s*/?>").unwrap());
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
    let m = scan::mask(t);
    let s: String = t
        .char_indices()
        .filter(|(i, _)| !m[*i])
        .map(|x| x.1)
        .collect();
    let s = LINK
        .replace_all(&BR.replace_all(&s, ", "), "$1")
        .replace("'''", "")
        .replace("''", "")
        .replace("&nbsp;", " ")
        .replace('\u{a0}', " ");
    TAG.replace_all(&s, "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches([',', ' '])
        .into()
}
fn first_number(s: &str) -> Option<f64> {
    static R: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"-?\d{1,3}(?:[. ]\d{3})+(?:,\d+)?|-?\d+(?:[.,]\d+)?").unwrap()
    });
    number(R.find(s)?.as_str()).ok()?.parse().ok()
}
/// Does the value from the infobox match what Wikidata has as current?
fn matches(datatype: &str, wiki: &str, w: &[&Fact]) -> bool {
    let plain = readable(wiki);
    let (low, targets) = (plain.to_lowercase(), translate::link_targets(wiki));
    let file = |s: &str| {
        s.rsplit(':')
            .next()
            .unwrap_or(s)
            .trim()
            .replace('_', " ")
            .to_lowercase()
    };
    let address = |s: &str| {
        s.trim()
            .to_lowercase()
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_start_matches("www.")
            .trim_end_matches('/')
            .to_string()
    };
    match datatype {
        "time" => date(&plain).is_some_and(|(j, m, d)| {
            w.iter().any(|x| {
                // Compare down to the coarser of the two: 1950 fits 3 May 1950.
                let r: Vec<u32> = x.raw.split('-').filter_map(|y| y.parse().ok()).collect();
                r.first() == Some(&(j as u32))
                    && r.get(1).is_none_or(|y| m == 0 || *y == m)
                    && r.get(2).is_none_or(|y| d == 0 || *y == d)
            })
        }),
        "quantity" => first_number(&plain).is_some_and(|g| {
            w.iter().any(|x| {
                x.raw
                    .parse::<f64>()
                    .is_ok_and(|y| (y - g).abs() < 1e-9 * y.abs().max(1.0))
            })
        }),
        // All current items must be mentioned.
        "wikibase-item" => w.iter().all(|x| {
            let target = x
                .wiki
                .trim_start_matches("[[")
                .split(['|', ']'])
                .next()
                .unwrap_or("");
            (x.wiki.starts_with("[[") && targets.contains(target))
                || (!x.text.is_empty()
                    && !wikidata::is_item(&x.text)
                    && low.contains(&x.text.to_lowercase()))
        }),
        "commonsMedia" => w.iter().any(|x| {
            file(
                wiki.trim_matches(['[', ']'])
                    .split('|')
                    .next()
                    .unwrap_or(""),
            ) == file(&x.raw)
        }),
        "url" => {
            let l = wiki.to_lowercase();
            w.iter().any(|x| l.contains(&address(&x.raw)))
        }
        // "12" is not in "1234".
        _ => w.iter().any(|x| {
            let raw = x.raw.to_lowercase();
            let part = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
            low.match_indices(&raw).any(|(i, _)| {
                !part(low[..i].chars().next_back()) && !part(low[i + raw.len()..].chars().next())
            })
        }),
    }
}

/// An infobox is not always called that; then the first template with at least three recognised fields counts.
fn infobox(every: &[templates::Template]) -> Option<&templates::Template> {
    let known = |s: &templates::Template| {
        s.params
            .iter()
            .filter(|p| !templatehelp::property(&p.name).is_empty())
            .count()
    };
    every
        .iter()
        .find(|s| s.name.to_lowercase().contains("infobox"))
        .or_else(|| {
            every
                .iter()
                .find(|s| !s.name.starts_with("Citeer") && known(s) >= 3)
        })
}
/// Name, label and value of the fields in the article, plus fields the template has but that are missing here.
async fn fields(
    settings: &Settings,
    sj: &templates::Template,
    text: &str,
) -> Vec<(String, String, String)> {
    let mut fields: Vec<(String, String, String)> = sj
        .params
        .iter()
        .filter_map(|p| {
            Some((
                p.name.clone(),
                p.name.clone(),
                text[p.after_is?..p.end].trim().to_string(),
            ))
        })
        .collect();
    if let Ok(info) = templatehelp::fetch(settings, &sj.name).await {
        for v in &info.fields {
            if let Some(x) = fields
                .iter_mut()
                .find(|x| x.0 == v.name || v.aliases.contains(&x.0))
            {
                if !v.label.is_empty() {
                    x.1 = v.label.clone();
                }
            } else if info.documented && !v.outdated {
                fields.push((
                    v.name.clone(),
                    if v.label.is_empty() {
                        v.name.clone()
                    } else {
                        v.label.clone()
                    },
                    String::new(),
                ));
            }
        }
    }
    fields
}
/// The fields that belong to a property on Wikidata, with that property.
fn with_property(fields: Vec<(String, String, String)>, item: &wikidata::Item) -> Vec<Field> {
    let mut row = vec![];
    for (n, l, v) in fields {
        let ps = templatehelp::property(&n);
        // If the field has several properties, take the one the item has.
        let Some(p) = ps
            .iter()
            .find(|p| item.statements.iter().any(|u| u.p == **p))
            .or(if v.is_empty() { None } else { ps.first() })
        else {
            continue;
        };
        if *p != "P625" {
            row.push((n, l, v, *p));
        }
    }
    row
}
/// Name, label and value of a field in the article, and its property on Wikidata.
type Field = (String, String, String, &'static str);
fn datatype(props: &HashMap<String, Value>, p: &str) -> String {
    props
        .get(p)
        .and_then(|e| e["datatype"].as_str())
        .unwrap_or("")
        .to_string()
}
/// `qs` are the items of the articles that the fields link to.
fn list_row(
    (param, label, v, p): Field,
    item: &wikidata::Item,
    props: &HashMap<String, Value>,
    qs: &HashMap<String, String>,
) -> ListRow {
    let u = item.statements.iter().find(|u| u.p == p);
    let (values, choice) = u.map_or((vec![], vec![]), |u| (u.values.clone(), u.choice.clone()));
    let now: Vec<&Fact> = if choice.is_empty() {
        values.iter().collect()
    } else {
        choice.iter().filter_map(|k| values.get(*k)).collect()
    };
    let (dt, plain) = (datatype(props, p), readable(&v));
    let outcome = outcome(&dt, &v, &plain, &now);
    ListRow {
        q: first_link(&v)
            .and_then(|l| qs.get(&l).cloned())
            .unwrap_or_default(),
        sources: sources(&v),
        article: if plain.is_empty() { v } else { plain },
        name: props
            .get(p)
            .map(|e| wikidata::text(e, "labels", "nl"))
            .filter(|n| !n.is_empty())
            .unwrap_or(p.into()),
        param,
        label,
        p: p.into(),
        datatype: dt,
        values,
        choice,
        outcome: outcome.into(),
    }
}
/// `v` is the wikitext in the article and `plain` the same without markup; `now` is what Wikidata has.
fn outcome(datatype: &str, v: &str, plain: &str, now: &[&Fact]) -> &'static str {
    if v.is_empty() {
        "only_wikidata"
    } else if now.is_empty() {
        if plain.is_empty() {
            "unreadable"
        } else {
            "only_article"
        }
    } else if matches(datatype, v, now) {
        "same"
    } else if plain.is_empty() {
        "unreadable"
    } else {
        "different"
    }
}

/// Puts every recognised field of the infobox next to the item. Only reads.
#[tauri::command]
pub async fn wd_compare(
    s: State<'_, AppState>,
    title: String,
    id: String,
    text: String,
) -> Res<Comparison> {
    let settings = s.db().settings()?;
    let wiki = Wiki::new(&settings.api_url, &settings.user)?;
    let id = if wikidata::is_item(&id) {
        id
    } else {
        wiki.wikidata_ids(std::slice::from_ref(&title))
            .await?
            .remove(&title)
            .ok_or("This article is not linked to Wikidata yet.")?
    };
    let every = templates::every(&text);
    let Some(sj) = infobox(&every) else {
        return Ok(Comparison {
            id,
            begin: 0,
            end: 0,
            template: String::new(),
            rows: vec![],
            sources: sources(&text),
        });
    };
    let c = wikidata::client(&settings)?;
    let item = wikidata::fetch_item(&c, &id, &settings.site(), "nl").await?;
    let fields = fields(&settings, sj, &text).await;
    let row = with_property(fields, &item);
    let ps: Vec<String> = row
        .iter()
        .map(|r| r.3.to_string())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let props = if ps.is_empty() {
        HashMap::new()
    } else {
        wikidata::entities(&c, &ps, "labels|datatype", "", "nl").await?
    };
    let targets: Vec<String> = row
        .iter()
        .filter(|r| datatype(&props, r.3) == "wikibase-item")
        .filter_map(|r| first_link(&r.2))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .take(50)
        .collect();
    let qs = if targets.is_empty() {
        HashMap::new()
    } else {
        wiki.wikidata_ids(&targets).await?
    };
    let rows = row
        .into_iter()
        .map(|r| list_row(r, &item, &props, &qs))
        .collect();
    let u16 = |b: usize| text[..b].encode_utf16().count();
    Ok(Comparison {
        id,
        begin: u16(sj.begin),
        end: u16(sj.end),
        template: sj.name.clone(),
        rows,
        sources: sources(&text),
    })
}
fn first_link(v: &str) -> Option<String> {
    static L: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[([^\]|#:]+)").unwrap());
    Some(L.captures(v)?[1].trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_and_dates() {
        for (a, b) in [
            ("265.086", "+265086"),
            ("1 234 567", "+1234567"),
            ("12,5", "+12.5"),
            ("-3", "-3"),
            ("1.234", "+1234"),
        ] {
            assert_eq!(number(a).unwrap(), b);
        }
        // A point as a decimal separator is ambiguous: better an error than a factor of a thousand.
        for a in ["12.5", "1,234,567", "ca. 5", "", "1.23.456"] {
            assert!(number(a).is_err(), "{a}");
        }
        assert_eq!(
            (
                date("Gent, 3 mei 1950"),
                date("mei 1950"),
                date("in 1950"),
                date("2024-02-30"),
                date("x")
            ),
            (
                Some((1950, 5, 3)),
                Some((1950, 5, 0)),
                Some((1950, 0, 0)),
                None,
                None
            )
        );
        let t = timevalue("mei 1950").unwrap();
        assert_eq!(
            (
                t["value"]["time"].as_str(),
                t["value"]["precision"].as_i64()
            ),
            (Some("+1950-05-00T00:00:00Z"), Some(10))
        );
        assert!(timevalue("3 mei 1302").is_err());
        for s in [
            "3 May 1950",
            "May 3, 1950",
            "3. Mai 1950",
            "3 de mayo de 1950",
            "born 3 maggio 1950",
        ] {
            assert_eq!(date(s), Some((1950, 5, 3)), "{s}");
        }
        for t in ["21 april 753 v.Chr.", "2500 v. Chr.", "1200 BC", "1200 BCE"] {
            assert_eq!(date(t), None, "{t}");
        }
        assert_eq!(date("Gent 1950, mei 1951"), Some((1951, 5, 0)));
        assert_eq!(timevalue("1950-05").unwrap()["value"]["precision"], 10);
        assert_eq!(typed("265.086").unwrap(), "+265086");
        assert_eq!(typed("12.5").unwrap(), "+12.5");
        assert_eq!(typed("0,125").unwrap(), "+0.125");
        assert!(typed("265,086").unwrap_err().contains("265086"));
    }
    #[test]
    fn values_building() {
        assert!(
            build_value("P19", "wikibase-item", "Gent").is_err()
                && build_value("P2067", "quantity", "5").is_err()
                && build_value("P625", "globe-coordinate", "1").is_err()
                && build_value("P856", "url", "javascript:x").is_err()
        );
        assert!(
            build_value("P2046", "quantity", "156,2").unwrap()["value"]["unit"]
                .as_str()
                .unwrap()
                .ends_with("Q712226")
        );
        assert_eq!(
            build_value("P18", "commonsMedia", "Bestand:Gent_1.jpg").unwrap()["value"],
            "Gent 1.jpg"
        );
        let c = statement(
            "P1082",
            &build_value("P1082", "quantity", "265.086").unwrap(),
            Some(&timevalue("2024").unwrap()),
            Some(("https://a.be", "Title")),
        );
        assert_eq!(c["mainsnak"]["datavalue"]["value"]["amount"], "+265086");
        assert_eq!(
            c["references"][0]["snaks"]["P854"][0]["datavalue"]["value"],
            "https://a.be"
        );
        assert_eq!(
            c["qualifiers"]["P585"][0]["datavalue"]["value"]["precision"],
            9
        );
    }
    #[test]
    fn comparing() {
        let w = |raw: &str, text: &str, wiki: &str| Fact {
            raw: raw.into(),
            text: text.into(),
            wiki: wiki.into(),
            ..Default::default()
        };
        let (d, g, q) = (
            w("1950-05-03", "", ""),
            w("265086", "", ""),
            w("Q1", "Gent", "[[Gent (stad)|Gent]]"),
        );
        assert!(
            matches("time", "[[Gent]], [[3 mei]] [[1950]]", &[&d])
                && matches("time", "1950", &[&d])
                && !matches("time", "4 mei 1950", &[&d])
                && !matches("time", "unknown", &[&d])
        );
        assert!(
            matches("quantity", "265.086 (1 januari 2024)<ref>9</ref>", &[&g])
                && !matches("quantity", "265.087", &[&g])
        );
        assert!(
            matches("wikibase-item", "[[Gent (stad)|De stad]]", &[&q])
                && matches("wikibase-item", "gent", &[&q])
                && !matches("wikibase-item", "[[Brugge]]", &[&q])
        );
        assert!(
            !matches(
                "wikibase-item",
                "[[Gent]]",
                &[&q, &w("Q2", "Brugge", "Brugge")]
            ),
            "one of two is not enough"
        );
        assert!(
            matches(
                "commonsMedia",
                "[[Bestand:A_b.jpg|200px]]",
                &[&w("A b.jpg", "", "")]
            ) && matches(
                "url",
                "[https://www.gent.be/ site]",
                &[&w("http://gent.be", "", "")]
            )
        );
    }
    #[test]
    fn sources_out_footnotes() {
        let b = sources("a<ref>{{Citeer web |url=https://a.be |title= |titel=Een ''A''}}</ref><ref name=\"x\">[https://b.be/1 B een]</ref><ref name=\"x\" /><ref name=\"y/2\">https://c.be</ref><ref>Boek</ref><ref>[https://nl.wikipedia.org/wiki/X x]</ref><ref>{{Citeer web|url=https://a.be}}</ref>");
        assert_eq!(
            b.iter()
                .map(|b| format!("{}={}", b.url, b.title))
                .collect::<Vec<_>>(),
            [
                "https://a.be=Een A",
                "https://b.be/1=B een",
                "https://c.be="
            ]
        );
    }
    #[test]
    fn priority() {
        let (a, b) = (
            json!({"id": "Q1$a", "rank": "preferred", "references": [1]}),
            json!({"id": "Q1$b", "rank": "normal"}),
        );
        let r = with_priority(json!({"rank": "normal", "x": 1}), &[&a, &b]);
        assert_eq!(
            r,
            [
                json!({"id": "Q1$a", "rank": "normal", "references": [1]}),
                json!({"rank": "preferred", "x": 1})
            ]
        );
    }
    #[test]
    fn same_value() {
        assert!(
            equal("+5".trim_start_matches('+'), "5.0")
                && equal("Q1", "Q1")
                && !equal("Q1", "Q2")
                && !equal("5", "6")
        );
    }
}
