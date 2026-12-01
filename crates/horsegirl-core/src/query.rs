//! The questions an agent can ask a file without reading every line.
//!
//! A question is one of four forms, so its answer is exact and the same on
//! every run. A path follows links only: a `-x` rule is no link, so no path
//! takes it. A path holds no thing twice.

use crate::describe::written;
use crate::model::{Model, ThingId};

/// The four forms, as the command line and its mistakes list them.
pub const FORMS: &str = concat!(
    "  paths A to B   every path from A to B\n",
    "  reaches X      every path to X from a thing that no link reaches\n",
    "  from X         every path from X to a thing that links to nothing\n",
    "  owners of S    the owners of the things in story S, in step order",
);

/// The most paths an answer lists. A small file can hold a great many paths,
/// and an agent needs the first few, not all of them.
pub const LIMIT: usize = 100;

/// The most things a search visits, so a file of many loops answers at once.
const STEPS: usize = 100_000;

/// What a cut answer to `reaches` or `from` tells an agent to ask next.
const MORE: &str = "Ask `paths A to B` for fewer.";

/// A question, read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    /// `paths A to B`.
    Paths(String, String),
    /// `reaches X`.
    Reaches(String),
    /// `from X`.
    From(String),
    /// `owners of S`.
    Owners(String),
}

/// One word of a question, or one quoted text.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Word {
    Bare(String),
    Quoted(String),
}

/// Reads a question. A name is quoted as in a file: a quoted name is its
/// exact text, and a bare name has one space between its words. A name that
/// holds the word `to` needs quotes in `paths`.
///
/// # Errors
///
/// A text that is none of the four forms gives a message that lists them.
pub fn parse(question: &str) -> Result<Question, String> {
    let mistake = || {
        format!(
            "`{question}` is not a question. Ask one of these, with a name in double quotes when it holds `to` or a `\"`:\n{FORMS}"
        )
    };
    let words = words(question).ok_or_else(mistake)?;
    let parsed = match words.split_first() {
        Some((Word::Bare(form), rest)) if form == "paths" => {
            let to = rest
                .iter()
                .position(|word| *word == Word::Bare("to".to_owned()));
            to.and_then(|at| Some(Question::Paths(name(&rest[..at])?, name(&rest[at + 1..])?)))
        }
        Some((Word::Bare(form), rest)) if form == "reaches" => name(rest).map(Question::Reaches),
        Some((Word::Bare(form), rest)) if form == "from" => name(rest).map(Question::From),
        Some((Word::Bare(form), [Word::Bare(of), rest @ ..])) if form == "owners" && of == "of" => {
            name(rest).map(Question::Owners)
        }
        _ => None,
    };
    parsed.ok_or_else(mistake)
}

/// The words of a question, or `None` when a quote is not closed.
fn words(question: &str) -> Option<Vec<Word>> {
    let mut words = Vec::new();
    let mut rest = question.trim_start();
    while !rest.is_empty() {
        if let Some(inner) = rest.strip_prefix('"') {
            let end = inner.find('"')?;
            words.push(Word::Quoted(inner[..end].to_owned()));
            rest = &inner[end + 1..];
        } else {
            let end = rest.find(|c: char| c.is_whitespace() || c == '"');
            let end = end.unwrap_or(rest.len());
            words.push(Word::Bare(rest[..end].to_owned()));
            rest = &rest[end..];
        }
        rest = rest.trim_start();
    }
    Some(words)
}

/// The name that `words` spell: one quoted text, or bare words.
fn name(words: &[Word]) -> Option<String> {
    match words {
        [Word::Quoted(text)] => Some(text.clone()),
        [] => None,
        _ => {
            let bare: Option<Vec<&str>> = words
                .iter()
                .map(|word| match word {
                    Word::Bare(text) => Some(text.as_str()),
                    Word::Quoted(_) => None,
                })
                .collect();
            bare.map(|bare| bare.join(" "))
        }
    }
}

