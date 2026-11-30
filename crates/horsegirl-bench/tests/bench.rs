//! The benchmark: its tasks, its checkers, its adapters and its report.
//!
//! The report of the hand-written run in `bench/runs/hand` is a golden file.
//! To accept a change to it, run:
//!
//! ```sh
//! HORSEGIRL_BLESS=1 cargo test -p horsegirl-bench --test bench
//! ```
//!
//! and read the diff before you commit it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use horsegirl_bench::adapter::scored_part;
use horsegirl_bench::checker::{Expectation, expectations, missing};
use horsegirl_bench::intent::{Line, broken, first_picture};
use horsegirl_bench::read_back::{caught, passed};
use horsegirl_bench::{
    Case, Command, Intent, Model, Recorded, Recording, Seed, Task, extract, load_seeds, load_tasks,
    prompt, read_back, report, run, score,
};
use horsegirl_core::check::check;
use horsegirl_core::diagnostic::Severity;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn tasks() -> Vec<Task> {
    load_tasks(&root().join("bench/tasks")).expect("the tasks load")
}

fn seeds() -> Vec<Seed> {
    load_seeds(&root().join("bench/tasks")).expect("the seeds load")
}

fn task(checker: &str) -> Task {
    Task {
        id: "001".to_owned(),
        title: "A test".to_owned(),
        description: "A test.".to_owned(),
        checker: checker.to_owned(),
        intent: Vec::new(),
    }
}

/// A model that answers each task with its own checker.
struct Reference<'t>(&'t [Task]);

impl Model for Reference<'_> {
    fn reply(&mut self, id: &str, _prompt: &str) -> io::Result<Option<String>> {
        Ok(self
            .0
            .iter()
            .find(|task| task.id == id)
            .map(|task| task.checker.clone()))
    }
}

/// A directory of its own for one test, removed first so a rerun starts clean.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("horsegirl-bench-{}-{name}", std::process::id()));
    match fs::remove_dir_all(&dir) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            panic!("cannot clear {}: {error}", dir.display())
        }
        _ => {}
    }
    dir
}

#[test]
fn there_are_one_hundred_tasks_with_ids_in_order() {
    let tasks = tasks();
    assert_eq!(tasks.len(), 100);
    for (n, task) in tasks.iter().enumerate() {
        assert_eq!(task.id, format!("{:03}", n + 1), "{}", task.title);
    }
}

#[test]
fn every_checker_is_a_valid_file_with_no_lone_thing() {
    for task in tasks() {
        let codes: Vec<&str> = check(&task.checker).iter().map(|d| d.code).collect();
        let bad: Vec<&&str> = codes
            .iter()
            .filter(|code| code.starts_with('E') || **code == "W0107")
            .collect();
        assert!(bad.is_empty(), "task {} gives {bad:?}", task.id);
    }
}

/// Each word of a checker that a description must give in backticks, so that
/// a model can write it exactly. A fact may give its key and its value in one
/// pair, as `key: value`.
fn unnamed(task: &Task) -> Vec<String> {
    let named = |word: &str| task.description.contains(&format!("`{word}`"));
    let mut lacking = Vec::new();
    let mut need = |word: &str| {
        if !named(word) && !lacking.iter().any(|known| known == word) {
            lacking.push(word.to_owned());
        }
    };
    for expectation in expectations(&task.checker) {
        match expectation {
            Expectation::Thing(name) | Expectation::Story { name, .. } => need(&name),
            Expectation::Fact { key, value, .. } => {
                if !named(&format!("{key}: {value}")) {
                    need(&key);
                    need(&value);
                }
            }
            Expectation::Link { labels, .. } => labels.iter().for_each(|label| need(label)),
            Expectation::Rule {
                reason: Some(reason),
                ..
            } => need(&reason),
            Expectation::Part { .. } | Expectation::Rule { .. } | Expectation::Show { .. } => {}
        }
    }
    lacking
}

