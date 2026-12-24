//! Runs a program or script of the user on the text of a page, instead of the modules that AutoWikiBrowser has.
//! The text goes in through standard input, or through a file if %%file%% is one of the arguments, and comes back the same way.
use crate::{rules::Title, Res};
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
            ));
        }
    }
    let mut c = tokio::process::Command::new(program);
    c.args(&filled)
        .env("PYTHONUTF8", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // no console window
    if by_file {
        // Only a new file: nobody else on this computer can have put something there.
        let mut new = std::fs::OpenOptions::new();
        new.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut new, 0o600);
        std::io::Write::write_all(
            &mut new.open(&path).map_err(|e| e.to_string())?,
            text.as_bytes(),
        )
        .map_err(|e| e.to_string())?;
    }
    let work = async {
        let mut p = c
            .spawn()
            .map_err(|e| format!("The program cannot be started: {e}"))?;
        let mut into = p.stdin.take();
        let give = async {
            // A program that does not read everything closes this early; that is its own choice.
            if let (Some(i), false) = (into.as_mut(), by_file) {
                let _ = i.write_all(text.as_bytes()).await;
            }
            drop(into.take());
        };
        let (_, out) = tokio::join!(give, p.wait_with_output());
        out.map_err(|e| e.to_string())
    };
    let out = tokio::time::timeout(Duration::from_secs(SECONDS), work).await;
    let back = by_file.then(|| std::fs::read(&path));
    let _ = std::fs::remove_file(&path);
    let out =
        out.map_err(|_| format!("The program did not finish within {SECONDS} seconds."))??;
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    if !out.status.success() {
        let last = said
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("")
            .trim();
        return Err(format!(
            "The program gave an error: {}",
            if last.is_empty() {
                format!("code {}", out.status.code().unwrap_or(-1))
            } else {
                crate::rules::summary::short(last, 300)
            }
        ));
    }
    let told = |k: &str| {
        said.lines()
            .find_map(|l| l.trim().strip_prefix(k).map(|x| x.trim().to_string()))
    };
    let raw = match back {
        Some(r) => r.map_err(|e| format!("The file with the text cannot be read any more: {e}"))?,
        None => out.stdout,
    };
    let new = String::from_utf8(raw)
        .map_err(|_| "The program did not give back UTF-8 text.")?
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n");
    // Many scripts print one line break too many or too few.
    let new = if new.trim_end_matches('\n') == text.trim_end_matches('\n') {
        text.to_string()
    } else if text.ends_with('\n') {
        new
    } else {
        new.trim_end_matches('\n').to_string()
    };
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
        _ => 0,
    }
}
/// Runs a C# or Visual Basic module that was made for AutoWikiBrowser. PowerShell compiles it, so nothing has to be installed on Windows.
pub async fn run_module(code: &str, title: &str, text: &str) -> Res<Ran> {
    let shell = if cfg!(windows) {
        format!(
            r"{}\System32\WindowsPowerShell\v1.0\powershell.exe",
            std::env::var("SystemRoot").unwrap_or(r"C:\Windows".into())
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
    .stderr(Stdio::piped())
    .kill_on_drop(true);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // no console window
    let into: String = [code, title, &space(title).to_string(), text]
        .iter()
        .map(|x| STANDARD.encode(x) + "\n")
        .collect();
    let work = async {
        let mut p = c.spawn().map_err(|e| {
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
        ));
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
