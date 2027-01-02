//! A talk page from its wikitext: who said what, and where an answer goes. For wikis without DiscussionTools, and for
//! topics where nobody signed. Also makes wikitext of what somebody typed as ordinary text.
use crate::aitools::headings;
use crate::error::{Error, Kind};
use crate::Res;
use serde::Deserialize;

/// Something that was said, in one piece of the text.
#[derive(Debug, Clone, PartialEq)]
pub struct Said {
    /// Where it begins, and the end of its last line.
    pub from: usize,
    pub to: usize,
    /// The signs before the line, such as ":*". Their number is how deep it is.
    pub prefix: String,
    /// Empty if nobody signed.
    pub author: String,
    /// The time as it is in the signature.
    pub stamp: String,
}
impl Said {
    pub fn depth(&self) -> usize {
        self.prefix.len()
    }
}
#[derive(Debug)]
pub struct Topic {
    /// Without markup. Empty for what is above the first heading.
    pub heading: String,
    pub level: usize,
    /// Above the first comment there is nothing else, so this is where the text begins.
    pub body: usize,
    pub end: usize,
    pub said: Vec<Said>,
}

/// What an answer belongs to. Without an author it goes below everything in the topic.
#[derive(Deserialize, Default, Debug, Clone)]
#[serde(default)]
pub struct Target {
    /// What DiscussionTools calls the comment. Empty if the app read the text itself.
    pub id: String,
    pub heading: String,
    pub author: String,
    pub stamp: String,
}

/// The same text with spaces where nothing counts, so that every place stays the same.
pub fn blanked(text: &str) -> String {
    lazy!(
        ASIDE,
        r"(?is)<!--.*?(?:-->|\z)|<nowiki>.*?</nowiki>|<pre\b[^>]*>.*?</pre>|<syntaxhighlight\b[^>]*>.*?</syntaxhighlight>"
    );
    ASIDE
        .replace_all(text, |c: &regex::Captures| {
            c[0].bytes()
                .map(|b| if b == b'\n' { '\n' } else { ' ' })
                .collect::<String>()
        })
        .into_owned()
}

/// A heading or a name without links, bold type and the like.
pub fn plain(s: &str) -> String {
    lazy!(TAG, r"</?[A-Za-z][^<>]*>|<!--.*?-->");
    lazy!(LINK, r"\[\[:?(?:[^\[\]|]*\|)?([^\[\]|]*)\]\]");
    lazy!(OUT, r"\[https?://[^\s\]]+\s+([^\]]+)\]");
    let s = TAG.replace_all(s, "");
    let s = LINK.replace_all(&s, "$1");
    let s = OUT
        .replace_all(&s, "$1")
        .replace("'''", "")
        .replace("''", "");
    let s = html_escape::decode_html_entities(&s).replace(['_', '\u{a0}'], " ");
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A time as wikis write it in a signature, in any language.
pub fn moments() -> &'static regex::Regex {
    lazy!(
        STAMP,
        r"(?:\d{1,2}[:.]\d{2}[^\[\]{}|\n]{3,50}?\d{4}[^\[\]{}|()\n]{0,12}|(?:\d{1,2}\.?\s+(?:de\s+)?\p{L}[\p{L}\p{M}.]*\s+(?:de\s+)?)?\d{4}[^\[\]{}|\n]{1,50}?\d{1,2}[:.]\d{2}(?::\d{2})?\s*)\([\p{L}\p{M}\d+\-−: ]{1,9}\)"
    );
    &STAMP
}