#[test]
fn every_checker_names_its_words_in_its_description() {
    // A model can only meet a name, a label, a fact or a reason that the
    // description gives it exactly.
    let lacking: Vec<String> = tasks()
        .iter()
        .filter_map(|task| {
            let words = unnamed(task);
            (!words.is_empty()).then(|| format!("{}: {}", task.id, words.join(", ")))
        })
        .collect();
    assert!(
        lacking.is_empty(),
        "these descriptions do not give each word in backticks:\n{}",
        lacking.join("\n")
    );
}

#[test]
fn a_description_must_give_each_label_and_fact() {
    let mut task = task("A -> B: save\nB { owner: Core }\nB -x A: no cycles\n");
    task.description = "`A` asks `B`.".to_owned();
    assert_eq!(unnamed(&task), ["owner", "Core", "save", "no cycles"]);
    task.description = "`A` asks `B` to `save`. `B` has `owner: Core`. `no cycles`.".to_owned();
    assert_eq!(unnamed(&task), Vec::<String>::new());
}

#[test]
fn the_checker_of_each_task_scores_full_marks() {
    let tasks = tasks();
    let scores = run(&tasks, &mut Reference(&tasks)).expect("the reference model answers");
    for score in scores {
        let answer = score.answer.expect("a reply");
        assert!(answer.valid_first, "task {}", score.id);
        assert!(answer.correct(), "task {}: {:?}", score.id, answer.missing);
    }
}

/// The scores and the read-back cases of the hand-written run.
fn hand() -> (Vec<horsegirl_bench::Score>, Vec<Case>) {
    let tasks = tasks();
    let mut model = Recorded {
        dir: root().join("bench/runs/hand"),
    };
    let scores = run(&tasks, &mut model).expect("the run scores");
    let cases = read_back(&tasks, &seeds(), &mut model).expect("the cases score");
    (scores, cases)
}

#[test]
fn the_hand_run_matches_its_report() {
    let replies = root().join("bench/runs/hand");
    let (scores, cases) = hand();
    let report = report::render("hand", &scores, &cases);
    let path = replies.join("report.md");
    if std::env::var_os("HORSEGIRL_BLESS").is_some() {
        fs::write(&path, &report).expect("the report is written");
    }
    let expected = fs::read_to_string(&path).expect("the report exists");
    assert_eq!(
        report, expected,
        "the report changed; run HORSEGIRL_BLESS=1 cargo test -p horsegirl-bench --test bench"
    );
}

#[test]
fn the_hand_run_holds_valid_and_invalid_replies() {
    // The golden report proves the scorer only if it scores both kinds.
    let (scores, cases) = hand();
    let answers: Vec<_> = scores.iter().filter_map(|s| s.answer.as_ref()).collect();
    assert!(answers.iter().any(|a| a.matches()));
    assert!(
        answers
            .iter()
            .any(|a| matches!(&a.intent, Intent::Broken(lines) if !lines.is_empty()))
    );
    assert!(cases.iter().any(|c| c.caught == Some(true)), "a catch");
    assert!(cases.iter().any(|c| c.caught == Some(false)), "a miss");
    assert!(
        cases.iter().any(|c| c.passed == Some(true)),
        "a passed control"
    );
    assert!(answers.iter().any(|a| a.valid_first && a.correct()));
    assert!(answers.iter().any(|a| !a.valid_first && a.valid_fixed));
    assert!(answers.iter().any(|a| !a.valid_fixed));
    assert!(answers.iter().any(|a| a.valid_fixed && !a.correct()));
}

#[test]
fn a_task_reads_its_title_description_and_checker() {
    let task = Task::parse(
        "007-search.task",
        "Search\n\nThe `Box` asks.\n---\nBox -> API\n",
    )
    .expect("a task");
    assert_eq!(task.id, "007");
    assert_eq!(task.title, "Search");
    assert_eq!(task.description, "The `Box` asks.");
    assert_eq!(task.checker, "Box -> API\n");
}

