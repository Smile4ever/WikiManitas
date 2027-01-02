//! Runs a program or script of the user on the text of a page, instead of the modules that AutoWikiBrowser has.
//! The text goes in through standard input, or through a file if %%file%% is one of the arguments, and comes back the same way.
use crate::{family, rules::Title, Res};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;

const SECONDS: u64 = 60;

#[derive(Debug, Default, PartialEq)]
pub struct Ran {
    pub text: String,
    /// What the script says about its edit: a line "summary: ..." on standard error.
    pub summary: String,
    /// "skip: reason" on standard error.
    pub skip: Option<String>,
}

/// Divides the arguments at spaces, except between double quotes.
pub fn split(s: &str) -> Vec<String> {
    let (mut out, mut now, mut quoted, mut any) = (vec![], String::new(), false, false);
    for c in s.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true
            }
            c if c.is_whitespace() && !quoted => {
                if any || !now.is_empty() {
                    out.push(std::mem::take(&mut now));
                    any = false
                }
            }
            c => now.push(c),
        }
    }
    if any || !now.is_empty() {
        out.push(now);
    }
    out
}

/// A place for a temporary file that others cannot guess.
pub fn temporary() -> Res<std::path::PathBuf> {
    let mut b = [0u8; 12];
    getrandom::fill(&mut b).map_err(|e| e.to_string())?;
    Ok(std::env::temp_dir().join(format!(
        "wikimanitas-{}.txt",
        b.iter().map(|x| format!("{x:02x}")).collect::<String>()
    )))
}
/// A shell reads these characters in a title as a command of its own.
fn unsafe_in(program: &str, args: &[String], title: &str) -> Option<char> {
    let low = program.to_lowercase();
    let name = low
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .trim_end_matches(".exe");
    let command = args.iter().any(|a| {
        a.to_lowercase().starts_with("-c") || a.to_lowercase().starts_with("/c") || a == "-lc"
    });
    let signs = match name {
        n if n == "cmd" || n.ends_with(".bat") || n.ends_with(".cmd") => "&|<>^%\"!",
        // Without -File PowerShell takes everything as a command.
        "powershell" | "pwsh"
            if command || !args.iter().any(|a| a.to_lowercase().starts_with("-f")) =>
        {
            "&|<>;$`'\"(){}@#,"
        }
        "sh" | "bash" | "zsh" | "dash" | "wsl" if command => "&|<>;$`'\"(){}*?~\\#!",
        _ => return None,
    };
    title.chars().find(|c| signs.contains(*c))
}

/// Only a new file: nobody else on this computer can have put something there.
fn new_file(path: &std::path::Path, text: &str) -> Res<()> {
    let mut new = std::fs::OpenOptions::new();
    new.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut new, 0o600);
    std::io::Write::write_all(
        &mut new.open(path).map_err(|e| e.to_string())?,
        text.as_bytes(),
    )
    .map_err(|e| e.to_string().into())
}
/// Runs the program, with `input` as its standard input.
async fn output(mut c: tokio::process::Command, input: Option<&str>) -> Res<std::process::Output> {
    let (mut p, family) =
        family::start(&mut c).map_err(|e| format!("The program cannot be started: {e}"))?;
    let mut into = p.stdin.take();
    let give = async {
        // A program that does not read everything closes this early; that is its own choice.
        if let (Some(i), Some(text)) = (into.as_mut(), input) {
            let _ = i.write_all(text.as_bytes()).await;
        }
        drop(into.take());
    };
    let (_, out) = tokio::join!(give, p.wait_with_output());
    family.ready();
    out.map_err(|e| e.to_string().into())
}
/// The last line of the error output says what went wrong.
fn failed(said: &str, code: Option<i32>) -> String {
    let last = said
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim();
    format!(
        "The program gave an error: {}",
        if last.is_empty() {
            format!("code {}", code.unwrap_or(-1))
        } else {
            crate::rules::summary::short(last, 300)
        }
    )
}
/// The text a program gave back, with the line ends as they were.
fn given_back(raw: Vec<u8>, text: &str) -> Res<String> {
    let new = String::from_utf8(raw)
        .map_err(|_| "The program did not give back UTF-8 text.")?
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n");
    // Many scripts print one line break too many or too few.
    Ok(
        if new.trim_end_matches('\n') == text.trim_end_matches('\n') {
            text.to_string()
        } else if text.ends_with('\n') {
            new
        } else {
            new.trim_end_matches('\n').to_string()
        },
    )
}