/// The name and the time of a signature at the end of this line. `spaces`: what the wiki calls the namespaces for users.
pub fn signature(line: &str, spaces: &[String]) -> Option<(String, String)> {
    lazy!(LINK, r"\[\[\s*:?\s*([^\[\]|#]+?)\s*(?:[|#][^\[\]]*)?\]\]");
    lazy!(
        ADDRESS,
        r"^(?:\d{1,3}(?:\.\d{1,3}){3}|[0-9A-Fa-f]{0,4}(?::[0-9A-Fa-f]{0,4}){3,7}|~\d{4}-[\d-]+)$"
    );
    lazy!(
        UNSIGNED,
        r"(?i)\{\{\s*(?:subst:)?unsigned[^|{}]*\|\s*(?:1=)?([^|{}]+?)\s*(?:\|\s*(?:2=)?([^|{}]*?)\s*)?\}\}\s*$"
    );
    if let Some(c) = UNSIGNED.captures(line) {
        let stamp = c.get(2).map_or("", |m| m.as_str());
        return Some((c[1].into(), stamp.into()));
    }
    let stamp = moments().find_iter(line).last()?;
    // A few words can follow, such as "(edited)". More than that, and it is a quotation.
    if plain(&line[stamp.end()..]).chars().count() > 40 {
        return None;
    }
    let who = LINK.captures_iter(&line[..stamp.start()]).filter_map(|c| {
        let (space, name) = c.get(1)?.as_str().split_once(':')?;
        let name = name.trim().replace('_', " ");
        // "Special:Contributions/192.0.2.1", in any language.
        let last = name.rsplit('/').next().unwrap_or("").trim();
        if ADDRESS.is_match(last) {
            return Some(last.to_string());
        }
        let space = space.trim().replace('_', " ").to_lowercase();
        let known = ["user", "user talk"].contains(&space.as_str())
            || spaces.iter().any(|s| s.to_lowercase() == space);
        let name = name.split('/').next().unwrap_or("").trim();
        (known && !name.is_empty()).then(|| name.to_string())
    });
    Some((who.last()?, stamp.as_str().trim().into()))
}

fn prefix(line: &str) -> &str {
    let n = line
        .bytes()
        .take_while(|b| matches!(b, b'*' | b':' | b'#'))
        .count();
    &line[..n]
}
/// Only templates or the end of a table, such as {{Archive bottom}}: nobody says that.
fn no_words(s: &str) -> bool {
    lazy!(
        ONLY,
        r"^(?:\s|\{\{[^{}]*\}\}|\|\}|\}\}|</?[A-Za-z][^<>]*>)*$"
    );
    ONLY.is_match(s)
}

fn comments(text: &str, body: usize, end: usize, spaces: &[String]) -> Vec<Said> {
    let mut out: Vec<Said> = vec![];
    let (mut at, mut begin, mut last) = (body, None::<usize>, body);
    let first = |from: usize| prefix(text[from..end].lines().next().unwrap_or("")).to_string();
    for line in text[body..end].split_inclusive('\n') {
        let (from, whole) = (at, line.trim_end());
        at += line.len();
        if whole.is_empty() {
            continue;
        }
        let start = *begin.get_or_insert(from);
        last = from + whole.len();
        if let Some((author, stamp)) = signature(whole, spaces) {
            // Somebody who begins with a list, or ends with one, is no deeper for that.
            let (a, b) = (first(start), prefix(whole));
            let prefix = if b.len() < a.len() { b.into() } else { a };
            out.push(Said {
                from: start,
                to: last,
                prefix,
                author,
                stamp,
            });
            begin = None;
        }
    }
    if let Some(from) = begin.filter(|b| !no_words(&text[*b..last])) {
        out.push(Said {
            from,
            to: last,
            prefix: first(from),
            author: String::new(),
            stamp: String::new(),
        });
    }
    out
}

/// The topics of a page, in order. What is above the first heading comes first, if there is anything.
pub fn topics(text: &str, spaces: &[String]) -> Vec<Topic> {
    let text = &blanked(text);
    let all = headings(text);
    let first = all.first().map_or(text.len(), |h| h.from);
    let mut out = vec![];
    if !text[..first].trim().is_empty() {
        out.push(Topic {
            heading: String::new(),
            level: 0,
            body: 0,
            end: first,
            said: comments(text, 0, first, spaces),
        });
    }
    for (n, h) in all.iter().enumerate() {
        let end = all.get(n + 1).map_or(text.len(), |x| x.from);
        out.push(Topic {
            heading: plain(&h.name),
            level: h.level,
            body: h.body,
            end,
            said: comments(text, h.body, end, spaces),
        });
    }
    out
}

