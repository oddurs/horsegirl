//! The gate: each recorded run, scored by this checkout, held to the scores
//! on record.
//!
//! A recorded reply does not change, and the scorer is deterministic, so a
//! score of a recorded run changes only when the language, `check`, `fix` or
//! a task changes. A score below the last score on record means that a model
//! that writes these replies now gets a worse result, and the gate fails. A
//! score above it fails too, until a new row keeps the gain. The file of the
//! scores on record only gains rows, and a lower row names a decision.

use std::fmt::Write as _;

use crate::{Answer, Score};

/// The four scores of a run, in the order of the report.
pub const SCORES: [&str; 4] = [
    "Valid on the first try",
    "Valid after one `fix`",
    "Valid after one `fix`, with every expected fact",
    "Read-back matches the intent",
];

/// How many of the last scores on record the report shows for each run.
pub const HISTORY: usize = 3;

/// The four totals of a run, in the order of [`SCORES`].
#[must_use]
pub fn totals(scores: &[Score]) -> [usize; 4] {
    let answers: Vec<&Answer> = scores.iter().filter_map(|s| s.answer.as_ref()).collect();
    let count = |test: fn(&Answer) -> bool| answers.iter().filter(|a| test(a)).count();
    [
        count(|a| a.valid_first),
        count(|a| a.valid_fixed),
        count(Answer::correct),
        count(Answer::matches),
    ]
}

/// One score on record: the four totals of a run at one point in history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The directory of the run in `bench/runs`.
    pub run: String,
    /// Where the scores were taken: a release, a commit or a backlog item.
    pub at: String,
    pub scores: [usize; 4],
    /// The id of the `decision` item that accepts a drop, on a row that is
    /// lower than the row before it.
    pub decision: Option<String>,
}

/// The rows of `text`, each with its line number. See [`parse`].
fn rows(text: &str) -> Result<Vec<(usize, Row)>, String> {
    let mut rows = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').map(str::trim).collect();
        let row = match fields.as_slice() {
            [run, at, rest @ ..] if matches!(rest.len(), 4 | 5) => Some((run, at, rest)),
            _ => None,
        };
        let Some((run, at, rest)) = row.filter(|(run, at, rest)| {
            !run.is_empty() && !at.is_empty() && rest.get(4).is_none_or(|d| !d.is_empty())
        }) else {
            return Err(format!(
                "line {number} is not a row: it has {} fields, or a field is empty. A row is six fields separated by tabs: the run, where the scores were taken, and the four totals. A seventh field names a decision.",
                fields.len()
            ));
        };
        let mut scores = [0; 4];
        for (slot, total) in scores.iter_mut().zip(rest) {
            *slot = total.parse().map_err(|_| {
                format!("line {number}: `{total}` is not a whole number. A total counts tasks.")
            })?;
        }
        rows.push((
            number,
            Row {
                run: (*run).to_owned(),
                at: (*at).to_owned(),
                scores,
                decision: rest.get(4).map(|d| (*d).to_owned()),
            },
        ));
    }
    Ok(rows)
}

/// Reads the scores on record: one row on each line, six fields separated by
/// tabs, `run`, `at` and the four totals, and an optional seventh, the id of
/// a `decision` item. A blank line and a line that starts with `#` are
/// skipped. The rows of a run are in order, the oldest first.
///
/// # Errors
///
/// A line does not have six or seven fields, a total is not a whole number,
/// or no line is a row.
pub fn parse(text: &str) -> Result<Vec<Row>, String> {
    let rows: Vec<Row> = rows(text)?.into_iter().map(|(_, row)| row).collect();
    if rows.is_empty() {
        return Err(
            "no line is a row, so the gate holds nothing. Add a row for each run.".to_owned(),
        );
    }
    Ok(rows)
}

/// Each run that has a row, in the order of its first row.
#[must_use]
pub fn runs(rows: &[Row]) -> Vec<&str> {
    let mut runs: Vec<&str> = Vec::new();
    for row in rows {
        if !runs.contains(&row.run.as_str()) {
            runs.push(&row.run);
        }
    }
    runs
}

