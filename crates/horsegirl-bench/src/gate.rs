//! The gate: each recorded run, scored by this checkout, held to the scores
//! on record.
//!
//! A recorded reply does not change, and the scorer is deterministic, so a
//! score of a recorded run changes only when the language, `check`, `fix` or
//! a task changes. A score below the last score on record means that a model
//! that writes these replies now gets a worse result, and the gate fails.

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
}

/// Reads the scores on record: one row on each line, six fields separated by
/// tabs, `run`, `at` and the four totals. A blank line and a line that starts
/// with `#` are skipped. The rows of a run are in order, the oldest first.
///
/// # Errors
///
/// A line does not have six fields, a total is not a whole number, or no line
/// is a row.
pub fn parse(text: &str) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').map(str::trim).collect();
        let row = match fields.as_slice() {
            [run, at, totals @ ..] if totals.len() == SCORES.len() => Some((run, at, totals)),
            _ => None,
        };
        let Some((run, at, totals)) = row.filter(|(run, at, _)| !run.is_empty() && !at.is_empty())
        else {
            return Err(format!(
                "line {number} is not a row: it has {} fields, or the run or the place is empty. A row is six fields separated by tabs: the run, where the scores were taken, and the four totals.",
                fields.len()
            ));
        };
        let mut scores = [0; 4];
        for (slot, total) in scores.iter_mut().zip(totals) {
            *slot = total.parse().map_err(|_| {
                format!("line {number}: `{total}` is not a whole number. A total counts tasks.")
            })?;
        }
        rows.push(Row {
            run: (*run).to_owned(),
            at: (*at).to_owned(),
            scores,
        });
    }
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

/// The verdict of the gate and its report in Markdown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub passed: bool,
    pub report: String,
}

/// Holds each run of `now`, its name and its totals, to its last row in
/// `rows`, less `tolerance` tasks. `file` names the scores on record in the
/// report.
///
/// # Panics
///
/// A run of `now` has no row in `rows`.
#[must_use]
pub fn judge(rows: &[Row], now: &[(&str, [usize; 4])], tolerance: usize, file: &str) -> Verdict {
    let mut report = format!(
        "# Benchmark gate\n\n\
The gate scores the recorded replies of each run with this checkout. A score passes when it is at least its threshold: the last score on record in `{file}`, less a tolerance of {tolerance} tasks. The columns before the threshold are the last {HISTORY} scores on record, the oldest first.\n"
    );
    let mut fell = Vec::new();
    let mut rose = false;
    for (run, totals) in now {
        let history: Vec<&Row> = rows.iter().filter(|row| row.run == *run).collect();
        let last = history.last().expect("each run has a row");
        let shown = &history[history.len().saturating_sub(HISTORY)..];
        let mut header = "| Score |".to_owned();
        let mut rule = "| --- |".to_owned();
        for row in shown {
            let _ = write!(header, " {} |", row.at.replace('|', "\\|"));
            rule.push_str(" ---: |");
        }
        header.push_str(" Threshold | Now | Gate |");
        rule.push_str(" ---: | ---: | --- |");
        let _ = write!(report, "\n## {run}\n\n{header}\n{rule}\n");
        for (index, name) in SCORES.iter().enumerate() {
            let threshold = last.scores[index].saturating_sub(tolerance);
            let score = totals[index];
            let gate = if score < threshold {
                fell.push(format!(
                    "{run}: {name} is {score}, below the threshold of {threshold}"
                ));
                format!("fail, {} below", threshold - score)
            } else if score > last.scores[index] {
                rose = true;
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
    if fell.is_empty() {
        report.push_str("The gate passes.\n");
        if rose {
            let _ = writeln!(
                report,
                "\nA score rose. Add a row with the scores of \"Now\" to `{file}`, so that the gain is kept."
            );
        }
    } else {
        report.push_str("The gate fails:\n\n");
        for line in &fell {
            let _ = writeln!(report, "- {line}");
        }
        let _ = writeln!(
            report,
            "\nWhen a recorded run falls, a change to the language, `check`, `fix` or a task made its replies score worse. Run `horsegirl-bench score bench/runs/<run>` to find the replies that lost the score, and restore the rule that read them. When the drop is intended, record the decision in a backlog item, and add a row with the scores of \"Now\" to `{file}`. When a live run falls, compare its replies with the recorded replies of the run."
        );
    }
    Verdict {
        passed: fell.is_empty(),
        report,
    }
}