pub async fn run(host: &str, program: &str, args: &str, title: &str, text: &str) -> Res<Ran> {
    let program = program.trim().trim_matches('"');
    let by_file = args.contains("%%file%%");
    let path = temporary()?;
    // Filled in after dividing, so that a title can never become an extra argument.
    crate::rules::at(host);
    let parts = split(args);
    let filled: Vec<String> = parts
        .iter()
        .map(|a| Title(title).fill(&a.replace("%%file%%", &path.display().to_string())))
        .collect();
    if parts.iter().any(|a| Title(title).fill(a) != *a) {
        if let Some(c) = unsafe_in(program, &parts, title) {
            return Err(format!(
                "The title holds a character that this program could run as a command: {c}"
            )
            .into());
        }
    }
    let mut c = tokio::process::Command::new(program);
    c.args(&filled)
        .env("PYTHONUTF8", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // no console window
    if by_file {
        new_file(&path, text)?;
    }
    let input = if by_file { None } else { Some(text) };
    let work = output(c, input);
    let out = tokio::time::timeout(Duration::from_secs(SECONDS), work).await;
    let back = by_file.then(|| std::fs::read(&path));
    let _ = std::fs::remove_file(&path);
    let out =
        out.map_err(|_| format!("The program did not finish within {SECONDS} seconds."))??;
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    if !out.status.success() {
        return Err(failed(&said, out.status.code()).into());
    }
    let told = |k: &str| {
        said.lines()
            .find_map(|l| l.trim().strip_prefix(k).map(|x| x.trim().to_string()))
    };
    let raw = match back {
        Some(r) => r.map_err(|e| format!("The file with the text cannot be read any more: {e}"))?,
        None => out.stdout,
    };
    let new = given_back(raw, text)?;
    let skip = told("skip:");
    if new.trim().is_empty() && !text.trim().is_empty() && skip.is_none() {
        return Err("The program gave back no text.".into());
    }
    Ok(Ran {
        text: new,
        summary: told("summary:").unwrap_or_default(),
        skip,
    })
}

/// The number of the namespace, as modules of AutoWikiBrowser get it.
fn space(title: &str) -> i32 {
    let Some((s, _)) = title.split_once(':') else {
        return 0;
    };
    match s.trim().to_lowercase().as_str() {
        "overleg" | "talk" => 1,
        "gebruiker" | "user" => 2,
        "overleg gebruiker" | "user talk" => 3,
        "wikipedia" | "project" => 4,
        "overleg wikipedia" | "wikipedia talk" => 5,
        "bestand" | "file" => 6,
        "overleg bestand" | "file talk" => 7,
        "mediawiki" => 8,
        "overleg mediawiki" | "mediawiki talk" => 9,
        "sjabloon" | "template" => 10,
        "overleg sjabloon" | "template talk" => 11,
        "help" => 12,
        "overleg help" | "help talk" => 13,
        "categorie" | "category" => 14,
        "overleg categorie" | "category talk" => 15,
        "portaal" | "portal" => 100,
        "overleg portaal" | "portal talk" => 101,
        "module" => 828,
        "overleg module" | "module talk" => 829,
        s if crate::customs::is_user(title) => {
            let talk = ["talk", "overleg", "disku", "discu", "discussion"];
            2 + i32::from(talk.iter().any(|x| s.contains(x)))
        }
        _ if crate::customs::is_category(title) => 14,
        _ if crate::customs::is_media(title) => 6,
        _ if crate::customs::is_template(title) => 10,
        _ => 0,
    }
}
/// Whether a .NET file only works in a 32-bit process, as those of AutoWikiBrowser. None if it cannot be read.
fn only_32_bit(file: &[u8]) -> Option<bool> {
    let two = |i: usize| Some(u16::from_le_bytes(file.get(i..i + 2)?.try_into().ok()?) as usize);
    let four = |i: usize| Some(u32::from_le_bytes(file.get(i..i + 4)?.try_into().ok()?) as usize);
    let pe = four(0x3c)?;
    if file.get(pe..pe + 4)? != b"PE\0\0" {
        return None;
    }
    let (parts, optional) = (two(pe + 6)?, pe + 24);
    // The 64-bit format has another layout, and never needs 32 bits.
    if two(optional)? != 0x10b {
        return Some(false);
    }
    // The header of .NET is the 15th in the directory.
    let net = four(optional + 96 + 14 * 8)?;
    let table = optional + two(pe + 20)?;
    let at = (0..parts).find_map(|i| {
        let s = table + i * 40;
        let (start, size) = (four(s + 12)?, four(s + 8)?.max(four(s + 16)?));
        (net >= start && net < start + size).then_some(net - start + four(s + 20)?)
    })?;
    // 0x2: needs 32 bits. Together with 0x20000 it only prefers them.
    Some(four(at + 16)? & 0x20002 == 0x2)
}
/// The files that a module names with "// reference: C:\\x.dll".
fn references(code: &str) -> Vec<String> {
    code.lines()
        .filter_map(|l| {
            let l = l.trim();
            let l = l.strip_prefix("//").or(l.strip_prefix('\''))?.trim_start();
            Some(l.strip_prefix("reference:")?.trim().to_string())
        })
        .filter(|r| !r.is_empty())
        .collect()
}
/// What a module with functions of AutoWikiBrowser itself has to know about the wiki.
pub fn wiki_for_module(host: &str, spaces: Option<&crate::rules::Spaces>) -> String {
    let language = host.strip_suffix(".wikipedia.org").unwrap_or("-");
    let names: Vec<String> = match spaces {
        Some(s) => {
            let (cat, file) = s.names();
            vec![format!("14={cat}"), format!("6={file}")]
        }
        None => crate::problemlist::SPACES
            .iter()
            .filter(|x| x.0 != 0)
            .map(|x| format!("{}={}", x.0, x.1))
            .collect(),
    };
    format!("{language}\n{}", names.join("\n"))
}
/// Runs a C# or Visual Basic module that was made for AutoWikiBrowser. PowerShell compiles it, so nothing has to be installed on Windows.
pub async fn run_module(code: &str, title: &str, text: &str, wiki: &str) -> Res<Ran> {
    let shell = if cfg!(windows) {
        let old = references(code)
            .iter()
            .any(|r| std::fs::read(r).is_ok_and(|f| only_32_bit(&f).unwrap_or(false)));
        format!(
            r"{}\{}\WindowsPowerShell\v1.0\powershell.exe",
            std::env::var("SystemRoot").unwrap_or(r"C:\Windows".into()),
            if old { "SysWOW64" } else { "System32" }
        )
    } else {
        "pwsh".into()
    };
    let mut c = tokio::process::Command::new(shell);
    c.args([
        "-NoLogo",
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        include_str!("module.ps1"),
    ])
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // no console window
    let into: String = [
        code,
        title,
        &space(title).to_string(),
        text,
        include_str!("wikifunctions.cs"),
        wiki,
    ]
    .iter()
    .map(|x| STANDARD.encode(x) + "\n")
    .collect();
    let work = async {
        let (mut p, family) = family::start(&mut c).map_err(|e| {
            format!("PowerShell is needed for a module, and cannot be started: {e}")
        })?;
        let mut pipe = p.stdin.take();
        let give = async {
            if let Some(i) = pipe.as_mut() {
                let _ = i.write_all(into.as_bytes()).await;
            }
            drop(pipe.take());
        };
        let (_, out) = tokio::join!(give, p.wait_with_output());
        family.ready();
        out.map_err(|e| e.to_string())
    };
    let out = tokio::time::timeout(Duration::from_secs(SECONDS), work)
        .await
        .map_err(|_| format!("The program did not finish within {SECONDS} seconds."))??;
    if !out.status.success() {
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        return Err(format!(
            "The module gave an error: {}",
            crate::rules::summary::short(
                said.lines()
                    .find(|l| !l.trim().is_empty())
                    .unwrap_or("?")
                    .trim(),
                300
            )
        )
        .into());
    }
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    let part: Vec<String> = said
        .lines()
        .filter_map(|l| STANDARD.decode(l.trim()).ok())
        .filter_map(|b| String::from_utf8(b).ok())
        .collect();
    // A module can write lines of its own; the last three are ours.
    let [.., new, summary, skip] = part.as_slice() else {
        return Err("The program gave back no text.".into());
    };
    let (new, skip) = (new.replace("\r\n", "\n"), skip == "True");
    if new.trim().is_empty() && !text.trim().is_empty() && !skip {
        return Err("The program gave back no text.".into());
    }
    // In AutoWikiBrowser the summary of a module is added to the summary of the edit.
    let summary = summary.trim().trim_matches([',', ';']).trim().to_string();
    Ok(Ran {
        text: new,
        skip: skip.then(|| summary.clone()),
        summary,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    async fn run_module(code: &str, title: &str, text: &str) -> Res<Ran> {
        super::run_module(
            code,
            title,
            text,
            &wiki_for_module("nl.wikipedia.org", None),
        )
        .await
    }
    #[test]
    fn what_a_module_needs() {
        assert_eq!(
            references("// reference: C:\\a b.dll\n  //reference:x.dll \n' reference: y.dll\n// reference\ncode // reference: z"),
            [r"C:\a b.dll", "x.dll", "y.dll"]
        );
        let w = wiki_for_module("nl.wikipedia.org", None);
        assert!(w.starts_with("nl\n") && w.contains("\n14=Categorie") && !w.contains("\n0="));
        let s = crate::rules::Spaces::new(&["Kategorie".into()], &["Datei".into()]);
        assert_eq!(
            wiki_for_module("commons.wikimedia.org", Some(&s)),
            "-\n14=Kategorie\n6=Datei"
        );
    }
    #[test]
    fn files_for_32_bits() {
        // The smallest file with everything that is looked at.
        let file = |flags: u32| {
            let mut f = vec![0u8; 0x400];
            let mut put = |i: usize, v: u32| f[i..i + 4].copy_from_slice(&v.to_le_bytes());
            put(0x3c, 0x80);
            put(0x80, 0x4550);
            put(0x84, 0x1_014c);
            put(0x94, 0xe0);
            put(0x98, 0x10b);
            put(0x98 + 96 + 112, 0x2008);
            let s = 0x98 + 0xe0;
            for (i, v) in [(8, 0x100), (12, 0x2000), (16, 0x200), (20, 0x200)] {
                put(s + i, v);
            }
            put(0x218, flags);
            f
        };
        assert_eq!(only_32_bit(&file(0x3)), Some(true));
        assert_eq!(only_32_bit(&file(0x1)), Some(false));
        assert_eq!(only_32_bit(&file(0x20003)), Some(false));
        assert_eq!(only_32_bit(b"MZ"), None);
        assert_eq!(only_32_bit(&vec![0xff; 0x400]), None);
    }
    /// The real AutoWikiBrowser, if you say where it is: AWB=folder cargo test -- --ignored real_awb
    #[tokio::test]
    #[ignore]
    async fn real_awb() {
        let awb = std::env::var("AWB").unwrap();
        let code = format!("// reference: {awb}\\WikiFunctions.dll\npublic string ProcessArticle(string ArticleText, string ArticleTitle, int wikiNamespace, out string Summary, out bool Skip) {{ Skip = false; bool none; Summary = Variables.LangCode; return WikiFunctions.Parse.Parsers.ReCategoriser(\"Oud\", \"Nieuw\", ArticleText, out none); }}");
        let r = run_module(&code, "Gent", "x\n[[Categorie:Oud]]")
            .await
            .unwrap();
        assert_eq!(
            (r.text.as_str(), r.summary.as_str()),
            ("x\n[[Categorie:Nieuw]]", "nl")
        );
    }
    /// The body of a module, the text of the page, and what comes back.
    const WIKIFUNCTIONS: &[(&str, &str, &str)] = &[
        (
            // Reading: links, comments and other templates in a value; several values at once.
            r#"Func<string,string> v = p => Tools.GetTemplateParameterValue(ArticleText, p);
            return string.Join(";", new[]{ v("a"), v("b"), v("c"), v("d"), v("e"), "" + Tools.GetTemplateArgumentCount(ArticleText), "" + Tools.GetTemplateArgumentCount(ArticleText, true), Tools.GetTemplateName(ArticleText) });"#,
            "{{Foo_bar| a = x [[y|z]] |b={{t|c=no}} e|c <!--k-->=here|<!--d=foo-->e=yes|f=|g}}",
            "x [[y|z]];{{t|c=no}} e;here;;yes;6;4;Foo bar",
        ),
        (
            r#"var t = Tools.SetTemplateParameterValue(ArticleText, "a", "new"); t = Tools.SetTemplateParameterValue(t, "z", "last");
            t = Tools.RenameTemplateParameter(t, "b", "B"); return WikiFunctions.Tools.RemoveTemplateParameter(t, "c", false);"#,
            "{{x| a = old | b = 1 | c = {{y|c=2}} }}",
            "{{x| a = new | B = 1 | z=last }}",
        ),
        (
            r#"var t = Tools.SetTemplateParameterValue(ArticleText, "c", "3"); return Tools.RemoveTemplateParameter(t, "c");"#,
            "{{x\n| a = 1\n| b = 2\n}}",
            "{{x\n| a = 1\n| b = 2\n}}",
        ),
        (
            // Finding a template, with nested ones and a redirect, and only that one.
            r#"var r = Tools.NestedTemplateRegex("infobox stad,Ibx".Split(',').ToList()); var m = r.Match(ArticleText);
            return r.Matches(ArticleText).Count + m.Groups[1].Value + "/" + m.Groups[2].Value + "/" + m.Groups[3].Value + WikiFunctions.Parse.Parsers.GetTemplate(ArticleText, "ibx");"#,
            "{{ Infobox_stad <!--x-->|a={{b|{c}}} }} {{infobox stad2}} {{ibx}} {{Infobox stad|a={b}",
            "2{{ /Infobox_stad/ <!--x-->|a={{b|{c}}} }}{{ibx}}",
        ),
        (
            r##"return string.Join("#", Tools.SplitToSections(ArticleText)) + Namespace.IsTalk("Overleg:Gent") + Namespace.IsMainSpace("Gent: stad") + Namespace.IsMainSpace(ArticleTitle)
            + Namespace.IsTalk("User talk:X") + Tools.IsRedirect("#REDIRECT [[Gent]]") + Tools.IsRedirect(ArticleText) + Tools.RemoveDuplicateTemplateParameters("{{x|a=1|a=|b=2|b=2|c=3|c=4}}");"##,
            "Intro\n== A ==\nx = 1\n=== B ===\ny",
            "Intro\n#== A ==\nx = 1\n#=== B ===\nyTrueTrueTrueTrueTrueFalse{{x|a=1|b=2|c=3|c=4}}",
        ),
    ];
    #[tokio::test]
    async fn runs_a_module() {
        // Elsewhere PowerShell is not always installed.
        if !cfg!(windows) {
            return;
        }
        let head = "public string ProcessArticle(string ArticleText, string ArticleTitle, int wikiNamespace, out string Summary, out bool Skip)\n{\n";
        let code = format!("// for a test\nstatic int N = 2;\n{head}Skip = ArticleTitle == \"Overleg:X\" && wikiNamespace == 1; Summary = \", één \\\"x\\\"\";\nreturn Regex.Replace(ArticleText, @\"\\bteh\\b\", \"thé\" + N + new List<int>{{1}}.Count());\n}}");
        assert_eq!(
            run_module(&code, "Gent", "teh é\n\nteh's\n").await.unwrap(),
            Ran {
                text: "thé21 é\n\nthé21's\n".into(),
                summary: "één \"x\"".into(),
                skip: None
            }
        );
        assert!(run_module(&code, "Overleg:X", "a")
            .await
            .unwrap()
            .skip
            .is_some());
        // Functions of AutoWikiBrowser, without AutoWikiBrowser.
        let calls = |body: &str| format!("{head}Skip = false; Summary = \"\";\n{body}\n}}");
        for (body, text, expected) in WIKIFUNCTIONS {
            let r = run_module(&calls(body), "Gent", text).await;
            assert_eq!(r.map(|r| r.text).as_deref(), Ok(*expected), "{body}");
        }
        let e = run_module(
            &format!("{head}Skip = false; Summary = \"\";\nreturn ArticleTxt;\n}}"),
            "X",
            "a",
        )
        .await
        .unwrap_err();
        assert!(
            e.starts_with("The module gave an error: line 4: ") && e.contains("ArticleTxt"),
            "{e}"
        );
        let e = run_module(
            &format!("{head}throw new Exception(\"kapot\");\n}}"),
            "X",
            "a",
        )
        .await
        .unwrap_err();
        assert_eq!(e, "The module gave an error: kapot");
        let vb = "Public Function ProcessArticle(ByVal ArticleText As String, ByVal ArticleTitle As String, ByVal wikiNamespace As Integer, ByRef Summary As String, ByRef Skip As Boolean) As String\nSkip = False\nSummary = \"\"\nReturn ArticleText.Replace(\"a\", \"b\")\nEnd Function";
        assert_eq!(run_module(vb, "X", "aé").await.unwrap().text, "bé");
        let e = run_module(&vb.replace("Return ArticleText", "Return Nix"), "X", "a")
            .await
            .unwrap_err();
        assert!(e.starts_with("The module gave an error: line 4: "), "{e}");
    }
    #[test]
    fn divides_arguments() {
        assert_eq!(
            split(r#"-I "C:\My scripts\a.py" --t="a b" "" x"#),
            ["-I", r"C:\My scripts\a.py", "--t=a b", "", "x"]
        );
        assert!(split("  ").is_empty());
    }
    #[tokio::test]
    async fn runs_a_script() {
        // The program itself is no part of the test: any program that every system has will do.
        let (sh, copy) = if cfg!(windows) {
            ("findstr", "/r .*")
        } else {
            ("cat", "")
        };
        let text = "Gent é\nTweede";
        assert_eq!(
            run("nl.wikipedia.org", sh, copy, "T", text).await.unwrap(),
            Ran {
                text: text.into(),
                ..Default::default()
            }
        );
        let (sh, write) = if cfg!(windows) {
            ("cmd", r#"/d /c "echo nieuw>%%file%%""#)
        } else {
            ("sh", r#"-c "echo nieuw > %%file%%""#)
        };
        assert_eq!(
            run("nl.wikipedia.org", sh, write, "T", text)
                .await
                .unwrap()
                .text,
            "nieuw"
        );
        // A title never becomes a command, and a file that is gone is a mistake.
        let (sh, echo, gone) = if cfg!(windows) {
            ("cmd", "/d /c echo %%title%%", r#"/d /c "del %%file%%""#)
        } else {
            ("sh", "-c 'echo %%title%%'", r#"-c "rm %%file%%""#)
        };
        assert!(run("", sh, echo, "A & B", text)
            .await
            .unwrap_err()
            .ends_with("command: &"));
        assert!(run("", sh, gone, "A & B", text)
            .await
            .unwrap_err()
            .starts_with("The file with the text"));
        assert!(run(
            "nl.wikipedia.org",
            "there-is-no-such-program",
            "",
            "T",
            text
        )
        .await
        .unwrap_err()
        .starts_with("The program cannot be started"));
        let (sh, bad) = if cfg!(windows) {
            ("cmd", "/d /c exit 3")
        } else {
            ("sh", r#"-c "exit 3""#)
        };
        assert_eq!(
            run("nl.wikipedia.org", sh, bad, "T", text)
                .await
                .unwrap_err(),
            "The program gave an error: code 3"
        );
        let (sh, no) = if cfg!(windows) {
            ("cmd", r#"/d /c "echo skip: niets te doen 1>&2""#)
        } else {
            ("sh", r#"-c "echo skip: niets te doen >&2""#)
        };
        assert_eq!(
            run("nl.wikipedia.org", sh, no, "T", text)
                .await
                .unwrap()
                .skip
                .as_deref(),
            Some("niets te doen")
        );
    }
}
