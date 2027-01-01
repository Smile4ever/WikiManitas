//! One item of Wikidata as a whole: names in every language, statements with qualifiers and sources, and links to wikis.
//! The interface shows it and sends back one change at a time. What the user did not touch goes back exactly as it was,
//! and a change on something that is different by now is refused.
use crate::{
    db::Settings,
    state::AppState,
    wdlang,
    wdtime::{self, When, JULIAN},
    wdwrite::{check_source, date, edit, entity, equal, read, snak, without_source},
    wikidata::{self, client, is_item, named, text},
    Res,
};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use tauri::State;

const CHANGED: &str =
    "Somebody changed this on Wikidata in the meantime. Nothing was overwritten. Load the item again.";
/// The names of items and properties are fetched fifty at a time; a large item mentions thousands.
const MOST_NAMES: usize = 800;
pub(crate) const UNREADABLE: &str =
    "This date is unreadable. Write for example 1950-05-03, 1950-05, 1950, 1950s, 19th century or 44 BC.";
const ENTITY: &str = "http://www.wikidata.org/entity/";

// ---------------------------------------------------------------- reading

/// One property with one value.
#[derive(Serialize, Debug, PartialEq, Default)]
pub struct Shown {
    p: String,
    name: String,
    datatype: String,
    /// value, somevalue (unknown) or novalue
    kind: String,
    text: String,
    /// The value the way the user can change it. Empty if the app can only keep it.
    input: String,
    /// Name of the item in `input`.
    label: String,
    language: String,
    unit: String,
    unit_name: String,
    /// Only if the calendar matters.
    julian: Option<bool>,
    editable: bool,
    hash: String,
}
#[derive(Serialize)]
pub struct Claim {
    id: String,
    /// Changes when anything in this statement changes.
    mark: String,
    rank: String,
    main: Shown,
    qualifiers: Vec<Shown>,
    references: Vec<Vec<Shown>>,
}
#[derive(Serialize)]
pub struct Group {
    p: String,
    name: String,
    datatype: String,
    claims: Vec<Claim>,
}
#[derive(Serialize, Deserialize, Debug, PartialEq, Default, Clone)]
pub struct Names {
    language: String,
    label: String,
    description: String,
    aliases: Vec<String>,
}
#[derive(Serialize)]
pub struct Link {
    site: String,
    title: String,
    url: String,
}
#[derive(Serialize)]
pub struct Whole {
    id: String,
    /// Language of the wiki, as Wikidata calls it.
    home: String,
    label: String,
    description: String,
    names: Vec<Names>,
    groups: Vec<Group>,
    links: Vec<Link>,
}

fn mark(c: &Value) -> String {
    let hash = Sha256::digest(c.to_string().as_bytes());
    hash.iter().take(12).map(|b| format!("{b:02x}")).collect()
}
fn string(v: &Value) -> String {
    v.as_str().unwrap_or("").into()
}
/// A map of lists, such as qualifiers, in the order that Wikidata gives with it.
fn ordered<'a>(snaks: &'a Value, order: &Value) -> Vec<&'a Value> {
    let mut keys: Vec<&str> = order
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let all = snaks.as_object();
    for k in all.into_iter().flat_map(|o| o.keys()) {
        if !keys.contains(&k.as_str()) {
            keys.push(k);
        }
    }
    keys.iter()
        .flat_map(|k| snaks[*k].as_array().into_iter().flatten())
        .collect()
}
fn qualifiers(c: &Value) -> Vec<&Value> {
    ordered(&c["qualifiers"], &c["qualifiers-order"])
}
fn references(c: &Value) -> Vec<Vec<&Value>> {
    c["references"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|r| ordered(&r["snaks"], &r["snaks-order"]))
        .collect()
}
/// Everything in a claim, the value itself first.
fn snaks(c: &Value) -> Vec<&Value> {
    [&c["mainsnak"]]
        .into_iter()
        .chain(qualifiers(c))
        .chain(references(c).into_iter().flatten())
        .collect()
}

type Labels = HashMap<String, (String, String)>;