/// The ids of the `decision` items that are done, among the backlog item
/// files `items`: the text of each file.
#[must_use]
pub fn decisions<'t>(items: impl IntoIterator<Item = &'t str>) -> Vec<u32> {
    let mut ids = Vec::new();
    for text in items {
        // The front matter is the block between the first two `---` lines.
        let front = text.split("\n---").next().unwrap_or("");
        let field = |key: &str| {
            front
                .lines()
                .find_map(|line| line.strip_prefix(key).map(str::trim))
        };
        if field("type:") == Some("decision")
            && field("status:") == Some("done")
            && let Some(id) = field("id:").and_then(|id| id.parse().ok())
        {
            ids.push(id);
        }
    }
    ids.sort_unstable();
    ids
}

/// Holds the scores on record `new` to the same file at the base of the
/// change, `base`. The file only gains lines at its end, so no row of the
/// history is changed, moved or removed. A new row that is lower than the
/// last row of its run, in any score, names a decision: its seventh field is
/// one of `decisions`, the ids of the `decision` items that are done and that
/// the change adds or changes. A drop is accepted by a decision made in the
/// same change, not by an old or an open one. When `base` holds no row, the
/// change adds the file, and its rows are the history as they stand. Gives
/// each problem, and none when the change is sound.
#[must_use]
pub fn history(base: &str, new: &str, decisions: &[u32]) -> Vec<String> {
    let old: Vec<&str> = base.lines().collect();
    let lines: Vec<&str> = new.lines().collect();
    if let Some(index) = (0..old.len()).find(|&i| lines.get(i) != Some(&old[i])) {
        return vec![format!(
            "line {} of the file at the base is changed, moved or removed. The rows are the history: restore the line, and only add lines at the end.",
            index + 1
        )];
    }
    let (old_rows, new_rows) = match (rows(base), rows(new)) {
        (Ok(old_rows), Ok(new_rows)) => (old_rows, new_rows),
        (Err(error), _) => return vec![format!("the file at the base: {error}")],
        (_, Err(error)) => return vec![error],
    };
    // The change that first adds the file brings its history with it, and an
    // old drop has no decision to name. The scores of the checkout are still
    // held to the last rows.
    if old_rows.is_empty() {
        return Vec::new();
    }
    let mut last: Vec<(String, [usize; 4])> = Vec::new();
    let mut problems = Vec::new();
    for (number, row) in old_rows.into_iter().chain(
        new_rows
            .into_iter()
            .filter(|(number, _)| *number > old.len()),
    ) {
        let before = last.iter_mut().find(|(run, _)| *run == row.run);
        let lower = before
            .as_ref()
            .is_some_and(|(_, scores)| row.scores.iter().zip(scores).any(|(new, old)| new < old));
        let new_line = number > old.len();
        if new_line && lower {
            let decided = row
                .decision
                .as_deref()
                .and_then(|id| id.parse::<u32>().ok())
                .is_some_and(|id| decisions.binary_search(&id).is_ok());
            match &row.decision {
                _ if decided => {}
                None => problems.push(format!(
                    "line {number} gives {} a score lower than its last row and names no decision. Add a seventh field: the id of the backlog item of type `decision` that accepts the drop, is done, and is added or changed in this change.",
                    row.run
                )),
                Some(id) => problems.push(format!(
                    "line {number} names the decision `{id}`, and no item that this change adds or changes is a `decision` with that id and the status `done`. Record the decision that accepts the drop in this change, close it, and give its number, as in `190`."
                )),
            }
        }
        match before {
            Some((_, scores)) => *scores = row.scores,
            None => last.push((row.run, row.scores)),
        }
    }
    problems
}

/// The verdict of the gate and its report in Markdown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub passed: bool,
    pub report: String,
}

impl Verdict {
    /// Adds the section on the history, `problems` from [`history`] or
    /// `None` when no base was compared, and the last line of the report.
    pub fn add_history(&mut self, problems: Option<&[String]>, file: &str) {
        self.report.push_str("\n## The history\n\n");
        match problems {
            None => {
                let _ = writeln!(
                    self.report,
                    "No base was given, so the history of `{file}` was not compared."
                );
            }
            Some([]) => {
                let _ = writeln!(
                    self.report,
                    "The history of `{file}` holds against the base: no line is changed, moved or removed, and each new lower row names a decision. A base with no row accepts the rows as they stand."
                );
            }
            Some(problems) => {
                self.passed = false;
                let _ = writeln!(self.report, "The history of `{file}` fails:\n");
                for problem in problems {
                    let _ = writeln!(self.report, "- {problem}");
                }
            }
        }
        self.report.push_str(if self.passed {
            "\nThe gate passes.\n"
        } else {
            "\nThe gate fails.\n"
        });
    }
}

