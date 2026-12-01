//! Add: append facts to a file and change no byte before them.
//!
//! An agent that rewrites a whole file to state one fact can damage the rest
//! of it. [`add`] reads the fact, fixes it, prints it in canonical form and
//! appends it. A fact that the file states already is skipped, and a fact that
//! the file contradicts is refused.

use std::collections::BTreeSet;

use crate::check::{check, checked, fix_all};
use crate::data::Files;
use crate::diagnostic::{Confidence, Diagnostic, LineIndex, Severity};
use crate::format::{format, unquotable_name};
use crate::model::{Model, lower};
use crate::syntax::{Element, Node, NodeKind, TokenKind, parse};

/// What [`add`] did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Added {
    /// The file with the new lines at its end. It starts with every byte of
    /// the old file.
    pub text: String,
    /// Each line that was appended: its number in `text`, counted from 1, and
    /// its content.
    pub added: Vec<(usize, String)>,
    /// Each statement that the file made already: the statement, and the line
    /// where the file states it, when the file has one.
    pub present: Vec<(String, Option<usize>)>,
}

/// Why [`add`] left the file as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// What went wrong and what to do next.
    pub message: String,
    /// The diagnostics that caused it, if any. Their spans are bytes of
    /// `source`.
    pub diagnostics: Vec<Diagnostic>,
    /// The text that `diagnostics` is about.
    pub source: String,
}

impl Refusal {
    fn message(message: String) -> Refusal {
        Refusal {
            message,
            diagnostics: Vec::new(),
            source: String::new(),
        }
    }

    fn errors(message: String, source: &str, diagnostics: Vec<Diagnostic>) -> Refusal {
        Refusal {
            message,
            diagnostics,
            source: source.to_owned(),
        }
    }
}

/// Appends `fact` to `source`.
///
/// The fact is fixed with [`fix_all`] and printed with [`format`]. Each of its
/// statements is then appended on its own, unless the file states it already.
/// The statements are a link, a rule, a name with facts, or a block.
///
/// # Errors
///
/// Returns a [`Refusal`], and the caller writes nothing, when `source` has an
/// error, when the fact has an error that no safe fix removes, when a
/// statement gives a key a second value, or when the new file would have an
/// error that the old file did not have.
pub fn add(source: &str, fact: &str) -> Result<Added, Refusal> {
    add_in(source, fact, None)
}

/// [`add`], with the checks of the file reading the facts of `files`, as
/// [`crate::data::check`] reads them.
///
/// # Errors
///
/// As [`add`].
pub fn add_with(source: &str, fact: &str, files: &Files) -> Result<Added, Refusal> {
    add_in(source, fact, Some(files))
}

fn add_in(source: &str, fact: &str, files: Option<&Files>) -> Result<Added, Refusal> {
    let errors = errors_of(source, files);
    if !errors.is_empty() {
        return Err(Refusal::errors(
            "The file has an error, so nothing was added. Fix each error and add again.".to_owned(),
            source,
            errors,
        ));
    }
    let statements = statements(fact)?;
    let mut text = source.to_owned();
    let mut added = Vec::new();
    let mut present = Vec::new();
    for statement in statements {
        let before = lower(&parse(&text).tree);
        let mut next = text.clone();
        // The old file may end without a line break. The break is then the
        // first appended byte.
        if !next.is_empty() && !next.ends_with('\n') {
            next.push('\n');
        }
        let start = next.len();
        next.push_str(&statement);
        next.push('\n');
        let after = lower(&parse(&next).tree);
        if let Some(message) = conflict(&before, &after) {
            return Err(Refusal::message(format!(
                "{message} Nothing was added. Change the value in the file by hand if the new value is right."
            )));
        }
        // A model holds no stories, so a story is compared by its name and
        // its steps, not by the links it names.
        if let Some((name, steps)) = story_of(&statement) {
            let same = stories(&text).into_iter().find(|(n, _)| *n == name);
            match same {
                Some((_, old)) if old == steps => {
                    present.push((first_line(&statement), story_line(&text, &name)));
                    continue;
                }
                Some(_) => {
                    return Err(Refusal::message(format!(
                        "The file has a story named `{name}` with other steps. Nothing was added. Give the new story another name."
                    )));
                }
                None => {}
            }
        } else if state(&before) == state(&after) {
            let line = stated_at(&text, &before, &statement);
            present.push((first_line(&statement), line));
            continue;
        }
        let errors = errors_of(&next, files);
        if !errors.is_empty() {
            return Err(Refusal::errors(
                format!(
                    "`{}` would give the file an error, so nothing was added. Correct the fact and add again.",
                    first_line(&statement)
                ),
                &next,
                errors,
            ));
        }
        let first = LineIndex::new(&next).position(start).line;
        for (offset, line) in statement.lines().enumerate() {
            added.push((first + offset, line.to_owned()));
        }
        text = next;
    }
    Ok(Added {
        text,
        added,
        present,
    })
}