fn shown(s: &Value, labels: &Labels, language: &str) -> Shown {
    let name = |id: &str| labels.get(id).map_or(String::new(), |n| n.0.clone());
    let (d, p) = (&s["datavalue"], string(&s["property"]));
    let v = &d["value"];
    let mut x = Shown {
        name: Some(name(&p))
            .filter(|n| !n.is_empty())
            .unwrap_or(p.clone()),
        p,
        datatype: string(&s["datatype"]),
        kind: string(&s["snaktype"]),
        hash: string(&s["hash"]),
        editable: true,
        ..Default::default()
    };
    if x.kind != "value" {
        return x;
    }
    x.text = wikidata::value(d, labels, language).map_or_else(
        || {
            v["time"]
                .as_str()
                .map_or_else(|| wikidata::raw(d), String::from)
        },
        |f| f.text,
    );
    match d["type"].as_str().unwrap_or("") {
        "wikibase-entityid" => {
            x.input = string(&v["id"]);
            x.label = name(&x.input);
            x.editable = ["wikibase-item", "wikibase-property"].contains(&x.datatype.as_str());
        }
        "time" => {
            let when = When::of(v);
            let julian = v["calendarmodel"] == JULIAN;
            x.julian = (julian || when.is_some_and(|w| w.early())).then_some(julian);
            x.input = when.map_or(String::new(), |w| w.plain());
            // What the app would not read back as the same is only for Wikidata itself, such as millions of years.
            x.editable = wdtime::read(&x.input).is_some();
            if let Some(w) = when.filter(|w| w.coarse() || w.bc) {
                x.text = w.words(language);
            }
        }
        "quantity" => {
            x.input = string(&v["amount"]).trim_start_matches('+').into();
            x.unit = string(&v["unit"]).strip_prefix(ENTITY).unwrap_or("").into();
            x.unit_name = name(&x.unit);
        }
        "monolingualtext" => {
            x.input = string(&v["text"]);
            x.language = string(&v["language"]);
        }
        "globecoordinate" => {
            x.input = format!("{}, {}", v["latitude"], v["longitude"]);
            x.editable = v["globe"] == format!("{ENTITY}Q2");
        }
        "string" => x.input = string(v),
        _ => x.editable = false,
    }
    x
}

fn claim(c: &Value, labels: &Labels, language: &str) -> Claim {
    let list = |s: Vec<&Value>| s.into_iter().map(|s| shown(s, labels, language)).collect();
    Claim {
        id: string(&c["id"]),
        mark: mark(c),
        rank: string(&c["rank"]),
        main: shown(&c["mainsnak"], labels, language),
        qualifiers: list(qualifiers(c)),
        references: references(c).into_iter().map(list).collect(),
    }
}
/// Names of everything mentioned: first the properties and values, then what is in qualifiers and sources.
fn mentioned(claims: &Value) -> Vec<String> {
    let all: Vec<&Value> = claims
        .as_object()
        .into_iter()
        .flatten()
        .flat_map(|(_, c)| c.as_array().into_iter().flatten())
        .collect();
    let ids = |s: &Value| {
        [
            s["property"].as_str().map(String::from),
            wikidata::referred(&s["datavalue"]),
        ]
    };
    let first = all.iter().flat_map(|c| ids(&c["mainsnak"]));
    let rest = all
        .iter()
        .flat_map(|c| snaks(c).into_iter().skip(1).flat_map(ids));
    let mut seen = BTreeSet::new();
    first
        .chain(rest)
        .flatten()
        .filter(|i| seen.insert(i.clone()))
        .take(MOST_NAMES)
        .collect()
}
fn names(e: &Value) -> Vec<Names> {
    let mut all: BTreeMap<String, Names> = BTreeMap::new();
    let mut of = |kind: &str, put: &dyn Fn(&mut Names, &Value)| {
        for (l, v) in e[kind].as_object().into_iter().flatten() {
            let n = all.entry(l.clone()).or_default();
            n.language = l.clone();
            put(n, v);
        }
    };
    of("labels", &|n, v| n.label = string(&v["value"]));
    of("descriptions", &|n, v| n.description = string(&v["value"]));
    of("aliases", &|n, v| {
        n.aliases = v
            .as_array()
            .into_iter()
            .flatten()
            .map(|a| string(&a["value"]))
            .collect()
    });
    all.into_values().collect()
}
/// The name in the language of the reader, or else the one for all languages, in English or in the language of the wiki.
fn best(e: &Value, kind: &str, language: &str, home: &str) -> String {
    Some(named(e, kind, language))
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| text(e, kind, home))
}
fn whole(e: &Value, labels: &Labels, language: &str, home: &str) -> Whole {
    let mut groups: Vec<Group> = e["claims"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(p, c)| {
            let claims: Vec<Claim> = c
                .as_array()
                .into_iter()
                .flatten()
                .map(|c| claim(c, labels, language))
                .collect();
            let main = claims.first().map(|c| &c.main);
            Group {
                name: main.map_or(p.clone(), |m| m.name.clone()),
                datatype: main.map_or(String::new(), |m| m.datatype.clone()),
                p: p.clone(),
                claims,
            }
        })
        .collect();
    // "Instance of" and "subclass of" say what it is, so they come first.
    let place = |p: &str| match p {
        "P31" => 0,
        "P279" => 1,
        _ => p[1..].parse::<u32>().map_or(u32::MAX, |n| n + 2),
    };
    groups.sort_by_key(|g| (g.datatype == "external-id", place(&g.p)));
    let links = e["sitelinks"].as_object().into_iter().flatten();
    Whole {
        id: string(&e["id"]),
        home: home.into(),
        label: best(e, "labels", language, home),
        description: best(e, "descriptions", language, home),
        names: names(e),
        groups,
        links: links
            .map(|(s, l)| Link {
                site: s.clone(),
                title: string(&l["title"]),
                url: string(&l["url"]),
            })
            .collect(),
    }
}

