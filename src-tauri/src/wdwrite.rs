//! Writing to Wikidata, each time after a click, and comparing an infobox with the item.
use crate::error::Kind;
use crate::{
    db::Settings,
    scan,
    state::AppState,
    templatehelp, templates, translate, wditem, wdlang,
    wdtime::{self, When},
    wiki::Wiki,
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
    if matches!(&r, Err(e) if e.is(Kind::SessionExpired)) {
        state.session.lock().await.clear();
        r = state.logged_in(&j).await?.with_token(params).await;
    }
    r
}
fn log(
    state: &AppState,
    settings: &Settings,
    id: &str,
    summary: &str,
    rev: Option<i64>,
) -> Res<()> {
    state
        .db()
        .0
        .execute(
            "INSERT INTO publication(translation,title,summary,rev,account) VALUES(-1,?1,?2,?3,?4)",
            rusqlite::params![id, summary, rev, crate::preferences::account(settings)],
        )
        .map(|_| ())
        .map_err(|e| format!("Database: {e}").into())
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
    let (rev_text, data) = (rev.to_string(), data.to_string());
    let mut params = vec![
        ("action", "wbeditentity"),
        ("id", id),
        ("baserevid", &rev_text),
        ("data", &data),
        ("summary", summary),
    ];
    // Edits by hand never have it: see `as_main_account`.
    if settings.botflag {
        params.push(("bot", "1"));
    }
    let v = saving(state, settings, &params).await?;
    log(
        state,
        settings,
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
            ("languages", &wdlang::chain(wdlang::of(settings)).join("|")),
        ])
        .await?;
    let e = v["entities"][id].clone();
    if e.get("missing").is_some() || !e.is_object() {
        Err(format!("Item {id} does not exist on Wikidata.").into())
    } else {
        Ok(e)
    }
}

/// The entry in a Wiktionary is about a word, and those have no items. Its categories and help pages do.
fn without_items(settings: &Settings, title: &str) -> Res<()> {
    if settings.host().ends_with(".wiktionary.org") && !title.contains(':') {
        return Err("Words in a Wiktionary do not have items on Wikidata.".into());
    }
    Ok(())
}
/// What the log calls a label or description in this language.
fn logged(what: &str, language: &str) -> String {
    match language {
        "nl" => format!("Dutch {what}"),
        l => format!("{what} ({l})"),
    }
}

