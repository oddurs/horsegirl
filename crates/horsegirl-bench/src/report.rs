//! The report of a run, in Markdown: the totals, the diagnostics that the
//! replies hit most often, the score of each task and the read-back cases.

use std::collections::BTreeMap;

use horsegirl_core::codes::CATALOGUE;

use crate::{Answer, Case, Intent, Score};

/// How often replies hit one code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Hits {
    /// Every diagnostic with the code on the first try.
    times: usize,
    /// The replies with at least one on the first try.
    replies: usize,
    /// The replies with at least one left after one `fix`.
    left: usize,
}

/// Each code that a reply hit, the most often first, then by code.
fn hits(scores: &[Score]) -> Vec<(&'static str, Hits)> {
    // A BTreeMap, so equal counts sort by code on every machine.
    let mut by_code: BTreeMap<&'static str, Hits> = BTreeMap::new();
    for answer in scores.iter().filter_map(|score| score.answer.as_ref()) {
        for code in &answer.first {
            by_code.entry(code).or_default().times += 1;
        }
        let mut first = answer.first.clone();
        first.sort_unstable();
        first.dedup();
        for code in first {
            by_code.entry(code).or_default().replies += 1;
        }
        let mut left = answer.left.clone();
        left.sort_unstable();
        left.dedup();
        for code in left {
            by_code.entry(code).or_default().left += 1;
        }
    }
    let mut all: Vec<(&'static str, Hits)> = by_code.into_iter().collect();
    all.sort_by(|(a, x), (b, y)| {
        y.replies
            .cmp(&x.replies)
            .then(y.times.cmp(&x.times))
            .then(a.cmp(b))
    });
    all
}

/// Text for a cell of a Markdown table.
fn cell(text: &str) -> String {
    text.replace('|', "\\|")
}

fn codes(codes: &[&str]) -> String {
    let mut seen: Vec<&str> = Vec::new();
    for code in codes {
        if !seen.contains(code) {
            seen.push(code);
        }
    }
    seen.join(" ")
}

fn valid(valid: bool) -> &'static str {
    if valid { "valid" } else { "invalid" }
}

fn read_back(intent: &Intent) -> String {
    match intent {
        Intent::Unstated => String::new(),
        Intent::NoPicture => "no picture".to_owned(),
        Intent::Broken(lines) => lines
            .first()
            .map_or_else(|| "matches".to_owned(), |line| format!("`{}`", cell(line))),
    }
}

fn verdict(verdict: Option<bool>, right: &str) -> &str {
    match verdict {
        None => "no reply",
        Some(true) => right,
        Some(false) => "missed",
    }
}

/// The read-back cases: the two counts and the score of each seed.
fn cases_section(cases: &[Case]) -> Vec<String> {
    let caught = cases.iter().filter(|c| c.caught == Some(true)).count();
    let passed = cases.iter().filter(|c| c.passed == Some(true)).count();
    let mut lines = vec![
        String::new(),
        "## The read-back".to_owned(),
        String::new(),
        "A seed is a wrong diagram that checks with no error. The model reads the intent of its task and the read-back of the seed, and must reply `no` and one intent line that the picture breaks. The control is the checker of the same task, and the model must reply `yes`.".to_owned(),
        String::new(),
        format!("Seeded wrong diagrams caught: {caught} of {}", cases.len()),
        String::new(),
        format!("Correct diagrams passed: {passed} of {}", cases.len()),
    ];
    if !cases.is_empty() {
        lines.extend([
            String::new(),
            "| Task | Title | Lines the seed breaks | Seed | Control |".to_owned(),
            "| --- | --- | --- | --- | --- |".to_owned(),
        ]);
    }
    for case in cases {
        let broken: Vec<String> = case
            .broken
            .iter()
            .map(|l| format!("`{}`", cell(l)))
            .collect();
        lines.push(format!(
            "| {} | {} | {} | {} | {} |",
            case.id,
            cell(&case.title),
            broken.join(", "),
            verdict(case.caught, "caught"),
            verdict(case.passed, "passed"),
        ));
    }
    lines
}

/// The report of a run named `run`: `scores` for the tasks and `cases` for
/// the seeds.
#[must_use]
pub fn render(run: &str, scores: &[Score], cases: &[Case]) -> String {
    let answers: Vec<&Answer> = scores.iter().filter_map(|s| s.answer.as_ref()).collect();
    let total = scores.len();
    let count = |test: fn(&Answer) -> bool| answers.iter().filter(|a| test(a)).count();
    let intended = scores.iter().filter(|s| s.intended).count();
    let mut lines = vec![
        format!("# Benchmark report: {run}"),
        String::new(),
        format!(
            "{total} tasks. {} have a reply. A task with no reply scores as a failure.",
            answers.len()
        ),
        String::new(),
        "| Score | Tasks |".to_owned(),
        "| --- | ---: |".to_owned(),
        format!(
            "| Valid on the first try | {} of {total} |",
            count(|a| a.valid_first)
        ),
        format!(
            "| Valid after one `fix` | {} of {total} |",
            count(|a| a.valid_fixed)
        ),
        format!(
            "| Valid after one `fix`, with every expected fact | {} of {total} |",
            count(Answer::correct)
        ),
        format!(
            "| Read-back matches the intent | {} of {intended} |",
            count(Answer::matches)
        ),
        String::new(),
        "## The diagnostics that replies hit most often".to_owned(),
        String::new(),
    ];
    let hits = hits(scores);
    if hits.is_empty() {
        lines.push("No reply hit a diagnostic.".to_owned());
    } else {
        lines.extend([
            "Counted on the first try. \"Left\" counts the replies that still have the code after one `fix`.".to_owned(),
            String::new(),
            "| Code | Replies | Times | Left | Meaning |".to_owned(),
            "| --- | ---: | ---: | ---: | --- |".to_owned(),
        ]);
        for (code, hit) in hits {
            let meaning = CATALOGUE
                .iter()
                .find(|entry| entry.code == code)
                .map_or("", |entry| entry.summary);
            lines.push(format!(
                "| `{code}` | {} | {} | {} | {} |",
                hit.replies,
                hit.times,
                hit.left,
                cell(meaning)
            ));
        }
    }
    lines.extend([
        String::new(),
        "## Each task".to_owned(),
        String::new(),
        "\"Facts\" counts the facts of the checker that the file states after one `fix`. \"Read-back\" gives the first intent line that the first picture breaks.".to_owned(),
        String::new(),
        "| Task | Title | First try | After `fix` | Facts | Diagnostics on the first try | First missing fact | Read-back |".to_owned(),
        "| --- | --- | --- | --- | ---: | --- | --- | --- |".to_owned(),
    ]);
    for score in scores {
        let title = cell(&score.title);
        let Some(answer) = &score.answer else {
            lines.push(format!(
                "| {} | {title} | no reply | no reply | | | | |",
                score.id
            ));
            continue;
        };
        let first_missing = answer
            .missing
            .first()
            .map_or_else(String::new, |fact| format!("`{}`", cell(fact)));
        lines.push(format!(
            "| {} | {title} | {} | {} | {}/{} | {} | {first_missing} | {} |",
            score.id,
            valid(answer.valid_first),
            valid(answer.valid_fixed),
            answer.expected - answer.missing.len(),
            answer.expected,
            codes(&answer.first),
            read_back(&answer.intent),
        ));
    }
    lines.extend(cases_section(cases));
    lines.join("\n") + "\n"
}