/// The answer to `question` about `model`, as lines of text with no newline
/// after the last. Each name is written as a file writes it.
///
/// # Errors
///
/// A name that is no thing, or no story, gives a message that names the
/// closest one.
pub fn answer(model: &Model, question: &Question) -> Result<String, String> {
    match question {
        Question::Paths(from, to) => {
            let (from, to) = (thing(model, from)?, thing(model, to)?);
            let (from_name, to_name) = (
                written(&model.things[from].name),
                written(&model.things[to].name),
            );
            let none = format!("No path leads from {from_name} to {to_name}.");
            let reach = reaching(model, to);
            // A path holds no thing twice, so no path leads from a thing to
            // itself.
            if from == to || !reach[from] {
                return Ok(none);
            }
            let found = walk(model, from, true, Some((to, &reach)));
            let more = format!("Ask from a thing nearer to {to_name} for fewer.");
            Ok(paths(model, &found, &none, &more))
        }
        Question::Reaches(name) => {
            let to = thing(model, name)?;
            let mut found = walk(model, to, false, None);
            for path in &mut found.paths {
                path.reverse();
            }
            let none = format!("No link reaches {}.", written(&model.things[to].name));
            Ok(paths(model, &found, &none, MORE))
        }
        Question::From(name) => {
            let from = thing(model, name)?;
            let found = walk(model, from, true, None);
            let none = format!("{} links to nothing.", written(&model.things[from].name));
            Ok(paths(model, &found, &none, MORE))
        }
        Question::Owners(name) => owners(model, name),
    }
}

/// The thing named `name`, or a message that names the closest thing.
fn thing(model: &Model, name: &str) -> Result<ThingId, String> {
    model.find(name).ok_or_else(|| {
        let names = model.things.iter().map(|thing| thing.name.as_str());
        unknown("thing", name, names)
    })
}

/// A message for a name that is not a known thing or story: the closest
/// known name, or the first few.
fn unknown<'a>(noun: &str, name: &str, known: impl Iterator<Item = &'a str>) -> String {
    let known: Vec<&str> = known.collect();
    let near = known
        .iter()
        .min_by_key(|known| crate::check::distance(name, known))
        .filter(|known| crate::check::distance(name, known) <= crate::check::NEAR);
    if let Some(near) = near {
        return format!(
            "No {noun} is named {}. Did you mean {}?",
            written(name),
            written(near)
        );
    }
    if known.is_empty() {
        return format!("No {noun} is named {}. The file has none.", written(name));
    }
    let listed = crate::check::LISTED;
    let first: Vec<String> = known
        .iter()
        .take(listed)
        .map(|name| written(name))
        .collect();
    let more = if known.len() > listed { ", ..." } else { "" };
    format!(
        "No {noun} is named {}. The file has: {}{more}.",
        written(name),
        first.join(", ")
    )
}

/// The paths a walk found.
struct Found {
    paths: Vec<Vec<ThingId>>,
    /// The walk stopped before it saw every path.
    cut: bool,
}

/// For each thing, whether a run of links leads from it to `target`. The
/// target leads to itself.
fn reaching(model: &Model, target: ThingId) -> Vec<bool> {
    let mut reach = vec![false; model.things.len()];
    reach[target] = true;
    let mut todo = vec![target];
    while let Some(here) = todo.pop() {
        for link in model.links.iter().filter(|link| link.to == here) {
            if !reach[link.from] {
                reach[link.from] = true;
                todo.push(link.from);
            }
        }
    }
    reach
}