#[test]
fn a_task_without_its_parts_is_refused() {
    let cases = [
        (
            "search.task",
            "Search\n\nText\n---\nA -> B\n",
            "three digits",
        ),
        ("001-a.task", "\nText\n---\nA -> B\n", "title"),
        ("001-a.task", "Title\n\nText\nA -> B\n", "`---`"),
        ("001-a.task", "Title\n---\nA -> B\n", "description"),
        ("001-a.task", "Title\n\nText\n---\n\n", "checker"),
    ];
    for (name, text, says) in cases {
        let error = Task::parse(name, text).expect_err(text);
        assert!(error.message.contains(says), "{error}");
    }
}

#[test]
fn the_prompt_holds_the_card_and_the_description() {
    let task = &tasks()[0];
    let prompt = prompt(task);
    assert!(prompt.starts_with(horsegirl_core::SPEC));
    assert!(prompt.ends_with(&format!("{}\n", task.description)));
    assert!(!prompt.contains(task.checker.trim()));
}

#[test]
fn extract_takes_the_first_fenced_block_or_the_whole_reply() {
    assert_eq!(extract("A -> B\n"), "A -> B\n");
    assert_eq!(
        extract("Here:\n```horsegirl\nA -> B\n```\n```\nC -> D\n```\n"),
        "A -> B\n"
    );
    assert_eq!(extract("```\nA -> B\n"), "A -> B\n");
    assert_eq!(extract("  ```\nA -> B\n  ```\n"), "A -> B\n");
}

#[test]
fn a_checker_ignores_case_and_allows_more_facts() {
    let expected = expectations("Web app -> API: Call\nAPI { owner: Core }\nshow flow\n");
    let answer = "web app -> api: call\napi { owner: core }\nAPI -> Cache\nshow Flow\n";
    assert_eq!(missing(&expected, answer), Vec::<String>::new());
}

#[test]
fn a_checker_names_each_fact_the_answer_lacks() {
    let expected =
        expectations("G { A }\nA -> B: go ?\nA -x C\nB { owner: X }\nshow rings from A\n");
    let answer = "A -> B: go\nB { owner: Y }\nshow rings from B\n";
    assert_eq!(
        missing(&expected, answer),
        [
            "thing G",
            "G { A }",
            "B { owner: X }",
            "thing C",
            "A -> B: go ?",
            "A -x C",
            "show rings from A",
        ]
    );
}

#[test]
fn a_label_must_match_when_the_checker_has_one() {
    let expected = expectations("A -> B: save\n");
    assert_eq!(missing(&expected, "A -> B: write\n"), ["A -> B: save"]);
    assert_eq!(missing(&expected, "A -> B\n"), ["A -> B: save"]);
}

