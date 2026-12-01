//! Data: the tables that `load` lines name, joined to things and links as
//! facts.
//!
//! The core does no I/O. A host reads each path that [`files`] asks for,
//! with the rules of `verify`: from the repository root, and never a path
//! that leaves it. [`join`] then adds the columns of each table to the model
//! as facts. The command line reads the files. The MCP server and the
//! WebAssembly package read none, so a `load` line there is `E0800`.

use std::collections::BTreeMap;

use crate::check::{self, THICKNESS};
use crate::diagnostic::Diagnostic;
use crate::lens::number;
use crate::model::{Fact, Load, Model, lower};
use crate::syntax::parse;
use crate::verify::inside;

pub use crate::verify::Found;

/// What the host found at each path that a `load` line names, by path.
pub type Files = BTreeMap<String, Found>;

/// Each path that a `load` line of `source` names, read once through `read`.
/// `read` is never called for a path that is absolute or that holds a `..`
/// part.
#[must_use]
pub fn files(source: &str, mut read: impl FnMut(&str) -> Found) -> Files {
    let model = lower(&parse(source).tree);
    let mut files = Files::new();
    for load in &model.loads {
        if inside(&load.path) && !files.contains_key(&load.path) {
            let found = read(&load.path);
            files.insert(load.path.clone(), found);
        }
    }
    files
}

/// The diagnostics of [`check::check`], with the checks reading the facts
/// of every table, and the diagnostics of [`join`] too.
#[must_use]
pub fn check(source: &str, files: &Files) -> Vec<Diagnostic> {
    check::checked(source, Some(files))
}

/// `model` with the columns of each table that it loads as facts, and the
/// diagnostics of the tables and of each `thickness` binding.
///
/// A table whose first two headers are `from` and `to` names a link in each
/// row. Any other table names a thing in the first cell of each row. Each
/// other column is a fact, keyed by its header, and an empty cell states no
/// fact. A fact that the file states, or that an earlier row or table gives,
/// is kept.
#[must_use]
pub fn join(model: &Model, files: &Files) -> (Model, Vec<Diagnostic>) {
    let mut joined = model.clone();
    let mut diagnostics = Vec::new();
    for load in &model.loads {
        match table(load, files) {
            Ok(rows) => diagnostics.extend(add(&mut joined, load, &rows)),
            Err(diagnostic) => diagnostics.push(diagnostic),
        }
    }
    diagnostics.extend(thickness(&joined));
    (joined, diagnostics)
}

/// The rows of the table at the path of `load`, each with its line number,
/// with the header first.
fn table(load: &Load, files: &Files) -> Result<Vec<(usize, Vec<String>)>, Diagnostic> {
    let path = &load.path;
    let error = |code: &'static str, message: String| Diagnostic {
        code,
        span: load.span.clone(),
        message,
        fix: None,
    };
    let outside = || {
        error(
            "E0801",
            format!(
                "`load {path}` names a path that leads outside the repository: an absolute path, a `..` part or a symbolic link out of it. horsegirl does not read it. Write the path of a table inside the repository, from its root, as in `load data/calls.csv`."
            ),
        )
    };
    if !inside(path) {
        return Err(outside());
    }
    let text = match files.get(path) {
        Some(Found::Text(text)) => text,
        Some(Found::Outside) => return Err(outside()),
        Some(Found::Missing(why)) => {
            return Err(error(
                "E0800",
                format!(
                    "`load {path}` cannot read `{path}`: {why}. Write the path of the table from the repository root, or remove the line."
                ),
            ));
        }
        None => {
            return Err(error(
                "E0800",
                format!(
                    "`load {path}` names a file, and this host reads no files. The command line reads it from the repository root: run `horsegirl check` or `horsegirl draw` on the file."
                ),
            ));
        }
    };
    let not_a_table = |why: String| {
        error(
            "E0802",
            format!(
                "`{path}` is not a table that `load` reads: {why}. `load` reads CSV: a header row, then one row on each line, with a comma between two cells and double quotes around a cell that holds a comma."
            ),
        )
    };
    if !path.to_ascii_lowercase().ends_with(".csv") {
        return Err(not_a_table("its name does not end in `.csv`".to_owned()));
    }
    let rows = csv(text)
        .map_err(|line| not_a_table(format!("a double quote on line {line} does not close")))?;
    let Some((_, header)) = rows.first() else {
        return Err(not_a_table("it has no header row".to_owned()));
    };
    if header.len() < 2 {
        return Err(not_a_table(
            "its header has one column, so a row names a thing and states no fact".to_owned(),
        ));
    }
    if let Some(column) = header.iter().position(String::is_empty) {
        return Err(not_a_table(format!("column {} has no header", column + 1)));
    }
    if let Some((line, row)) = rows.iter().find(|(_, row)| row.len() > header.len()) {
        return Err(not_a_table(format!(
            "line {line} has {} cells, and the header has {}",
            row.len(),
            header.len()
        )));
    }
    Ok(rows)
}

