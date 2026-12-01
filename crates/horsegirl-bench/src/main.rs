use std::path::{Path, PathBuf};
use std::process::ExitCode;

use horsegirl_bench::{
    Command, Model, Recorded, Recording, Seed, Task, gate, load_seeds, load_tasks, prompt,
    read_back, report, run,
};

const USAGE: &str = "\
horsegirl-bench: can a model write horsegirl from the language card?

Usage:
  horsegirl-bench prompt [--tasks DIR] ID
      Print what a model reads for task ID: the card, the instruction and
      the description of the system.
  horsegirl-bench score [--tasks DIR] [--name NAME] REPLIES
      Score the replies recorded in REPLIES, one file <id>.txt for each
      task, <id>-seeded.txt and <id>-control.txt for each seed, and print
      the report. Needs no network.
  horsegirl-bench run [--tasks DIR] [--name NAME] --command CMD REPLIES
      Run CMD through `sh -c` once for each task and twice for each seed,
      with the prompt on standard input and HORSEGIRL_TASK set to the id of
      the reply. Record the scored part of each reply in REPLIES as <id>.txt,
      then print the report. The report never holds CMD, so keep the command
      in a variable outside the repository: --command \"$HORSEGIRL_BENCH_M1\".
  horsegirl-bench gate [--tasks DIR] [--runs RUNS] [--tolerance N]
                       [--base BASE] [--changed LIST] [FILE]
      Score the replies of each run in RUNS, and hold each of the four
      scores to the last score on record in FILE for the run. With N of 0,
      a score must equal it. With N above 0, the runs are live, and a score
      must be at least the last score less N tasks. Each directory in RUNS
      must have a row. With BASE, the same file at the base of the change,
      FILE must only gain lines at its end, and a new row that is lower than
      the last row of its run must name a decision item that is done and is
      one of the backlog item files in LIST, one path on each line: the
      items that the change adds or changes. Print the
      threshold, the last three scores on record and the score now. FILE is
      bench/gate.tsv, RUNS is bench/runs, and N is 0 when they are not
      given. With no LIST, the change changes no item.

DIR is bench/tasks when it is not given, and holds the tasks and the seeds.
NAME is the name of the report, and the last part of REPLIES when it is not
given. Exit codes: 0 when the report is printed and the gate passes, 1 when
a file or the model fails or a score falls below its threshold, 2 for a
mistake in the command line.";

/// What the command line asks for.
enum Action {
    Prompt {
        id: String,
    },
    Score {
        replies: PathBuf,
    },
    Run {
        command: String,
        replies: PathBuf,
    },
    Gate {
        file: PathBuf,
        runs: PathBuf,
        tolerance: usize,
        base: Option<PathBuf>,
        changed: Option<PathBuf>,
    },
}

/// The command line, read.
struct Args {
    action: Action,
    tasks: PathBuf,
    name: Option<String>,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "--help" | "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let args = match read(&args) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("horsegirl-bench: {message}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let loaded = load_tasks(&args.tasks).and_then(|tasks| Ok((tasks, load_seeds(&args.tasks)?)));
    let (tasks, seeds) = match loaded {
        Ok(loaded) => loaded,
        Err(error) => {
            eprintln!(
                "horsegirl-bench: cannot read the tasks in {}: {error}",
                args.tasks.display()
            );
            return ExitCode::FAILURE;
        }
    };
    match args.action {
        Action::Prompt { id } => print_prompt(&tasks, &id),
        Action::Score { replies } => {
            // A mistyped path would otherwise score as a run with no replies.
            if !replies.is_dir() {
                eprintln!(
                    "horsegirl-bench: {} is not a directory. Give the directory that holds the replies, one <id>.txt for each task.",
                    replies.display()
                );
                return ExitCode::FAILURE;
            }
            let name = args.name.unwrap_or_else(|| name_of(&replies));
            print_report(&name, &tasks, &seeds, &mut Recorded { dir: replies })
        }
        Action::Run { command, replies } => {
            let name = args.name.unwrap_or_else(|| name_of(&replies));
            let mut model = Command { command };
            let mut recording = Recording {
                model: &mut model,
                dir: replies,
            };
            print_report(&name, &tasks, &seeds, &mut recording)
        }
        Action::Gate {
            file,
            runs,
            tolerance,
            base,
            changed,
        } => match hold(
            &tasks,
            &file,
            &runs,
            tolerance,
            base.as_deref(),
            changed.as_deref(),
        ) {
            Ok(verdict) => {
                print!("{}", verdict.report);
                if verdict.passed {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(message) => {
                eprintln!("horsegirl-bench: {message}");
                ExitCode::FAILURE
            }
        },
    }
}

fn read(args: &[String]) -> Result<Args, String> {
    let mut args = args.iter();
    let command = args.next().map_or("", String::as_str);
    if !matches!(command, "prompt" | "score" | "run" | "gate") {
        return Err(format!("unknown command `{command}`"));
    }
    let mut tasks = PathBuf::from("bench/tasks");
    let mut name = None;
    let mut model = None;
    let mut runs = PathBuf::from("bench/runs");
    let mut tolerance = 0;
    let mut base = None;
    let mut changed = None;
    let mut operand: Option<String> = None;
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .cloned()
                .ok_or_else(|| format!("`{arg}` needs a value"))
        };
        match arg.as_str() {
            "--tasks" => tasks = PathBuf::from(value()?),
            "--name" if matches!(command, "score" | "run") => name = Some(value()?),
            "--command" if command == "run" => model = Some(value()?),
            "--runs" if command == "gate" => runs = PathBuf::from(value()?),
            "--base" if command == "gate" => base = Some(PathBuf::from(value()?)),
            "--changed" if command == "gate" => changed = Some(PathBuf::from(value()?)),
            "--tolerance" if command == "gate" => {
                let text = value()?;
                tolerance = text.parse().map_err(|_| {
                    format!("`--tolerance` needs a whole number of tasks, not `{text}`")
                })?;
            }
            option if option.starts_with('-') => {
                return Err(format!("unknown option `{option}`"));
            }
            _ if operand.is_some() => return Err(format!("unexpected `{arg}`")),
            _ => operand = Some(arg.clone()),
        }
    }
    let action = match (command, operand, model) {
        ("prompt", Some(id), _) => Action::Prompt { id },
        ("prompt", None, _) => return Err("`prompt` needs a task id".to_owned()),
        ("score", Some(replies), _) => Action::Score {
            replies: PathBuf::from(replies),
        },
        ("run", Some(replies), Some(command)) => Action::Run {
            command,
            replies: PathBuf::from(replies),
        },
        ("run", _, None) => return Err("`run` needs --command".to_owned()),
        ("gate", file, _) => Action::Gate {
            file: file.map_or_else(|| PathBuf::from("bench/gate.tsv"), PathBuf::from),
            runs,
            tolerance,
            base,
            changed,
        },
        _ => return Err(format!("`{command}` needs the directory of the replies")),
    };
    Ok(Args {
        action,
        tasks,
        name,
    })
}

