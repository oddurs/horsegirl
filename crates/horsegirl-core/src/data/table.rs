//! The reading of a table: its CSV text, its rows joined to things and links
//! as facts, and the numbers in those facts.
//!
//! A link has facts from a table only, so every number that the core reads
//! is a fact from here. The feature `tables` builds this module. The
//! WebAssembly package reads no file, so it builds without it.

use super::{Files, Found};
use crate::diagnostic::Diagnostic;
use crate::model::{Fact, Load, Model};

/// Adds the facts of the table at the path of `load`, a path inside the
/// repository, to `model`. Gives the E0800 or E0801 of a path that `files`
/// holds no text for, E0802 when the text is not a table that `load` reads,
/// and the warnings of its rows otherwise.
pub(super) fn join(model: &mut Model, load: &Load, files: &Files) -> Vec<Diagnostic> {
    let path = &load.path;
    let text = match files.get(path) {
        Some(Found::Text(text)) => text,
        Some(Found::Outside) => return vec![super::outside(load)],
        Some(Found::Missing(why)) => {
            return vec![Diagnostic {
                code: "E0800",
                span: load.span.clone(),
                message: format!(
                    "`load {path}` cannot read `{path}`: {why}. Write the path of the table from the repository root, or remove the line."
                ),
                fix: None,
            }];
        }
        None => return vec![super::no_files(load)],
    };
    match rows(load, text) {
        Ok(rows) => {
            let mut diagnostics = Vec::new();
            if text.contains('\u{fffd}') {
                diagnostics.push(not_utf8(load));
            }
            diagnostics.extend(add(model, load, &rows));
            diagnostics
        }
        Err(diagnostic) => vec![diagnostic],
    }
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

/// The rows of the table `text` at the path of `load`, the header first.
fn rows(load: &Load, text: &str) -> Result<Rows, Diagnostic> {
    let path = &load.path;
    let not_a_table = |why: String| Diagnostic {
        code: "E0802",
        span: load.span.clone(),
        message: format!(
            "`{path}` is not a table that `load` reads: {why}. `load` reads CSV: a header row, then one row on each line, with a comma between two cells and double quotes around a cell that holds a comma."
        ),
        fix: None,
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
    Ok(rows)
}

/// The cells of each line of `text` that holds a cell, with the number of
/// the line, from 1. A cell is trimmed of spaces. `Err` gives the line of a
/// double quote that does not close.
fn csv(text: &str) -> Result<Rows, usize> {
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

/// The value of a fact as a number, when it is one: finite and not below 0.
pub(crate) fn number(value: &str) -> Option<f64> {
    value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n >= 0.0)
}

/// Adds `facts` to the facts of a link that a fold merges them into. The
/// numbers of one key add up, so a folded link of a thickness is as wide as
/// the links it stands for. A value that is no number is left out of the
/// sum: it stays only while no number of its key comes. The sum keeps every
/// digit of an `f64`, so small numbers do not round to 0, and a sum past
/// `f64::MAX` stays at `f64::MAX`.
pub(crate) fn add_facts(into: &mut Vec<Fact>, facts: &[Fact]) {
    for fact in facts {
        let Some(kept) = into.iter_mut().find(|kept| kept.key == fact.key) else {
            into.push(fact.clone());
            continue;
        };
        match (number(&kept.value), number(&fact.value)) {
            (Some(a), Some(b)) => kept.value = short((a + b).min(f64::MAX)),
            (None, Some(_)) => kept.value.clone_from(&fact.value),
            (_, None) => {}
        }
    }
}

/// A sum as a fact value: 12 significant digits, so `0.1 + 0.2` reads `0.3`,
/// in exponent form when the plain form is long, as `1.7e308` is. The value
/// is never rounded to a fixed count of decimals, so `0.001` stays above 0.
fn short(value: f64) -> String {
    let rounded: f64 = format!("{value:.11e}").parse().unwrap_or(value);
    let plain = rounded.to_string();
    if plain.len() <= 16 {
        plain
    } else {
        format!("{rounded:e}")
    }
}