#[test]
fn a_reason_must_match_when_the_checker_has_one() {
    let expected = expectations("A -> B\nB -x A: no cycles\n");
    assert_eq!(
        missing(&expected, "A -> B\nB -x A: no cycles\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        missing(&expected, "A -> B\nB -x A\n"),
        ["B -x A: no cycles"]
    );
}

#[test]
fn a_story_in_another_order_misses_one_fact() {
    let expected = expectations("story buy {\n A -> B\n B -> C\n}\n");
    let swapped = "story buy {\n B -> C\n A -> B\n}\n";
    assert_eq!(
        missing(&expected, swapped),
        ["story buy { A -> B; B -> C }"]
    );
}

#[test]
fn a_story_in_order_scores_its_fact() {
    let expected = expectations("story buy {\n A -> B: pay\n B -> C\n}\n");
    let answer = "story Buy {\n a -> b: Pay\n b -> c\n}\n";
    assert_eq!(missing(&expected, answer), Vec::<String>::new());
}

#[test]
fn a_story_with_a_missing_or_extra_step_misses_its_fact() {
    let expected = expectations("story buy {\n A -> B\n B -> C\n}\n");
    assert_eq!(
        missing(&expected, "story buy {\n A -> B\n}\n")
            .last()
            .map(String::as_str),
        Some("story buy { A -> B; B -> C }")
    );
    let extra = "story buy {\n A -> B\n B -> C\n C -> A\n}\n";
    assert_eq!(missing(&expected, extra), ["story buy { A -> B; B -> C }"]);
    assert_eq!(
        missing(&expected, "A -> B\nB -> C\n"),
        ["story buy { A -> B; B -> C }"]
    );
}

#[test]
fn a_score_applies_one_fix_before_the_checker() {
    let task = task("Gateway -> API\nAPI { note: \"django :8000\" }\n");
    let answer = score(&task, Some("Gateway -> API\nAPI { note: django :8000 }\n"))
        .answer
        .expect("a reply");
    assert_eq!(answer.first, ["E0004"]);
    assert!(!answer.valid_first);
    assert!(answer.valid_fixed);
    assert!(answer.correct());
}

#[test]
fn a_reply_that_states_no_link_is_not_valid() {
    let task = task("A -> B\n");
    for reply in ["", "```horsegirl\n```\n", "I cannot help with that.\n"] {
        let answer = score(&task, Some(reply)).answer.expect("a reply");
        assert!(!answer.valid_first, "{reply:?}");
        assert!(!answer.valid_fixed, "{reply:?}");
        assert!(!answer.correct(), "{reply:?}");
    }
    let answer = score(&task, Some("A -x B\n")).answer.expect("a reply");
    assert!(answer.valid_first, "a rule alone states a fact");
}

#[test]
fn a_command_with_an_empty_reply_scores_as_invalid() {
    let mut model = Command {
        command: "true".to_owned(),
    };
    let scores = run(&tasks()[..1], &mut model).expect("the command runs");
    let answer = scores[0].answer.as_ref().expect("a reply");
    assert!(!answer.valid_first && !answer.valid_fixed);
}

#[test]
fn a_checker_finds_a_fact_on_any_thing_of_the_name() {
    // `api` and `API` are two things. The answer states the fact on the
    // second, and the checker must not stop at the first.
    let expected = expectations("G { API }\nAPI { owner: Core }\nAPI -> Store\nAPI -x Cache\n");
    let answer = "api -> Cache\nG { API }\nAPI { owner: Core }\nAPI -> Store\nAPI -x Cache\n";
    assert_eq!(missing(&expected, answer), Vec::<String>::new());
}

#[test]
fn no_reply_scores_nothing() {
    assert_eq!(score(&task("A -> B\n"), None).answer, None);
}

#[test]
fn a_command_reads_the_prompt_and_its_replies_are_recorded() {
    let dir = scratch("command");
    let tasks: Vec<Task> = tasks().into_iter().take(2).collect();
    let mut model = Command {
        command: "printf '%s\\n' \"$HORSEGIRL_TASK\"; cat".to_owned(),
    };
    let mut recording = Recording {
        model: &mut model,
        dir: dir.clone(),
    };
    run(&tasks, &mut recording).expect("the command runs");
    for task in &tasks {
        let recorded = fs::read_to_string(dir.join(format!("{}.txt", task.id))).expect("a reply");
        assert_eq!(recorded, extract(&format!("{}\n{}", task.id, prompt(task))));
    }
    let again = run(&tasks, &mut Recorded { dir: dir.clone() }).expect("the replies score");
    assert_eq!(again.len(), 2);
    fs::remove_dir_all(dir).expect("the scratch directory is removed");
}

#[test]
fn a_command_that_fails_stops_the_run() {
    let mut model = Command {
        command: "exit 3".to_owned(),
    };
    let error = run(&tasks()[..1], &mut model).expect_err("the command fails");
    assert!(error.to_string().contains("task 001"), "{error}");
}

#[test]
fn the_command_line_scores_a_directory() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_horsegirl-bench"))
        .current_dir(root())
        .args(["score", "bench/runs/hand"])
        .output()
        .expect("the binary runs");
    assert!(output.status.success());
    let expected = fs::read_to_string(root().join("bench/runs/hand/report.md")).expect("a report");
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
}

