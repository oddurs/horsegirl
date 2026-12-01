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
  horsegirl-bench gate [--tasks DIR] [--runs RUNS] [--tolerance N] [FILE]
      Score the recorded replies of each run that FILE names, in
      RUNS/<run>, and hold each of the four scores to the last score on
      record for the run, less N tasks. Print the threshold, the last three
      scores on record and the score now. FILE is bench/gate.tsv, RUNS is
      bench/runs and N is 0 when they are not given.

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
        } => match hold(&tasks, &file, &runs, tolerance) {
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

/// Scores the recorded replies of each run that `file` names, in `runs`, and
/// judges them against the rows of `file`.
fn hold(
    tasks: &[Task],
    file: &Path,
    runs: &Path,
    tolerance: usize,
) -> Result<gate::Verdict, String> {
    let text = std::fs::read_to_string(file)
        .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
    let rows = gate::parse(&text).map_err(|message| format!("{}: {message}", file.display()))?;
    let mut now = Vec::new();
    for name in gate::runs(&rows) {
        let dir = runs.join(name);
        // A missing run would otherwise score as a run with no replies.
        if !dir.is_dir() {
            return Err(format!(
                "{} names the run `{name}`, and {} is not a directory. Give the directory of the runs with --runs, or remove the rows of the run.",
                file.display(),
                dir.display()
            ));
        }
        let scores = run(tasks, &mut Recorded { dir }).map_err(|error| error.to_string())?;
        now.push((name, gate::totals(&scores)));
    }
    Ok(gate::judge(
        &rows,
        &now,
        tolerance,
        &file.display().to_string(),
    ))
}

fn name_of(dir: &Path) -> String {
    dir.file_name().map_or_else(
        || dir.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}