/// A code such as nl, pt-br or be-tarask.
fn language_code(l: &str) -> bool {
    (2..=20).contains(&l.len())
        && l.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

#[tauri::command]
pub async fn wd_whole(
    state: State<'_, AppState>,
    wiki: String,
    id: String,
    language: String,
) -> Res<Whole> {
    let id = id.trim().to_uppercase();
    if !is_item(&id) || !language_code(&language) {
        return Err("First choose an item.".into());
    }
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let (language, home) = (wdlang::code(&language), wdlang::of(&settings));
    let c = client(&settings)?;
    let v = c
        .query(&[
            ("action", "wbgetentities"),
            ("ids", &id),
            (
                "props",
                "info|labels|descriptions|aliases|claims|sitelinks/urls",
            ),
        ])
        .await?;
    // With a merged item, the answer is about the other one.
    let e = v["entities"].as_object().and_then(|o| o.values().next());
    let e = e
        .filter(|e| e.get("missing").is_none() && e["id"].is_string())
        .ok_or_else(|| format!("Item {id} does not exist on Wikidata."))?;
    let mut labels = Labels::new();
    let mut languages = wdlang::chain(language);
    languages.push(home);
    for part in mentioned(&e["claims"]).chunks(50) {
        let v = c
            .query(&[
                ("action", "wbgetentities"),
                ("ids", &part.join("|")),
                ("props", "labels"),
                ("languages", &languages.join("|")),
            ])
            .await?;
        for (k, e) in v["entities"].as_object().into_iter().flatten() {
            labels.insert(
                k.clone(),
                (best(e, "labels", language, home), String::new()),
            );
        }
    }
    Ok(whole(e, &labels, language, home))
}

// ---------------------------------------------------------------- changing

/// One property with one value, from the interface.
#[derive(Deserialize, Default, Clone)]
pub struct Input {
    p: String,
    kind: String,
    #[serde(default)]
    input: String,
    #[serde(default)]
    language: String,
    #[serde(default)]
    unit: String,
    /// Empty: the calendar that Wikidata would take.
    #[serde(default)]
    julian: Option<bool>,
    /// The hash of the value that was there, if the user did not touch it.
    #[serde(default)]
    keep: String,
}
#[derive(Deserialize)]
pub struct Change {
    /// Empty for a new statement.
    claim: String,
    mark: String,
    main: Input,
    rank: String,
    qualifiers: Vec<Input>,
    references: Vec<Vec<Input>>,
}

/// A whole number or one with a decimal. 265.086 can mean two things, so that is refused.
pub(crate) fn amount(s: &str) -> Res<String> {
    let s: String = s
        .chars()
        .filter(|c| !matches!(c, ' ' | '\u{a0}' | '\u{202f}'))
        .collect::<String>()
        .replace(',', ".")
        .replace('\u{2212}', "-");
    let n = Regex::new(r"^([+-]?)(\d+)(?:\.(\d+))?$").unwrap();
    let c = n
        .captures(&s)
        .ok_or("This number is unreadable. Write for example 265086 or 12.5.")?;
    let rest = c.get(3).map_or("", |r| r.as_str());
    if rest.len() == 3 && c[2].len() <= 3 && &c[2] != "0" {
        return Err(format!(
            "Does {s} have thousands or decimals? Write {}{rest}, or {s}0 for decimals.",
            &c[2]
        ));
    }
    let sign = if &c[1] == "-" { "-" } else { "+" };
    let dot = if rest.is_empty() { "" } else { "." };
    Ok(format!("{sign}{}{dot}{rest}", &c[2]))
}
/// Year, month and day; zero is unknown. A date can also be in words.
pub(crate) fn day(s: &str) -> Option<(i32, u32, u32)> {
    let iso = Regex::new(r"^(\d{4})(?:-(\d{2})(?:-(\d{2}))?)?$").unwrap();
    let Some(c) = iso.captures(s.trim()) else {
        // Never a year out of a text that could mean something else.
        return date(s).filter(|d| d.1 > 0);
    };
    let n = |i: usize| c.get(i).map_or(Some(0), |x| x.as_str().parse::<u32>().ok());
    let (y, m, d) = (n(1)? as i32, n(2)?, n(3)?);
    crate::days::of(y, m.max(1), d.max(1)).map(|_| (y, m, d))
}
fn moment(s: &str, julian: Option<bool>) -> Res<Value> {
    wdtime::read(s).ok_or(UNREADABLE)?.value(julian)
}
fn place(s: &str) -> Res<Value> {
    let bad = "These coordinates are unreadable. Write for example 51.5055, -0.0754.";
    let (a, b) = s.split_once(',').ok_or(bad)?;
    let n = |x: &str, most: f64| {
        let v = x.trim().parse::<f64>().ok();
        v.filter(|v| v.is_finite() && v.abs() <= most).ok_or(bad)
    };
    let digits = |x: &str| x.trim().split_once('.').map_or(0, |d| d.1.len().min(8)) as i32;
    let precision = 10f64.powi(-digits(a).max(digits(b)));
    Ok(
        json!({"latitude": n(a, 90.0)?, "longitude": n(b, 180.0)?, "precision": precision, "globe": format!("{ENTITY}Q2")}),
    )
}
/// The value of an input in the form that Wikidata wants.
fn datavalue(i: &Input, datatype: &str) -> Res<Value> {
    let s = i.input.trim();
    if s.is_empty() {
        return Err("Enter a value first.".into());
    }
    let of = |kind: &str, v: Value| Ok(json!({"type": kind, "value": v}));
    match datatype {
        "wikibase-item" if is_item(s) => Ok(entity(s)),
        "wikibase-item" => Err("Choose an item from the list.".into()),
        "wikibase-property" if s.len() > 1 && s.starts_with('P') => of(
            "wikibase-entityid",
            json!({"entity-type": "property", "id": s}),
        ),
        "wikibase-property" => Err("First choose a property.".into()),
        "time" => of("time", moment(s, i.julian)?),
        "quantity" => {
            let unit = match i.unit.as_str() {
                "" => "1".into(),
                u if is_item(u) => format!("{ENTITY}{u}"),
                _ => return Err("Choose an item from the list.".into()),
            };
            of("quantity", json!({"amount": amount(s)?, "unit": unit}))
        }
        "globe-coordinate" => of("globecoordinate", place(s)?),
        "monolingualtext" if language_code(&i.language) => of(
            "monolingualtext",
            json!({"text": s, "language": i.language}),
        ),
        "monolingualtext" => Err("Enter the code of the language, for example en or fr.".into()),
        "url"
            if !url::Url::parse(s)
                .is_ok_and(|u| matches!(u.scheme(), "http" | "https" | "mailto")) =>
        {
            Err("This is not a web address.".into())
        }
        "commonsMedia" => of("string", json!(wikidata::filename(s))),
        "url" | "string" | "external-id" => of("string", json!(s)),
        _ => Err("The app cannot add this kind of value. Do it on Wikidata itself.".into()),
    }
}
/// `old` are the values that were in this statement, `types` the datatype of each property.
fn built(i: &Input, old: &[&Value], types: &HashMap<String, String>) -> Res<Value> {
    if !i.keep.is_empty() {
        let same = old.iter().find(|s| s["hash"] == i.keep.as_str());
        return same.map(|s| (*s).clone()).ok_or(CHANGED.into());
    }
    match i.kind.as_str() {
        "somevalue" | "novalue" => Ok(json!({"snaktype": i.kind, "property": i.p})),
        _ => {
            let datatype = types.get(&i.p).ok_or("First choose a property.")?;
            Ok(snak(&i.p, &datavalue(i, datatype)?))
        }
    }
}
/// The list per property, and the order of the properties.
fn grouped(list: Vec<Value>) -> (Value, Vec<String>) {
    let (mut by, mut order) = (json!({}), vec![]);
    for s in list {
        let p = string(&s["property"]);
        if !order.contains(&p) {
            by[&p] = json!([]);
            order.push(p.clone());
        }
        by[&p].as_array_mut().unwrap().push(s);
    }
    (by, order)
}
/// The statement as it goes to Wikidata. `old` is null for a new one.
fn updated(old: &Value, c: &Change, types: &HashMap<String, String>) -> Res<Value> {
    if !["preferred", "normal", "deprecated"].contains(&c.rank.as_str()) {
        return Err("Unknown edit".into());
    }
    let known = snaks(old);
    let every = |l: &[Input]| {
        l.iter()
            .map(|i| built(i, &known, types))
            .collect::<Res<Vec<_>>>()
    };
    let mut new =
        json!({"type": "statement", "rank": c.rank, "mainsnak": built(&c.main, &known, types)?});
    if old.is_object() {
        new["id"] = old["id"].clone();
    }
    let (q, order) = grouped(every(&c.qualifiers)?);
    if !order.is_empty() {
        new["qualifiers"] = q;
        new["qualifiers-order"] = json!(order);
    }
    let mut refs = vec![];
    for r in c.references.iter().filter(|r| !r.is_empty()) {
        let (snaks, order) = grouped(every(r)?);
        refs.push(json!({"snaks": snaks, "snaks-order": order}));
    }
    new["references"] = json!(refs);
    Ok(new)
}
fn find<'a>(claims: &'a Value, id: &str) -> Option<&'a Value> {
    let all = claims.as_object().into_iter().flatten();
    all.flat_map(|(_, c)| c.as_array().into_iter().flatten())
        .find(|c| c["id"] == id)
}
/// The datatype and name of every property that gets a new value.
async fn properties(
    settings: &Settings,
    c: &Change,
) -> Res<(HashMap<String, String>, HashMap<String, String>)> {
    let mut ids: BTreeSet<String> = c
        .qualifiers
        .iter()
        .chain(c.references.iter().flatten())
        .filter(|i| i.keep.is_empty())
        .map(|i| i.p.clone())
        .collect();
    ids.insert(c.main.p.clone());
    let property = |p: &String| p.starts_with('P') && p[1..].parse::<u32>().is_ok();
    if !ids.iter().all(property) {
        return Err("First choose a property.".into());
    }
    let ids: Vec<String> = ids.into_iter().collect();
    let language = wdlang::of(settings);
    let e = wikidata::entities(&client(settings)?, &ids, "labels|datatype", "", language).await?;
    let types = e.iter().map(|(p, e)| (p.clone(), string(&e["datatype"])));
    let names = e
        .iter()
        .map(|(p, e)| (p.clone(), named(e, "labels", language)));
    Ok((types.collect(), names.collect()))
}
fn check(c: &Change, claims: &Value, types: &HashMap<String, String>, new: &Value) -> Res<()> {
    for i in c.references.iter().flatten() {
        if i.p == "P854" && i.keep.is_empty() {
            check_source(i.input.trim())?;
        }
    }
    if !c.claim.is_empty() {
        return Ok(());
    }
    let datatype = types.get(&c.main.p).map_or("", |t| t.as_str());
    if c.references.iter().all(|r| r.is_empty()) && !without_source(&c.main.p, datatype) {
        return Err("Give a source. Without a source nobody can check this value.".into());
    }
    let value = |c: &Value| wikidata::raw(&c["mainsnak"]["datavalue"]);
    let there = claims[&c.main.p].as_array().into_iter().flatten();
    if c.qualifiers.is_empty()
        && there
            .filter(|x| x["mainsnak"]["snaktype"] == new["mainsnak"]["snaktype"])
            .any(|x| equal(&value(new), &value(x)))
    {
        return Err("This value is already on Wikidata.".into());
    }
    Ok(())
}
/// `ai`: the AI proposed this change.
pub(crate) fn summary(ai: Option<bool>) -> &'static str {
    if ai == Some(true) {
        "via WikiManitas #AI"
    } else {
        "via WikiManitas"
    }
}
const TEST: &str = "Test mode: {id} was not changed.";