pub fn gone() -> Error {
    Error::new(Kind::NotSaved, "This comment is no longer on the page. It may have been changed or moved to an archive. Your text is kept.")
}
const TWICE: &str =
    "The app cannot tell where this answer belongs. Open the page in the editor and reply there.";

/// The page with an answer below what it answers, and below the answers that are already there.
pub fn with_answer(text: &str, to: &Target, answer: &str, spaces: &[String]) -> Res<String> {
    let all = topics(text, spaces);
    let heading = plain(&to.heading);
    let mut fits = all.iter().filter(|t| t.heading == heading);
    let (place, prefix) = if to.author.is_empty() {
        let t = fits.next().ok_or_else(gone)?;
        if fits.next().is_some() {
            return Err(TWICE.into());
        }
        (t.body + text[t.body..t.end].trim_end().len(), ":".into())
    } else {
        let mut found = fits.flat_map(|t| {
            let mine = |s: &Said| s.author == to.author && s.stamp == to.stamp;
            let places = t.said.iter().enumerate().filter(move |(_, s)| mine(s));
            places.map(move |(n, _)| (t, n))
        });
        let (t, n) = found.next().ok_or_else(gone)?;
        if found.next().is_some() {
            return Err(TWICE.into());
        }
        let (said, depth) = (&t.said[n], t.said[n].depth());
        let below: Vec<&Said> = t.said[n + 1..]
            .iter()
            .take_while(|s| s.depth() > depth)
            .collect();
        // The same signs as the other answers, so that the wiki makes one list of them.
        let prefix = below.last().map_or_else(
            || format!("{}:", said.prefix),
            |s| s.prefix[..=depth].to_string(),
        );
        (below.last().unwrap_or(&said).to, prefix)
    };
    let lines: String = answer.lines().map(|l| format!("\n{prefix} {l}")).collect();
    Ok(format!("{}{lines}{}", &text[..place], &text[place..]))
}

/// A comment as simple HTML. Everything in it is made harmless first; only links and paragraphs come back.
pub fn html(text: &str) -> String {
    lazy!(TAG, r"(?s)</?[A-Za-z][^<>]*>|<!--.*?-->");
    lazy!(LINK, r"\[\[:?([^\[\]|]+)(?:\|([^\[\]]*))?\]\]");
    lazy!(OUT, r"\[(https?://[^\s\[\]]+)(?:\s+([^\[\]]*))?\]");
    let clean = TAG.replace_all(text, "");
    let mut out = String::new();
    for line in clean.lines() {
        let line = line[prefix(line).len()..].trim();
        if line.is_empty() {
            continue;
        }
        let safe = html_escape::encode_double_quoted_attribute(
            html_escape::decode_html_entities(line).as_ref(),
        )
        .replace("'''", "")
        .replace("''", "");
        let safe = OUT.replace_all(&safe, |c: &regex::Captures| {
            let name = c.get(2).map_or(&c[1], |m| m.as_str());
            format!("<a href=\"{}\">{name}</a>", &c[1])
        });
        let safe = LINK.replace_all(&safe, |c: &regex::Captures| {
            let title = html_escape::decode_html_entities(c[1].trim()).replace(' ', "_");
            let to: String = url::form_urlencoded::byte_serialize(title.as_bytes()).collect();
            let name = c
                .get(2)
                .map(|m| m.as_str())
                .filter(|n| !n.is_empty())
                .unwrap_or(&c[1]);
            format!("<a href=\"/wiki/{to}\">{name}</a>")
        });
        out += &format!("<p>{safe}</p>");
    }
    out
}

