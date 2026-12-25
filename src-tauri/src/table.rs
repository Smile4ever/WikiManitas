//! A list of pages from a table of your own (CSV): one page per row, and the other columns for the edits as %%csv:column%%.
use crate::db::db_error;
use crate::workbench::{list, settings_for_task};
use crate::{problemlist, state::AppState, Res};
use rusqlite::params;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use tauri::State;

const PAGE: [&str; 8] = [
    "page_title",
    "titel",
    "title",
    "pagina",
    "page",
    "artikel",
    "article",
    "page title",
];
const ROWS: usize = 200_000;

/// What separates the columns: the sign that is most often on the first line, outside quotes.
fn separator(text: &str) -> char {
    let (mut quoted, mut line) = (false, String::new());
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            '\n' if !quoted => break,
            c if !quoted => line.push(c),
            _ => {}
        }
    }
    let mut best = (0, ',');
    for s in [';', '\t', '|', ','] {
        let n = line.matches(s).count();
        if n > best.0 {
            best = (n, s);
        }
    }
    best.1
}
/// The cells of every row that is not empty. A cell between quotes can hold separators, line breaks and "" for a quote.
fn cells(text: &str) -> Vec<Vec<String>> {
    let mut text = text.trim_start_matches('\u{feff}');
    // Excel can say itself what separates the columns.
    let said = text
        .strip_prefix("sep=")
        .and_then(|r| r.chars().next())
        .filter(|c| !c.is_whitespace() || *c == '\t');
    if said.is_some() {
        text = text.split_once('\n').map_or("", |x| x.1);
    }
    let by = said.unwrap_or_else(|| separator(text));
    let (mut rows, mut row, mut cell) = (vec![], vec![], String::new());
    let mut quoted = false;
    let mut signs = text.chars().peekable();
    let end = |row: &mut Vec<String>, cell: &mut String, rows: &mut Vec<Vec<String>>| {
        row.push(std::mem::take(cell).trim().to_string());
        let r = std::mem::take(row);
        if r.iter().any(|c| !c.is_empty()) {
            rows.push(r);
        }
    };
    while let Some(c) = signs.next() {
        if quoted {
            if c != '"' {
                cell.push(c);
            } else if signs.next_if_eq(&'"').is_some() {
                cell.push('"');
            } else {
                quoted = false;
            }
        } else if c == '"' && cell.trim().is_empty() {
            cell.clear();
            quoted = true;
        } else if c == by {
            row.push(std::mem::take(&mut cell).trim().to_string());
        } else if c == '\n' {
            end(&mut row, &mut cell, &mut rows);
        } else if c != '\r' {
            cell.push(c);
        }
    }
    end(&mut row, &mut cell, &mut rows);
    rows
}
fn table(text: &str) -> Res<(Vec<String>, Vec<Vec<String>>)> {
    let mut rows = cells(text);
    if rows.len() < 2 {
        return Err("This table has no rows. The first line must have the names of the columns, and every other line one page.".into());
    }
    if rows.len() > ROWS + 1 {
        return Err("This table has more than 200000 rows. Divide it over several files.".into());
    }
    let mut names: Vec<String> = vec![];
    for (i, n) in rows.remove(0).into_iter().enumerate() {
        // Between %% a name cannot hold these.
        let n = n.to_lowercase().replace(['%', '\n'], " ");
        let n = n.split_whitespace().collect::<Vec<_>>().join(" ");
        names.push(if n.is_empty() || names.contains(&n) {
            format!("{}{}", if n.is_empty() { "column " } else { &n }, i + 1)
        } else {
            n
        });
    }
    Ok((names, rows))
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Table {
    columns: Vec<String>,
    /// The column that probably has the page.
    page: String,
    rows: usize,
}
/// What is in a table, before it goes in the list.
#[tauri::command(async)]
pub fn table_look(text: String) -> Res<Table> {
    let (columns, rows) = table(&text)?;
    let page = PAGE
        .iter()
        .find(|p| columns.iter().any(|c| c == *p))
        .map_or(columns[0].clone(), |p| p.to_string());
    Ok(Table {
        columns,
        page,
        rows: rows.len(),
    })
}

/// One page: its title, what the reviewer sees of the row, and the cells by column.
type Point = (String, String, BTreeMap<String, String>);
/// Also how many rows had no usable title. For a page with several rows, the first one counts.
fn points(text: &str, page: &str, host: &str) -> Res<(Vec<Point>, usize)> {
    let (names, rows) = table(text)?;
    let at = names
        .iter()
        .position(|n| n == page)
        .ok_or("Choose the column with the page.")?;
    let (mut out, mut lost): (Vec<Point>, usize) = (vec![], 0);
    let mut seen = HashMap::new();
    for r in rows {
        let cell = |i: usize| r.get(i).map_or("", |c| c.as_str());
        let title = list::titles_from(cell(at))
            .into_iter()
            .next()
            .map(|t| problemlist::title_on(host, &t))
            .filter(|t| !t.is_empty());
        let Some(title) = title else {
            lost += 1;
            continue;
        };
        if seen.insert(title.clone(), ()).is_some() {
            continue;
        }
        let note = names
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != at && !cell(*i).is_empty())
            .map(|(i, n)| format!("{n}: {}", cell(i)))
            .collect::<Vec<_>>()
            .join(", ");
        let values = names
            .iter()
            .enumerate()
            .map(|(i, n)| (n.clone(), cell(i).to_string()))
            .collect();
        out.push((title, crate::rules::summary::short(&note, 300), values));
    }
    Ok((out, lost))
}

