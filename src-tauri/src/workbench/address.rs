//! A ready-made task: replaces a web address everywhere, by an ordinary rule that you can see and change.
use super::tasks::make_task;
use crate::rules::replace::repairs;
use crate::rules::{pattern::Pattern, summary::short, Rule, Task};
use crate::wiki::Wiki;
use crate::{progress::report, state::AppState, Res};
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering::SeqCst;
use tauri::{AppHandle, State};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Change {
    old: String,
    new: String,
    /// Also with http or https, with or without www. and with or without a slash at the end.
    variants: bool,
    /// Also longer addresses that start with the old one; what comes after it stays.
    starts: bool,
}

#[derive(Serialize)]
pub struct Made {
    task: i64,
    pages: usize,
}

/// "https", "example.org" and "/page?x=1".
fn parts(address: &str) -> Option<(&str, &str, &str)> {
    let (scheme, rest) = address.split_once("://")?;
    let bad = |c: char| c.is_whitespace() || c.is_control() || r#"<>[]{}|"\^`"#.contains(c);
    if !["http", "https"].contains(&scheme.to_lowercase().as_str())
        || address.contains(bad)
        // Those would be code words in a rule.
        || address.contains("%%")
    {
        return None;
    }
    let (host, path) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
    let dot = host.trim_matches('.').contains('.');
    (dot && !host.contains('*') && url::Url::parse(address).is_ok()).then_some((scheme, host, path))
}

fn without_www(host: &str) -> &str {
    match host.get(..4) {
        Some(w) if w.eq_ignore_ascii_case("www.") => &host[4..],
        _ => host,
    }
}

impl Change {
    pub(super) fn checked(mut self) -> Res<Self> {
        (self.old, self.new) = (self.old.trim().into(), self.new.trim().into());
        for x in [&self.old, &self.new] {
            if parts(x).is_none() {
                return Err(format!("This is not a full web address: {x}. It starts with http:// or https:// and has no spaces.").into());
            }
        }
        if self.old == self.new {
            return Err("The old and the new address are the same.".into());
        }
        // http://a.org to http://a.org/en would make /en/en the next time.
        if self.starts && repairs(&self.rule(), &self.new) {
            return Err("The new address starts with the old one, so the task would change it again every time. Untick the longer addresses.".into());
        }
        Ok(self)
    }

    /// The old address: scheme, host and path. A slash at the end that may be missing is not in the path.
    fn old(&self) -> (&str, &str, &str) {
        let (scheme, host, path) = parts(&self.old).unwrap_or_default();
        let bare = path.strip_suffix('/').unwrap_or(path);
        // https://example.org and https://example.org/ are one and the same address.
        let loose = (self.variants || bare.is_empty()) && !path.contains(['?', '#']);
        (scheme, host, if loose { bare } else { path })
    }

    pub(super) fn rule(&self) -> Rule {
        /// What comes after an address in wikitext, perhaps after a full stop or a comma of the sentence.
        const END: &str = r#"(?=[.,;:!?)]*(?:[\s\[\]{}|<>"]|''|$))"#;
        let esc = |s: &str| fancy_regex::escape(s).into_owned();
        let (scheme, host, path) = self.old();
        let site = if self.variants {
            format!(r"https?://(?:www\.)?{}", esc(without_www(host)))
        } else {
            format!("{scheme}://{}", esc(host))
        };
        let whole = parts(&self.old).map_or("", |x| x.2);
        let (old_slash, new_slash) = (whole.ends_with('/'), self.new.ends_with('/'));
        let query = whole.contains(['?', '#']);
        let base = path.strip_suffix('/').unwrap_or(path);
        // May the address also stand there without the slash you typed?
        let loose = self.variants || base.is_empty() || !old_slash;
        let (path, end) = if !self.starts {
            // The path has no slash at the end when both forms count.
            let slash = if !query && (self.variants || path.is_empty()) {
                "/?"
            } else {
                ""
            };
            (path, format!("{slash}{END}"))
        } else if query || !(old_slash || new_slash || path.is_empty()) {
            (path, String::new())
        } else {
            // One slash between the new address and what comes after it, not two and not none.
            let next = if new_slash { "/" } else { "(?=/)" };
            let more = if base.is_empty() && !new_slash {
                "|(?=[?#])"
            } else {
                ""
            };
            let end = if loose {
                format!("|{END}")
            } else {
                String::new()
            };
            (base, format!("(?:{next}{more}{end})"))
        };
        Rule {
            // Not inside another address, such as that of an archive or a translation of the page.
            find: format!(r"(?<![\w/?&]|[?&][\w.-]*=)(?i:{site}){}{end}", esc(path)),
            door: self.new.replace('$', "$$"),
            regex: true,
            casesensitive: true,
            on: true,
            repeat: 1,
            problem_note: self.name(80),
            ..Default::default()
        }
    }