/// The name and the steps of the story that `statement` is, if it is one.
fn story_of(statement: &str) -> Option<(String, String)> {
    stories(statement).into_iter().next()
}

/// Each story of `text`: its canonical name, and its steps in canonical
/// form. A story is printed with [`format`] first, so spacing and quoting do
/// not matter, and its comments are dropped.
fn stories(text: &str) -> Vec<(String, String)> {
    let tree = parse(text).tree;
    tree.children
        .iter()
        .filter_map(|element| match element {
            Element::Node(node) if node.kind == NodeKind::Story => Some(node.to_string()),
            _ => None,
        })
        .filter_map(|raw| {
            let canonical = format(&raw).unwrap_or(raw);
            let parsed = parse(&canonical).tree;
            let story = parsed.children.iter().find_map(|e| match e {
                Element::Node(n) if n.kind == NodeKind::Story => Some(n),
                _ => None,
            })?;
            let name = story.children.iter().find_map(|e| match e {
                Element::Node(n) if n.kind == NodeKind::Name => Some(n.to_string()),
                _ => None,
            })?;
            let mut words = Vec::new();
            words_of(story, &mut words);
            Some((name, words.join(" ")))
        })
        .collect()
}

/// The words of `node` in order, without comments.
fn words_of<'s>(node: &Node<'s>, words: &mut Vec<&'s str>) {
    for element in &node.children {
        match element {
            Element::Node(inner) => words_of(inner, words),
            Element::Token(token) if token.kind != TokenKind::Comment => {
                words.extend(token.text.split_whitespace());
            }
            Element::Token(_) => {}
        }
    }
}

/// The line where `text` starts the story `name`, counted from 1.
fn story_line(text: &str, name: &str) -> Option<usize> {
    let tree = parse(text).tree;
    let mut offset = 0;
    for element in &tree.children {
        if let Element::Node(node) = element
            && node.kind == NodeKind::Story
            && stories(&node.to_string())
                .first()
                .is_some_and(|(n, _)| n == name)
        {
            return Some(LineIndex::new(text).position(offset).line);
        }
        offset += match element {
            Element::Node(node) => node.to_string().len(),
            Element::Token(token) => token.text.len(),
        };
    }
    None
}

fn errors_of(source: &str, files: Option<&Files>) -> Vec<Diagnostic> {
    let all = checked(source, files);
    all.into_iter()
        .filter(|d| d.severity() == Severity::Error)
        .collect()
}

fn first_line(statement: &str) -> String {
    statement.lines().next().unwrap_or_default().to_owned()
}