/// Every path from `start` with no thing on it twice, along links when
/// `forward` and against them when not. With a `target`, a path ends there
/// and steps only onto the things that `reach` marks, because a path through
/// any other thing never ends at the target. Without a target, a path ends
/// where no link leads on to a thing that is not on it yet. Links are taken
/// in the order the file states them.
fn walk(model: &Model, start: ThingId, forward: bool, target: Option<(ThingId, &[bool])>) -> Found {
    let reach = target.map(|(_, reach)| reach);
    let target = target.map(|(target, _)| target);
    let next = |id: ThingId| {
        model.links.iter().filter_map(move |link| {
            let (here, there) = if forward {
                (link.from, link.to)
            } else {
                (link.to, link.from)
            };
            (here == id).then_some(there)
        })
    };
    let mut found = Found {
        paths: Vec::new(),
        cut: false,
    };
    let mut path = vec![start];
    // A frame for each thing on the path: the links from it still to try,
    // and whether the path went on from it.
    let mut stack = vec![(next(start), false)];
    let mut steps = 0;
    while let Some((links, went_on)) = stack.last_mut() {
        let here = path[path.len() - 1];
        let at_target = here != start && target == Some(here);
        let step = if at_target {
            None
        } else {
            links.find(|&there| !path.contains(&there) && reach.is_none_or(|reach| reach[there]))
        };
        if let Some(there) = step {
            *went_on = true;
            steps += 1;
            if steps > STEPS {
                found.cut = true;
                break;
            }
            path.push(there);
            stack.push((next(there), false));
            continue;
        }
        let ends = here != start && (at_target || (target.is_none() && !*went_on));
        if ends {
            if found.paths.len() == LIMIT {
                found.cut = true;
                break;
            }
            found.paths.push(path.clone());
        }
        stack.pop();
        path.pop();
    }
    found
}

/// The paths as lines, one for each path, or `none` when there are none.
/// A cut answer ends with `more`, which says what to ask next.
fn paths(model: &Model, found: &Found, none: &str, more: &str) -> String {
    if found.paths.is_empty() && !found.cut {
        return none.to_owned();
    }
    let mut lines: Vec<String> = found
        .paths
        .iter()
        .map(|path| {
            let names: Vec<String> = path
                .iter()
                .map(|&id| written(&model.things[id].name))
                .collect();
            names.join(" -> ")
        })
        .collect();
    if found.cut {
        let count = found.paths.len();
        let noun = if count == 1 { "path" } else { "paths" };
        lines.push(format!(
            "The answer stops here, after {count} {noun}. {more}"
        ));
    }
    lines.join("\n")
}

/// Each owner of a thing in story `name`, in the order its first thing
/// appears in the steps, with the things it owns there.
fn owners(model: &Model, name: &str) -> Result<String, String> {
    let Some(story) = model.stories.iter().find(|story| story.name == name) else {
        let names = model.stories.iter().map(|story| story.name.as_str());
        return Err(unknown("story", name, names));
    };
    let mut things: Vec<ThingId> = Vec::new();
    for step in &story.steps {
        let link = &model.links[step.link];
        for id in [link.from, link.to] {
            if !things.contains(&id) {
                things.push(id);
            }
        }
    }
    // An owner and its things, in order. `None` holds the things with no owner.
    let mut groups: Vec<(Option<&str>, Vec<ThingId>)> = Vec::new();
    for &id in &things {
        let owner = model.things[id].facts.iter().find(|f| f.key == "owner");
        let owner = owner.map(|fact| fact.value.as_str());
        match groups.iter_mut().find(|(known, _)| *known == owner) {
            Some((_, ids)) => ids.push(id),
            None => groups.push((owner, vec![id])),
        }
    }
    let line = |(owner, ids): &(Option<&str>, Vec<ThingId>)| {
        let names: Vec<String> = ids
            .iter()
            .map(|&id| written(&model.things[id].name))
            .collect();
        let owner = owner.map_or_else(|| "No owner".to_owned(), written);
        format!("{owner}: {}", names.join(", "))
    };
    // The things with no owner come last, so the owners keep step order.
    let owned = groups.iter().filter(|(owner, _)| owner.is_some());
    let unowned = groups.iter().filter(|(owner, _)| owner.is_none());
    let lines: Vec<String> = owned.chain(unowned).map(line).collect();
    if lines.is_empty() {
        return Ok(format!("The story {} has no steps.", written(name)));
    }
    Ok(lines.join("\n"))
}
