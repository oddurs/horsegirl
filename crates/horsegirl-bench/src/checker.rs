//! The checker of a task: the facts that a correct answer states.
//!
//! A checker is written in horsegirl. Each thing, part, fact, link, rule and
//! `show` line in it is one expectation, and an answer meets it when its own
//! model states the same. An answer may state more than the checker.
//!
//! Names, labels and values match without regard to case, because the card
//! does not say that case matters and a model may capitalise a name. A story
//! is one expectation: the steps of the story of the same name must be the
//! same links in the same order. Its links are also expected as links.

use horsegirl_core::model::{Model, lower};
use horsegirl_core::syntax::parse;

/// One fact that a correct answer states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expectation {
    Thing(String),
    /// A part and the group that holds it.
    Part {
        part: String,
        group: String,
    },
    Fact {
        thing: String,
        key: String,
        value: String,
    },
    Link {
        from: String,
        to: String,
        labels: Vec<String>,
        guess: bool,
    },
    Rule {
        from: String,
        to: String,
        reason: Option<String>,
    },
    Show {
        lens: String,
        arg: Option<String>,
    },
    /// A story and its steps, in order.
    Story {
        name: String,
        steps: Vec<ExpectedStep>,
    },
}

/// One step of an expected story: the ends of its link and, where the
/// checker writes one, the label of the step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpectedStep {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
}

impl Expectation {
    /// The expectation as a line of horsegirl, for the report.
    #[must_use]
    pub fn describe(&self) -> String {
        match self {
            Expectation::Thing(name) => format!("thing {name}"),
            Expectation::Part { part, group } => format!("{group} {{ {part} }}"),
            Expectation::Fact { thing, key, value } => format!("{thing} {{ {key}: {value} }}"),
            Expectation::Link {
                from,
                to,
                labels,
                guess,
            } => {
                let label = if labels.is_empty() {
                    String::new()
                } else {
                    format!(": {}", labels.join(" / "))
                };
                let guess = if *guess { " ?" } else { "" };
                format!("{from} -> {to}{label}{guess}")
            }
            Expectation::Rule { from, to, reason } => match reason {
                Some(reason) => format!("{from} -x {to}: {reason}"),
                None => format!("{from} -x {to}"),
            },
            Expectation::Show { lens, arg } => match arg {
                Some(arg) => format!("show {lens} {arg}"),
                None => format!("show {lens}"),
            },
            Expectation::Story { name, steps } => {
                let steps: Vec<String> = steps
                    .iter()
                    .map(|step| match &step.label {
                        Some(label) => format!("{} -> {}: {label}", step.from, step.to),
                        None => format!("{} -> {}", step.from, step.to),
                    })
                    .collect();
                format!("story {name} {{ {} }}", steps.join("; "))
            }
        }
    }
}

/// The model of `file` as `check` and the pictures read it, each part with
/// the owner that it takes from its group.
fn owned(file: &str) -> Model {
    let mut model = lower(&parse(file).tree);
    model.inherit_owners();
    model
}

/// Every expectation of a checker, in the order of its model.
#[must_use]
pub fn expectations(checker: &str) -> Vec<Expectation> {
    let model = owned(checker);
    let name = |id: usize| model.things[id].name.clone();
    let mut all = Vec::new();
    for thing in &model.things {
        all.push(Expectation::Thing(thing.name.clone()));
        if let Some(group) = thing.parent {
            all.push(Expectation::Part {
                part: thing.name.clone(),
                group: name(group),
            });
        }
        for fact in &thing.facts {
            all.push(Expectation::Fact {
                thing: thing.name.clone(),
                key: fact.key.clone(),
                value: fact.value.clone(),
            });
        }
    }
    for link in &model.links {
        all.push(Expectation::Link {
            from: name(link.from),
            to: name(link.to),
            labels: link.labels.clone(),
            guess: link.guess,
        });
    }
    for rule in &model.rules {
        all.push(Expectation::Rule {
            from: name(rule.from),
            to: name(rule.to),
            reason: rule.reason.clone(),
        });
    }
    for show in &model.shows {
        all.push(Expectation::Show {
            lens: show.lens.clone(),
            arg: show
                .arg
                .as_ref()
                .map(|(keyword, arg)| format!("{keyword} {arg}")),
        });
    }
    for story in &model.stories {
        all.push(Expectation::Story {
            name: story.name.clone(),
            steps: story
                .steps
                .iter()
                .map(|step| ExpectedStep {
                    from: name(model.links[step.link].from),
                    to: name(model.links[step.link].to),
                    label: step.label.clone(),
                })
                .collect(),
        });
    }
    all
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Whether the thing `id` of `model` has this name, in any case.
fn is(model: &Model, id: usize, name: &str) -> bool {
    same(&model.things[id].name, name)
}

/// Whether `answer` states `expectation`.
///
/// Each test compares names and never the id of one matching thing: an
/// answer may hold two things whose names differ only in case, and either of
/// them may be the one that states the fact.
fn meets(answer: &Model, expectation: &Expectation) -> bool {
    let things = || answer.things.iter().enumerate();
    match expectation {
        Expectation::Thing(name) => things().any(|(id, _)| is(answer, id, name)),
        Expectation::Part { part, group } => things().any(|(id, thing)| {
            is(answer, id, part) && thing.parent.is_some_and(|parent| is(answer, parent, group))
        }),
        Expectation::Fact { thing, key, value } => things().any(|(id, known)| {
            is(answer, id, thing)
                && known
                    .facts
                    .iter()
                    .any(|fact| same(&fact.key, key) && same(&fact.value, value))
        }),
        Expectation::Link {
            from,
            to,
            labels,
            guess,
        } => answer.links.iter().any(|link| {
            is(answer, link.from, from)
                && is(answer, link.to, to)
                && link.guess == *guess
                && labels
                    .iter()
                    .all(|label| link.labels.iter().any(|known| same(known, label)))
        }),
        Expectation::Rule { from, to, reason } => answer.rules.iter().any(|rule| {
            is(answer, rule.from, from)
                && is(answer, rule.to, to)
                && reason.as_ref().is_none_or(|reason| {
                    rule.reason
                        .as_ref()
                        .is_some_and(|known| same(known, reason))
                })
        }),
        Expectation::Show { lens, arg } => answer.shows.iter().any(|show| {
            let shown = show
                .arg
                .as_ref()
                .map(|(keyword, arg)| format!("{keyword} {arg}"));
            same(&show.lens, lens)
                && match (arg, shown) {
                    (None, None) => true,
                    (Some(arg), Some(shown)) => same(arg, &shown),
                    _ => false,
                }
        }),
        Expectation::Story { name, steps } => answer.stories.iter().any(|story| {
            same(&story.name, name)
                && story.steps.len() == steps.len()
                && story.steps.iter().zip(steps).all(|(known, step)| {
                    let link = &answer.links[known.link];
                    is(answer, link.from, &step.from)
                        && is(answer, link.to, &step.to)
                        && step.label.as_ref().is_none_or(|label| {
                            known.label.as_ref().is_some_and(|known| same(known, label))
                        })
                })
        }),
    }
}

/// Each expectation that the file `answer` does not meet, as a line of
/// horsegirl, in the order of the checker.
#[must_use]
pub fn missing(expectations: &[Expectation], answer: &str) -> Vec<String> {
    let model = owned(answer);
    expectations
        .iter()
        .filter(|expectation| !meets(&model, expectation))
        .map(Expectation::describe)
        .collect()
}
