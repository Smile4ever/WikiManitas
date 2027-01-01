//! Examples with a rule: what should come out of a text, or that the text must stay as it is.
//! They go through all the rules of the task, in order and with its protection, as on a page.
use super::{replace, Rule, Task};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Example {
    pub text: String,
    pub becomes: String,
    /// The text must stay as it is; `becomes` does not count then.
    pub stays: bool,
}
impl Example {
    pub fn wanted(&self) -> &str {
        if self.stays {
            &self.text
        } else {
            &self.becomes
        }
    }
}

/// An example that does not come out as it should. `rule` and `example` are their places, from zero.
#[derive(Debug, Serialize)]
pub struct Failing {
    pub rule: usize,
    pub example: usize,
    pub got: String,
    /// Why hits were left alone, and rules that did not work.
    pub why: Vec<String>,
    /// Without the other rules it comes out right.
    pub alone: bool,
}

/// A task that only finds and replaces, with these rules and the protection of `t`.
pub fn only(t: &Task, rules: Vec<Rule>) -> Task {
    Task {
        rules,
        protecting: t.protecting,
        archives: t.archives,
        spaces: t.spaces.clone(),
        host: t.host.clone(),
        ..Default::default()
    }
}

/// The examples that fail. Those of a rule that is off do not count.
pub fn failing(t: &Task) -> Vec<Failing> {
    let all = only(t, t.rules.clone());
    let mut out = vec![];
    for (rule, r) in t.rules.iter().enumerate().filter(|(_, r)| r.on) {
        for (example, e) in r.examples.iter().enumerate() {
            if e.text.is_empty() {
                continue;
            }
            let u = super::apply(&all, "Preview", &e.text, &[]);
            if u.text == e.wanted() {
                continue;
            }
            let hits = replace::why(&all, "Preview", &e.text, &u);
            let alone = t.rules.len() > 1
                && super::apply(&only(t, vec![r.clone()]), "Preview", &e.text, &[]).text
                    == e.wanted();
            out.push(Failing {
                rule,
                example,
                why: u
                    .notes
                    .into_iter()
                    .chain(Some(hits).filter(|h| !h.is_empty()))
                    .collect(),
                got: u.text,
                alone,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rule(find: &str, door: &str, examples: &[(&str, Option<&str>)]) -> Rule {
        Rule {
            find: find.into(),
            door: door.into(),
            on: true,
            casesensitive: true,
            examples: examples
                .iter()
                .map(|(text, becomes)| Example {
                    text: text.to_string(),
                    becomes: becomes.unwrap_or_default().into(),
                    stays: becomes.is_none(),
                })
                .collect(),
            ..Default::default()
        }
    }
    fn task(rules: Vec<Rule>) -> Task {
        Task {
            rules,
            ..Default::default()
        }
    }
    #[test]
    fn examples_go_through_the_real_rules() {
        let good = [
            ("teh bridge", Some("the bridge")),
            ("{{Cite|teh}}", None),
            ("", Some("x")),
        ];
        assert!(failing(&task(vec![rule("teh", "the", &good)])).is_empty());
        // Protected, so nothing changes; and a text that should have stayed.
        let bad = [
            ("{{Cite|teh}}", Some("{{Cite|the}}")),
            ("tehran", None),
            ("teh", Some("the")),
        ];
        let v = failing(&task(vec![rule("teh", "the", &bad)]));
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].example, v[0].got.as_str()), (0, "{{Cite|teh}}"));
        assert!(v[0].why[0].contains("protected"), "{v:?}");
        assert_eq!((v[1].example, v[1].got.as_str()), (1, "theran"));
        // The same without the protection of the task.
        let mut t = task(vec![rule("teh", "the", &bad[..1])]);
        t.protecting = false;
        assert!(failing(&t).is_empty());
    }
    #[test]
    fn another_rule_can_break_an_example() {
        let mut t = task(vec![
            rule("teh", "the", &[("teh", Some("the"))]),
            rule("the", "a", &[]),
        ]);
        let v = failing(&t);
        assert_eq!((v.len(), v[0].got.as_str(), v[0].alone), (1, "a", true));
        t.rules[1].on = false;
        assert!(failing(&t).is_empty());
        // A rule that is off has nothing to show yet.
        t.rules[0].on = false;
        assert!(failing(&t).is_empty());
    }
    #[test]
    fn rules_without_examples_stay_as_they_were() {
        let r: Rule = serde_json::from_str(r#"{"find":"a","on":true}"#).unwrap();
        assert!(r.examples.is_empty());
        assert!(serde_json::to_value(&r).unwrap().get("examples").is_none());
        let r = rule("a", "b", &[("a", Some("b")), ("c", None)]);
        let back: Rule = serde_json::from_value(serde_json::to_value(&r).unwrap()).unwrap();
        assert_eq!(back.examples, r.examples);
        assert!(task(vec![r]).without_examples().rules[0]
            .examples
            .is_empty());
    }
}
