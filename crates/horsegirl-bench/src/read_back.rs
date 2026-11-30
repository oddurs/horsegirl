//! The read-back cases: can a model find a wrong diagram from its read-back
//! alone?
//!
//! A seed is a wrong diagram for one task. It checks with no error, and its
//! first picture breaks at least one line of the intent of the task. The
//! model reads the intent and the read-back of the seed, and must answer
//! `no` and copy a broken line. The checker of the same task is the control,
//! and the model must answer `yes`. The model never reads the card or the
//! source, and no model judges a reply: the bench compares the lines.

use std::fs;
use std::io;
use std::path::Path;

use crate::intent::{self, Line};
use crate::{Model, Task};

/// The extension of a seed file.
pub const SEED_EXTENSION: &str = "seed";

/// The end of the id of a seeded case, after the task id.
const SEEDED: &str = "-seeded";

/// The end of the id of a control case, after the task id.
const CONTROL: &str = "-control";

/// A wrong diagram for the task with the id `id`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seed {
    /// The three digits at the start of the file name: the id of the task.
    pub id: String,
    /// The file name, as `010-ci.seed`.
    pub file: String,
    /// A horsegirl file.
    pub source: String,
}

/// Every seed in `dir`, in the order of the file names.
///
/// # Errors
///
/// The directory cannot be read, a seed file cannot be read, a file name does
/// not start with three digits and a `-`, or two seeds have one task id.
pub fn load_seeds(dir: &Path) -> io::Result<Vec<Seed>> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == SEED_EXTENSION) {
            paths.push(path);
        }
    }
    // read_dir has no order, and the report must be the same on every machine.
    paths.sort();
    let invalid = |message: String| io::Error::new(io::ErrorKind::InvalidData, message);
    let mut seeds: Vec<Seed> = Vec::with_capacity(paths.len());
    for path in paths {
        let file = path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let id = file.get(..3).filter(|id| {
            id.bytes().all(|b| b.is_ascii_digit()) && file.as_bytes().get(3) == Some(&b'-')
        });
        let Some(id) = id.map(str::to_owned) else {
            return Err(invalid(format!(
                "{file}: the name of a seed must start with the three digits of its task and a `-`, as in `010-ci.seed`"
            )));
        };
        // A reply is recorded as `<id>-seeded.txt`, so a task has one seed.
        if seeds.iter().any(|seed| seed.id == id) {
            return Err(invalid(format!(
                "{file}: another seed is for task {id}, and a task has one seed"
            )));
        }
        let source = fs::read_to_string(&path)?;
        seeds.push(Seed { id, file, source });
    }
    Ok(seeds)
}

/// Whether `id` is the id of a read-back case and not of a task.
#[must_use]
pub fn is_case(id: &str) -> bool {
    id.ends_with(SEEDED) || id.ends_with(CONTROL)
}

/// What a model reads for one case: the instruction, the intent and the
/// read-back of one picture.
#[must_use]
pub fn prompt(intent: &[Line], read_back: &str) -> String {
    let lines: Vec<&str> = intent.iter().map(|line| line.text.as_str()).collect();
    format!(
        "A diagram was meant to show each fact under Intent. Read-back is what the
drawn picture shows. Does the picture show every fact of the intent?
Reply `yes` or `no` on the first line. After `no`, copy the one fact of the
intent that the picture breaks onto the second line, exactly as it is written.

Intent:
{}

Read-back:
{}
",
        lines.join("\n"),
        read_back.trim_end()
    )
}

/// The non-blank lines of `reply`, each trimmed, without one pair of
/// surrounding backticks, a leading `- ` and a final `.`, in lower case and
/// with each run of spaces as one space.
#[must_use]
pub fn answer(reply: &str) -> Vec<String> {
    reply
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| plain(&clean(line)))
        .collect()
}

/// `line` without one pair of surrounding backticks, one leading `- ` and
/// one final `.`, in whichever order they wrap it.
fn clean(line: &str) -> String {
    let mut line = line.trim();
    let (mut ticks, mut dash, mut dot) = (false, false, false);
    loop {
        if let Some(inner) = (!ticks)
            .then(|| line.strip_prefix('`').and_then(|l| l.strip_suffix('`')))
            .flatten()
            .filter(|inner| !inner.is_empty())
        {
            line = inner.trim();
            ticks = true;
        } else if let Some(rest) = (!dash).then(|| line.strip_prefix("- ")).flatten() {
            line = rest.trim();
            dash = true;
        } else if let Some(rest) = (!dot).then(|| line.strip_suffix('.')).flatten() {
            line = rest.trim();
            dot = true;
        } else {
            return line.to_owned();
        }
    }
}

/// `text` in lower case, with each run of spaces as one space.
fn plain(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Whether `reply` catches a seed whose picture breaks `broken`: its first
/// line is `no` and its second is one of the broken lines.
#[must_use]
pub fn caught(reply: &str, broken: &[&Line]) -> bool {
    match answer(reply).as_slice() {
        [first, second, ..] if first == "no" => {
            broken.iter().any(|line| plain(&line.text) == *second)
        }
        _ => false,
    }
}

/// Whether `reply` passes a control: its first line is `yes`.
#[must_use]
pub fn passed(reply: &str) -> bool {
    answer(reply).first().is_some_and(|first| first == "yes")
}

/// One seed and its control, scored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    /// The id of the task.
    pub id: String,
    pub title: String,
    /// The intent lines that the seed breaks.
    pub broken: Vec<String>,
    /// Whether the reply to the seed caught it. `None` for no reply.
    pub caught: Option<bool>,
    /// Whether the reply to the control passed it. `None` for no reply.
    pub passed: Option<bool>,
}

/// Asks `model` about each seed and its control, and scores each reply. The
/// id of a reply is `<task>-seeded` or `<task>-control`.
///
/// # Errors
///
/// The model fails, or a seed cannot be scored: its task does not exist or
/// has no intent, the seed or the checker draws no picture, or the seed
/// breaks no intent line.
pub fn read_back(tasks: &[Task], seeds: &[Seed], model: &mut dyn Model) -> io::Result<Vec<Case>> {
    let invalid = |seed: &Seed, message: &str| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{}: {message}", seed.file),
        )
    };
    let mut cases = Vec::with_capacity(seeds.len());
    for seed in seeds {
        let task = tasks
            .iter()
            .find(|task| task.id == seed.id && !task.intent.is_empty())
            .ok_or_else(|| invalid(seed, "no task with this id states an intent"))?;
        let wrong = intent::first_picture(&seed.source)
            .ok_or_else(|| invalid(seed, "the seed has an error, so it draws no picture"))?;
        let right = intent::first_picture(&task.checker)
            .ok_or_else(|| invalid(seed, "the checker of its task draws no picture"))?;
        let broken = intent::broken(&task.intent, &wrong);
        if broken.is_empty() {
            return Err(invalid(seed, "the seed breaks no intent line of its task"));
        }
        let asked = model.reply(
            &format!("{}{SEEDED}", seed.id),
            &prompt(&task.intent, &wrong.text()),
        )?;
        let control = model.reply(
            &format!("{}{CONTROL}", seed.id),
            &prompt(&task.intent, &right.text()),
        )?;
        cases.push(Case {
            id: seed.id.clone(),
            title: task.title.clone(),
            broken: broken.iter().map(|line| line.text.clone()).collect(),
            caught: asked.map(|reply| caught(&reply, &broken)),
            passed: control.map(|reply| passed(&reply)),
        });
    }
    Ok(cases)
}
