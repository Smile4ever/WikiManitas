//! Which recent changes "Fighting vandalism" shows: the filters, and how far the app looks for changes that fit them.
//! The wiki filters where it can; the rest happens here, with as few requests as possible.
use crate::{
    db::{db_error, Settings},
    follow::logged_in,
    preferences::account,
    state::AppState,
    vandal::Edit,
    wiki::{
        vandal::{Person, Recent},
        Wiki,
    },
    Res,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    net::IpAddr,
    sync::{atomic::Ordering::SeqCst, Arc},
};
use tauri::State;

/// So many times the app asks for more recent changes, if the filters leave too few.
const ROUNDS: usize = 5;
/// The same for a category, where an answer has 50 pages.
const CATEGORY_ROUNDS: usize = 10;

/// Empty means off. A change has to fit everything that is on.
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Filters {
    /// Accounts younger than so many days.
    pub days: Option<u32>,
    /// Accounts with fewer edits than this.
    pub edits: Option<i64>,
    /// At least one of these tags.
    pub tags: Vec<String>,
    /// At least so many bytes less, or so many more.
    pub removed: Option<i64>,
    pub added: Option<i64>,
    pub category: String,
    /// Also its subcategories.
    pub deep: bool,
}
impl Filters {
    fn size(&self) -> bool {
        self.removed.is_some() || self.added.is_some()
    }
    fn newcomers(&self) -> bool {
        self.days.is_some() || self.edits.is_some()
    }
    fn on(&self) -> bool {
        self.size() || self.newcomers() || !self.tags.is_empty() || !self.category.is_empty()
    }
    fn fits_size(&self, diff: i64) -> bool {
        !self.size()
            || self.removed.is_some_and(|n| diff < 0 && -diff >= n)
            || self.added.is_some_and(|n| diff > 0 && diff >= n)
    }
    fn fits_tags(&self, tags: &[String]) -> bool {
        self.tags.is_empty() || tags.iter().any(|t| self.tags.contains(t))
    }
    /// `since` is the time from which an account is new. What the wiki does not tell hides nothing.
    fn fits_person(&self, p: Option<&Person>, since: &str) -> bool {
        p.is_none_or(|p| {
            (self.days.is_none() || p.since.as_str() >= since)
                && self.edits.is_none_or(|n| p.edits < n)
        })
    }
    /// The category as a search. The wiki itself stops at five levels and 256 subcategories.
    fn search(&self, names: &[String]) -> String {
        let name = crate::quarry::bare(&self.category, names);
        let name = name.replace('_', " ").replace(['"', '\\'], "");
        let how = if self.deep { "deepcat" } else { "incategory" };
        format!("{how}:\"{name}\"")
    }
}

/// What the screen asks for.
pub struct Look<'a> {
    pub count: usize,
    pub without: bool,
    pub waiting: bool,
    pub watchlist: bool,
    /// What is in the list already, and what the filters hid before.
    pub known: HashSet<i64>,
    /// Following live: only the newest changes.
    pub quiet: bool,
    pub filters: &'a Filters,
}
#[derive(Default)]
pub struct Gathered {
    pub rows: Vec<Edit>,
    /// What the filters hid, of the changes the app looked at.
    pub hidden: Vec<i64>,
    pub note: &'static str,
}