/// Adds a statement, or changes one.
#[tauri::command]
pub async fn wd_claim(
    state: State<'_, AppState>,
    wiki: String,
    id: String,
    change: Change,
    ai: Option<bool>,
) -> Res<String> {
    let settings = state.db().settings()?.for_wiki(&wiki)?.as_main_account();
    if !is_item(&id) {
        return Err("First choose an item.".into());
    }
    let (types, names) = properties(&settings, &change).await?;
    let _slot = state.saving.lock().await;
    let e = read(&settings, &id, "info|claims").await?;
    let old = match change.claim.as_str() {
        "" => &Value::Null,
        c => find(&e["claims"], c)
            .filter(|c| mark(c) == change.mark)
            .ok_or(CHANGED)?,
    };
    if old.is_object() && old["mainsnak"]["property"] != change.main.p.as_str() {
        return Err("Unknown edit".into());
    }
    let new = updated(old, &change, &types)?;
    check(&change, &e["claims"], &types, &new)?;
    if settings.testmode {
        return Ok(TEST.replace("{id}", &id));
    }
    let p = &change.main.p;
    let name = names.get(p).filter(|n| !n.is_empty()).unwrap_or(p);
    let value = match new["mainsnak"]["snaktype"].as_str() {
        Some("value") => wikidata::raw(&new["mainsnak"]["datavalue"]),
        _ => change.main.kind.clone(),
    };
    let rev = e["lastrevid"].as_i64().unwrap_or(0);
    let what = format!("{name} ({p}): {value}");
    let data = json!({"claims": [new]});
    edit(&state, &settings, &id, rev, &data, &what, summary(ai)).await?;
    Ok(format!("{id}: saved on Wikidata."))
}

