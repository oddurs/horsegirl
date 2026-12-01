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
            Ok((rows, lossy)) => {
                if lossy {
                    diagnostics.push(not_utf8(load));
                }
                diagnostics.extend(add(&mut joined, load, &rows));
            }
            Err(diagnostic) => diagnostics.push(diagnostic),
        }
    }
    diagnostics.extend(thickness(&joined));
    (joined, diagnostics)
}

/// The cells of each row of a table, with the number of its line.
type Rows = Vec<(usize, Vec<String>)>;

/// W0803: a table that holds bytes that are not UTF-8. The host reads each
/// such byte as U+FFFD, so a name with one matches no thing.
fn not_utf8(load: &Load) -> Diagnostic {
    Diagnostic {
        code: "W0803",
        span: load.span.clone(),
        message: format!(
            "`{}` holds bytes that are not UTF-8, and each reads as U+FFFD, so a name that holds one matches no thing. Save the table as UTF-8.",
            load.path
        ),
        fix: None,
    }
}

/// The rows of the table at the path of `load`, the header first, and
/// whether the text holds U+FFFD, the mark of a byte that is not UTF-8.
fn table(load: &Load, files: &Files) -> Result<(Rows, bool), Diagnostic> {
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
    // `str::lines` ends a line at `\n` only, so a file of old Mac line ends
    // would read as one row.
    if text.replace("\r\n", "").contains('\r') {
        return Err(not_a_table(
            "its lines end in a carriage return alone; end each line in a line feed".to_owned(),
        ));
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
    if let Some(column) = (1..header.len()).find(|&c| header[..c].contains(&header[c])) {
        return Err(not_a_table(format!(
            "the header `{}` names two columns",
            header[column]
        )));
    }
    if let Some((line, row)) = rows.iter().find(|(_, row)| row.len() > header.len()) {
        return Err(not_a_table(format!(
            "line {line} has {} cells, and the header has {}",
            row.len(),
            header.len()
        )));
    }
    Ok((rows, text.contains('\u{fffd}')))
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

/// The most rows that one W0800 or W0804 names. The count covers the rest,
/// so a large table gives one warning and not one for each row.
const NAMED: usize = 3;

/// Adds the facts of `rows`, the header first, to `model`. Gives one W0800
/// for the rows that name no thing or no link, and one W0804 for the rows
/// that name a thing or a link that an earlier row names.
fn add(model: &mut Model, load: &Load, rows: &[(usize, Vec<String>)]) -> Vec<Diagnostic> {
    let header = &rows[0].1;
    let links = header[0].eq_ignore_ascii_case("from") && header[1].eq_ignore_ascii_case("to");
    let keys = if links { 2 } else { 1 };
    let mut lost: Vec<String> = Vec::new();
    let mut again: Vec<usize> = Vec::new();
    let mut seen: Vec<(String, String)> = Vec::new();
    for (line, row) in &rows[1..] {
        let cell = |column: usize| row.get(column).map_or("", String::as_str);
        let facts: Vec<Fact> = (keys..header.len())
            .filter(|&column| !cell(column).is_empty())
            .map(|column| Fact {
                key: header[column].clone(),
                value: cell(column).to_owned(),
            })
            .collect();
        let named = (cell(0).to_owned(), cell(1).to_owned());
        let target = if (0..keys).any(|column| cell(column).is_empty()) {
            let what = if links {
                "an empty `from` or `to` cell, so it names no link"
            } else {
                "an empty first cell, so it names no thing"
            };
            Err(format!("line {line} has {what}"))
        } else if links {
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
                    "line {line} names the link `{from} -> {to}`, and the file states no such link"
                )),
                (None, _) => {
                    let missing = if model.find(from).is_none() { from } else { to };
                    Err(format!(
                        "line {line} names `{missing}`, and no thing has that name"
                    ))
                }
            }
        } else {
            let name = cell(0);
            match model.find(name) {
                Some(thing) => Ok(&mut model.things[thing].facts),
                None => Err(format!(
                    "line {line} names `{name}`, and no thing has that name"
                )),
            }
        };
        let named = if links {
            named
        } else {
            (named.0, String::new())
        };
        match target {
            Ok(_) if seen.contains(&named) => again.push(*line),
            Ok(into) => {
                seen.push(named);
                for fact in facts {
                    if !into.iter().any(|kept| kept.key == fact.key) {
                        into.push(fact);
                    }
                }
            }
            Err(why) => lost.push(why),
        }
    }
    warnings(load, &lost, &again)
}

/// The W0800 of the rows in `lost`, each the reason it joined nothing, and
/// the W0804 of the lines in `again`, as [`add`] gives them.
fn warnings(load: &Load, lost: &[String], again: &[usize]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    if !lost.is_empty() {
        diagnostics.push(Diagnostic {
            code: "W0800",
            span: load.span.clone(),
            message: format!(
                "{} of `{}` {} no thing or no link of the file, so {} facts go nowhere: {}. Correct each name in the table, or add the thing or the link to the file.",
                rows_of(lost.len()).0,
                load.path,
                rows_of(lost.len()).1,
                rows_of(lost.len()).2,
                first(lost)
            ),
            fix: None,
        });
    }
    if !again.is_empty() {
        let named: Vec<String> = again.iter().map(|line| format!("line {line}")).collect();
        diagnostics.push(Diagnostic {
            code: "W0804",
            span: load.span.clone(),
            message: format!(
                "{} of `{}` {} a thing or a link that an earlier row names, so the earlier row wins and the later adds nothing: {}. Keep one row for each name.",
                rows_of(again.len()).0,
                load.path,
                rows_of(again.len()).1,
                first(&named)
            ),
            fix: None,
        });
    }
    diagnostics
}

/// `1 row`, `names` and `its`, or `N rows`, `name` and `their`, so the
/// subject, the verb and the pronoun agree.
fn rows_of(count: usize) -> (String, &'static str, &'static str) {
    if count == 1 {
        ("1 row".to_owned(), "names", "its")
    } else {
        (format!("{count} rows"), "name", "their")
    }
}

/// The first [`NAMED`] of `items`, with `and more` after them when there
/// are more.
fn first(items: &[String]) -> String {
    let named = items[..items.len().min(NAMED)].join("; ");
    if items.len() > NAMED {
        format!("{named}; and {} more", items.len() - NAMED)
    } else {
        named
    }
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