/// A time so many days ago, as the wiki writes it.
fn ago(state: &AppState, days: u32) -> Res<String> {
    let sql = "SELECT strftime('%Y-%m-%dT%H:%M:%SZ','now',?1)";
    let db = state.db();
    let r = db.0.query_row(sql, [format!("-{days} days")], |r| {
        r.get::<_, Option<String>>(0)
    });
    Ok(r.map_err(db_error)?.unwrap_or_default())
}
/// Your login, if that account is a patroller. Without a working login you can still look.
pub async fn patroller(state: &AppState, settings: &Settings) -> Option<Arc<Wiki>> {
    let main = settings.as_main_account();
    if main.user.trim().is_empty() {
        return None;
    }
    let may = |w: Arc<Wiki>| async move { Ok(w.may("patrol").await?.then_some(w)) };
    logged_in(state, &main, may).await.ok().flatten()
}
/// Recent changes to the pages on the watchlist. With a search also which titles it finds.
async fn watched(
    state: &AppState,
    settings: &Settings,
    w: &Wiki,
    search: &str,
    note: &mut &'static str,
) -> Res<(Vec<Edit>, Option<HashSet<String>>)> {
    let rows = logged_in(state, &settings.as_main_account(), |w| async move {
        let patrol = w.may("patrol").await?;
        let which = Recent {
            watchlist: true,
            patrol,
            ..Default::default()
        };
        Ok(w.recent_edits(&which).await?.0)
    })
    .await?;
    let oldest = rows.iter().map(|r| r.time.clone()).min();
    let Some(since) = oldest.filter(|_| !search.is_empty()) else {
        return Ok((rows, None));
    };
    let (titles, all) = w.found_since(search, &since).await?;
    if !all {
        *note = "This category is so large that older changes on your watchlist can be missing.";
    }
    Ok((rows, Some(titles)))
}
/// What a category search gives, without what is too old to be a recent change. Returns whether there can be more.
async fn categorized(
    look: &Look<'_>,
    w: &Wiki,
    search: &str,
    from: &mut String,
    since: &str,
) -> Res<(Vec<Edit>, bool)> {
    let f = look.filters;
    let (mut rows, sizes, next) = w.latest_found(search, from).await?;
    if rows.is_empty() && from.is_empty() && !look.quiet {
        return Err(format!(
            "The category {} has no articles, or does not exist.",
            f.category.trim()
        )
        .into());
    }
    let all = rows.len();
    rows.retain(|r| r.time.as_str() >= since);
    let more = next.is_some() && rows.len() == all;
    *from = next.unwrap_or_default();
    if f.size() {
        rows.retain(|r| !look.known.contains(&r.rev));
        let parents: Vec<i64> = rows.iter().map(|r| sizes[&r.rev].0).collect();
        let before = w.sizes(&parents).await?;
        for r in &mut rows {
            let (parent, size) = sizes[&r.rev];
            r.diff = before.get(&parent).map_or(0, |b| size - b);
        }
    }
    Ok((rows, more))
}
/// Takes out what does not fit the filters that the wiki could not apply itself. `bots`: the list can have bots in it.
/// `titles`: the pages of the category, if the list was not made from it.
async fn narrow(
    w: &Wiki,
    f: &Filters,
    rows: &mut Vec<Edit>,
    bots: bool,
    titles: Option<&HashSet<String>>,
    since: &str,
    hidden: &mut Vec<i64>,
) -> Res<()> {
    let mut keep = |rows: &mut Vec<Edit>, fits: &dyn Fn(&Edit) -> bool| {
        rows.retain(|r| {
            let fit = fits(r);
            if !fit {
                hidden.push(r.rev);
            }
            fit
        });
    };
    keep(rows, &|r| {
        f.fits_size(r.diff) && f.fits_tags(&r.tags) && titles.is_none_or(|t| t.contains(&r.title))
    });
    if !f.newcomers() && !bots {
        return Ok(());
    }
    // An IP address is no account; there is nothing to ask about it.
    let names: HashSet<String> = rows
        .iter()
        .filter(|r| r.user.parse::<IpAddr>().is_err())
        .map(|r| r.user.clone())
        .collect();
    let people = w.people(&names).await?;
    for r in rows.iter_mut() {
        r.changes = people.get(&r.user).map(|p| p.edits);
    }
    if bots {
        rows.retain(|r| people.get(&r.user).is_none_or(|p| !p.bot));
    }
    keep(rows, &|r| f.fits_person(people.get(&r.user), since));
    Ok(())
}