/// Holds each run of `now`, its name and its totals, to its last row in
/// `rows`. With a `tolerance` of 0 the run is recorded, and each score must
/// equal its last score: a score that rises fails too, until a row keeps
/// it. With a tolerance the run is live, and a score passes when it is at
/// least its last score less `tolerance` tasks. `file` names the scores on
/// record in the report.
///
/// # Panics
///
/// A run of `now` has no row in `rows`.
#[must_use]
pub fn judge(rows: &[Row], now: &[(&str, [usize; 4])], tolerance: usize, file: &str) -> Verdict {
    let rule = if tolerance == 0 {
        format!(
            "A score passes when it equals its threshold: the last score on record in `{file}`."
        )
    } else {
        format!(
            "A score passes when it is at least its threshold: the last score on record in `{file}`, less a tolerance of {tolerance} tasks."
        )
    };
    let mut report = format!(
        "# Benchmark gate\n\n\
The gate scores the replies of each run with this checkout. {rule} The columns before the threshold are the last {HISTORY} scores on record, the oldest first.\n"
    );
    let mut fell = Vec::new();
    let mut rose = Vec::new();
    for (run, totals) in now {
        let history: Vec<&Row> = rows.iter().filter(|row| row.run == *run).collect();
        let last = history.last().expect("each run has a row");
        let shown = &history[history.len().saturating_sub(HISTORY)..];
        let mut header = "| Score |".to_owned();
        let mut columns = "| --- |".to_owned();
        for row in shown {
            let _ = write!(header, " {} |", row.at.replace('|', "\\|"));
            columns.push_str(" ---: |");
        }
        header.push_str(" Threshold | Now | Gate |");
        columns.push_str(" ---: | ---: | --- |");
        let _ = write!(report, "\n## {run}\n\n{header}\n{columns}\n");
        for (index, name) in SCORES.iter().enumerate() {
            let threshold = last.scores[index].saturating_sub(tolerance);
            let score = totals[index];
            let gate = if score < threshold {
                fell.push(format!(
                    "{run}: {name} is {score}, below the threshold of {threshold}"
                ));
                format!("fail, {} below", threshold - score)
            } else if score > last.scores[index] && tolerance == 0 {
                rose.push(format!(
                    "{run}: {name} is {score}, above the last score of {}",
                    last.scores[index]
                ));
                format!("fail, {} above", score - last.scores[index])
            } else if score > last.scores[index] {
                format!("pass, {} above the last score", score - last.scores[index])
            } else {
                "pass".to_owned()
            };
            let mut line = format!("| {name} |");
            for row in shown {
                let _ = write!(line, " {} |", row.scores[index]);
            }
            let _ = writeln!(line, " {threshold} | {score} | {gate} |");
            report.push_str(&line);
        }
    }
    report.push('\n');
    if fell.is_empty() && rose.is_empty() {
        report.push_str("The scores pass.\n");
    } else {
        report.push_str("The scores fail:\n\n");
        for line in fell.iter().chain(&rose) {
            let _ = writeln!(report, "- {line}");
        }
    }
    if !fell.is_empty() {
        let _ = writeln!(
            report,
            "\nWhen a recorded run falls, a change to the reader, `check`, `fix` or a task made its replies score worse. Run `horsegirl-bench score bench/runs/<run>` to find the replies that lost the score, and restore the rule that read them. When the drop is intended, record the decision in a backlog item of type `decision` in the same change and close it, and add a row with the scores of \"Now\" and the id of the decision to `{file}`. When a live run falls, compare its replies with the recorded replies of the run."
        );
    }
    if !rose.is_empty() {
        let _ = writeln!(
            report,
            "\nA recorded score rose. Add a row with the scores of \"Now\" to the end of `{file}`, so that a later change cannot lose the gain."
        );
    }
    Verdict {
        passed: fell.is_empty() && rose.is_empty(),
        report,
    }
}