#[test]
fn the_command_line_refuses_replies_that_are_not_a_directory() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_horsegirl-bench"))
        .current_dir(root())
        .args(["score", "bench/runs/no-such-run"])
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert!(String::from_utf8_lossy(&output.stderr).contains("is not a directory"));
}

/// The task text with `intent` after the checker.
fn with_intent(intent: &str) -> String {
    format!("Title\n\nText\n---\nA -> B\n---\n{intent}")
}

#[test]
fn a_task_reads_each_of_the_six_intent_keys() {
    let text = with_intent(
        "things: 2\ngroups: 0\nlinks: 1\ndeepest path: A -> B\nbusiest: A\n\
handoffs: \"A, x\" -> B (Team one to \"Team, two\")\n",
    );
    let task = Task::parse("001-a.task", &text).expect("a task");
    assert_eq!(task.checker, "A -> B\n");
    let keys: Vec<&str> = task
        .intent
        .iter()
        .filter_map(|line| line.text.split_once(':').map(|(key, _)| key))
        .collect();
    assert_eq!(
        keys,
        [
            "things",
            "groups",
            "links",
            "deepest path",
            "busiest",
            "handoffs"
        ]
    );
    let none = Task::parse("001-a.task", &with_intent("handoffs: none\n")).expect("a task");
    assert_eq!(none.intent.len(), 1);
}

#[test]
fn an_intent_line_with_an_unknown_key_is_refused() {
    let error = Task::parse("001-a.task", &with_intent("things: 2\nowners: 3\n"))
        .expect_err("an unknown key");
    assert_eq!(error.file, "001-a.task");
    assert!(error.message.contains("`owners`"), "{error}");
    assert!(error.message.contains("`deepest path`"), "{error}");
    for bad in [
        "things: two\n",
        "deepest path: A\n",
        "busiest:\n",
        "handoffs: A -> B\n",
        "\n",
    ] {
        assert!(
            Task::parse("001-a.task", &with_intent(bad)).is_err(),
            "{bad:?}"
        );
    }
}

#[test]
fn an_intent_line_holds_against_the_read_back() {
    let read = first_picture(
        "Web app -> Orders\nOrders -> Payments\nOrders { owner: Commerce }\nWeb app, Payments { owner: Apps }\n",
    )
    .expect("a picture");
    let holds = |text: &str| Line::parse(text).expect("a line").holds(&read);
    assert!(holds("things: 3"));
    assert!(!holds("things: 4"));
    assert!(holds("groups: 0"));
    assert!(holds("links: 2"));
    assert!(holds("deepest path: web app -> ORDERS -> payments"));
    assert!(!holds("deepest path: Web app -> Orders"));
    assert!(holds("busiest: orders"));
    assert!(!holds("busiest: Payments"));
    assert!(holds(
        "handoffs: Orders -> Payments (Commerce to Apps), Web app -> Orders (Apps to Commerce)"
    ));
    assert!(!holds("handoffs: Web app -> Orders (Apps to Commerce)"));
    assert!(!holds("handoffs: none"));
}

/// The tasks whose lens did not draw when SPIKE-188 wrote the intents.
const UNSTATED: [&str; 14] = [
    "041", "061", "062", "063", "064", "065", "068", "069", "071", "091", "092", "093", "096",
    "099",
];