/// One edit on Wikidata, after a click: `label`, `description` or `connection` (the title of the article).
/// `was` is what the user saw; if something else is there by now, nothing is overwritten.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn wd_set(
    state: State<'_, AppState>,
    wiki: String,
    id: String,
    what: String,
    value: String,
    was: String,
    ai: Option<bool>,
) -> Res<String> {
    let settings = state.db().settings()?.for_wiki(&wiki)?.as_main_account();
    let language = wdlang::of(&settings);
    let w = value.trim();
    if !wikidata::is_item(&id) || w.is_empty() {
        return Err("Enter a value first.".into());
    }
    if w.chars().count() > 250 {
        return Err("Wikidata accepts at most 250 characters.".into());
    }
    if what == "connection" {
        without_items(&settings, w)?;
    }
    if settings.testmode {
        return Ok(format!("Test mode: {id} was not changed."));
    }
    let site = settings.site();
    let _slot = state.saving.lock().await;
    let e = read(&settings, &id, "info|labels|descriptions|sitelinks").await?;
    let (now, data, name) = match what.as_str() {
        "label" => (
            wikidata::own_label(&e, language),
            json!({"labels": {language: {"language": language, "value": w}}}),
            logged("label", language),
        ),
        "description" => (
            wikidata::text(&e, "descriptions", language),
            json!({"descriptions": {language: {"language": language, "value": w}}}),
            logged("description", language),
        ),
        "connection" => (
            e["sitelinks"][&site]["title"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            json!({"sitelinks": {site.as_str(): {"site": site, "title": w}}}),
            "link to".into(),
        ),
        _ => return Err("Unknown edit".into()),
    };
    if now == w {
        return Err(format!("This is already on Wikidata: {w}").into());
    }
    if now != was {
        return Err(format!("Wikidata now shows something else: {now}. Nothing was overwritten; check the article again.").into());
    }
    edit(
        &state,
        &settings,
        &id,
        e["lastrevid"].as_i64().unwrap_or(0),
        &data,
        &format!("{name}: {w}"),
        wditem::summary(ai),
    )
    .await?;
    Ok(format!("{id}: saved on Wikidata."))
}

/// Four Wikipedias that may have an article with the same title. For Wikivoyage and the like, first that of the same language.
fn others(settings: &Settings) -> String {
    let (host, own) = (settings.real_host(), settings.site());
    let mut all: Vec<String> = ["enwiki", "dewiki", "frwiki", "eswiki", "nlwiki"]
        .map(String::from)
        .into();
    if !host.ends_with(".wikipedia.org") && !host.ends_with(".wikimedia.org") {
        let same = format!("{}wiki", settings.prefix().replace('-', "_"));
        all.retain(|s| *s != same);
        all.insert(0, same);
    }
    all.retain(|s| *s != own);
    all.truncate(4);
    all.join("|")
}
/// Possible existing items for an article without a link: by name in two languages, and through the same title on other Wikipedias.
#[tauri::command]
pub async fn wd_candidates(
    state: State<'_, AppState>,
    wiki: String,
    title: String,
) -> Res<Vec<Candidate>> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let own = wdlang::of(&settings);
    let c = wikidata::client(&settings)?;
    let name = crate::tidy::plain_name(&title).to_string();
    let mut out: Vec<Candidate> = vec![];
    let v = c
        .query(&[
            ("action", "wbgetentities"),
            ("sites", &others(&settings)),
            ("titles", &title),
            ("props", "labels|descriptions|sitelinks"),
            ("languages", &wdlang::chain(own).join("|")),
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
        // If it is already linked to another article of this wiki, this cannot be the one.
        if e["sitelinks"].get(settings.site().as_str()).is_some() {
            continue;
        }
        out.push(Candidate {
            id: e["id"].as_str().unwrap_or("").into(),
            label: wikidata::named(e, "labels", own),
            description: wikidata::named(e, "descriptions", own),
        });
    }
    for language in [own, "en"].iter().take(if own == "en" { 1 } else { 2 }) {
        let v = c
            .query(&[
                ("action", "wbsearchentities"),
                ("search", &name),
                ("language", language),
                ("uselang", own),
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
    wiki: String,
    title: String,
    description: String,
    instance_of: String,
) -> Res<String> {
    let settings = state.db().settings()?.for_wiki(&wiki)?.as_main_account();
    let language = wdlang::of(&settings);
    without_items(&settings, &title)?;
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
        return Err(format!("The page {title} does not exist.").into());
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
    let mut d = json!({"labels": {language: {"language": language, "value": label}}, "sitelinks": {site.as_str(): {"site": site, "title": title}}, "claims": [statement("P31", &entity(&instance_of), None, None)]});
    if !description.trim().is_empty() {
        d["descriptions"] = json!({language: {"language": language, "value": description.trim()}});
    }
    let _slot = state.saving.lock().await;
    let v = saving(
        &state,
        &settings,
        &[
            ("action", "wbeditentity"),
            ("new", "item"),
            ("data", &d.to_string()),
            ("summary", ""),
        ],
    )
    .await?;
    let id = v["entity"]["id"].as_str().unwrap_or("").to_string();
    // Without a number in the log: a new item cannot be reverted, only deleted on request.
    log(
        &state,
        &settings,
        &id,
        &format!("new item for {title}"),
        None,
    )?;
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
            ("summary", "Reverted own edit"),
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
            return Err(
                format!("{q}: the revert failed, perhaps because of later edits. {e}").into(),
            )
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
        Regex::new(
            r"(?:\b(\d{1,2})(?:\.?[º°]|\.|er)?\s+(?:de\s+)?)?\b(\p{L}{3,})\s+(?:de\s+)?(\d{3,4})\b",
        )
        .unwrap()
    });
    // May 3, 1950
    static AMERICAN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(\p{L}{3,})\s+(\d{1,2}),?\s+(\d{4})\b").unwrap());
    static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(\d{4})\b").unwrap());
    // 1950年5月3日; 1950年代 is a decade.
    static ASIAN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(\d{3,4})年(?:\s*(\d{1,2})月(?:(\d{1,2})日)?|[^代\d]|$)").unwrap()
    });
    // "753 v.Chr." is not the year 753.
    static BEFORE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\d\s*(?:v\.?\s*chr\b|v\.?\s*c\.|b\.?\s*c\b|bce\b|voor christus|before christ|av\.?\s*j|a\.\s*c\.|p\.\s*n\.\s*e|f\.\s*kr|до\s+н|ق\.\s?م|(?-i:SM)\b)|前\s*\d+年",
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
    } else if let Some(c) = ASIAN.captures(s) {
        (g(&c, 1) as i32, g(&c, 2), g(&c, 3))
    } else if let Some((c, m)) = in_words(&FULL, s, 2) {
        (g(&c, 3) as i32, m, g(&c, 1))
    } else if let Some((c, m)) = in_words(&AMERICAN, s, 1) {
        (g(&c, 3) as i32, m, g(&c, 2))
    } else {
        (g(&YEAR.captures(s)?, 1) as i32, 0, 0)
    };
    crate::days::of(d.0, d.1.max(1), d.2.max(1)).map(|_| d)
}
/// 17.11.1988, with the day first in every language that writes it with full stops.
fn dotted(s: &str) -> Option<(i32, u32, u32)> {
    static R: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\s*(\d{1,2})\.\s?(\d{1,2})\.\s?(\d{4})\b").unwrap());
    let c = R.captures(s)?;
    let n = |i: usize| c[i].parse::<u32>().ok();
    let (y, m, d) = (n(3)? as i32, n(2)?, n(1)?);
    crate::days::of(y, m, d).map(|_| (y, m, d))
}
/// The first date in a text of this language. Outside Dutch, a date that the app reads only in part counts as unreadable.
fn date_in(s: &str, language: &str) -> Option<(i32, u32, u32)> {
    static PART: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d[./-]\d").unwrap());
    static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\d{4}\s*$").unwrap());
    static ISO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\s*\d{4}-\d{2}(?:-\d{2})?\s*$").unwrap());
    if language == "nl" {
        return date(s);
    }
    if YEAR.is_match(s) || ISO.is_match(s) {
        return wditem::day(s);
    }
    dotted(s).or_else(|| {
        // In another language, a word can be the name of another month.
        date(s).filter(|d| wdlang::reads_dates(language) && (d.1 > 0 || !PART.is_match(s)))
    })
}
/// The date in a template such as {{birth date|1950|5|3}} or {{fecha|3|5|1950}}.
fn date_of_template(v: &str, language: &str) -> Option<(i32, u32, u32)> {
    let number = |x: &str| x.parse::<u32>().ok();
    let month = |x: &str| number(x).or_else(|| translate::month(x));
    templates::every(v).iter().find_map(|s| {
        let nameless = s.params.iter().filter(|p| p.after_is.is_none());
        let a: Vec<&str> = nameless.map(|p| v[p.begin..p.end].trim()).collect();
        let (y, m, d) = match a[..] {
            [one] => return date_in(one, language).filter(|d| d.1 > 0),
            [y, m, d, ..] if y.len() == 4 => (y, m, d),
            // In English the month can come first, so there this would be a guess.
            [d, m, y, ..] if y.len() == 4 && language != "en" => (y, m, d),
            _ => return None,
        };
        let (y, m, d) = (number(y)? as i32, month(m)?, number(d)?);
        crate::days::of(y, m, d).map(|_| (y, m, d))
    })
}
/// What somebody typed in a date field, in the language of the wiki.
pub(crate) fn when(s: &str, language: &str) -> Option<When> {
    static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\d{4}年?\s*$").unwrap());
    if let Some(w) = special(s, language) {
        return Some(w);
    }
    // Never a year alone out of a longer text: that may be a date the app does not understand.
    let certain = |d: &(i32, u32, u32)| language == "nl" || d.1 > 0 || YEAR.is_match(s);
    let day = (language == "nl").then_some(s).and_then(wditem::day);
    let d = day.or_else(|| date_in(s, language)).filter(certain)?;
    (d.0 > 0).then(|| positive(d))
}
fn positive((y, m, d): (i32, u32, u32)) -> When {
    When {
        bc: false,
        y,
        m,
        d,
        precision: 9 + i64::from(m > 0) + i64::from(d > 0),
    }
}
/// A date before our era, a decade or a century. In another language, a word can be the name of another month.
fn special(s: &str, language: &str) -> Option<When> {
    wdtime::special(s).filter(|w| {
        w.m == 0 || wdlang::reads_dates(language) || !s.chars().any(char::is_alphabetic)
    })
}
fn timevalue(s: &str, language: &str, julian: Option<bool>) -> Res<Value> {
    let value = when(s, language).ok_or(wditem::UNREADABLE)?.value(julian)?;
    Ok(json!({"type": "time", "value": value}))
}
/// A number that the user typed or that comes from the article. What this language puts between thousands is understood;
/// 265,086 in Dutch or 265.086 in English could mean two things, so that is not guessed.
fn typed(s: &str, language: &str) -> Res<String> {
    let number = Some(s)
        .filter(|s| !wdlang::doubtful(s, language))
        .and_then(|s| wdlang::number(s, language));
    number.map_or_else(|| wditem::amount(s), Ok)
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

fn build_value(
    p: &str,
    datatype: &str,
    s: &str,
    language: &str,
    julian: Option<bool>,
) -> Res<Value> {
    let s = s.trim();
    if s.is_empty() {
        return Err("Enter a value first.".into());
    }
    match datatype {
        "wikibase-item" if wikidata::is_item(s) => Ok(entity(s)),
        "wikibase-item" => Err("Choose an item from the list.".into()),
        "time" => timevalue(s, language, julian),
        "quantity" => {
            let unit = if WITHOUT_UNIT.contains(&p) {
                "1".to_string()
            } else {
                UNIT.iter()
                    .find(|e| e.0 == p)
                    .map(|e| format!("http://www.wikidata.org/entity/{}", e.1))
                    .ok_or("This property needs a unit. Add it on Wikidata itself.")?
            };
            Ok(json!({"type": "quantity", "value": {"amount": typed(s, language)?, "unit": unit}}))
        }
        "url" if url::Url::parse(s).is_ok_and(|u| matches!(u.scheme(), "http" | "https")) => {
            Ok(json!({"type": "string", "value": s}))
        }
        "url" => Err("This is not a web address.".into()),
        "commonsMedia" => Ok(json!({"type": "string", "value": wikidata::filename(s)})),
        "string" | "external-id" => Ok(json!({"type": "string", "value": s})),
        "monolingualtext" => {
            Ok(json!({"type": "monolingualtext", "value": {"text": s, "language": language}}))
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
    let name = wikidata::named(&e, "labels", language);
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
    wiki: String,
    p: String,
    language: Option<String>,
) -> Res<Property> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let language = language.as_deref().unwrap_or(settings.wikilanguage());
    property(&settings, &p, wdlang::code(language)).await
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
    let language = wdlang::of(settings);
    let names = if ids.is_empty() {
        HashMap::new()
    } else {
        wikidata::entities(&wikidata::client(settings)?, &ids, "labels", "", language).await?
    };
    Ok(er
        .iter()
        .take(5)
        .map(|c| {
            let r = wikidata::raw(&c["mainsnak"]["datavalue"]);
            let n = names
                .get(&r)
                .map(|x| wikidata::named(x, "labels", language))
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
    wiki: String,
    id: String,
    p: String,
    value: String,
    when: String,
    source_url: String,
    source_title: String,
    also: bool,
    priority: bool,
    julian: Option<bool>,
) -> Res<String> {
    let settings = state.db().settings()?.for_wiki(&wiki)?.as_main_account();
    let language = wdlang::of(&settings);
    if !wikidata::is_item(&id) {
        return Err("First choose an item.".into());
    }
    let e = property(&settings, &p, language).await?;
    let w = build_value(&p, &e.datatype, &value, language, julian)?;
    let point = if when.trim().is_empty() {
        None
    } else {
        Some(timevalue(&when, language, None)?)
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
        )
        .into());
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
        "",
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
    /// Whether a footnote can stand behind a value in this field.
    footnote: bool,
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
/// What the first number in a text of this language can mean. Outside Dutch there may be two readings:
/// writers do not all follow the habit of their language, and only a match with Wikidata counts.
fn first_number(s: &str, language: &str) -> Vec<f64> {
    static DUTCH: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"-?\d{1,3}(?:[. ]\d{3})+(?:,\d+)?|-?\d+(?:[.,]\d+)?").unwrap()
    });
    static R: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"-?\d{1,3}(?:[., ]\d{3})+\b(?:[.,]\d+)?|-?\d+(?:[.,]\d+)?").unwrap()
    });
    let r = if language == "nl" { &DUTCH } else { &R };
    let Some(n) = r.find(s).map(|m| m.as_str()) else {
        return vec![];
    };
    let mut all = vec![wdlang::number(n, language)];
    if language != "nl" {
        all.push(wditem::amount(n).ok());
        let parts: Vec<&str> = n.trim_start_matches('-').split(['.', ',', ' ']).collect();
        if parts.len() > 1 && parts[1..].iter().all(|p| p.len() == 3) {
            let sign = if n.starts_with('-') { "-" } else { "" };
            all.push(Some(format!("{sign}{}", parts.concat())));
        }
    }
    all.into_iter()
        .flatten()
        .filter_map(|x| x.parse().ok())
        .collect()
}
/// The date in a field: that of a template if there is one, because then the text beside it says something else, such as the age.
fn date_from(v: &str, plain: &str, language: &str) -> Option<When> {
    let template = (language != "nl")
        .then_some(v)
        .and_then(|v| date_of_template(v, language));
    if let Some(d) = template {
        return Some(positive(d));
    }
    match special(plain, language) {
        Some(w) => Some(w).filter(|w| !w.doubtful()),
        None => date_in(plain, language).map(positive),
    }
}
/// The date in the raw form of a fact: 1950-05-03, 980, -44 or "7th century".
fn wikidata_date(raw: &str) -> Option<When> {
    let digits = raw.trim_start_matches('-').split('-').next()?;
    if digits.bytes().all(|b| b.is_ascii_digit()) && !raw.starts_with('-') {
        return wdtime::read(&format!("{digits:0>4}{}", &raw[digits.len()..]));
    }
    wdtime::read(raw)
}
/// Does the value from the infobox match what Wikidata has as current?
fn matches(datatype: &str, wiki: &str, w: &[&Fact], language: &str) -> bool {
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
        "time" => date_from(wiki, &plain, language).is_some_and(|d| {
            w.iter()
                .any(|x| wikidata_date(&x.raw).is_some_and(|r| r.fits(&d)))
        }),
        "quantity" => first_number(&plain, language).into_iter().any(|g| {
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
fn infobox<'a>(
    every: &'a [templates::Template],
    language: &str,
) -> Option<&'a templates::Template> {
    let known = |s: &templates::Template| {
        s.params
            .iter()
            .filter(|p| !wdlang::properties(&p.name, language).is_empty())
            .count()
    };
    every
        .iter()
        .find(|s| wdlang::is_infobox(&s.name))
        .or_else(|| {
            every
                .iter()
                .find(|s| !wdlang::is_source(&s.name) && known(s) >= 3)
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
/// The one property of this item with the same name as a field, in the language of the wiki.
fn of_same_name(name: &str, label: &str, item: &wikidata::Item) -> Option<String> {
    let (name, label) = (wdlang::plain(name), wdlang::plain(label));
    let same = |u: &&wikidata::Statement| {
        let n = wdlang::plain(&u.name);
        !n.is_empty() && (n == name || n == label)
    };
    let mut all = item.statements.iter().filter(same);
    all.next()
        .filter(|_| all.next().is_none())
        .map(|u| u.p.clone())
}
/// The fields that belong to a property on Wikidata, with that property.
fn with_property(
    fields: Vec<(String, String, String)>,
    item: &wikidata::Item,
    language: &str,
) -> Vec<Field> {
    let mut row = vec![];
    for (n, l, v) in fields {
        let ps = wdlang::properties(&n, language);
        // If the field has several properties, take the one the item has. Outside Dutch the app does not guess the first one.
        let first = ps
            .first()
            .filter(|_| !v.is_empty() && (language == "nl" || ps.len() == 1));
        let p = ps
            .iter()
            .find(|p| item.statements.iter().any(|u| u.p == **p))
            .or(first)
            .map(|p| p.to_string());
        let p = match p {
            None if language != "nl" && ps.is_empty() => of_same_name(&n, &l, item),
            p => p,
        };
        if let Some(p) = p.filter(|p| p != "P625") {
            row.push((n, l, v, p));
        }
    }
    row
}
/// Name, label and value of a field in the article, and its property on Wikidata.
type Field = (String, String, String, String);
fn datatype(props: &HashMap<String, Value>, p: &str) -> String {
    props
        .get(p)
        .and_then(|e| e["datatype"].as_str())
        .unwrap_or("")
        .to_string()
}
/// Outside Dutch: a date or number that the app cannot read, or with another unit than the field has. Then a difference says nothing.
fn uncertain(datatype: &str, p: &str, v: &str, plain: &str, now: &[&Fact], language: &str) -> bool {
    match datatype {
        _ if language == "nl" => false,
        "time" => date_from(v, plain, language).is_none(),
        "quantity" => {
            first_number(plain, language).is_empty() || !now.iter().all(|f| usual_unit(p, f))
        }
        _ => false,
    }
}
/// The unit that fields for this property have, or none at all.
fn usual_unit(p: &str, f: &Fact) -> bool {
    f.unit.is_empty() || UNIT.iter().any(|u| u.0 == p && u.1 == f.unit)
}
/// `qs` are the items of the articles that the fields link to.
fn list_row(
    (param, label, v, p): Field,
    item: &wikidata::Item,
    props: &HashMap<String, Value>,
    qs: &HashMap<String, String>,
    language: &str,
) -> ListRow {
    let u = item.statements.iter().find(|u| u.p == p);
    let (mut values, choice) = u.map_or((vec![], vec![]), |u| (u.values.clone(), u.choice.clone()));
    let dt = datatype(props, &p);
    if dt == "quantity" && language != "nl" {
        for f in values.iter_mut().filter(|f| usual_unit(&p, f)) {
            f.wiki = wdlang::for_template(&f.raw, language);
        }
    }
    let now: Vec<&Fact> = if choice.is_empty() {
        values.iter().collect()
    } else {
        choice.iter().filter_map(|k| values.get(*k)).collect()
    };
    let mut plain = readable(&v);
    if dt == "time" && language != "nl" {
        if let Some((y, m, d)) = date_of_template(&v, language) {
            plain = format!("{y:04}-{m:02}-{d:02}");
        }
    }
    let outcome = match outcome(&dt, &v, &plain, &now, language) {
        "different" | "same" if uncertain(&dt, &p, &v, &plain, &now, language) => "unreadable",
        o => o,
    };
    ListRow {
        q: first_link(&v)
            .and_then(|l| qs.get(&l).cloned())
            .unwrap_or_default(),
        sources: sources(&v),
        article: if plain.is_empty() { v } else { plain },
        name: props
            .get(&p)
            .map(|e| wikidata::text(e, "labels", language))
            .filter(|n| !n.is_empty())
            .unwrap_or(p.clone()),
        // Outside Dutch many templates count with a number, and a footnote would break that.
        footnote: dt != "commonsMedia" && (dt != "quantity" || language == "nl"),
        param,
        label,
        p,
        datatype: dt,
        values,
        choice,
        outcome: outcome.into(),
    }
}
/// `v` is the wikitext in the article and `plain` the same without markup; `now` is what Wikidata has.
fn outcome(datatype: &str, v: &str, plain: &str, now: &[&Fact], language: &str) -> &'static str {
    if v.is_empty() {
        "only_wikidata"
    } else if now.is_empty() {
        if plain.is_empty() {
            "unreadable"
        } else {
            "only_article"
        }
    } else if matches(datatype, v, now, language) {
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
    wiki: String,
    title: String,
    id: String,
    text: String,
) -> Res<Comparison> {
    let settings = s.db().settings()?.for_wiki(&wiki)?;
    let language = wdlang::of(&settings);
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
    let Some(sj) = infobox(&every, language) else {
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
    let item = wikidata::fetch_item(&c, &id, &settings.site(), language).await?;
    let fields = fields(&settings, sj, &text).await;
    let row = with_property(fields, &item, language);
    let ps: Vec<String> = row
        .iter()
        .map(|r| r.3.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let props = if ps.is_empty() {
        HashMap::new()
    } else {
        wikidata::entities(&c, &ps, "labels|datatype", "", language).await?
    };
    let targets: Vec<String> = row
        .iter()
        .filter(|r| datatype(&props, &r.3) == "wikibase-item")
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
    let mut rows: Vec<ListRow> = row
        .into_iter()
        .map(|r| list_row(r, &item, &props, &qs, language))
        .collect();
    // Data for search engines on the German Wikipedia, which readers do not see.
    if sj.name == "Personendaten" {
        rows.iter_mut().for_each(|r| r.footnote = false);
    }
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
            assert_eq!(wdlang::number(a, "nl").unwrap(), b);
        }
        // A point as a decimal separator is ambiguous: better an error than a factor of a thousand.
        for a in ["12.5", "1,234,567", "ca. 5", "", "1.23.456"] {
            assert!(wdlang::number(a, "nl").is_none(), "{a}");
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
        let t = timevalue("mei 1950", "nl", None).unwrap();
        assert_eq!(
            (
                t["value"]["time"].as_str(),
                t["value"]["precision"].as_i64()
            ),
            (Some("+1950-05-00T00:00:00Z"), Some(10))
        );
        let old = timevalue("3 mei 1302", "nl", None).unwrap();
        assert_eq!(old["value"]["calendarmodel"], wdtime::JULIAN);
        let chosen = timevalue("3 mei 1302", "nl", Some(false)).unwrap();
        assert_ne!(chosen["value"]["calendarmodel"], wdtime::JULIAN);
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
        assert_eq!(
            timevalue("1950-05", "nl", None).unwrap()["value"]["precision"],
            10
        );
        assert_eq!(typed("265.086", "nl").unwrap(), "+265086");
        assert_eq!(typed("12.5", "nl").unwrap(), "+12.5");
        assert_eq!(typed("0,125", "nl").unwrap(), "+0.125");
        assert!(typed("265,086", "nl").unwrap_err().contains("265086"));
    }
    #[test]
    fn values_building() {
        assert!(
            build_value("P19", "wikibase-item", "Gent", "nl", None).is_err()
                && build_value("P2067", "quantity", "5", "nl", None).is_err()
                && build_value("P625", "globe-coordinate", "1", "nl", None).is_err()
                && build_value("P856", "url", "javascript:x", "nl", None).is_err()
        );
        assert!(
            build_value("P2046", "quantity", "156,2", "nl", None).unwrap()["value"]["unit"]
                .as_str()
                .unwrap()
                .ends_with("Q712226")
        );
        assert_eq!(
            build_value("P18", "commonsMedia", "Bestand:Gent_1.jpg", "nl", None).unwrap()["value"],
            "Gent 1.jpg"
        );
        let c = statement(
            "P1082",
            &build_value("P1082", "quantity", "265.086", "nl", None).unwrap(),
            Some(&timevalue("2024", "nl", None).unwrap()),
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
        let fits = |kind: &str, v: &str, w: &[&Fact]| matches(kind, v, w, "nl");
        let (d, g, q) = (
            w("1950-05-03", "", ""),
            w("265086", "", ""),
            w("Q1", "Gent", "[[Gent (stad)|Gent]]"),
        );
        assert!(
            fits("time", "[[Gent]], [[3 mei]] [[1950]]", &[&d])
                && fits("time", "1950", &[&d])
                && !fits("time", "4 mei 1950", &[&d])
                && !fits("time", "unknown", &[&d])
        );
        assert!(
            fits("quantity", "265.086 (1 januari 2024)<ref>9</ref>", &[&g])
                && !fits("quantity", "265.087", &[&g])
        );
        assert!(
            fits("wikibase-item", "[[Gent (stad)|De stad]]", &[&q])
                && fits("wikibase-item", "gent", &[&q])
                && !fits("wikibase-item", "[[Brugge]]", &[&q])
        );
        assert!(
            !fits(
                "wikibase-item",
                "[[Gent]]",
                &[&q, &w("Q2", "Brugge", "Brugge")]
            ),
            "one of two is not enough"
        );
        assert!(
            fits(
                "commonsMedia",
                "[[Bestand:A_b.jpg|200px]]",
                &[&w("A b.jpg", "", "")]
            ) && fits(
                "url",
                "[https://www.gent.be/ site]",
                &[&w("http://gent.be", "", "")]
            )
        );
    }
    #[test]
    fn an_infobox_with_old_and_vague_dates() {
        let t = |s: &str, l: &str| {
            let v = timevalue(s, l, None).ok()?["value"].clone();
            Some((
                v["time"].as_str()?[..11].to_string(),
                v["precision"].as_i64()?,
            ))
        };
        assert_eq!(t("jaren 1980", "nl"), Some(("+1980-00-00".into(), 8)));
        assert_eq!(
            t("15 mars 44 av. J.-C.", "fr"),
            Some(("-0044-03-15".into(), 11))
        );
        assert_eq!(t("7th century BC", "cs"), Some(("-0700-00-00".into(), 7)));
        // In Croatian, listopad is another month than in Polish.
        assert_eq!(t("3. listopada 44 p. n. e.", "hr"), None);
        let same = |field: &str, raw: &str, l: &str| {
            let f = Fact {
                raw: raw.into(),
                ..Default::default()
            };
            matches("time", field, &[&f], l)
        };
        assert!(same("15 March 44 BC", "-44-03-15", "en") && same("44 v.Chr.", "-44-03-15", "nl"));
        assert!(
            same("7th century", "7th century", "en") && same("VIIe siècle", "7th century", "fr")
        );
        assert!(same("1950", "1950-05-03", "en") && same("3 mei 843", "843-05-03", "nl"));
        assert!(!same("3 mei 753", "-753-05-03", "nl") && !same("44 BC", "44", "en"));
        assert!(!same("8th century", "7th century", "en") && !same("1900s", "1950", "en"));
        // What can mean two things is not called different.
        assert!(uncertain("time", "P571", "1900s", "1900s", &[], "en"));
        assert!(!uncertain("time", "P571", "44 BC", "44 BC", &[], "en"));
        let raw = |t: &str, p: i64| {
            wikidata::raw(&json!({"type": "time", "value": {"time": t, "precision": p}}))
        };
        assert_eq!(
            raw("+0601-00-00T00:00:00Z", 7),
            raw("+0700-00-00T00:00:00Z", 7)
        );
        assert_ne!(
            raw("+0700-00-00T00:00:00Z", 7),
            raw("+0700-00-00T00:00:00Z", 9)
        );
    }
    #[test]
    fn dates_and_numbers_in_other_languages() {
        for (s, l, d) in [
            ("1º maggio 1950", "it", Some((1950, 5, 1))),
            ("1er mai 1950", "fr", Some((1950, 5, 1))),
            ("3 мая 1950 г.", "ru", Some((1950, 5, 3))),
            ("17.11.1988", "ru", Some((1988, 11, 17))),
            ("1950年 5月3日", "ja", Some((1950, 5, 3))),
            ("1950年5月3日", "ja", Some((1950, 5, 3))),
            ("1950年（75歳）", "ja", Some((1950, 0, 0))),
            ("1950年代", "zh", None),
            ("前221年", "zh", None),
            ("753 av. J.-C.", "fr", None),
            // Not May 1950 and not 1950: the app does not know these words or this order.
            ("3. května 1950", "cs", None),
            ("3. listopada 1950", "hr", None),
            ("3/5/1950", "en", None),
            ("1950-05-03", "cs", Some((1950, 5, 3))),
        ] {
            assert_eq!(date_in(s, l), d, "{s}");
        }
        for (s, l, d) in [
            (
                "{{birth date and age|df=yes|1950|5|3}}",
                "en",
                Some((1950, 5, 3)),
            ),
            (
                "{{fecha|3|5|1950}}<br />(75 años)",
                "es",
                Some((1950, 5, 3)),
            ),
            (
                "{{Date de naissance|21|août|1950}}",
                "fr",
                Some((1950, 8, 21)),
            ),
            ("{{birth-date|March 14, 1938}}", "en", Some((1938, 3, 14))),
            ("{{birth date|3|5|1950}}", "en", None),
            ("{{flag|Germany}} 1950", "en", None),
        ] {
            assert_eq!(date_of_template(s, l), d, "{s}");
        }
        assert!(
            timevalue("3 květen 1950", "cs", None).is_err()
                && timevalue("about 1950", "en", None).is_err()
        );
        assert_eq!(
            timevalue("1950", "cs", None).unwrap()["value"]["precision"],
            9
        );
        assert_eq!(typed("265,086", "en").unwrap(), "+265086");
        assert_eq!(typed("12.5", "de").unwrap(), "+12.5");
        assert!(typed("265.086", "en").is_err() && typed("265,086", "fr").is_err());
        assert_eq!(first_number("265.086 hab.", "es"), [265086.0]);
        assert_eq!(
            first_number("about 1,234,567 (2020)", "en"),
            [1234567.0, 1234567.0]
        );
        let v = build_value("P1448", "monolingualtext", "Gand", "fr", None).unwrap();
        assert_eq!(v["value"]["language"], "fr");
        assert_eq!(
            build_value("P18", "commonsMedia", "Fichier:A_b.jpg", "fr", None).unwrap()["value"],
            "A b.jpg"
        );
    }
    fn item(statements: Vec<(&str, &str, Fact)>) -> wikidata::Item {
        let statements = statements
            .into_iter()
            .map(|(p, name, f)| wikidata::Statement {
                p: p.into(),
                name: name.into(),
                values: vec![f],
                choice: vec![0],
            });
        wikidata::Item {
            id: "Q1".into(),
            rev: 1,
            label: String::new(),
            description: String::new(),
            label_and: String::new(),
            description_and: String::new(),
            nlwiki: String::new(),
            languages: 0,
            statements: statements.collect(),
        }
    }
    #[test]
    fn an_infobox_in_another_language() {
        let t = "{{Cite web|url=a|title=b|author=c|publisher=d}}{{Infobox settlement|population_total=265,086|birth_date={{birth date|1950|5|3}}|country=[[Belgium]]|native_name=X|area_total_km2=1}}";
        let every = templates::every(t);
        let s = infobox(&every, "en").unwrap();
        assert_eq!(s.name, "Infobox settlement");
        let fields = |s: &templates::Template| -> Vec<(String, String, String)> {
            s.params
                .iter()
                .map(|p| {
                    (
                        p.name.clone(),
                        p.name.clone(),
                        t[p.after_is.unwrap()..p.end].into(),
                    )
                })
                .collect()
        };
        let f = |raw: &str, unit: &str| Fact {
            raw: raw.into(),
            text: raw.into(),
            wiki: "shown".into(),
            unit: unit.into(),
            ..Default::default()
        };
        let i = item(vec![
            ("P1082", "population", f("265087", "")),
            ("P569", "date of birth", f("1950-05-03", "")),
            ("P1705", "native name", f("X", "")),
            ("P2046", "area", f("100", "Q35852")),
        ]);
        let rows = with_property(fields(s), &i, "en");
        // For the country there are three properties and the item has none of them, so the app does not choose.
        let ps: Vec<&str> = rows.iter().map(|r| r.3.as_str()).collect();
        assert_eq!(ps, ["P1082", "P569", "P1705", "P2046"]);
        let props: HashMap<String, Value> = [
            ("P1082", "quantity"),
            ("P569", "time"),
            ("P1705", "string"),
            ("P2046", "quantity"),
        ]
        .map(|(p, d)| (p.to_string(), json!({"datatype": d})))
        .into();
        let made: Vec<ListRow> = rows
            .into_iter()
            .map(|r| list_row(r, &i, &props, &HashMap::new(), "en"))
            .collect();
        let outcomes: Vec<&str> = made.iter().map(|r| r.outcome.as_str()).collect();
        // The area on Wikidata is in hectares, so it cannot be compared with square kilometres.
        assert_eq!(outcomes, ["different", "same", "same", "unreadable"]);
        assert_eq!(
            (made[0].values[0].wiki.as_str(), made[0].footnote),
            ("265087", false)
        );
        assert_eq!(
            (made[1].article.as_str(), made[1].footnote),
            ("1950-05-03", true)
        );
        assert_eq!(made[3].values[0].wiki, "shown");
    }
    #[test]
    fn the_wiki_decides() {
        let s = crate::db::Settings {
            wikis: ["fr.wikipedia.org", "fr.wikivoyage.org", "fr.wiktionary.org"]
                .map(|h| crate::db::WikiChoice {
                    host: h.into(),
                    language: "fr".into(),
                    ..Default::default()
                })
                .into(),
            ..crate::db::Settings::dutch()
        };
        let on = |w: &str| s.for_wiki(w).unwrap();
        assert_eq!(others(&s), "enwiki|dewiki|frwiki|eswiki");
        assert_eq!(
            others(&on("fr.wikipedia.org")),
            "enwiki|dewiki|eswiki|nlwiki"
        );
        assert_eq!(
            others(&on("fr.wikivoyage.org")),
            "frwiki|enwiki|dewiki|eswiki"
        );
        assert!(without_items(&on("fr.wiktionary.org"), "chat").is_err());
        assert!(without_items(&on("fr.wiktionary.org"), "Catégorie:Chats").is_ok());
        assert!(without_items(&s, "Kat").is_ok());
        assert_eq!(
            (logged("label", "nl"), logged("label", "fr")),
            ("Dutch label".into(), "label (fr)".into())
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
