//! Verify: the facts whose evidence no longer holds.
//!
//! A link or a rule can end in `@ path:line`. Verify reads each cited file
//! through the host and reports a citation whose file is gone, whose path
//! leaves the repository, whose line is past the end of the file, or whose
//! line names neither end of the link. The core does no I/O: the host reads
//! the files, and the core never asks it for a path that leaves the root.

use std::collections::BTreeMap;

use crate::diagnostic::{Confidence, Diagnostic, Edit, Fix};
use crate::model::{Evidence, Model, ThingId, lower};
use crate::syntax::parse;

/// What the host found at a cited path, relative to the repository root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// The text of the file.
    Text(String),
    /// No file can be read there. The text says why, such as `no file is
    /// there`.
    Missing(String),
    /// The path leads outside the root, as a symbolic link can. The host
    /// read nothing.
    Outside,
}

/// The diagnostics of every citation in `source`, sorted by the start of the
/// span and then by code. `read` gives the file at a path, relative to the
/// repository root. It is called once for each path, and never for a path
/// that is absolute or that holds a `..` part.
#[must_use]
pub fn verify(source: &str, mut read: impl FnMut(&str) -> Found) -> Vec<Diagnostic> {
    let model = lower(&parse(source).tree);
    let mut files: BTreeMap<String, Found> = BTreeMap::new();
    let mut diagnostics = Vec::new();
    for (fact, from, to, evidence) in citations(&model) {
        let found = if inside(&evidence.path) {
            files
                .entry(evidence.path.clone())
                .or_insert_with(|| read(&evidence.path))
        } else {
            &Found::Outside
        };
        let ends = [
            model.things[from].name.as_str(),
            model.things[to].name.as_str(),
        ];
        if let Some(diagnostic) = one(source, &fact, ends, evidence, found) {
            diagnostics.push(diagnostic);
        }
    }
    diagnostics.sort_by(|a, b| (a.span.start, a.code).cmp(&(b.span.start, b.code)));
    // A citation at the end of `A, B -> C` belongs to two links. A fault of
    // its file or of its number is one fault. Each link judges its line on
    // its own, so `E0703` stays one for each link. Two links can want two
    // lines, and then the one error has no fix.
    diagnostics.dedup_by(|later, kept| {
        let same = later.code == kept.code && later.span == kept.span && later.code != "E0703";
        if same && later.fix != kept.fix {
            kept.fix = None;
        }
        same
    });
    diagnostics
}

/// Each link and rule with each of its citations: the statement as the file
/// writes it, its two ends and the citation.
fn citations(model: &Model) -> Vec<(String, ThingId, ThingId, &Evidence)> {
    let name = |id: ThingId| &model.things[id].name;
    let links = model.links.iter().flat_map(|link| {
        let fact = format!("{} -> {}", name(link.from), name(link.to));
        link.evidence
            .iter()
            .map(move |evidence| (fact.clone(), link.from, link.to, evidence))
    });
    let rules = model.rules.iter().flat_map(|rule| {
        let fact = format!("{} -x {}", name(rule.from), name(rule.to));
        rule.evidence
            .iter()
            .map(move |evidence| (fact.clone(), rule.from, rule.to, evidence))
    });
    links.chain(rules).collect()
}

/// Whether `path` stays inside the root when read from it: it is relative and
/// no part of it is `..`.
pub(crate) fn inside(path: &str) -> bool {
    let bytes = path.as_bytes();
    let absolute = matches!(bytes.first(), Some(b'/' | b'\\')) || bytes.get(1) == Some(&b':');
    !absolute && !path.split(['/', '\\']).any(|part| part == "..")
}

/// The diagnostic of one citation of `fact`, when the citation does not hold.
fn one(
    source: &str,
    fact: &str,
    ends: [&str; 2],
    evidence: &Evidence,
    found: &Found,
) -> Option<Diagnostic> {
    let cited = &source[evidence.span.clone()];
    let path = &evidence.path;
    let text = match found {
        Found::Outside => {
            return Some(Diagnostic {
                code: "E0701",
                span: evidence.span.clone(),
                message: format!(
                    "`{cited}` names a path that leads outside the repository: an absolute path, a `..` part or a symbolic link out of it. Verify does not read it. Write the path of a file inside the repository, from its root, as in `@ src/app.ts:17`."
                ),
                fix: None,
            });
        }
        Found::Missing(why) => {
            return Some(Diagnostic {
                code: "E0700",
                span: evidence.span.clone(),
                message: format!(
                    "`{cited}` cites `{path}`, and verify cannot read it: {why}. Find the file that now holds the fact, and write its path and line after the `@`, or remove the citation."
                ),
                fix: None,
            });
        }
        Found::Text(text) => text,
    };
    let lines: Vec<&str> = text.lines().collect();
    // The number as the file writes it: a number too large to hold reads the
    // same on a 32-bit and a 64-bit target.
    let line = cited.rsplit(':').next().unwrap_or_default();
    let stated = evidence
        .line
        .checked_sub(1)
        .and_then(|index| lines.get(index))
        .copied();
    let fix = || nearest(source, evidence, &lines, ends);
    let Some(stated) = stated else {
        let count = lines.len();
        return Some(Diagnostic {
            code: "E0702",
            span: evidence.span.clone(),
            message: format!(
                "`{cited}` cites line {line}, and `{path}` has {count} lines, numbered from 1. The code moved. Find the line that holds the fact, and write its number after the `:`."
            ),
            fix: fix(),
        });
    };
    if ends.iter().any(|end| mentions(stated, end)) {
        return None;
    }
    let [from, to] = ends;
    Some(Diagnostic {
        code: "E0703",
        span: evidence.span.clone(),
        message: format!(
            "Line {line} of `{path}` names neither `{from}` nor `{to}`, so it may no longer be evidence for `{fact}`. Read the file, then write the line that holds the fact after the `:`, or remove `{fact}` if it no longer holds."
        ),
        fix: fix(),
    })
}

/// Whether `line` names `name`. Case and every character that is not a letter
/// or a digit are left out of both, so `Web app` is named by `webApp` and by
/// `web_app`. A name with no letter and no digit is looked for as written.
fn mentions(line: &str, name: &str) -> bool {
    let key = squeeze(name);
    if key.is_empty() {
        return line.contains(name.trim());
    }
    squeeze(line).contains(&key)
}

fn squeeze(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// A fix that cites the line nearest the cited one that names both ends,
/// when one does. The earlier line wins a tie. It is only suggested: a line
/// that names both ends can still say something else.
fn nearest(source: &str, evidence: &Evidence, lines: &[&str], ends: [&str; 2]) -> Option<Fix> {
    let near = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| ends.iter().all(|end| mentions(line, end)))
        .map(|(index, _)| index + 1)
        .min_by_key(|&number| number.abs_diff(evidence.line))?;
    let cited = &source[evidence.span.clone()];
    let digits = cited.len() - cited.rfind(':').map_or(cited.len(), |colon| colon + 1);
    Some(Fix {
        confidence: Confidence::Suggested,
        description: format!(
            "Cite line {near}, the nearest line of `{}` that names both ends.",
            evidence.path
        ),
        edits: vec![Edit {
            span: evidence.span.end - digits..evidence.span.end,
            text: near.to_string(),
        }],
    })
}
