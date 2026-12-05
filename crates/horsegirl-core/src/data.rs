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
use crate::model::{Load, Model, lower};
use crate::syntax::parse;
use crate::verify::inside;

pub use crate::verify::Found;
pub(crate) use table::{add_facts, number};

#[cfg(feature = "tables")]
mod table;

/// What the host found at each path that a `load` line names, by path.
pub type Files = BTreeMap<String, Found>;

/// The files of a host that reads none. A constant, so no caller builds
/// and drops a map.
pub const NONE: &Files = &Files::new();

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

/// Adds the columns of each table that `model` loads to it as facts. Gives
/// the diagnostics of the tables and of each `thickness` binding.
///
/// A table whose first two headers are `from` and `to` names a link in each
/// row. Any other table names a thing in the first cell of each row. Each
/// other column is a fact, keyed by its header, and an empty cell states no
/// fact. A fact that the file states, or that an earlier row or table gives,
/// is kept.
#[must_use]
pub fn join(model: &mut Model, files: &Files) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    // A row adds facts to the model, so the loads are out of it meanwhile.
    let loads = std::mem::take(&mut model.loads);
    for load in &loads {
        if inside(&load.path) {
            diagnostics.extend(table::join(model, load, files));
        } else {
            diagnostics.push(outside(load));
        }
    }
    model.loads = loads;
    diagnostics.extend(thickness(model));
    diagnostics
}

/// E0801: a `load` line whose path leads outside the repository.
fn outside(load: &Load) -> Diagnostic {
    let path = &load.path;
    Diagnostic {
        code: "E0801",
        span: load.span.clone(),
        message: format!(
            "`load {path}` names a path that leads outside the repository: an absolute path, a `..` part or a symbolic link out of it. horsegirl does not read it. Write the path of a table inside the repository, from its root, as in `load data/calls.csv`."
        ),
        fix: None,
    }
}

/// E0800: a `load` line on a host that reads no files.
fn no_files(load: &Load) -> Diagnostic {
    let path = &load.path;
    Diagnostic {
        code: "E0800",
        span: load.span.clone(),
        message: format!(
            "`load {path}` names a file, and this host reads no files. The command line reads it from the repository root: run `horsegirl check` or `horsegirl draw` on the file."
        ),
        fix: None,
    }
}

/// A build without the feature `tables` reads no table, as the WebAssembly
/// package, which reads no file, is built. So the CSV reader and the parsing
/// of numbers stay out of it.
#[cfg(not(feature = "tables"))]
mod table {
    use super::Files;
    use crate::diagnostic::Diagnostic;
    use crate::model::{Fact, Load, Model};

    /// Each `load` line is the E0800 of a host that reads no files, whatever
    /// `files` holds.
    pub(super) fn join(_: &mut Model, load: &Load, _: &Files) -> Vec<Diagnostic> {
        vec![super::no_files(load)]
    }

    /// A whole number of 0 or more. This build reads no table, so a link
    /// has facts only from a lens: the seams lens counts the links of each
    /// line in a whole number. Reading an integer needs none of the tables
    /// that reading a float or a fraction does, so the package stays small.
    pub(crate) fn number(value: &str) -> Option<f64> {
        let n: u64 = value.trim().parse().ok()?;
        #[expect(clippy::cast_precision_loss, reason = "a count of links is small")]
        let n = n as f64;
        Some(n)
    }

    /// This build folds no fact that a lens writes, so a fact that the link
    /// has already is kept.
    pub(crate) fn add_facts(into: &mut Vec<Fact>, facts: &[Fact]) {
        for fact in facts {
            if !into.iter().any(|kept| kept.key == fact.key) {
                into.push(fact.clone());
            }
        }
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
        let values = || {
            model.links.iter().filter_map(|link| {
                let fact = link.facts.iter().find(|fact| &fact.key == key)?;
                Some((link, fact.value.as_str()))
            })
        };
        // The search for the links that are no number waits until one link
        // is a number. Without the feature `tables` a link of the file has
        // no fact, so the search never runs in the WebAssembly package.
        let message = if values().any(|(_, value)| number(value).is_some()) {
            let bad: Vec<String> = values()
                .filter(|(_, value)| number(value).is_none())
                .map(|(link, value)| {
                    format!("`{} -> {}` ({value})", name(link.from), name(link.to))
                })
                .collect();
            if bad.is_empty() {
                continue;
            }
            format!(
                "`{key}` is no number on {}, so each of them draws 1 px wide. Write a number of 0 or more in the table.",
                bad.join(", ")
            )
        } else {
            format!(
                "No link states a number for `{key}`, so every link draws 1 px wide. A link gets facts from a table that `load` names, with the headers `from`, `to` and `{key}`."
            )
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
