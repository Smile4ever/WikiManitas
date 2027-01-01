//! Puts two edits of the same text together, if they are in different places. Like `diff3`: by line, and within a changed paragraph by word.
use std::ops::Range;

/// For each part of `a`, which part of `b` is the same one. None if the texts differ too much to compare quickly.
pub(crate) fn same(a: &[&str], b: &[&str]) -> Option<Vec<Option<usize>>> {
    let mut out = vec![None; a.len()];
    let head = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let tail = a[head..]
        .iter()
        .rev()
        .zip(b[head..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    for (i, o) in out.iter_mut().enumerate().take(head) {
        *o = Some(i)
    }
    for k in 1..=tail {
        out[a.len() - k] = Some(b.len() - k)
    }
    let (a, b) = (&a[head..a.len() - tail], &b[head..b.len() - tail]);
    let (n, m) = (a.len() as isize, b.len() as isize);
    if n == 0 || m == 0 {
        return Some(out);
    }
    // Myers: the furthest place on each diagonal, per number of differences.
    const MOST: isize = 3000;
    let max = (n + m).min(MOST);
    let mid = max + 1;
    let mut v = vec![0isize; (2 * max + 3) as usize];
    let mut trace: Vec<Vec<isize>> = vec![];
    let mut found = None;
    'search: for d in 0..=max {
        trace.push(v[(mid - d - 1) as usize..=(mid + d + 1) as usize].to_vec());
        for k in (-d..=d).step_by(2) {
            let at = (mid + k) as usize;
            let mut x = if k == -d || (k != d && v[at - 1] < v[at + 1]) {
                v[at + 1]
            } else {
                v[at - 1] + 1
            };
            while x < n && x - k < m && x - k >= 0 && a[x as usize] == b[(x - k) as usize] {
                x += 1
            }
            v[at] = x;
            if x >= n && x - k >= m {
                found = Some(d);
                break 'search;
            }
        }
    }
    let (mut x, mut y) = (n, m);
    for d in (0..=found?).rev() {
        let old = &trace[d as usize];
        let get = |k: isize| old[(k + d + 1) as usize];
        let k = x - y;
        let from = if k == -d || (k != d && get(k - 1) < get(k + 1)) {
            k + 1
        } else {
            k - 1
        };
        let (px, py) = if d == 0 {
            (0, 0)
        } else {
            (get(from), get(from) - from)
        };
        while x > px && y > py && x > 0 && y > 0 && a[x as usize - 1] == b[y as usize - 1] {
            x -= 1;
            y -= 1;
            out[head + x as usize] = Some(head + y as usize);
        }
        (x, y) = (px, py);
    }
    Some(out)
}

pub(crate) fn words(t: &str) -> Vec<&str> {
    let mut v = vec![];
    let mut begin = 0;
    let mut last = false;
    for (i, c) in t.char_indices() {
        let w = c.is_alphanumeric();
        if i > 0 && !(w && last) {
            v.push(&t[begin..i]);
            begin = i;
        }
        last = w;
    }
    if begin < t.len() {
        v.push(&t[begin..])
    }
    v
}

fn join(base: &[&str], mine: &[&str], theirs: &[&str], by_word: bool) -> Option<String> {
    let (m, t) = (same(base, mine)?, same(base, theirs)?);
    // Stretches that are the same in all three.
    let mut runs: Vec<(Range<usize>, usize, usize)> = vec![];
    for i in 0..base.len() {
        let (Some(a), Some(b)) = (m[i], t[i]) else {
            continue;
        };
        match runs.last_mut() {
            Some((r, x, y)) if r.end == i && *x + r.len() == a && *y + r.len() == b => r.end += 1,
            _ => runs.push((i..i + 1, a, b)),
        }
    }
    if by_word {
        // A few words in between are not enough to call it another place in the sentence.
        runs.retain(|(r, x, y)| {
            r.len() >= 8
                || (r.start == 0 && *x == 0 && *y == 0)
                || (r.end == base.len()
                    && *x + r.len() == mine.len()
                    && *y + r.len() == theirs.len())
        });
    }
    runs.push((base.len()..base.len(), mine.len(), theirs.len()));
    let mut out = String::new();
    let (mut b, mut x, mut y) = (0, 0, 0);
    for (r, rx, ry) in runs {
        let (was, own, other) = (
            base[b..r.start].concat(),
            mine[x..rx].concat(),
            theirs[y..ry].concat(),
        );
        if own == was || own == other {
            out.push_str(&other);
        } else if other == was {
            out.push_str(&own);
        } else if by_word || was.is_empty() {
            return None;
        } else {
            out.push_str(&join(&words(&was), &words(&own), &words(&other), true)?);
        }
        out.push_str(&base[r.clone()].concat());
        (b, x, y) = (r.end, rx + r.len(), ry + r.len());
    }
    Some(out)
}

/// `mine` and `theirs` both started from `base`. None if they changed the same place.
pub fn merge(base: &str, mine: &str, theirs: &str) -> Option<String> {
    let [b, m, t] = [base, mine, theirs].map(|t| t.split_inclusive('\n').collect::<Vec<_>>());
    join(&b, &m, &t, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edits_in_different_places() {
        let base = "Een.\nTwee is een lange zin over de stad Gent, waar altijd veel te doen is.\nDrie.\nVier.";
        let m = |a: &str, b: &str| merge(base, a, b);
        assert_eq!(m(&base.replace("Een.", "Eén."), &base.replace("Vier.", "Vier.\nVijf.")).unwrap(), "Eén.\nTwee is een lange zin over de stad Gent, waar altijd veel te doen is.\nDrie.\nVier.\nVijf.");
        // The same paragraph, far enough apart.
        assert_eq!(
            m(
                &base.replace("Twee is", "Twee was"),
                &base.replace("doen is", "beleven is")
            )
            .unwrap(),
            base.replace("Twee is", "Twee was")
                .replace("doen is", "beleven is")
        );
        // The same words, or right next to them.
        assert_eq!(
            m(
                &base.replace("stad Gent", "stad Brugge"),
                &base.replace("stad Gent", "stad Aalst")
            ),
            None
        );
        assert_eq!(
            m(
                &base.replace("de stad", "een stad"),
                &base.replace("Gent,", "Aalst,")
            ),
            None
        );
        assert_eq!(
            m(
                &format!("{base}\nVan mij."),
                &format!("{base}\nVan een ander.")
            ),
            None
        );
        // The same edit twice, a removed line, and nothing changed.
        assert_eq!(
            m(&base.replace("Drie.", "3."), &base.replace("Drie.", "3.")).unwrap(),
            base.replace("Drie.", "3.")
        );
        assert_eq!(
            m(&base.replace("Een.\n", ""), &base.replace("Vier.", "4.")).unwrap(),
            base.replace("Een.\n", "").replace("Vier.", "4.")
        );
        assert_eq!(m(base, "Heel iets anders.").unwrap(), "Heel iets anders.");
        assert_eq!(
            m(
                &base.replace("Drie.", ""),
                &base.replace("Drie.", "Drie en meer.")
            ),
            None
        );
        assert_eq!(merge("", "a", "b"), None);
    }
}