/// Puts the pages of a table in the list, with their rows; or keeps or removes them.
#[tauri::command(async)]
pub fn table_load(
    state: State<AppState>,
    id: i64,
    text: String,
    page: String,
    mode: String,
) -> Res<String> {
    let _busy = state.start()?;
    let settings = settings_for_task(&state, id)?;
    let (points, lost) = points(&text, &page, &settings.real_host())?;
    let titles: Vec<String> = points.iter().map(|p| p.0.clone()).collect();
    let said = list::combine(&state, id, &titles, &mode)?;
    if mode == "add" {
        fill(&mut state.db().0, id, &points)?;
    }
    Ok(if lost > 0 {
        format!("{said} {lost} rows without a usable page were left out.")
    } else {
        said
    })
}
fn fill(c: &mut rusqlite::Connection, id: i64, points: &[Point]) -> Res<()> {
    let tx = c.transaction().map_err(db_error)?;
    for (title, note, values) in points {
        let row = serde_json::to_string(values).map_err(db_error)?;
        tx.prepare_cached(
            "UPDATE page SET problem_note=?3,source_row=?4 WHERE task_id=?1 AND title=?2",
        )
        .and_then(|mut q| q.execute(params![id, title, note, row]))
        .map_err(db_error)?;
    }
    tx.commit().map_err(db_error)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_tables() {
        for (text, expected) in [
            ("a,b\n1,2\n", vec![vec!["a", "b"], vec!["1", "2"]]),
            (
                "\u{feff}a;b,c\r\n\"x;\"\"y\"\"\nz\"; 2 \r\n\r\n",
                vec![vec!["a", "b,c"], vec!["x;\"y\"\nz", "2"]],
            ),
            ("sep=|\na|b\n1|", vec![vec!["a", "b"], vec!["1", ""]]),
            (
                "a\tb\n5\" pipe\t2",
                vec![vec!["a", "b"], vec!["5\" pipe", "2"]],
            ),
        ] {
            assert_eq!(cells(text), expected, "{text}");
        }
        assert!(table_look("a,b\n".into()).is_err() && table_look(String::new()).is_err());
        assert_eq!(
            table_look("Area,Title,,area\n1,Gent,,2".into()).unwrap(),
            Table {
                columns: ["area", "title", "column 3", "area4"]
                    .map(String::from)
                    .into(),
                page: "title".into(),
                rows: 1
            }
        );
    }
    #[test]
    fn pages_with_their_values() {
        let (p, lost) = points(
            "Name,Link\nhttps://nl.wikipedia.org/wiki/New_York,https://a.b/c_d\n[[gent]],\n,x\ngent,2",
            "name",
            "nl.wikipedia.org",
        )
        .unwrap();
        assert_eq!((p.len(), lost), (2, 1));
        // Underscores in a value stay: it can be an address.
        assert_eq!(
            (p[0].0.as_str(), p[0].1.as_str(), p[0].2["link"].as_str()),
            ("New York", "link: https://a.b/c_d", "https://a.b/c_d")
        );
        assert_eq!((p[1].0.as_str(), p[1].1.as_str()), ("Gent", ""));
        assert!(points("a\nb", "c", "").is_err());
    }
}