    /// "example.org/old → example.org/new". Without https://, because a wiki can refuse a summary with a link to a blocked site.
    pub(super) fn name(&self, max: usize) -> String {
        let plain = |s: &str| s.split_once("://").map_or(s, |x| x.1).to_string();
        let (o, n) = (plain(&self.old), plain(&self.new));
        let (o, n) = if o == n {
            (self.old.clone(), self.new.clone())
        } else {
            (o, n)
        };
        format!("{} → {}", short(&o, max), short(&n, max))
    }

    pub(super) fn config(&self) -> Task {
        Task {
            rules: vec![self.rule()],
            protecting: false,
            archives: true,
            need_rule: true,
            summary: self.name(200),
            ..Default::default()
        }
    }

    /// What to ask the wiki for: the address, and http or https; empty is both. The wiki gives every address that
    /// starts with it, but www.example.org and example.org are two sites to it.
    pub(super) fn searches(&self) -> (Vec<String>, String) {
        let (scheme, host, path) = self.old();
        // As the wiki stores it: without what comes after #, and é as %C3%A9.
        let path = path.split('#').next().unwrap_or("");
        let whole = format!("https://{host}{path}");
        let path = if path.is_ascii() {
            path.to_string()
        } else {
            url::Url::parse(&whole).map_or(path.into(), |u| {
                format!(
                    "{}{}",
                    u.path(),
                    u.query().map_or(String::new(), |q| format!("?{q}"))
                )
            })
        };
        let host = host.to_lowercase();
        let bare = without_www(&host);
        if self.variants {
            (
                vec![format!("{bare}{path}"), format!("www.{bare}{path}")],
                String::new(),
            )
        } else {
            (vec![format!("{host}{path}")], scheme.to_lowercase())
        }
    }

    /// Would the rule change this address on a page?
    pub(super) fn wanted(&self) -> Res<impl Fn(&str) -> bool + '_> {
        let p = Pattern::new(&self.rule().find, 500_000)?;
        // These can be written in another way on the page than the wiki gives them.
        let unsure = !self.old.is_ascii() || self.old.contains(['%', '#']);
        let bare = |s: &str| s.trim_end_matches('/').to_string();
        Ok(move |url: &str| {
            let done = if self.starts {
                url.starts_with(&self.new)
            } else {
                bare(url) == bare(&self.new)
            };
            !done && (unsure || p.is_match(url).unwrap_or(true))
        })
    }
}

/// The articles that have the old address now. The caller holds the running task.
pub(super) async fn articles(
    state: &AppState,
    settings: &crate::db::Settings,
    change: &Change,
) -> Res<Vec<String>> {
    let w = Wiki::new(&settings.api_url, &settings.user)?;
    let (addresses, protocol) = change.searches();
    let stop = || state.stop.load(SeqCst);
    w.with_address(&addresses, &protocol, "0", change.wanted()?, stop)
        .await
}

/// Finds the articles with the old address, and makes a task of them. Calculating and publishing is up to the user.
#[tauri::command]
pub async fn address_task(
    app: AppHandle,
    state: State<'_, AppState>,
    wiki: String,
    change: Change,
) -> Res<Made> {
    let change = change.checked()?;
    let _busy = state.start()?;
    let settings = state.db().settings()?.for_wiki(&wiki)?;
    report(&app, "Get list".into(), 0, 0);
    let titles = articles(&state, &settings, &change).await?;
    if state.stop.load(SeqCst) {
        return Err("Stopped.".into());
    }
    if titles.is_empty() {
        return Err("No article has a link to this address.".into());
    }
    let task = make_task(&state.db(), &wiki, &change.name(80), Some(change.config()))?;
    let pages = super::list::add_titles_to(&state, task, &titles)?;
    Ok(Made { task, pages })
}

#[cfg(test)]
mod tests {
    use super::*;
    const OLD: &str = "http://www.ibzdgip.fgov.be/result/nl/main.html";
    const NEW: &str = "https://verkiezingsresultaten.belgium.be/nl";