/// The statements of `fact`, each in canonical form without its line break.
///
/// A statement is a line that starts at the left edge and the indented lines
/// and the closing brace that follow it. A comment and a blank line state
/// nothing, so they are left out.
fn statements(fact: &str) -> Result<Vec<String>, Refusal> {
    // A Mermaid label moves text out of a name. The fix is only suggested, so
    // `fix_all` leaves it, and `format` would then print a thing named after
    // the label. The agent must check the line first.
    if let Some(note) = check(fact).into_iter().find(|d| {
        d.code == "N0101"
            && d.fix
                .as_ref()
                .is_some_and(|fix| fix.confidence == Confidence::Suggested)
    }) {
        return Err(Refusal::errors(
            format!(
                "{} Nothing was added. Add the canonical form instead.",
                note.message
            ),
            fact,
            vec![note],
        ));
    }
    let fixed = fix_all(fact).text;
    let formatted = match format(&fixed) {
        Ok(text) => text,
        Err(errors) => {
            return Err(Refusal::errors(
                "The fact has an error that no safe fix removes, so nothing was added. Correct the fact and add again.".to_owned(),
                &fixed,
                errors,
            ));
        }
    };
    if let Some(name) = unquotable_name(&fixed) {
        return Err(Refusal::message(format!(
            "The name `{name}` needs quotes, and quotes cannot hold a `\"`, so the fact has no canonical form. Rename it without the `\"`. Nothing was added."
        )));
    }
    let mut statements: Vec<String> = Vec::new();
    for line in formatted.lines() {
        let continues = line.starts_with(' ') || line == "}";
        if line.trim().is_empty() || (!continues && line.starts_with('#')) {
            continue;
        }
        match statements.last_mut() {
            Some(last) if continues => {
                last.push('\n');
                last.push_str(line);
            }
            _ => statements.push(line.to_owned()),
        }
    }
    if statements.is_empty() {
        return Err(Refusal::message(
            "The fact states nothing, so nothing was added. Give a link, a rule or a name with facts, such as `A -> B`.".to_owned(),
        ));
    }
    Ok(statements)
}

/// What a model states, with no spans, so that two models that state the same
/// things compare equal.
fn state(model: &Model) -> Vec<String> {
    let name = |id: usize| model.things[id].name.as_str();
    let mut state = Vec::new();
    for thing in &model.things {
        let parent = thing.parent.map_or("", name);
        state.push(format!("thing {:?} in {parent:?}", thing.name));
        for fact in &thing.facts {
            state.push(format!(
                "fact {:?} {:?}={:?}",
                thing.name, fact.key, fact.value
            ));
        }
    }
    for link in &model.links {
        state.push(format!(
            "link {:?} {:?} {:?} {}",
            name(link.from),
            name(link.to),
            link.labels,
            link.guess
        ));
    }
    for rule in &model.rules {
        state.push(format!(
            "rule {:?} {:?} {:?} {}",
            name(rule.from),
            name(rule.to),
            rule.reason,
            rule.guess
        ));
    }
    for show in &model.shows {
        state.push(format!("show {:?} {:?}", show.lens, show.arg));
    }
    state
}

/// The sentence that names a key that `after` gives a second value, if there
/// is one.
fn conflict(before: &Model, after: &Model) -> Option<String> {
    for thing in &before.things {
        let keys: BTreeSet<&str> = thing.facts.iter().map(|f| f.key.as_str()).collect();
        let now = &after.things[after.find(&thing.name)?];
        for key in keys {
            let values = |t: &crate::model::Thing| -> Vec<String> {
                t.facts
                    .iter()
                    .filter(|f| f.key == key)
                    .map(|f| f.value.clone())
                    .collect()
            };
            let (old, new) = (values(thing), values(now));
            if new.len() > old.len() {
                let added = new.iter().find(|value| !old.contains(value))?;
                return Some(format!(
                    "`{}` has `{key}: {}` already, and the fact gives it `{key}: {added}`.",
                    thing.name,
                    old.join("`, `")
                ));
            }
        }
    }
    None
}

/// The line of `text` where `before` states what `statement` states, counted
/// from 1. A statement of several parts gives the line of its first part.
fn stated_at(text: &str, before: &Model, statement: &str) -> Option<usize> {
    let lines = LineIndex::new(text);
    let own = lower(&parse(statement).tree);
    let name = |model: &Model, id: usize| model.things[id].name.clone();
    let span = if let Some(link) = own.links.first() {
        let (from, to) = (name(&own, link.from), name(&own, link.to));
        before
            .links
            .iter()
            .find(|l| name(before, l.from) == from && name(before, l.to) == to)?
            .span
            .clone()
    } else if let Some(rule) = own.rules.first() {
        let (from, to) = (name(&own, rule.from), name(&own, rule.to));
        before
            .rules
            .iter()
            .find(|r| name(before, r.from) == from && name(before, r.to) == to)?
            .span
            .clone()
    } else {
        let thing = own.things.first()?;
        let found = before.find(&thing.name)?;
        before.things[found].mentions.first()?.clone()
    };
    Some(lines.position(span.start).line)
}
