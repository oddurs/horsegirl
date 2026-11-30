//! The intent of a task: what its first picture must show, in the words of
//! `describe`.
//!
//! Each line is one fact, `key: value`. The bench compares each line with the
//! [`Description`] of the first picture of a file, so no model scores anything.
//! Names compare without regard to case, as the checker compares them.

use horsegirl_core::check::check;
use horsegirl_core::describe::{Description, describe};
use horsegirl_core::diagnostic::Severity;
use horsegirl_core::picture::pictures;
use horsegirl_core::theme::Theme;

/// The keys of an intent line, in the order the error message lists them.
const KEYS: [&str; 6] = [
    "things",
    "groups",
    "links",
    "deepest path",
    "busiest",
    "handoffs",
];

/// One line of an intent: the text as the task writes it, and the fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub text: String,
    fact: Fact,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Fact {
    Things(usize),
    Groups(usize),
    Links(usize),
    Deepest(Vec<String>),
    Busiest(String),
    /// Each handoff as from, to, the owner of from and the owner of to.
    Handoffs(Vec<[String; 4]>),
}

impl Line {
    /// Reads one line of an intent.
    ///
    /// # Errors
    ///
    /// The line is not `key: value`, the key is not one of the six, or the
    /// value is not the form of its key. The message names the line.
    pub fn parse(text: &str) -> Result<Line, String> {
        let text = text.trim();
        let Some((key, value)) = text.split_once(':') else {
            return Err(format!(
                "the intent line `{text}` is not `key: value`. A key is one of {}",
                keys()
            ));
        };
        let (key, value) = (key.trim(), value.trim());
        let count = || {
            value.parse::<usize>().map_err(|_| {
                format!("the intent line `{text}` needs a whole number after `{key}:`")
            })
        };
        let fact = match key {
            "things" => Fact::Things(count()?),
            "groups" => Fact::Groups(count()?),
            "links" => Fact::Links(count()?),
            "deepest path" => {
                let names = names(value, " -> ");
                if names.len() < 2 || names.iter().any(String::is_empty) {
                    return Err(format!(
                        "the intent line `{text}` needs two names or more, as in `deepest path: A -> B`"
                    ));
                }
                Fact::Deepest(names)
            }
            "busiest" if !value.is_empty() => Fact::Busiest(unquote(value)),
            "handoffs" if value == "none" => Fact::Handoffs(Vec::new()),
            "handoffs" => {
                let handoffs = split(value, ", ")
                    .into_iter()
                    .map(handoff)
                    .collect::<Option<Vec<_>>>()
                    .ok_or_else(|| {
                        format!(
                            "the intent line `{text}` needs handoffs as `A -> B (X to Y)`, \
separated by `, `, or `none`"
                        )
                    })?;
                Fact::Handoffs(handoffs)
            }
            "busiest" => return Err(format!("the intent line `{text}` needs a name")),
            _ => {
                return Err(format!(
                    "the intent line `{text}` has the key `{key}`. A key is one of {}",
                    keys()
                ));
            }
        };
        Ok(Line {
            text: text.to_owned(),
            fact,
        })
    }

    /// Whether the picture read back as `read` shows this fact.
    #[must_use]
    pub fn holds(&self, read: &Description) -> bool {
        match &self.fact {
            Fact::Things(n) => read.things == *n,
            Fact::Groups(n) => read.groups == *n,
            Fact::Links(n) => read.links == *n,
            Fact::Deepest(names) => {
                names.len() == read.deepest.len()
                    && names.iter().zip(&read.deepest).all(|(a, b)| same(a, b))
            }
            Fact::Busiest(name) => read.busiest.as_ref().is_some_and(|(b, _)| same(name, b)),
            Fact::Handoffs(expected) => {
                let drawn = read
                    .handoffs
                    .iter()
                    .map(|h| [&h.from, &h.to, &h.from_owner, &h.to_owner].map(|n| n.to_lowercase()))
                    .collect();
                let expected = expected
                    .iter()
                    .map(|h| h.clone().map(|n| n.to_lowercase()))
                    .collect();
                set(drawn) == set(expected)
            }
        }
    }
}

fn keys() -> String {
    let quoted: Vec<String> = KEYS.iter().map(|key| format!("`{key}`")).collect();
    quoted.join(", ")
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// The handoffs as a set: sorted, each once.
fn set(mut handoffs: Vec<[String; 4]>) -> Vec<[String; 4]> {
    handoffs.sort();
    handoffs.dedup();
    handoffs
}

/// `text` split at each `separator` that stands outside double quotes.
fn split<'a>(text: &'a str, separator: &str) -> Vec<&'a str> {
    let mut parts = Vec::new();
    let mut quoted = false;
    let mut start = 0;
    let mut i = 0;
    // Bytes, so a name in any script never splits inside a character: the
    // quote and the separators are ASCII.
    let bytes = text.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'"' {
            quoted = !quoted;
        } else if !quoted && bytes[i..].starts_with(separator.as_bytes()) {
            parts.push(&text[start..i]);
            i += separator.len();
            start = i;
            continue;
        }
        i += 1;
    }
    parts.push(&text[start..]);
    parts
}

/// A name as `describe` writes it, without the quotes that ADR-119 adds.
fn unquote(name: &str) -> String {
    let name = name.trim();
    name.strip_prefix('"')
        .and_then(|n| n.strip_suffix('"'))
        .unwrap_or(name)
        .to_owned()
}

fn names(text: &str, separator: &str) -> Vec<String> {
    split(text, separator).into_iter().map(unquote).collect()
}

/// `A -> B (X to Y)`, read.
fn handoff(text: &str) -> Option<[String; 4]> {
    let text = text.trim().strip_suffix(')')?;
    let open = split(text, " (");
    let [ends, owners] = open.as_slice() else {
        return None;
    };
    let [from, to] = <[String; 2]>::try_from(names(ends, " -> ")).ok()?;
    let [from_owner, to_owner] = <[String; 2]>::try_from(names(owners, " to ")).ok()?;
    let all = [from, to, from_owner, to_owner];
    (!all.iter().any(String::is_empty)).then_some(all)
}

/// The read-back of the first picture of `source`, or `None` when `check`
/// gives an error or the file draws no picture.
#[must_use]
pub fn first_picture(source: &str) -> Option<Description> {
    let error = check(source)
        .iter()
        .any(|d| Severity::of(d.code) == Some(Severity::Error));
    if error {
        return None;
    }
    let drawn = pictures(source, "diagram", &Theme::plain()).ok()?;
    drawn.first().map(|picture| describe(&picture.scene))
}

/// The lines of `intent` that the picture read back as `read` breaks.
#[must_use]
pub fn broken<'a>(intent: &'a [Line], read: &Description) -> Vec<&'a Line> {
    intent.iter().filter(|line| !line.holds(read)).collect()
}