    fn change(old: &str, new: &str, variants: bool, starts: bool) -> Change {
        Change {
            old: old.into(),
            new: new.into(),
            variants,
            starts,
        }
    }
    fn on(c: &Change, text: &str) -> String {
        crate::rules::apply(&c.config(), "T", text, &[]).text
    }

    #[test]
    fn in_wikitext() {
        let c = change(OLD, NEW, true, false);
        for before in [
            "[", "* ", "|url=", "| url = ", "<ref>", "", "(", "{{URL|", "\n", "\"", "Site:",
        ] {
            for after in [
                " Results]",
                "]",
                "|x",
                "}}",
                "</ref>",
                "",
                "\n",
                ".",
                ", and",
                ").",
                "''",
                "\" ",
            ] {
                let text = |a: &str| format!("{before}{a}{after}");
                assert_eq!(on(&c, &text(OLD)), text(NEW), "{before}…{after}");
            }
        }
        let cite = |a: &str| {
            format!("A.<ref name=\"x\">{{{{Cite web |url={a} |title=T |archive-url=https://web.archive.org/web/2010/{OLD} |url-status=dead}}}}</ref> [https://archive.today/2012/{OLD} b] <!-- {OLD} --> [[File:A.jpg|thumb|From [{a} here]]]")
        };
        assert_eq!(on(&c, &cite(OLD)), cite(NEW));
    }
    #[test]
    fn variants() {
        let all = [
            "http://www.ibzdgip.fgov.be/result/nl/main.html",
            "https://www.ibzdgip.fgov.be/result/nl/main.html",
            "http://ibzdgip.fgov.be/result/nl/main.html/",
            "HTTPS://IBZdgip.fgov.be/result/nl/main.html",
        ];
        for a in all {
            for typed in all {
                let c = change(typed, NEW, true, false);
                assert_eq!(
                    on(&c, &format!("[{a} x]")),
                    format!("[{NEW} x]"),
                    "{typed} {a}"
                );
                assert!(c.wanted().unwrap()(a));
            }
            let c = change(OLD, NEW, false, false);
            assert_eq!(on(&c, a) == NEW, a == OLD, "{a}");
        }
    }
    #[test]
    fn not_in_a_longer_address() {
        let c = change(OLD, NEW, true, false);
        for a in [
            "http://www.ibzdgip.fgov.be/result/nl/main.html5",
            "http://www.ibzdgip.fgov.be/result/nl/main.html?x=1",
            "http://www.ibzdgip.fgov.be/result/nl/main.html#x",
            "http://www.ibzdgip.fgov.be/result/nl/main.html/x",
            "http://www.ibzdgip.fgov.be/result/nl/main.html.old",
            "http://www.ibzdgip.fgov.be/result/nl/Main.html",
            "http://www.ibzdgip.fgov.be/result/nl/mainxhtml",
            "http://mirror.org/http://www.ibzdgip.fgov.be/result/nl/main.html",
            "http://translate.org/?u=http://www.ibzdgip.fgov.be/result/nl/main.html",
            "http://translate.org/?a=1&page_url=http://www.ibzdgip.fgov.be/result/nl/main.html",
            "http://old.ibzdgip.fgov.be/result/nl/main.html",
        ] {
            let text = format!("[{a} x] {{{{Cite web|url={a}}}}}");
            assert_eq!(on(&c, &text), text);
            assert!(!c.wanted().unwrap()(a), "{a}");
        }
        // A site without a path.
        for old in ["http://a.org", "http://a.org/"] {
            for variants in [true, false] {
                let c = change(old, "https://b.org/x", variants, false);
                assert_eq!(
                    on(&c, "[http://a.org] [http://a.org/ y]"),
                    "[https://b.org/x] [https://b.org/x y]"
                );
                for a in [
                    "http://a.org/x",
                    "http://a.org.uk",
                    "http://a.org:80/",
                    "http://a.org?x",
                    "http://a.organic",
                ] {
                    assert_eq!(on(&c, a), a);
                }
            }
        }
    }
    #[test]
    fn addresses_that_start_with_it() {
        for (old, new, text, expected) in [
            ("http://a.org/x", "https://b.org/y", "http://a.org/x http://a.org/x/z?q=1 http://a.org/xy", "https://b.org/y https://b.org/y/z?q=1 https://b.org/yy"),
            ("http://a.org/x/", "https://b.org/y", "http://a.org/x/ http://a.org/x/z http://a.org/x http://a.org/xy", "https://b.org/y/ https://b.org/y/z https://b.org/y http://a.org/xy"),
            ("http://a.org/x", "https://b.org/y/", "http://a.org/x http://a.org/x/z http://a.org/xy", "https://b.org/y/ https://b.org/y/z http://a.org/xy"),
            ("http://a.org", "https://b.org", "[http://a.org] http://a.org/z http://a.org?q http://a.org.uk/z http://a.org:80/", "[https://b.org] https://b.org/z https://b.org?q http://a.org.uk/z http://a.org:80/"),
            ("http://a.org", "https://b.org/", "[http://a.org] http://a.org/z", "[https://b.org/] https://b.org/z"),
            ("http://a.org/?id=", "https://b.org/", "http://www.a.org/?id=12", "https://b.org/12"),
            ("http://a.org", "https://a.org", "http://a.org/z https://a.org/z https://web.archive.org/web/2010/http://a.org/z", "https://a.org/z https://a.org/z https://web.archive.org/web/2010/http://a.org/z"),
        ] {
            assert_eq!(on(&change(old, new, true, true), text), expected, "{old} {new}");
        }
        // Exactly as typed: the slash has to be there.
        let c = change("http://a.org/x/", "https://b.org/y/", false, true);
        assert_eq!(
            on(&c, "http://a.org/x http://a.org/x/z"),
            "http://a.org/x https://b.org/y/z"
        );
    }
    #[test]
    fn special_characters() {
        let c = change(
            "http://a.org/a+b(c).php?x=$1&y=*",
            "https://b.org/?p=$1&q=$&",
            true,
            false,
        );
        assert_eq!(
            on(&c, "[http://a.org/a+b(c).php?x=$1&y=* z]"),
            "[https://b.org/?p=$1&q=$& z]"
        );
        assert_eq!(
            on(&c, "[http://a.org/aab(c).php?x=$1&y=* z]"),
            "[http://a.org/aab(c).php?x=$1&y=* z]"
        );
        let c = change("http://a.org/é", "https://b.org/", true, false);
        assert_eq!(on(&c, "http://a.org/é"), "https://b.org/");
        assert_eq!(c.searches().0[0], "a.org/%C3%A9");
    }
    #[test]
    fn asks_the_wiki() {
        let s = |old: &str, variants| change(old, NEW, variants, false).searches();
        assert_eq!(
            s("http://WWW.A.org/X/", true),
            (vec!["a.org/X".into(), "www.a.org/X".into()], String::new())
        );
        assert_eq!(
            s("http://WWW.A.org/X/", false),
            (vec!["www.a.org/X/".into()], "http".into())
        );
        assert_eq!(s("https://a.org/", true).0, ["a.org", "www.a.org"]);
        assert_eq!(s("https://a.org/x#y", false).0, ["a.org/x"]);
        // A page that has only the new address is not in the list.
        for starts in [true, false] {
            let c = change("http://a.org/x", "https://a.org/x", true, starts);
            let wanted = c.wanted().unwrap();
            assert!(wanted("http://a.org/x") && !wanted("https://a.org/x"));
        }
    }
    #[test]
    fn refuses_what_is_no_address() {
        let ok = |old: &str, new: &str, starts| change(old, new, true, starts).checked().is_ok();
        assert!(ok(&format!(" {OLD} "), NEW, false));
        for bad in [
            "",
            "www.a.org",
            "ftp://a.org",
            "http://a.org/a b",
            "http://",
            "http://a",
            "http://*.a.org",
            "http://a.org/%%title%%",
            "http://a.org|b",
        ] {
            assert!(!ok(bad, NEW, false) && !ok(OLD, bad, false), "{bad}");
        }
        assert!(!ok(OLD, OLD, false));
        assert!(
            ok("http://a.org", "https://a.org/en", false)
                && !ok("http://a.org", "https://a.org/en", true)
        );
        assert!(ok("http://a.org", "https://a.org", true));
    }
    #[test]
    fn the_task_says_what_it_does() {
        let c = change(OLD, NEW, true, false).config();
        assert_eq!(
            c.summary,
            "www.ibzdgip.fgov.be/result/nl/main.html → verkiezingsresultaten.belgium.be/nl"
        );
        assert!(!c.protecting && c.archives && c.need_rule);
        assert!(crate::rules::pattern::errors(&c.rules[0], 0).is_empty());
        assert_eq!(
            change("http://a.org", "https://a.org", true, false).name(80),
            "http://a.org → https://a.org"
        );
    }
}