#[tauri::command]
pub async fn wd_claim_remove(
    state: State<'_, AppState>,
    id: String,
    claim: String,
    seen: String,
    ai: Option<bool>,
) -> Res<String> {
    let settings = state.db().settings()?.as_main_account();
    if !is_item(&id) || claim.is_empty() {
        return Err("First choose an item.".into());
    }
    let _slot = state.saving.lock().await;
    let e = read(&settings, &id, "info|claims").await?;
    let old = find(&e["claims"], &claim)
        .filter(|c| mark(c) == seen)
        .ok_or(CHANGED)?;
    if settings.testmode {
        return Ok(TEST.replace("{id}", &id));
    }
    let main = &old["mainsnak"];
    let what = format!(
        "removed: {}: {}",
        string(&main["property"]),
        wikidata::raw(&main["datavalue"])
    );
    let rev = e["lastrevid"].as_i64().unwrap_or(0);
    let data = json!({"claims": [{"id": claim, "remove": ""}]});
    edit(&state, &settings, &id, rev, &data, &what, summary(ai)).await?;
    Ok(format!("{id}: saved on Wikidata."))
}

fn tidy(mut n: Names) -> Names {
    n.label = n.label.trim().into();
    n.description = n.description.trim().into();
    let mut seen = BTreeSet::from([n.label.clone(), String::new()]);
    let aliases = n.aliases.iter().map(|a| a.trim().to_string());
    n.aliases = aliases.filter(|a| seen.insert(a.clone())).collect();
    n
}
/// The parts of the names that differ, in the form that Wikidata wants. An empty value removes it.
fn difference(was: &Names, now: &Names) -> Value {
    let (l, mut d) = (now.language.as_str(), json!({}));
    if was.label != now.label {
        d["labels"] = json!({l: {"language": l, "value": now.label}});
    }
    if was.description != now.description {
        d["descriptions"] = json!({l: {"language": l, "value": now.description}});
    }
    if was.aliases != now.aliases {
        let list = now.aliases.iter();
        let list: Vec<Value> = list.map(|a| json!({"language": l, "value": a})).collect();
        d["aliases"] = json!({l: list});
    }
    d
}
/// Changes the label, description and aliases in one language.
#[tauri::command]
pub async fn wd_names(
    state: State<'_, AppState>,
    id: String,
    was: Names,
    now: Names,
    ai: Option<bool>,
) -> Res<String> {
    let settings = state.db().settings()?.as_main_account();
    let now = tidy(now);
    if !is_item(&id) || !language_code(&now.language) || was.language != now.language {
        return Err("Enter the code of the language, for example en or fr.".into());
    }
    if [&now.label, &now.description]
        .into_iter()
        .chain(&now.aliases)
        .any(|x| x.chars().count() > 250)
    {
        return Err("Wikidata accepts at most 250 characters.".into());
    }
    let data = difference(&was, &now);
    if data == json!({}) {
        return Err("There is nothing to save.".into());
    }
    let _slot = state.saving.lock().await;
    let v = client(&settings)?
        .query(&[
            ("action", "wbgetentities"),
            ("ids", &id),
            ("props", "info|labels|descriptions|aliases"),
            ("languages", &now.language),
        ])
        .await?;
    let e = &v["entities"][&id];
    let there = names(e).into_iter().find(|n| n.language == now.language);
    let empty = Names {
        language: now.language.clone(),
        ..Default::default()
    };
    if there.unwrap_or(empty) != was {
        return Err(CHANGED.into());
    }
    if settings.testmode {
        return Ok(TEST.replace("{id}", &id));
    }
    let what = format!("{}: {}, {}", now.language, now.label, now.description);
    let rev = e["lastrevid"].as_i64().unwrap_or(0);
    edit(&state, &settings, &id, rev, &data, &what, summary(ai)).await?;
    Ok(format!("{id}: saved on Wikidata."))
}

