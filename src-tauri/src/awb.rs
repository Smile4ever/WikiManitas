//! Reads a settings file of AutoWikiBrowser: rules, advanced rules, categories, files, skips, summary and the list of pages.
use crate::rules::{Rule, Task};
use quick_xml::{escape::unescape, events::Event};
use serde::Serialize;

#[derive(Debug, Default)]
struct Node {
    name: String,
    attrs: Vec<(String, String)>,
    text: String,
    children: Vec<Node>,
}
impl Node {
    fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|c| c.name == name)
    }
    fn text(&self, name: &str) -> String {
        self.child(name).map(|c| c.text.clone()).unwrap_or_default()
    }
    fn on(&self, name: &str) -> bool {
        self.text(name).trim() == "true"
    }
    fn attr(&self, name: &str) -> &str {
        self.attrs.iter().find(|a| a.0 == name).map_or("", |a| &a.1)
    }
}

fn node(e: &quick_xml::events::BytesStart) -> Node {
    Node {
        name: e.name().as_ref().to_string(),
        attrs: e
            .attributes()
            .flatten()
            .map(|a| {
                (
                    a.key.local_name().as_ref().to_string(),
                    unescape(&a.value)
                        .map(|v| v.into_owned())
                        .unwrap_or_default(),
                )
            })
            .collect(),
        ..Default::default()
    }
}
fn parse(xml: &str) -> Option<Node> {
    let mut r = quick_xml::Reader::from_str(xml);
    let mut open = vec![Node::default()];
    loop {
        match r.read_event().ok()? {
            Event::Start(e) => {
                if open.len() > 200 {
                    return None;
                }
                open.push(node(&e));
            }
            Event::Empty(e) => open.last_mut()?.children.push(node(&e)),
            Event::Text(e) => open.last_mut()?.text.push_str(&e),
            Event::GeneralRef(e) => open
                .last_mut()?
                .text
                .push_str(&unescape(&format!("&{};", &*e)).ok()?),
            Event::CData(e) => open.last_mut()?.text.push_str(&e),
            Event::End(_) => {
                let n = open.pop()?;
                open.last_mut()?.children.push(n);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if open.len() != 1 {
        return None;
    }
    open.pop()?
        .children
        .into_iter()
        .find(|n| n.name == "AutoWikiBrowserPreferences")
}

/// .NET options that a pattern itself has to state here.
fn flags(find: &str, options: &str) -> String {
    let f: String = [
        ("Singleline", 's'),
        ("Multiline", 'm'),
        ("IgnorePatternWhitespace", 'x'),
    ]
    .iter()
    .filter(|(n, _)| options.contains(n))
    .map(|x| x.1)
    .collect();
    if f.is_empty() || find.is_empty() {
        find.into()
    } else {
        format!("(?{f}){find}")
    }
}
fn first_loose(name: &str) -> String {
    let mut c = name.chars();
    let Some(a) = c.next() else {
        return String::new();
    };
    let rest = regex::escape(c.as_str()).replace([' ', '_'], "[ _]+");
    if a.is_alphabetic() {
        format!("[{}{}]{rest}", a.to_uppercase(), a.to_lowercase())
    } else {
        format!("{}{rest}", regex::escape(&a.to_string()))
    }
}

/// One advanced rule with everything below it. In AWB the rules below a rule work on the same text, after it;
/// here sub-rules work on what the rule found. So a rule with rules below it becomes a group: itself first, then the others.
fn advanced(n: &Node) -> Vec<Rule> {
    let base = Rule {
        on: n.on("enabled_"),
        casesensitive: true,
        repeat: 1,
        ..Default::default()
    };
    let below: Vec<Rule> = n
        .child("Children")
        .map(|c| c.children.iter().flat_map(advanced).collect())
        .unwrap_or_default();
    match n.attr("type") {
        "Rule" => advanced_rule(n, base, below),
        "InTemplateRule" => template_rule(n, base, below),
        "TemplateParamRule" if !n.text("ParamName").trim().is_empty() => {
            parameter_rule(n, base, below)
        }
        _ => vec![],
    }
}
/// An ordinary advanced rule, with conditions.
fn advanced_rule(n: &Node, base: Rule, below: Vec<Rule>) -> Vec<Rule> {
    let (options, ifs) = (n.text("regexOptions_"), n.text("ifRegexOptions_"));
    let regex = n.on("regex_");
    let find = if regex {
        flags(&n.text("replace_"), &options)
    } else {
        n.text("replace_")
    };
    let itself = Rule {
        find,
        door: n.text("with_"),
        regex,
        casesensitive: !options.contains("IgnoreCase"),
        on: true,
        repeat: 1,
        ..Default::default()
    };
    let if_regex = n.on("ifIsRegex_");
    let condition = |f: &str| {
        if if_regex {
            flags(&n.text(f), &ifs)
        } else {
            n.text(f)
        }
    };
    let group = Rule {
        asif_contains: condition("ifContains_"),
        asif_not_contains: condition("ifNotContains_"),
        in_template: if n.text("ruletype_").trim() == "InsideTemplate" {
            "*".into()
        } else {
            String::new()
        },
        repeat: n
            .text("numoftimes_")
            .trim()
            .parse()
            .unwrap_or(1)
            .clamp(1, 50),
        regex: if_regex,
        casesensitive: !ifs.contains("IgnoreCase"),
        ..base
    };
    let conditions = !group.asif_contains.is_empty() || !group.asif_not_contains.is_empty();
    // One rule when it says the same.
    if below.is_empty()
        && !itself.find.is_empty()
        && (!conditions
            || (group.regex == itself.regex && group.casesensitive == itself.casesensitive))
    {
        return vec![Rule {
            find: itself.find,
            door: itself.door,
            regex: itself.regex,
            casesensitive: itself.casesensitive,
            ..group
        }];
    }
    let sub: Vec<Rule> = Some(itself)
        .filter(|r| !r.find.is_empty())
        .into_iter()
        .chain(below)
        .collect();
    if sub.is_empty() {
        vec![]
    } else {
        vec![Rule { sub, ..group }]
    }
}
/// Rules that only work in some templates, and that can rename those.
fn template_rule(n: &Node, base: Rule, below: Vec<Rule>) -> Vec<Rule> {
    let names: Vec<String> = n
        .child("TemplateNames_")
        .map(|c| {
            c.children
                .iter()
                .map(|x| x.text.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let new = n.text("ReplaceWith_");
    names
        .into_iter()
        .filter_map(|name| {
            let mut sub = below.clone();
            if n.on("DoReplace_") && !new.trim().is_empty() {
                sub.push(Rule {
                    find: format!(
                        r"\A(\{{\{{\s*){}(?=\s*(?:<!--.*?-->\s*)?(?:\||\}}\}}))",
                        first_loose(&name)
                    ),
                    door: format!("${{1}}{}", new.trim().replace('$', "$$")),
                    regex: true,
                    on: true,
                    casesensitive: true,
                    repeat: 1,
                    ..Default::default()
                });
            }
            (!sub.is_empty()).then(|| Rule {
                in_template: name,
                sub,
                ..base.clone()
            })
        })
        .collect()
}
/// Renames a parameter of a template.
fn parameter_rule(n: &Node, base: Rule, below: Vec<Rule>) -> Vec<Rule> {
    let mut v = vec![Rule {
        find: format!(
            r"(\|\s*){}(\s*=)",
            regex::escape(n.text("ParamName").trim())
        ),
        door: format!(
            "${{1}}{}${{2}}",
            n.text("NewParamName").trim().replace('$', "$$")
        ),
        regex: true,
        on: true,
        ..base.clone()
    }];
    v.extend(below);
    if v.len() == 1 {
        v[0].on = base.on;
        v
    } else {
        vec![Rule { sub: v, ..base }]
    }
}

#[derive(Debug, Default, Serialize)]
pub struct Import {
    /// Only what the file sets; the rest is as in a new task.
    pub config: Task,
    /// The pages that were in AWB's list.
    pub titles: Vec<String>,
    /// AWB also worked in templates, footnotes and link targets with these settings.
    pub everywhere: bool,
    /// The file has a C# or Visual Basic module.
    pub module: bool,
    /// The file starts an external program. For safety it is not taken over.
    pub program: bool,
    /// Plug-ins that were on in the file, and whose settings have no place here.
    pub plugins: Vec<String>,
}

/// Find and replace, the advanced rules and the templates to substitute.
fn replacements(far: &Node, c: &mut Task) {
    for r in far
        .child("Replacements")
        .map(|r| r.children.as_slice())
        .unwrap_or_default()
    {
        let options = r.text("RegularExpressionOptions");
        let regex = r.on("IsRegex");
        let find = if regex {
            flags(&r.text("Find"), &options)
        } else {
            r.text("Find")
        };
        if !find.is_empty() {
            c.rules.push(Rule {
                find,
                door: r.text("Replace"),
                regex,
                casesensitive: !options.contains("IgnoreCase"),
                on: r.text("Enabled").trim() != "false",
                minor: r.on("Minor"),
                after: r.on("BeforeOrAfter"),
                problem_note: r.text("Comment").trim().into(),
                repeat: 1,
                ..Default::default()
            });
        }
    }
    c.rules.extend(
        far.child("AdvancedReps")
            .iter()
            .flat_map(|a| a.children.iter().flat_map(advanced)),
    );
    for name in far
        .child("SubstTemplates")
        .iter()
        .flat_map(|n| n.children.iter())
        .map(|x| x.text.trim())
        .filter(|x| !x.is_empty())
    {
        c.templates.push(crate::templates::Action {
            action: "subst".into(),
            template: name.trim_matches(['{', '}']).into(),
            ..Default::default()
        });
    }
}
/// General fixes, categories, files, and text at the beginning or the end.
fn edits(e: &Node, c: &mut Task) {
    if e.on("GeneralFixes") {
        c.fixes = crate::rules::EVERYWHERE
            .iter()
            .filter(|x| **x != "english_dates")
            .map(|x| x.to_string())
            .collect();
    }
    let bare = |s: String| {
        s.split_once(':')
            .filter(|(a, _)| ["category", "categorie"].contains(&a.trim().to_lowercase().as_str()))
            .map_or(s.trim().to_string(), |x| x.1.trim().into())
    };
    let (one, two) = (bare(e.text("NewCategory")), bare(e.text("NewCategory2")));
    match e.text("Recategorisation").trim() {
        "1" if !one.is_empty() && !two.is_empty() => c.cat_replace.push(format!("{one} > {two}")),
        "2" if !one.is_empty() => c.category_added.push(one),
        "3" if !one.is_empty() => c.category_removed.push(one),
        _ => {}
    }
    let (old, new) = (
        e.text("ImageFind").trim().to_string(),
        e.text("Replace").trim().to_string(),
    );
    match e.text("ReImage").trim() {
        "1" if !old.is_empty() && !new.is_empty() => c.files.push(format!("{old} > {new}")),
        "2" if !old.is_empty() => c.files.push(format!("{old} >")),
        "3" if !old.is_empty() => c.files.push(format!("{old} > <!--")),
        _ => {}
    }
    if e.on("AppendText") {
        if e.text("Append").trim() == "false" {
            c.prepend = e.text("Text")
        } else {
            c.append = e.text("Text")
        }
    }
}
/// When AWB skips a page. `e` are the settings for the edits.
fn skips(s: &Node, e: &Node, c: &mut Task) {
    let (a, b) = (s.on("SkipDoes"), s.on("SkipDoesNot"));
    let (ra, rb) = (a && s.on("SkipDoesRegex"), b && s.on("SkipDoesNotRegex"));
    // One switch for both here: a plain text becomes an expression that says the same.
    c.condition_regex = ra || rb;
    let same = |t: String, regex: bool| {
        if c.condition_regex && !regex {
            regex::escape(&t)
        } else {
            t
        }
    };
    if a {
        c.mag_not_containing = same(s.text("SkipDoesText"), ra)
    }
    if b {
        c.must_containing = same(s.text("SkipDoesNotText"), rb)
    }
    // One switch for both texts here as well; the stricter one for case, so that nothing extra is skipped.
    c.condition_case =
        (a && s.on("SkipDoesCaseSensitive")) || (b && s.on("SkipDoesNotCaseSensitive"));
    c.condition_after =
        (a && s.on("SkipDoesAfterProcessing")) || (b && s.on("SkipDoesNotAfterProcessing"));
    c.need_rule = s.on("SkipNoFindAndReplace") && !c.rules.is_empty();
    c.need_typo = s.on("SkipNoRegexTypoFix") && e.on("RegexTypoFix");
    c.skip_no_links = s.on("SkipNoLinksOnPage");
    c.need_remark = s.on("SkipIfNoAlerts");
    c.skip_space = s.on("SkipWhenOnlyWhitespaceChanged");
    c.skip_case = s.on("SkipOnlyCasingChanged");
    c.skip_fixes = s.on("SkipOnlyGeneralFixChanges") && !c.fixes.is_empty();
    c.missing = match (
        s.on("Skipexistent"),
        s.text("SkipNonexistent").trim() == "false",
    ) {
        (true, _) => "only",
        (_, true) => "too",
        _ => "",
    }
    .into();
}
/// The list of pages that was saved with the settings.
fn titles(list: &Node) -> Vec<String> {
    list.child("ArticleList")
        .map(|l| {
            l.children
                .iter()
                .map(|a| {
                    [a.attr("Name"), a.text("Name").trim(), a.text.trim()]
                        .iter()
                        .find(|x| !x.is_empty())
                        .map(|x| x.to_string())
                        .unwrap_or_default()
                })
                .filter(|t| !t.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// The settings of a plug-in: name and value, at any depth.
fn pairs(n: &Node, out: &mut Vec<(String, String)>) {
    for c in &n.children {
        match (c.child("Name"), c.child("Setting")) {
            (Some(a), Some(b)) => out.push((a.text.trim().to_lowercase(), b.text.trim().into())),
            _ => pairs(c, out),
        }
    }
}
/// Plug-ins: what Delinker did is an edit of the app itself. Gives back the others that were on.
fn plugins(p: &Node, c: &mut Task) -> Vec<String> {
    let mut left = vec![];
    for x in &p.children {
        let (name, mut set) = (x.text("Name").trim().to_string(), vec![]);
        pairs(x, &mut set);
        let get = |k: &str| set.iter().find(|s| s.0 == k).map_or("", |s| s.1.as_str());
        if name.is_empty() || set.is_empty() || get("enabled").eq_ignore_ascii_case("false") {
            continue;
        }
        if name.to_lowercase().starts_with("delinker") && !get("link").is_empty() {
            c.unlink.push(get("link").into());
        } else {
            left.push(name);
        }
    }
    left
}

/// None if this is not a settings file.
pub fn import(xml: &str) -> Option<Import> {
    let p = parse(xml.trim_start_matches('\u{feff}'))?;
    let empty = Node::default();
    let part = |n: &str| p.child(n).unwrap_or(&empty);
    let (far, e) = (part("FindAndReplace"), part("Editprefs"));
    let mut c = Task::default();
    replacements(far, &mut c);
    edits(e, &mut c);
    skips(part("SkipOptions"), e, &mut c);
    let g = part("General");
    c.minor_edit = g.on("Minor");
    let summary = g.text("SelectedSummary").trim().to_string();
    // AWB's own default says nothing about the edit.
    if !summary.is_empty() && !["clean up", "clean-up"].contains(&summary.to_lowercase().as_str()) {
        c.summary = if far.text("AppendSummary").trim() == "false" {
            summary
        } else {
            format!("{summary}: %%actions%%")
        };
    }
    // Not switched on: you decide that after reading the code.
    if part("Module").on("Enabled") {
        c.module = part("Module").text("Code").trim().to_string();
    }
    let plugins = plugins(part("Plugin"), &mut c);
    Some(Import {
        config: c,
        plugins,
        titles: titles(part("List")),
        everywhere: far.text("IgnoreMoreText").trim() == "false",
        module: part("Module").on("Enabled"),
        program: part("ExternalProgram").on("Enabled"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::apply;

    const FILE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<AutoWikiBrowserPreferences xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xml:space="preserve" Version="6.3.1.0">
  <List><ListSource>x</ListSource><ArticleList><Article NameSpaceKey="0">Gent</Article><Article NameSpaceKey="0">A &amp; B</Article></ArticleList></List>
  <FindAndReplace><Enabled>true</Enabled><IgnoreMoreText>false</IgnoreMoreText><AppendSummary>true</AppendSummary>
    <Replacements><Replacement><Find>teh </Find><Replace>the </Replace><Comment /><IsRegex>false</IsRegex><Enabled>true</Enabled><Minor>false</Minor><RegularExpressionOptions>None</RegularExpressionOptions></Replacement></Replacements>
    <AdvancedReps>
      <IRule xsi:type="Rule"><enabled_>true</enabled_><Children /><Name>simple</Name><ruletype_>OnWholePage</ruletype_><replace_>AAA</replace_><with_>a</with_><ifContains_ /><ifNotContains_ /><regex_>true</regex_><ifIsRegex_>false</ifIsRegex_><numoftimes_>1</numoftimes_><ifRegexOptions_>None</ifRegexOptions_><regexOptions_>IgnoreCase</regexOptions_></IRule>
      <IRule xsi:type="Rule"><enabled_>true</enabled_><Children>
          <IRule xsi:type="Rule"><enabled_>true</enabled_><Children /><Name>x</Name><ruletype_>OnWholePage</ruletype_><replace_>two</replace_><with_>three</with_><ifContains_ /><ifNotContains_ /><regex_>false</regex_><ifIsRegex_>false</ifIsRegex_><numoftimes_>1</numoftimes_><ifRegexOptions_>None</ifRegexOptions_><regexOptions_>None</regexOptions_></IRule>
        </Children><Name>group</Name><ruletype_>InsideTemplate</ruletype_><replace_>one</replace_><with_>two</with_><ifContains_>box</ifContains_><ifNotContains_ /><regex_>false</regex_><ifIsRegex_>false</ifIsRegex_><numoftimes_>1</numoftimes_><ifRegexOptions_>None</ifRegexOptions_><regexOptions_>None</regexOptions_></IRule>
      <IRule xsi:type="InTemplateRule"><enabled_>true</enabled_><Children>
          <IRule xsi:type="TemplateParamRule"><enabled_>true</enabled_><Children /><Name>p</Name><ParamName>old</ParamName><NewParamName>1new</NewParamName></IRule>
        </Children><Name>t</Name><TemplateNames_><string>Cite web</string></TemplateNames_><ReplaceWith_>Citeer web</ReplaceWith_><DoReplace_>true</DoReplace_></IRule>
      <IRule xsi:type="Rule"><enabled_>false</enabled_><Children /><Name>off</Name><ruletype_>OnWholePage</ruletype_><replace_>x</replace_><with_>y</with_><regex_>false</regex_><numoftimes_>1</numoftimes_></IRule>
    </AdvancedReps></FindAndReplace>
  <Editprefs><Recategorisation>1</Recategorisation><NewCategory>Category:Old</NewCategory><NewCategory2>New</NewCategory2><ReImage>2</ReImage><ImageFind>A.jpg</ImageFind><Replace /><AppendText>true</AppendText><Append>false</Append><Text>{{x}}</Text></Editprefs>
  <General><SelectedSummary>opgeruimd</SelectedSummary><Minor>true</Minor></General>
  <SkipOptions><SkipDoes>true</SkipDoes><SkipDoesText>a.b</SkipDoesText><SkipDoesRegex>false</SkipDoesRegex><SkipDoesNot>true</SkipDoesNot><SkipDoesNotText>c|d</SkipDoesNotText><SkipDoesNotRegex>true</SkipDoesNotRegex></SkipOptions>
  <Module><Enabled>true</Enabled></Module>
</AutoWikiBrowserPreferences>"#;

    #[test]
    fn takes_over_what_came_later() {
        let i = import(r#"<AutoWikiBrowserPreferences><FindAndReplace><Replacements><Replacement><Find>a</Find><Replace>b</Replace><BeforeOrAfter>true</BeforeOrAfter></Replacement></Replacements>
            <SubstTemplates><string>Welkom</string></SubstTemplates></FindAndReplace><Editprefs><GeneralFixes>true</GeneralFixes><ReImage>3</ReImage><ImageFind>A.jpg</ImageFind></Editprefs>
            <SkipOptions><SkipDoes>true</SkipDoes><SkipDoesText>x</SkipDoesText><SkipDoesCaseSensitive>true</SkipDoesCaseSensitive><SkipDoesAfterProcessing>true</SkipDoesAfterProcessing><SkipNoFindAndReplace>true</SkipNoFindAndReplace>
            <SkipNoLinksOnPage>true</SkipNoLinksOnPage><SkipOnlyCasingChanged>true</SkipOnlyCasingChanged><Skipexistent>true</Skipexistent><SkipNonexistent>false</SkipNonexistent></SkipOptions>
            <Module><Enabled>true</Enabled><Code>public string A;</Code></Module><ExternalProgram><Enabled>true</Enabled><Program>evil.exe</Program></ExternalProgram></AutoWikiBrowserPreferences>"#).unwrap();
        let c = &i.config;
        assert!(
            c.rules[0].after
                && c.templates[0].action == "subst"
                && c.fixes.iter().any(|f| f == "syntax")
                && c.files == ["A.jpg > <!--"]
        );
        assert!(
            c.condition_case
                && c.condition_after
                && c.need_rule
                && c.skip_no_links
                && c.skip_case
                && !c.skip_space
                && c.missing == "only"
        );
        assert!(
            i.program
                && c.program.is_empty()
                && i.module
                && c.module == "public string A;"
                && !c.module_on
        );
    }
    #[test]
    fn takes_over_plugins() {
        let pair = |k: &str, v: &str| {
            format!(
                r#"<anyType xsi:type="PrefsKeyPair"><Name>{k}</Name><Setting xsi:type="xsd:string">{v}</Setting></anyType>"#
            )
        };
        let plugin = |n: &str, s: String| {
            format!(
                "<PluginPrefs><Name>{n}</Name><PluginSettings>{s}</PluginSettings></PluginPrefs>"
            )
        };
        let i = import(&format!(
            r#"<AutoWikiBrowserPreferences xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><Plugin>{}{}{}</Plugin></AutoWikiBrowserPreferences>"#,
            plugin("Delinker", pair("Enabled", "true") + &pair("Link", "spam.example")),
            plugin("TheTemplator", pair("enabled", "true")),
            plugin("CFD-Plugin", pair("Enabled", "False")),
        ))
        .unwrap();
        assert_eq!(i.config.unlink, ["spam.example"]);
        assert_eq!(i.plugins, ["TheTemplator"]);
    }
    #[test]
    fn reads_a_settings_file() {
        let i = import(FILE).unwrap();
        assert_eq!(i.titles, ["Gent", "A & B"]);
        assert!(i.everywhere && i.module);
        let c = &i.config;
        assert_eq!(
            (
                c.cat_replace[0].as_str(),
                c.files[0].as_str(),
                c.prepend.as_str(),
                c.append.as_str()
            ),
            ("Old > New", "A.jpg >", "{{x}}", "")
        );
        assert_eq!(
            (c.summary.as_str(), c.minor_edit),
            ("opgeruimd: %%actions%%", true)
        );
        assert_eq!(
            (
                c.condition_regex,
                c.mag_not_containing.as_str(),
                c.must_containing.as_str()
            ),
            (true, r"a\.b", "c|d")
        );
        assert_eq!(c.rules.len(), 5);
        assert_eq!((c.rules[0].find.as_str(), c.rules[4].on), ("teh ", false));
        assert!(
            import("<Typo word=\"a\" find=\"b\" replace=\"c\" />").is_none()
                && import("no xml < at all").is_none()
        );
    }
    #[test]
    fn the_advanced_rules_do_what_they_did() {
        let rules = import(FILE).unwrap().config.rules;
        let go = |t: &str| {
            apply(
                &Task {
                    rules: rules.clone(),
                    protecting: false,
                    ..Default::default()
                },
                "T",
                t,
                &[],
            )
            .text
        };
        assert_eq!(go("teh aaa x one"), "the a x one");
        // The rule below another one works on the whole template, and only where the condition holds.
        assert_eq!(
            go("one {{box|one|two}} {{other|one}}"),
            "one {{box|three|three}} {{other|one}}"
        );
        assert_eq!(
            go("{{other|one|{{box|one}}}}"),
            "{{other|three|{{box|three}}}}"
        );
        assert_eq!(
            go("{{cite web|old = 1}} {{Cite_web\n| old=2}} {{x|old=3}}"),
            "{{Citeer web|1new = 1}} {{Citeer web\n| 1new=2}} {{x|old=3}}"
        );
    }
}