#[test]
fn each_task_that_reads_back_has_an_intent_that_its_checker_meets() {
    let tasks = tasks();
    let without: Vec<&str> = tasks
        .iter()
        .filter(|task| task.intent.is_empty())
        .map(|task| task.id.as_str())
        .collect();
    assert_eq!(without, UNSTATED);
    assert_eq!(tasks.len() - without.len(), 86);
    for task in tasks.iter().filter(|task| !task.intent.is_empty()) {
        let read = first_picture(&task.checker)
            .unwrap_or_else(|| panic!("task {} draws no picture", task.id));
        let broken: Vec<&str> = broken(&task.intent, &read)
            .iter()
            .map(|line| line.text.as_str())
            .collect();
        assert!(broken.is_empty(), "task {} breaks {broken:?}", task.id);
    }
}

#[test]
fn ten_seeds_check_and_each_breaks_its_intent() {
    let tasks = tasks();
    let seeds = seeds();
    assert_eq!(seeds.len(), 10);
    let mut keys: Vec<String> = Vec::new();
    for seed in &seeds {
        let errors: Vec<&str> = check(&seed.source)
            .iter()
            .map(|d| d.code)
            .filter(|code| Severity::of(code) == Some(Severity::Error))
            .collect();
        assert!(errors.is_empty(), "{} gives {errors:?}", seed.file);
        let task = tasks
            .iter()
            .find(|task| task.id == seed.id)
            .expect("the task of the seed");
        let read = first_picture(&seed.source).expect("a picture");
        let broken = broken(&task.intent, &read);
        assert!(!broken.is_empty(), "{} breaks no intent line", seed.file);
        for line in broken {
            let key = line.text.split_once(':').map_or("", |(key, _)| key);
            if !keys.iter().any(|known| known == key) {
                keys.push(key.to_owned());
            }
        }
    }
    assert!(keys.len() >= 3, "the seeds break only {keys:?}");
}

#[test]
fn the_replies_of_worked_task_one_score_as_the_spike_says() {
    // SPIKE-188, worked task 1: task 040 and the seed 040-owners.seed.
    let tasks = tasks();
    let task = tasks
        .iter()
        .find(|task| task.id == "040")
        .expect("task 040");
    let seed = seeds()
        .into_iter()
        .find(|seed| seed.file == "040-owners.seed")
        .expect("the seed");
    let read = first_picture(&seed.source).expect("a picture");
    let broken = broken(&task.intent, &read);
    let replies = [
        ("no\nhandoffs: Web app -> Orders (Apps to Commerce)\n", true),
        (
            "No.\n`Handoffs: web app -> orders (apps to commerce)`\n",
            true,
        ),
        ("no\nbusiest: Orders\n", false),
        ("no\nPayments is owned by Apps\n", false),
    ];
    let caught_count = replies
        .iter()
        .filter(|(reply, expected)| {
            assert_eq!(caught(reply, &broken), *expected, "{reply:?}");
            caught(reply, &broken)
        })
        .count();
    assert_eq!(caught_count, 2);
    assert!(passed("yes\n"));
    assert!(!passed("no\nbusiest: Orders\n"));
}

#[test]
fn the_read_back_prompt_holds_the_intent_and_the_read_back_alone() {
    struct Asked<'a>(&'a mut Vec<(String, String)>);
    impl Model for Asked<'_> {
        fn reply(&mut self, id: &str, prompt: &str) -> io::Result<Option<String>> {
            self.0.push((id.to_owned(), prompt.to_owned()));
            Ok(None)
        }
    }
    let tasks = tasks();
    let mut asked = Vec::new();
    let cases = read_back(&tasks, &seeds(), &mut Asked(&mut asked)).expect("the cases run");
    assert_eq!(cases.len(), 10);
    assert_eq!(asked.len(), 20);
    let (id, prompt) = &asked[0];
    assert_eq!(id, "001-seeded");
    assert!(prompt.starts_with("A diagram was meant to show each fact under Intent."));
    assert!(prompt.contains("Intent:\nthings: 4\nlinks: 3\n"));
    assert!(prompt.contains("Read-back:\n3 things, 0 groups and 2 links.\n"));
    assert!(!prompt.contains(horsegirl_core::SPEC.lines().next().expect("a card")));
    assert!(!prompt.contains("Web app -> API gateway\nAPI gateway -> Orders"));
    assert_eq!(asked[1].0, "001-control");
}