/// Sets the page of a wiki that this item is about. An empty title removes the link.
#[tauri::command]
pub async fn wd_link(
    state: State<'_, AppState>,
    id: String,
    site: String,
    title: String,
    was: String,
) -> Res<String> {
    let settings = state.db().settings()?.as_main_account();
    let (site, title) = (site.trim().to_lowercase(), title.trim().to_string());
    let good = site.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
    if !is_item(&id) || !good || !site.contains("wik") {
        return Err("Enter the name of a wiki, for example enwiki or commonswiki.".into());
    }
    if title == was {
        return Err("There is nothing to save.".into());
    }
    let _slot = state.saving.lock().await;
    let e = read(&settings, &id, "info|sitelinks").await?;
    if string(&e["sitelinks"][&site]["title"]) != was {
        return Err(CHANGED.into());
    }
    if settings.testmode {
        return Ok(TEST.replace("{id}", &id));
    }
    let data = json!({"sitelinks": {&site: {"site": site, "title": title}}});
    let rev = e["lastrevid"].as_i64().unwrap_or(0);
    let what = format!("{site}: {title}");
    edit(&state, &settings, &id, rev, &data, &what, "via WikiManitas").await?;
    Ok(format!("{id}: saved on Wikidata."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Value {
        json!({"id": "Q1$a", "type": "statement", "rank": "normal",
            "mainsnak": {"snaktype": "value", "property": "P1082", "hash": "h0", "datatype": "quantity",
                "datavalue": {"type": "quantity", "value": {"amount": "+265086", "unit": "1", "upperBound": "+265090"}}},
            "qualifiers": {
                "P585": [{"snaktype": "value", "property": "P585", "hash": "h1", "datatype": "time", "datavalue": {"type": "time", "value": {"time": "+2024-01-01T00:00:00Z", "precision": 11, "calendarmodel": "http://www.wikidata.org/entity/Q1985727"}}}],
                "P459": [{"snaktype": "somevalue", "property": "P459", "hash": "h2", "datatype": "wikibase-item"}]},
            "qualifiers-order": ["P585", "P459"],
            "references": [{"hash": "r", "snaks": {"P854": [{"snaktype": "value", "property": "P854", "hash": "h3", "datatype": "url", "datavalue": {"type": "string", "value": "https://stad.gent"}}]}, "snaks-order": ["P854"]}]})
    }
    fn kept(s: &Shown) -> Input {
        Input {
            p: s.p.clone(),
            kind: s.kind.clone(),
            input: s.input.clone(),
            keep: s.hash.clone(),
            ..Default::default()
        }
    }
    fn change(c: &Claim) -> Change {
        Change {
            claim: c.id.clone(),
            mark: c.mark.clone(),
            main: kept(&c.main),
            rank: c.rank.clone(),
            qualifiers: c.qualifiers.iter().map(kept).collect(),
            references: c
                .references
                .iter()
                .map(|r| r.iter().map(kept).collect())
                .collect(),
        }
    }

    #[test]
    fn what_you_do_not_touch_stays_the_same() {
        let old = example();
        let c = claim(&old, &Labels::new(), "nl");
        assert_eq!(
            (c.main.text.as_str(), c.main.input.as_str()),
            ("265.086", "265086")
        );
        assert_eq!(c.qualifiers[0].input, "2024-01-01");
        assert_eq!(c.qualifiers[1].kind, "somevalue");
        let mut ch = change(&c);
        ch.rank = "preferred".into();
        let new = updated(&old, &ch, &HashMap::new()).unwrap();
        // Also what the interface does not show, such as the margin of a number.
        for part in ["id", "mainsnak", "qualifiers", "qualifiers-order"] {
            assert_eq!(new[part], old[part], "{part}");
        }
        assert_eq!(new["references"][0]["snaks"], old["references"][0]["snaks"]);
        assert_eq!(new["rank"], "preferred");
        // A value that is gone by now is not made up.
        ch.qualifiers[0].keep = "gone".into();
        assert_eq!(updated(&old, &ch, &HashMap::new()).unwrap_err(), CHANGED);
        assert_ne!(mark(&old), mark(&new));
        assert!(find(&json!({"P1082": [old]}), "Q1$a").is_some());
    }
    #[test]
    fn a_change_touches_one_thing() {
        let old = example();
        let mut ch = change(&claim(&old, &Labels::new(), "en"));
        ch.main.keep.clear();
        ch.main.input = "270 000".into();
        ch.qualifiers.remove(1);
        ch.references.push(vec![]);
        let types = HashMap::from([("P1082".to_string(), "quantity".to_string())]);
        let new = updated(&old, &ch, &types).unwrap();
        assert_eq!(
            new["mainsnak"]["datavalue"]["value"],
            json!({"amount": "+270000", "unit": "1"})
        );
        assert_eq!(new["qualifiers-order"], json!(["P585"]));
        assert_eq!(new["references"].as_array().unwrap().len(), 1);
        ch.main.p = "P9".into();
        assert!(updated(&old, &ch, &types).is_err());
    }
    #[test]
    fn values_of_every_kind() {
        let v = |datatype: &str, input: &str| {
            let i = Input {
                input: input.into(),
                language: "fr".into(),
                ..Default::default()
            };
            datavalue(&i, datatype).map(|v| v["value"].clone())
        };
        for (n, wanted) in [
            ("12", "+12"),
            ("-3,5", "-3.5"),
            ("265 086", "+265086"),
            ("0.125", "+0.125"),
            ("1234.567", "+1234.567"),
            ("1.2500", "+1.2500"),
        ] {
            assert_eq!(amount(n).unwrap(), wanted);
        }
        assert!(amount("265.086").unwrap_err().contains("265086"));
        assert!(amount("1.265.086").is_err() && amount("x").is_err());
        assert_eq!(v("time", "1950-05").unwrap()["precision"], 10);
        assert_eq!(
            v("time", "3 mei 1950").unwrap()["time"],
            "+1950-05-03T00:00:00Z"
        );
        assert_eq!(moment("0843", Some(true)).unwrap()["calendarmodel"], JULIAN);
        assert_eq!(
            moment("0843", Some(false)).unwrap()["calendarmodel"],
            "http://www.wikidata.org/entity/Q1985727"
        );
        assert_eq!(
            v("time", "44 BC").unwrap(),
            json!({"time": "-0044-00-00T00:00:00Z", "timezone": 0, "before": 0, "after": 0, "precision": 9, "calendarmodel": JULIAN})
        );
        assert!(v("time", "1950-02-31").is_err() && v("time", "about 1950").is_err());
        let g = v("globe-coordinate", "51.0536, -3.72").unwrap();
        assert_eq!(
            (g["latitude"].as_f64(), g["longitude"].as_f64()),
            (Some(51.0536), Some(-3.72))
        );
        assert!((g["precision"].as_f64().unwrap() - 0.0001).abs() < 1e-12);
        assert!(v("globe-coordinate", "91, 0").is_err() && v("globe-coordinate", "51").is_err());
        assert_eq!(
            v("monolingualtext", "Gand").unwrap(),
            json!({"text": "Gand", "language": "fr"})
        );
        assert_eq!(v("commonsMedia", "File:A_b.jpg").unwrap(), "A b.jpg");
        assert!(v("url", "javascript:alert(1)").is_err() && v("wikibase-item", "Gent").is_err());
        assert!(v("wikibase-lexeme", "L1").is_err() && v("string", " ").is_err());
    }
    #[test]
    fn dates_that_can_be_changed() {
        let x = |t: &str, p: i64| {
            let s = json!({"snaktype": "value", "property": "P571", "hash": "h", "datatype": "time", "datavalue": {"type": "time", "value": {"time": t, "precision": p, "calendarmodel": JULIAN}}});
            let x = shown(&s, &Labels::new(), "nl");
            (x.text, x.input, x.editable, x.julian)
        };
        let all = |t: &str, i: &str| (t.to_string(), i.to_string(), true, Some(true));
        assert_eq!(
            x("-0753-04-21T00:00:00Z", 11),
            all("21 april 753 v.Chr.", "21 April 753 BC")
        );
        assert_eq!(x("+0650-00-00T00:00:00Z", 7), all("7e eeuw", "7th century"));
        assert_eq!(
            x("-0040-00-00T00:00:00Z", 8),
            all("jaren 40 v.Chr.", "40s BC")
        );
        assert_eq!(x("+0843-00-00T00:00:00Z", 9), all("843", "0843"));
        assert!(!x("-65000000-00-00T00:00:00Z", 3).2);
    }
    #[test]
    fn names_in_one_language() {
        let e = json!({"labels": {"nl": {"value": "Gent"}, "en": {"value": "Ghent"}}, "aliases": {"nl": [{"value": "Arteveldestad"}]}});
        let n = names(&e);
        assert_eq!((n.len(), n[1].label.as_str()), (2, "Gent"));
        let mut now = n[1].clone();
        now.aliases = vec![
            " Arteveldestad".into(),
            "Gent".into(),
            "Gand ".into(),
            "".into(),
        ];
        let d = difference(&n[1], &tidy(now.clone()));
        assert_eq!(
            d,
            json!({"aliases": {"nl": [{"language": "nl", "value": "Arteveldestad"}, {"language": "nl", "value": "Gand"}]}})
        );
        now.aliases.clear();
        assert_eq!(difference(&n[1], &now)["aliases"]["nl"], json!([]));
        assert_eq!(
            best(
                &json!({"labels": {"mul": {"value": "X"}}}),
                "labels",
                "nl",
                "nl"
            ),
            "X"
        );
        // The reader sees English, the wiki is Swedish.
        let e = json!({"labels": {"sv": {"value": "Lund"}}});
        assert_eq!(best(&e, "labels", "en", "sv"), "Lund");
        assert!(language_code("pt-br") && !language_code("NL") && !language_code("n"));
    }
}