/// The next recent changes with each of these tags, or all if the tag is empty.
async fn tagged(
    reader: &Wiki,
    recent: &Recent<'_>,
    places: &mut Vec<(&str, String)>,
) -> Res<Vec<Edit>> {
    let mut out = vec![];
    for (tag, from) in std::mem::take(places) {
        let which = Recent {
            tag,
            from: &from,
            ..*recent
        };
        let (mut rows, next) = reader.recent_edits(&which).await?;
        // The question had the tag, so the answer need not repeat it.
        rows.iter_mut().for_each(|r| r.tags = vec![tag.into()]);
        out.extend(rows);
        places.extend(next.map(|n| (tag, n)));
    }
    Ok(out)
}
/// Recent changes that wait for a patroller; a search does not tell.
async fn waits(reader: &Wiki) -> Res<HashSet<i64>> {
    let which = Recent {
        patrol: true,
        waiting: true,
        ..Default::default()
    };
    let all = reader.recent_edits(&which).await?.0;
    Ok(all
        .iter()
        .filter(|r| r.unpatrolled)
        .map(|r| r.rev)
        .collect())
}

/// The newest changes that fit, without what you judged already and your own edits.
pub async fn gather(
    state: &AppState,
    settings: &Settings,
    w: &Wiki,
    look: &Look<'_>,
    seen: &HashSet<i64>,
) -> Res<Gathered> {
    let f = look.filters;
    let own = [account(settings), account(&settings.as_main_account())];
    let mut names: Vec<String> = vec!["categorie".into(), "category".into()];
    names.extend(settings.other.iter().flat_map(|a| a.cat.clone()));
    let category = !f.category.is_empty();
    let search = if category {
        f.search(&names)
    } else {
        String::new()
    };
    let young = ago(state, f.days.unwrap_or(0))?;
    // The wiki keeps recent changes for a month.
    let month = ago(state, 30)?;
    let patroller = if look.watchlist {
        None
    } else {
        patroller(state, settings).await
    };
    let recent = Recent {
        patrol: patroller.is_some(),
        waiting: look.waiting,
        without: look.without,
        ..Default::default()
    };
    let reader = patroller.as_deref().unwrap_or(w);
    // The wiki takes one tag at a time. Each has its own place in the list, and goes out when it is at the end.
    let mut places: Vec<(&str, String)> = match f.tags.len() {
        0 => vec![("", String::new())],
        _ => f.tags.iter().map(|t| (t.as_str(), String::new())).collect(),
    };
    let rounds = match (look.quiet || !f.on() || look.watchlist, category) {
        (true, _) => 1,
        (false, true) => CATEGORY_ROUNDS,
        (false, false) => (ROUNDS / places.len()).max(1),
    };
    let (mut out, mut from, mut had) = (Gathered::default(), String::new(), HashSet::new());
    let (mut waiting, mut titles) = (None, None);
    for _ in 0..rounds {
        let mut more = false;
        let mut part = vec![];
        if look.watchlist {
            (part, titles) = watched(state, settings, w, &search, &mut out.note).await?;
        } else if category {
            (part, more) = categorized(look, w, &search, &mut from, &month).await?;
            if recent.patrol {
                let all = match waiting.take() {
                    Some(all) => all,
                    None => waits(reader).await?,
                };
                part.iter_mut()
                    .for_each(|r| r.unpatrolled = all.contains(&r.rev));
                waiting = Some(all);
            }
        } else {
            part = tagged(reader, &recent, &mut places).await?;
            more = !places.is_empty();
        }
        part.retain(|r| {
            had.insert(r.rev)
                && !seen.contains(&r.rev)
                && !look.known.contains(&r.rev)
                && !own.contains(&r.user)
                && (!look.without || r.without_account)
                && (!look.waiting || r.unpatrolled)
        });
        let bots = category && !look.watchlist;
        narrow(
            w,
            f,
            &mut part,
            bots,
            titles.as_ref(),
            &young,
            &mut out.hidden,
        )
        .await?;
        out.rows.extend(part);
        if !more || out.rows.len() >= look.count || (!look.quiet && state.stop.load(SeqCst)) {
            break;
        }
    }
    out.rows.sort_by(|a, b| b.time.cmp(&a.time));
    out.rows.truncate(look.count);
    Ok(out)
}