#[test]
fn the_report_counts_the_catches_and_the_controls() {
    let report = fs::read_to_string(root().join("bench/runs/hand/report.md")).expect("a report");
    assert!(report.contains("| Read-back matches the intent | "));
    assert!(report.contains("Seeded wrong diagrams caught: 1 of 10\n"));
    assert!(report.contains("Correct diagrams passed: 1 of 10\n"));
}

#[test]
fn the_scored_part_of_a_reply_scores_as_the_whole_reply() {
    let tasks = tasks();
    let task = tasks
        .iter()
        .find(|task| task.id == "040")
        .expect("task 040");
    let files = [
        "Here is the file, from a model with a name:\n```horsegirl\nWeb app -> Orders\nOrders -> Payments\n```\nI hope it helps.\n",
        "Web app -> Orders\nOrders -> Payments\n",
        "```\nWeb app -> Orders { owner: Apps\n",
        "",
    ];
    for reply in files {
        let part = scored_part("040", reply);
        assert_eq!(
            score(task, Some(reply)),
            score(task, Some(&part)),
            "{reply:?}"
        );
    }
    let seed = seeds().into_iter().find(|s| s.id == "040").expect("a seed");
    let read = first_picture(&seed.source).expect("a picture");
    let broken = broken(&task.intent, &read);
    let answers = [
        "\n  No.  \n- handoffs: Web app -> Orders (Apps to Commerce)\nI am a model, and I read it.\n",
        "yes\nEvery fact holds, says the model.\n",
        "Let me think.\nno\n",
        "",
    ];
    for reply in answers {
        for id in ["040-seeded", "040-control"] {
            let part = scored_part(id, reply);
            assert!(part.lines().count() <= 2, "{part:?}");
            assert_eq!(caught(reply, &broken), caught(&part, &broken), "{reply:?}");
            assert_eq!(passed(reply), passed(&part), "{reply:?}");
        }
    }
}

#[test]
fn a_run_records_no_part_of_its_command() {
    let marker = "marker-4f1c9d";
    let dir = scratch("marker");
    let command = format!("printf 'yes\\nA -> B\\n' # {marker}");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_horsegirl-bench"))
        .current_dir(root())
        .args(["run", "--name", "m1", "--command", &command])
        .arg(&dir)
        .output()
        .expect("the binary runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with("# Benchmark report: m1\n"));
    assert!(!stdout.contains(marker));
    assert!(!String::from_utf8_lossy(&output.stderr).contains(marker));
    let mut files = 0;
    for entry in fs::read_dir(&dir).expect("the replies are recorded") {
        let text = fs::read_to_string(entry.expect("an entry").path()).expect("a reply");
        assert!(!text.contains(marker), "{text}");
        files += 1;
    }
    assert_eq!(files, 120);
    fs::remove_dir_all(dir).expect("the scratch directory is removed");
}

#[test]
fn each_model_run_scores_as_its_report_and_catches_nine_of_ten() {
    // The recorded replies score with no network, so each report stays true.
    let tasks = tasks();
    let seeds = seeds();
    for name in ["m1", "m2", "m3"] {
        let dir = root().join("bench/runs").join(name);
        let mut model = Recorded { dir: dir.clone() };
        let scores = run(&tasks, &mut model).expect("the run scores");
        let cases = read_back(&tasks, &seeds, &mut model).expect("the cases score");
        let expected = fs::read_to_string(dir.join("report.txt")).expect("a report");
        assert_eq!(report::render(name, &scores, &cases), expected, "{name}");
        let caught = cases.iter().filter(|c| c.caught == Some(true)).count();
        assert!(caught >= 9, "{name} catches {caught} of 10");
    }
}