/// The cells of each line of `text` that holds a cell, with the number of
/// the line, from 1. A cell is trimmed of spaces. `Err` gives the line of a
/// double quote that does not close.
fn csv(text: &str) -> Result<Vec<(usize, Vec<String>)>, usize> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut rows = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let mut cells = Vec::new();
        let mut cell = String::new();
        let mut quoted = false;
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '"' if quoted && chars.peek() == Some(&'"') => {
                    chars.next();
                    cell.push('"');
                }
                '"' => quoted = !quoted,
                ',' if !quoted => cells.push(std::mem::take(&mut cell).trim().to_owned()),
                c => cell.push(c),
            }
        }
        if quoted {
            return Err(index + 1);
        }
        cells.push(cell.trim().to_owned());
        rows.push((index + 1, cells));
    }
    Ok(rows)
}

/// Adds the facts of `rows`, the header first, to `model`, and gives W0800
/// for each row that names no thing or no link.
fn add(model: &mut Model, load: &Load, rows: &[(usize, Vec<String>)]) -> Vec<Diagnostic> {
    let header = &rows[0].1;
    let links = header[0].eq_ignore_ascii_case("from") && header[1].eq_ignore_ascii_case("to");
    let keys = if links { 2 } else { 1 };
    let mut diagnostics = Vec::new();
    for (line, row) in &rows[1..] {
        let cell = |column: usize| row.get(column).map_or("", String::as_str);
        let facts: Vec<Fact> = (keys..header.len())
            .filter(|&column| !cell(column).is_empty())
            .map(|column| Fact {
                key: header[column].clone(),
                value: cell(column).to_owned(),
            })
            .collect();
        let target = if links {
            let (from, to) = (cell(0), cell(1));
            let ends = model.find(from).zip(model.find(to));
            let link = ends.and_then(|(from, to)| {
                model
                    .links
                    .iter()
                    .position(|link| (link.from, link.to) == (from, to))
            });
            match (ends, link) {
                (_, Some(link)) => Ok(&mut model.links[link].facts),
                (Some(_), None) => Err(format!(
                    "names the link `{from} -> {to}`, and the file states no such link"
                )),
                (None, _) => {
                    let missing = if model.find(from).is_none() { from } else { to };
                    Err(format!("names `{missing}`, and no thing has that name"))
                }
            }
        } else {
            let name = cell(0);
            match model.find(name) {
                Some(thing) => Ok(&mut model.things[thing].facts),
                None => Err(format!("names `{name}`, and no thing has that name")),
            }
        };
        match target {
            Ok(into) => {
                for fact in facts {
                    if !into.iter().any(|kept| kept.key == fact.key) {
                        into.push(fact);
                    }
                }
            }
            Err(why) => diagnostics.push(Diagnostic {
                code: "W0800",
                span: load.span.clone(),
                message: format!(
                    "Line {line} of `{}` {why}, so its facts go nowhere. Correct the name in the table, or state the missing fact in the file.",
                    load.path
                ),
                fix: None,
            }),
        }
    }
    diagnostics
}

/// W0801: a `thickness` binding of `show flow` whose field is no number on
/// a link, or on no link at all. Such a link draws 1 px wide.
fn thickness(model: &Model) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for show in &model.shows {
        if show.lens != "flow" {
            continue;
        }
        let Some(dial) = show.dials.iter().find(|dial| dial.channel == THICKNESS) else {
            continue;
        };
        let key = &dial.field;
        let name = |id: usize| model.things[id].name.as_str();
        let values: Vec<(String, Option<&str>)> = model
            .links
            .iter()
            .map(|link| {
                let fact = link.facts.iter().find(|fact| &fact.key == key);
                (
                    format!("{} -> {}", name(link.from), name(link.to)),
                    fact.map(|fact| fact.value.as_str()),
                )
            })
            .collect();
        let bad: Vec<String> = values
            .iter()
            .filter_map(|(link, value)| {
                value
                    .filter(|value| number(value).is_none())
                    .map(|value| format!("`{link}` ({value})"))
            })
            .collect();
        let message = if !values
            .iter()
            .any(|(_, value)| value.is_some_and(|value| number(value).is_some()))
        {
            format!(
                "No link states a number for `{key}`, so every link draws 1 px wide. A link gets facts from a table that `load` names, with the headers `from`, `to` and `{key}`."
            )
        } else if !bad.is_empty() {
            format!(
                "`{key}` is no number on {}, so each of them draws 1 px wide. Write a number of 0 or more in the table.",
                bad.join(", ")
            )
        } else {
            continue;
        };
        diagnostics.push(Diagnostic {
            code: "W0801",
            span: dial.field_span.clone(),
            message,
            fix: None,
        });
    }
    diagnostics
}