#[derive(Serialize)]
pub struct Tag {
    name: String,
    label: String,
}
/// The change tags of a wiki, with their readable names in the language of the screens.
#[tauri::command]
pub async fn vandal_tags(
    state: State<'_, AppState>,
    wiki: String,
    language: String,
) -> Res<Vec<Tag>> {
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    let tags = Wiki::new(&settings.api_url, &settings.user)?
        .tags(&language)
        .await?;
    let readable = |(name, html): (String, String)| {
        let label = Some(crate::follow::plain(&html)).filter(|l| !l.is_empty());
        Tag {
            label: label.unwrap_or_else(|| name.clone()),
            name,
        }
    };
    Ok(tags.into_iter().map(readable).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn person(since: &str, edits: i64) -> Person {
        Person {
            since: since.into(),
            edits,
            bot: false,
        }
    }
    #[test]
    fn nothing_filled_in_hides_nothing() {
        let f: Filters = serde_json::from_str("{}").unwrap();
        assert!(!f.on() && f.fits_size(0) && f.fits_tags(&[]));
        assert!(f.fits_person(Some(&person("", 9999)), "2026-01-01T00:00:00Z"));
    }
    #[test]
    fn large_removals_or_additions() {
        let f = |removed, added| Filters {
            removed,
            added,
            ..Default::default()
        };
        assert!(f(Some(500), None).fits_size(-500));
        assert!(!f(Some(500), None).fits_size(-499) && !f(Some(500), None).fits_size(800));
        assert!(f(None, Some(500)).fits_size(500) && !f(None, Some(500)).fits_size(-800));
        let both = f(Some(500), Some(1000));
        assert!(both.fits_size(-600) && both.fits_size(1000) && !both.fits_size(600));
        assert!(!f(Some(0), None).fits_size(0));
    }
    #[test]
    fn new_accounts() {
        let f = Filters {
            days: Some(30),
            edits: Some(50),
            ..Default::default()
        };
        let since = "2026-12-01T00:00:00Z";
        assert!(f.fits_person(Some(&person("2026-12-20T08:00:00Z", 3)), since));
        assert!(!f.fits_person(Some(&person("2026-12-20T08:00:00Z", 50)), since));
        assert!(!f.fits_person(Some(&person("2026-11-20T08:00:00Z", 3)), since));
        // The oldest accounts have no date.
        assert!(!f.fits_person(Some(&person("", 3)), since));
        // An IP address, or an account the wiki says nothing about.
        assert!(f.fits_person(None, since));
    }
    #[test]
    fn one_of_the_tags_is_enough() {
        let f = Filters {
            tags: vec!["mw-blank".into(), "mw-replace".into()],
            ..Default::default()
        };
        assert!(f.fits_tags(&["visualeditor".into(), "mw-replace".into()]));
        assert!(!f.fits_tags(&["visualeditor".into()]));
    }
    #[test]
    fn category_as_a_search() {
        let f = |category: &str, deep| Filters {
            category: category.into(),
            deep,
            ..Default::default()
        };
        let names = ["category".to_string(), "Kategorie".to_string()];
        assert_eq!(f("Coffee", true).search(&names), "deepcat:\"Coffee\"");
        assert_eq!(
            f("kategorie: Kaffee_und \"Tee\"", false).search(&names),
            "incategory:\"Kaffee und Tee\""
        );
        assert_eq!(f("A: B", true).search(&names), "deepcat:\"A: B\"");
    }
}
