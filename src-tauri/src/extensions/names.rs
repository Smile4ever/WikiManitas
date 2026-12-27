//! What a script makes at its top level: functions, classes and variables.
//! In a browser all scripts of an extension on a page share those. Here each file runs in a function, so `share` in shell.js hands them on.
//! This reads the code only roughly. A name too many does no harm: `share` looks whether the script really has it.

/// Words that cannot be a name. One of these would make the whole script unreadable.
const WORDS: &str = " arguments async await break case catch class const continue debugger default delete do else enum eval export extends false finally for function get if implements import in instanceof interface let new null of package private protected public return set static super switch this throw true try typeof var void while with yield undefined ";
/// After these a `/` begins a regular expression, and not a division.
const BEFORE: &str =
    " return typeof case in of delete void throw new else do instanceof yield await ";
/// More than this is not something that a person shares between files.
const MOST: usize = 5000;

fn part(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || b >= 0x80
}
/// The end of a text in quotes, or of a regular expression, that begins at `i`.
fn quoted(b: &[u8], mut i: usize) -> usize {
    let (end, mut class) = (b[i], false);
    i += 1;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 1,
            b'\n' if end != b'`' => return i,
            b'[' if end == b'/' => class = true,
            b']' if end == b'/' => class = false,
            c if c == end && !class => return i + 1,
            _ => {}
        }
        i += 1;
    }
    i.min(b.len())
}
/// The end of a space or a comment, if that is what stands at `i`.
fn nothing(b: &[u8], i: usize) -> Option<usize> {
    let rest = &b[i..];
    if rest[0].is_ascii_whitespace() {
        Some(i + 1)
    } else if rest.starts_with(b"//") {
        let end = rest.iter().position(|x| *x == b'\n');
        Some(i + end.unwrap_or(rest.len()))
    } else if rest.starts_with(b"/*") {
        let end = rest[2..].windows(2).position(|x| x == b"*/");
        Some(end.map_or(b.len(), |n| i + 2 + n + 2))
    } else {
        None
    }
}

/// The names, and whether the script asks for strict mode in its first words.
pub fn made(code: &str) -> (Vec<String>, bool) {
    let b = code.as_bytes();
    let (mut names, mut strict): (Vec<String>, bool) = (vec![], false);
    // Open brackets. A template opens one too, for each `${`.
    let mut open: Vec<u8> = vec![];
    let (mut i, mut last, mut word) = (0, 0u8, "");
    // In `var a = 1, b`: the depth it stands on, and whether a name comes now.
    let (mut declares, mut now) = (false, false);
    let mut template = false;
    while i < b.len() && names.len() < MOST {
        let c = b[i];
        if template {
            // In the text of a template.
            match c {
                b'\\' => i += 1,
                b'`' => (template, last, word) = (false, c, ""),
                b'$' if b.get(i + 1) == Some(&b'{') => {
                    open.push(b'`');
                    (template, last, word, i) = (false, b'{', "", i + 1);
                }
                _ => {}
            }
            i += 1;
            continue;
        }
        if let Some(end) = nothing(b, i) {
            i = end;
            continue;
        }
        if part(c) {
            let from = i;
            while i < b.len() && part(b[i]) {
                i += 1;
            }
            let one = &code[from..i];
            let known = WORDS.contains(&format!(" {one} "));
            let named = !known
                && !c.is_ascii_digit()
                && last != b'.'
                && one
                    .chars()
                    .all(|c| c.is_alphanumeric() || c == '_' || c == '$');
            if named && open.is_empty() && (now || matches!(word, "function" | "class")) {
                names.push(one.into());
            } else if named && now && !open.is_empty() && last != b'=' {
                // `const { a, b: c } = …`: also `b`, which `share` leaves out.
                names.push(one.into());
            }
            if open.is_empty() {
                if last != b'.' && matches!(one, "var" | "let" | "const") {
                    (declares, now) = (true, true);
                } else if named || known {
                    now = false;
                }
            }
            (last, word) = (b'a', one);
            continue;
        }
        if c == b'"' || c == b'\'' {
            let end = quoted(b, i);
            if last == 0 {
                strict = code.get(i + 1..end - 1) == Some("use strict");
            }
            (i, last, word) = (end, c, "");
            continue;
        }
        let ends = matches!(last, b'a' | b')' | b']' | b'}' | b'"' | b'\'' | b'`')
            && !BEFORE.contains(&format!(" {word} "));
        if c == b'/' && !ends {
            (i, last, word) = (quoted(b, i), b')', "");
            continue;
        }
        match c {
            b'`' => template = true,
            b'(' | b'[' | b'{' => open.push(c),
            b')' | b']' | b'}' => {
                if open.pop() == Some(b'`') {
                    template = true;
                }
                if open.is_empty() && c != b')' {
                    now = false;
                }
            }
            b';' if open.is_empty() => (declares, now) = (false, false),
            b',' if open.is_empty() => now = declares,
            b'=' if open.is_empty() => now = false,
            _ => {}
        }
        // `function* one`.
        if !(c == b'*' && word == "function") {
            word = "";
        }
        last = c;
        i += 1;
    }
    names.sort();
    names.dedup();
    (names, strict)
}

/// What stands in front of a script, in the same function.
pub fn shared(code: &str) -> String {
    let (names, strict) = made(code);
    let one = |n: &String| format!("share('{n}', () => {n}, (v) => {{ {n} = v; }});");
    let all: String = names.iter().map(one).collect();
    format!("{}{all}", if strict { "'use strict';" } else { "" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_what_a_script_makes() {
        let all = |s: &str| made(s).0.join(" ");
        for (code, names) in [
            ("function a() { var b; function c() {} }", "a"),
            (
                "async function a() {}\nfunction* b() {}\nclass C {}",
                "C a b",
            ),
            (
                "var a = 1, b, c = [x, y], d = f(g, h);\ne = 2, i",
                "a b c d",
            ),
            ("const { a, b: c } = z, [d] = y; let q", "a b c d q"),
            ("(function () { var a; })(); var b", "b"),
            (
                "var a = /[/\"]{/, b = 4 / 2, c = `}${ { x: 1 } }{`, d",
                "a b c d",
            ),
            (
                "// var a\n/* var b */ x.var; var c = 'var d; {'; let e",
                "c e",
            ),
            ("if (x) { var a } return /{/; var b", "b"),
            ("x = function a() {}; var é = 1", "a é"),
            ("var default1; export default 3", "default1"),
            ("var a = '", "a"),
        ] {
            assert_eq!(all(code), names, "{code}");
        }
        // Not a script at all, or one that stops halfway.
        for code in ["'", "'é", "'\\", "`\\é", "var a\u{a0}b", "/é", "/*", "}`${"] {
            assert!(made(code).0.is_empty(), "{code}");
        }
        assert!(made("/* x */ 'use strict'; var a").1);
        assert!(!made("var a = 'use strict'").1);
        assert!(shared("'use strict'; let a").starts_with("'use strict';share('a', () => a,"));
    }
}