fn entity(c: char) -> String {
    format!("&#{};", c as u32)
}
/// Ordinary text in a line: signs that mean something to a wiki stay what was typed. A link such as [[Coffee]] still works.
fn inline(line: &str) -> String {
    lazy!(ENTITY, r"&(#?\w+;)");
    lazy!(SPECIAL, r"'{2,}|\{\{|\}\}|\{\||-\{|~{3,}|__[\p{Lu}_]+__");
    lazy!(SPACE, r"\[\[\s*([^\[\]|:]+:)");
    let s = ENTITY.replace_all(line, "&amp;$1").replace('<', "&lt;");
    let s = SPECIAL.replace_all(&s, |c: &regex::Captures| {
        let sign = |c: char| match c.is_alphabetic() {
            true => c.to_string(),
            false => entity(c),
        };
        c[0].chars().map(sign).collect::<String>()
    });
    // To link to a picture or a category, not to put it on the page.
    SPACE.replace_all(&s, "[[:$1").trim().to_string()
}
/// What somebody typed as ordinary text, as wikitext. Every line that is not empty is a paragraph.
pub fn from_plain(text: &str) -> Vec<String> {
    let lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    lines
        .map(|l| {
            let l = inline(l);
            match l.chars().next() {
                Some(c) if "*#:;=|!".contains(c) || l.starts_with("----") => {
                    format!("{}{}", entity(c), &l[c.len_utf8()..])
                }
                _ => l,
            }
        })
        .collect()
}
/// A subject as it goes between the signs of a heading.
pub fn subject(text: &str) -> String {
    inline(&text.split_whitespace().collect::<Vec<_>>().join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spaces(s: &[&str]) -> Vec<String> {
        s.iter().map(|x| x.to_string()).collect()
    }
    const PAGE: &str = "{{Talk header}}\n\n== A [[Coffee|cup]] ==\nIs it hot? [[User:An|An]] ([[User talk:An|talk]]) 10:00, 1 May 2026 (UTC)\n:Yes. [[User:Bo|Bo]] 10:05, 1 May 2026 (UTC)\n::Really? [[User:An|An]] 10:06, 1 May 2026 (UTC)\n* No:\n* never. [[User talk:Cy|Cy]] 11:00, 2 May 2026 (UTC)\n** Why? [[User:Bo|Bo]] 11:05, 2 May 2026 (UTC)\n*: So. [[User:An|An]] 11:09, 2 May 2026 (UTC)\n{{outdent}} Enough. [[User:Bo|Bo]] 12:00, 3 May 2026 (UTC)\n\n== Empty ==\nNobody signed this.\n\n== Same ==\nx\n== Same ==\ny\n";
    fn to(heading: &str, author: &str, stamp: &str) -> Target {
        Target {
            heading: heading.into(),
            author: author.into(),
            stamp: stamp.into(),
            ..Default::default()
        }
    }
    fn answered(t: &Target) -> Res<String> {
        let out = with_answer(PAGE, t, "Ok. ~~~~", &[])?;
        // Nothing else changed.
        let new: Vec<&str> = out.lines().filter(|l| l.contains("~~~~")).collect();
        assert_eq!(new.len(), 1);
        assert_eq!(out.replacen(&format!("\n{}", new[0]), "", 1), PAGE);
        let before = out.lines().take_while(|l| !l.contains("~~~~")).last();
        Ok(format!("{} | {}", before.unwrap_or(""), new[0]))
    }

    #[test]
    fn who_said_what() {
        let t = topics(PAGE, &[]);
        let names: Vec<_> = t.iter().map(|t| t.heading.as_str()).collect();
        assert_eq!(names, ["", "A cup", "Empty", "Same", "Same"]);
        assert!(t[0].said.is_empty(), "only a template");
        let said: Vec<_> = t[1]
            .said
            .iter()
            .map(|s| (s.prefix.as_str(), s.author.as_str()))
            .collect();
        assert_eq!(
            said,
            [
                ("", "An"),
                (":", "Bo"),
                ("::", "An"),
                ("*", "Cy"),
                ("**", "Bo"),
                ("*:", "An"),
                ("", "Bo")
            ]
        );
        assert!(PAGE[t[1].said[3].from..t[1].said[3].to].starts_with("* No:\n* never."));
        assert_eq!(t[2].said.len(), 1);
        assert_eq!(t[2].said[0].author, "");
    }
    #[test]
    fn signatures_in_several_languages() {
        for (line, space, who, stamp) in [
            ("Ja. [[Gebruiker:Jan|Jan]] ([[Overleg gebruiker:Jan|overleg]]) 3 okt 2026 14:05 (CEST)", "Gebruiker", "Jan", "3 okt 2026 14:05 (CEST)"),
            ("Hi [[Benutzerin:Eva|Eva]] ([[Benutzerin Diskussion:Eva|Diskussion]]) 14:05, 3. Okt. 2026 (CEST)", "Benutzerin Diskussion", "Eva", "14:05, 3. Okt. 2026 (CEST)"),
            ("はい。--[[利用者:山田|山田]]([[利用者‐会話:山田|会話]]) 2026年10月19日 (月) 03:54 (UTC)", "利用者", "山田", "2026年10月19日 (月) 03:54 (UTC)"),
            ("نعم [[مستخدم:علي|علي]] ([[نقاش المستخدم:علي|نقاش]]) 03:54، 19 أكتوبر 2026 (ت ع م)", "مستخدم", "علي", "03:54، 19 أكتوبر 2026 (ت ع م)"),
            ("Oui [[Utilisateur:Léa|Léa]] ([[Discussion utilisateur:Léa|discuter]]) 19 octobre 2026 à 05:54 (CEST)", "Utilisateur", "Léa", "19 octobre 2026 à 05:54 (CEST)"),
            ("Ja [[Användare:Bo|Bo]] 19 oktober 2026 kl. 05.54 (CEST)", "Användare", "Bo", "19 oktober 2026 kl. 05.54 (CEST)"),
            ("হ্যাঁ [[ব্যবহারকারী:রবি|রবি]] ০৩:৫৪, ১৯ অক্টোবর ২০২৬ (ইউটিসি)", "ব্যবহারকারী", "রবি", "০৩:৫৪, ১৯ অক্টোবর ২০২৬ (ইউটিসি)"),
            ("x <small>—Preceding unsigned comment added by [[Special:Contributions/192.0.2.1|192.0.2.1]] ([[User talk:192.0.2.1|talk]]) 10:00, 1 May 2026 (UTC)</small>", "", "192.0.2.1", "10:00, 1 May 2026 (UTC)"),
            ("x [[Spécial:Contributions/~2026-12345-6|~2026-12345-6]] 10:00, 1 May 2026 (UTC)", "", "~2026-12345-6", "10:00, 1 May 2026 (UTC)"),
            ("x {{unsigned|Kim|10:00, 1 May 2026 (UTC)}}", "", "Kim", "10:00, 1 May 2026 (UTC)"),
            ("As [[User:An]] wrote at 10:00, 1 May 2026 (UTC), this is not what anybody here wanted to see happen", "", "", ""),
            ("See [[Coffee]] of 10:00, 1 May 2026 (UTC)", "", "", ""),
        ] {
            let found = signature(line, &spaces(&[space])).unwrap_or_default();
            assert_eq!((found.0.as_str(), found.1.as_str()), (who, stamp), "{line}");
        }
    }
    #[test]
    fn an_answer_goes_below_the_others_with_the_same_signs() {
        let a = |author, stamp| answered(&to("A cup", author, stamp)).unwrap();
        assert!(
            a("Bo", "10:05, 1 May 2026 (UTC)").ends_with("10:06, 1 May 2026 (UTC) | :: Ok. ~~~~")
        );
        assert!(a("An", "10:06, 1 May 2026 (UTC)").ends_with(" | ::: Ok. ~~~~"));
        assert!(
            a("Cy", "11:00, 2 May 2026 (UTC)").ends_with("11:09, 2 May 2026 (UTC) | *: Ok. ~~~~")
        );
        assert!(
            a("Bo", "11:05, 2 May 2026 (UTC)").ends_with("11:05, 2 May 2026 (UTC) | **: Ok. ~~~~")
        );
        // Below everything that answers the first one, and above the comment that begins at the left again.
        assert!(a("An", "10:00, 1 May 2026 (UTC)").starts_with("*: So."));
        assert!(a("Bo", "12:00, 3 May 2026 (UTC)").starts_with("{{outdent}} Enough."));
        assert_eq!(
            answered(&to("Empty", "", "")).unwrap(),
            "Nobody signed this. | : Ok. ~~~~"
        );
    }
    #[test]
    fn several_lines_stay_one_answer() {
        let t = to("A cup", "An", "10:06, 1 May 2026 (UTC)");
        let out = with_answer(PAGE, &t, "One\nTwo ~~~~", &[]).unwrap();
        assert!(out.contains("(UTC)\n::: One\n::: Two ~~~~\n* No:"));
    }
    #[test]
    fn refuses_when_the_place_is_gone_or_unclear() {
        let e = |t: &Target| with_answer(PAGE, t, "x", &[]).unwrap_err();
        assert_eq!(e(&to("A cup", "Di", "10:05, 1 May 2026 (UTC)")), gone());
        assert_eq!(e(&to("Gone", "", "")), gone());
        assert_eq!(e(&to("Same", "", "")), TWICE);
        let twice = PAGE.replace("10:06, 1 May", "10:00, 1 May");
        let t = to("A cup", "An", "10:00, 1 May 2026 (UTC)");
        assert_eq!(with_answer(&twice, &t, "x", &[]).unwrap_err(), TWICE);
    }
    #[test]
    fn what_is_hidden_is_no_heading_or_comment() {
        let t = "<!--\n== No ==\n-->\n== Yes ==\n<nowiki>[[User:An]] 10:00, 1 May 2026 (UTC)</nowiki> é\n";
        let all = topics(t, &[]);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].said[0].author, "");
    }
    #[test]
    fn html_of_a_comment_is_harmless() {
        let h = html(":See [[Tea & milk|\"tea\"]] <script>alert(1)</script> [https://a.example/?a=\"b x] &lt;img src=x onerror=y&gt;\n:: [[User:A\" onclick=\"b]] '''x'''");
        assert!(
            !h.contains("<script") && !h.contains("<img") && !h.contains("\" onclick"),
            "{h}"
        );
        assert!(
            h.contains("<a href=\"/wiki/Tea_%26_milk\">&quot;tea&quot;</a>"),
            "{h}"
        );
        assert!(h.starts_with("<p>See ") && h.ends_with("x</p>"), "{h}");
    }
    #[test]
    fn ordinary_text_stays_what_was_typed() {
        for (typed, wanted) in [
            ("Hi\n\n  there  ", "Hi\nthere"),
            ("* one", "&#42; one"),
            ("= x =", "&#61; x ="),
            (
                "{{delete}} <ref>",
                "&#123;&#123;delete&#125;&#125; &lt;ref>",
            ),
            ("a ~~~~ b", "a &#126;&#126;&#126;&#126; b"),
            (
                "[[Coffee]] [[Category:Tea]] [[:File:A.jpg]]",
                "[[Coffee]] [[:Category:Tea]] [[:File:A.jpg]]",
            ),
            (
                "it's ''x'' &nbsp; & __NOTOC__",
                "it's &#39;&#39;x&#39;&#39; &amp;nbsp; & &#95;&#95;NOTOC&#95;&#95;",
            ),
            (
                "https://a.example/b__c?d=1&e=2",
                "https://a.example/b__c?d=1&e=2",
            ),
        ] {
            assert_eq!(from_plain(typed).join("\n"), wanted, "{typed}");
        }
        assert_eq!(subject(" A\n {{b}} "), "A &#123;&#123;b&#125;&#125;");
    }
}