fn print_prompt(tasks: &[Task], id: &str) -> ExitCode {
    let Some(task) = tasks.iter().find(|task| task.id == id) else {
        eprintln!(
            "horsegirl-bench: no task has the id `{id}`. An id is the three digits at the start of a task file name."
        );
        return ExitCode::FAILURE;
    };
    print!("{}", prompt(task));
    ExitCode::SUCCESS
}

fn print_report(name: &str, tasks: &[Task], seeds: &[Seed], model: &mut dyn Model) -> ExitCode {
    let outcome =
        run(tasks, model).and_then(|scores| Ok((scores, read_back(tasks, seeds, model)?)));
    match outcome {
        Ok((scores, cases)) => {
            print!("{}", report::render(name, &scores, &cases));
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("horsegirl-bench: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The text of each file that `list` names, one path on each line.
fn texts(list: &Path) -> Result<Vec<String>, String> {
    let paths = std::fs::read_to_string(list)
        .map_err(|error| format!("cannot read {}: {error}", list.display()))?;
    paths
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|path| {
            std::fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))
        })
        .collect()
}

/// Scores the replies of each run in `runs`, judges them against the rows
/// of `file`, and, with `base`, holds `file` to its history.
fn hold(
    tasks: &[Task],
    file: &Path,
    runs: &Path,
    tolerance: usize,
    base: Option<&Path>,
    changed: Option<&Path>,
) -> Result<gate::Verdict, String> {
    let shown = file.display().to_string();
    let text =
        std::fs::read_to_string(file).map_err(|error| format!("cannot read {shown}: {error}"))?;
    let rows = gate::parse(&text).map_err(|message| format!("{shown}: {message}"))?;
    let on_record = gate::runs(&rows);
    // A run with no row would go ungated, so it is an error.
    let mut dirs = Vec::new();
    for entry in std::fs::read_dir(runs)
        .map_err(|error| format!("cannot read {}: {error}", runs.display()))?
    {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path.is_dir() {
            dirs.push(name_of(&path));
        }
    }
    dirs.sort();
    if let Some(dir) = dirs.iter().find(|dir| !on_record.contains(&dir.as_str())) {
        return Err(format!(
            "{} holds the run `{dir}`, and {shown} has no row for it, so the gate would not hold it. Score it with `horsegirl-bench score` and add its row.",
            runs.display()
        ));
    }
    let mut now = Vec::new();
    for name in on_record {
        let dir = runs.join(name);
        // A missing run would otherwise score as a run with no replies.
        if !dir.is_dir() {
            return Err(format!(
                "{shown} names the run `{name}`, and {} is not a directory. Give the directory of the runs with --runs.",
                dir.display()
            ));
        }
        let scores = run(tasks, &mut Recorded { dir }).map_err(|error| error.to_string())?;
        now.push((name, gate::totals(&scores)));
    }
    let mut verdict = gate::judge(&rows, &now, tolerance, &shown);
    let problems = match base {
        None => None,
        Some(base) => {
            let old = std::fs::read_to_string(base)
                .map_err(|error| format!("cannot read {}: {error}", base.display()))?;
            let items = match changed {
                None => Vec::new(),
                Some(list) => texts(list)?,
            };
            let decisions = gate::decisions(items.iter().map(String::as_str));
            Some(gate::history(&old, &text, &decisions))
        }
    };
    verdict.add_history(problems.as_deref(), &shown);
    Ok(verdict)
}

fn name_of(dir: &Path) -> String {
    dir.file_name().map_or_else(
        || dir.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}
