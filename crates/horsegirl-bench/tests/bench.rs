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
    Case, Command, Intent, Model, Recorded, Recording, Seed, Task, extract, gate, load_seeds,
    load_tasks, prompt, read_back, report, run, score,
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

fn row(run: &str, at: &str, scores: [usize; 4]) -> gate::Row {
    gate::Row {
        run: run.to_owned(),
        at: at.to_owned(),
        scores,
        decision: None,
    }
}

#[test]
fn the_gate_report_shows_the_threshold_and_the_last_three_scores() {
    let rows = [
        row("m1", "v1", [1, 1, 1, 1]),
        row("m1", "v2", [2, 2, 2, 2]),
        row("m1", "v3", [3, 3, 3, 3]),
        row("m1", "v4", [4, 4, 4, 4]),
    ];
    let mut verdict = gate::judge(&rows, &[("m1", [4, 4, 4, 4])], 0, "gate.tsv");
    verdict.add_history(Some(&[]), "gate.tsv");
    assert!(verdict.passed, "{}", verdict.report);
    let report = &verdict.report;
    assert!(
        report.contains("| Score | v2 | v3 | v4 | Threshold | Now | Gate |\n"),
        "{report}"
    );
    assert!(!report.contains("v1"), "{report}");
    assert!(
        report.contains("| Valid on the first try | 2 | 3 | 4 | 4 | 4 | pass |\n"),
        "{report}"
    );
    assert!(report.ends_with("\nThe gate passes.\n"), "{report}");
}

#[test]
fn a_score_below_its_threshold_fails_the_gate() {
    let rows = [
        row("m1", "v1", [90, 90, 80, 70]),
        row("habits", "v1", [8, 8, 6, 6]),
    ];
    let verdict = gate::judge(
        &rows,
        &[("m1", [90, 90, 80, 70]), ("habits", [7, 8, 6, 6])],
        0,
        "gate.tsv",
    );
    assert!(!verdict.passed);
    let report = &verdict.report;
    assert!(
        report.contains("| Valid on the first try | 8 | 8 | 7 | fail, 1 below |\n"),
        "{report}"
    );
    assert!(
        report.contains("- habits: Valid on the first try is 7, below the threshold of 8\n"),
        "{report}"
    );
    assert!(!report.contains("- m1:"), "{report}");
}

#[test]
fn a_tolerance_lowers_the_threshold_of_a_live_run() {
    let rows = [row("m1", "v1", [90, 90, 80, 70])];
    let verdict = gate::judge(&rows, &[("m1", [86, 90, 80, 70])], 5, "gate.tsv");
    assert!(verdict.passed, "{}", verdict.report);
    assert!(
        verdict
            .report
            .contains("| Valid on the first try | 90 | 85 | 86 | pass |\n")
    );
    let verdict = gate::judge(&rows, &[("m1", [84, 90, 80, 70])], 5, "gate.tsv");
    assert!(!verdict.passed, "{}", verdict.report);
    // A live model varies, so a rise passes.
    let verdict = gate::judge(&rows, &[("m1", [93, 90, 80, 70])], 5, "gate.tsv");
    assert!(verdict.passed, "{}", verdict.report);
    assert!(verdict.report.contains("pass, 3 above the last score"));
}

#[test]
fn a_recorded_score_above_the_last_fails_and_asks_for_a_row() {
    // A rise with no row would let a later change lose the gain unseen.
    let rows = [row("m1", "v1", [90, 90, 80, 70])];
    let verdict = gate::judge(&rows, &[("m1", [92, 90, 80, 70])], 0, "gate.tsv");
    assert!(!verdict.passed, "{}", verdict.report);
    let report = &verdict.report;
    assert!(
        report.contains("| Valid on the first try | 90 | 90 | 92 | fail, 2 above |\n"),
        "{report}"
    );
    assert!(
        report.contains("- m1: Valid on the first try is 92, above the last score of 90\n"),
        "{report}"
    );
    assert!(report.contains("Add a row with the scores of \"Now\" to the end of `gate.tsv`"));
}

#[test]
fn a_gate_file_reads_its_rows_and_refuses_a_bad_one() {
    let rows = gate::parse(
        "# runs\n\nm1\tv1\t1\t2\t3\t4\nm2\tv1\t5\t6\t7\t8\nm1\tv2\t1\t2\t3\t5\nm2\tv2\t4\t6\t7\t8\t253\n",
    )
    .expect("the rows read");
    assert_eq!(rows[2], row("m1", "v2", [1, 2, 3, 5]));
    assert_eq!(rows[3].decision.as_deref(), Some("253"));
    assert_eq!(gate::runs(&rows), ["m1", "m2"]);
    let short = gate::parse("m1\tv1\t1\t2\t3\n").expect_err("five fields");
    assert!(short.starts_with("line 1 is not a row"), "{short}");
    let one = gate::parse("m1 v1 1 2 3 4\n").expect_err("spaces, not tabs");
    assert!(one.starts_with("line 1 is not a row"), "{one}");
    let word = gate::parse("m1\tv1\t1\t2\tmany\t4\n").expect_err("a word");
    assert!(word.contains("`many` is not a whole number"), "{word}");
    let empty = gate::parse("m1\tv1\t1\t2\t3\t4\t\n").expect_err("an empty decision");
    assert!(empty.starts_with("line 1 is not a row"), "{empty}");
    assert!(gate::parse("# only a comment\n").is_err());
}

/// The text of each backlog item whose file name starts with one of
/// `prefixes`: the items that a change adds or changes.
fn items(prefixes: &[&str]) -> Vec<String> {
    let mut texts = Vec::new();
    for entry in fs::read_dir(root().join("cairn/items")).expect("the backlog exists") {
        let path = entry.expect("an entry").path();
        let name = path
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        if prefixes.iter().any(|prefix| name.starts_with(prefix)) {
            texts.push(fs::read_to_string(&path).expect("an item"));
        }
    }
    assert_eq!(texts.len(), prefixes.len(), "{prefixes:?}");
    texts
}

/// The decisions that a change that adds or changes the items `prefixes`
/// can name.
fn decided(prefixes: &[&str]) -> Vec<u32> {
    let texts = items(prefixes);
    gate::decisions(texts.iter().map(String::as_str))
}

/// An open decision. The text is here, not in the backlog, because a
/// decision of the backlog that is open today is closed one day.
const OPEN_DECISION: &str = "---\nid: 9001\ntype: decision\nstatus: backlog\n---\n";

#[test]
fn the_decisions_are_the_items_of_type_decision_that_are_done() {
    let mut texts = items(&["ADR-190-", "0091-"]);
    texts.push(OPEN_DECISION.to_owned());
    let ids = gate::decisions(texts.iter().map(String::as_str));
    assert_eq!(ids, [190], "190 is a done decision, 0091 is not a decision");
}

const BASE: &str = "# the rows\nm1\tv1\t90\t90\t80\t70\nhabits\tv1\t8\t8\t6\t6\n";

#[test]
fn the_history_accepts_rows_added_at_the_end() {
    let ids = decided(&["ADR-190-"]);
    let higher = format!("{BASE}m1\t0091\t91\t90\t80\t70\n");
    assert_eq!(gate::history(BASE, &higher, &ids), Vec::<String>::new());
    // A done decision that the change adds or changes accepts a drop.
    let decided_row = format!("{BASE}habits\t0300\t7\t8\t6\t6\t190\n");
    assert_eq!(
        gate::history(BASE, &decided_row, &ids),
        Vec::<String>::new()
    );
    // A run that is new in the change has no row to fall below.
    let new_run = format!("{BASE}story\tv1\t1\t1\t1\t1\n");
    assert_eq!(gate::history(BASE, &new_run, &ids), Vec::<String>::new());
    // The file is new in the change.
    assert_eq!(gate::history("", BASE, &ids), Vec::<String>::new());
}

#[test]
fn the_change_that_adds_the_file_brings_its_history_with_its_drops() {
    // The first rows record a drop of the past, which no decision of the
    // change names. A base with only a comment holds no row either.
    let drop = format!("{BASE}habits\tv2\t7\t8\t6\t6\n");
    assert_eq!(gate::history("", &drop, &[]), Vec::<String>::new());
    assert_eq!(
        gate::history("# the rows\n", &drop, &[]),
        Vec::<String>::new()
    );
    // Once the base has rows, the same drop needs a decision.
    assert_eq!(gate::history(BASE, &drop, &[]).len(), 1);
}

#[test]
fn the_history_refuses_a_changed_moved_or_removed_line() {
    let ids = decided(&["ADR-190-"]);
    let changed = BASE.replace("90\t90\t80\t70", "80\t80\t70\t60");
    let moved = "# the rows\nhabits\tv1\t8\t8\t6\t6\nm1\tv1\t90\t90\t80\t70\n";
    let removed = "# the rows\nm1\tv1\t90\t90\t80\t70\n";
    for new in [changed.as_str(), moved, removed] {
        let problems = gate::history(BASE, new, &ids);
        assert_eq!(problems.len(), 1, "{new}");
        assert!(
            problems[0].contains("is changed, moved or removed"),
            "{problems:?}"
        );
    }
}

#[test]
fn a_lower_row_must_name_a_done_decision_that_the_change_touches() {
    let refused = |row: &str, changed: &[&str], id: &str| {
        let problems = gate::history(BASE, &format!("{BASE}{row}\n"), &decided(changed));
        assert_eq!(problems.len(), 1, "{row}: {problems:?}");
        assert!(
            problems[0].contains(&format!(
                "names the decision `{id}`, and no item that this change adds or changes"
            )),
            "{problems:?}"
        );
    };
    let silent = format!("{BASE}habits\t0300\t7\t8\t6\t6\n");
    let problems = gate::history(BASE, &silent, &decided(&["ADR-190-"]));
    assert_eq!(problems.len(), 1);
    assert!(
        problems[0].starts_with(
            "line 4 gives habits a score lower than its last row and names no decision"
        ),
        "{problems:?}"
    );
    // A done decision that the change does not touch.
    refused("habits\t0300\t7\t8\t6\t6\t190", &["ADR-191-"], "190");
    // A decision that is not done, though the change touches it.
    let open = format!("{BASE}habits\t0300\t7\t8\t6\t6\t9001\n");
    let problems = gate::history(BASE, &open, &gate::decisions([OPEN_DECISION]));
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains("names the decision `9001`, and no item"),
        "{problems:?}"
    );
    // An item that is not a decision.
    refused("habits\t0300\t7\t8\t6\t6\t0091", &["0091-"], "0091");
    // Two new rows: the second is held to the first, not to the base.
    let twice = format!("{BASE}m1\ta\t91\t90\t80\t70\nm1\tb\t90\t90\t80\t70\n");
    assert_eq!(gate::history(BASE, &twice, &decided(&[])).len(), 1);
}

#[test]
fn each_habit_reply_is_valid_because_the_reader_forgives_a_mermaid_habit() {
    // The gate catches a forgiving-reader rule that is removed only when a
    // recorded reply needs the rule. The model runs need few, so each reply
    // of the habits run needs one: N0101 for a habit with a canonical form,
    // W0112 for an arrow with none.
    let dir = root().join("bench/runs/habits");
    let mut replies = 0;
    for entry in fs::read_dir(&dir).expect("the habits run exists") {
        let path = entry.expect("an entry").path();
        let file = extract(&fs::read_to_string(&path).expect("a reply"));
        let codes: Vec<&str> = check(&file).iter().map(|d| d.code).collect();
        assert!(
            codes.contains(&"N0101") || codes.contains(&"W0112"),
            "{}: {codes:?}",
            path.display()
        );
        assert!(
            !codes
                .iter()
                .any(|code| Severity::of(code) == Some(Severity::Error)),
            "{}: {codes:?}",
            path.display()
        );
        replies += 1;
    }
    assert_eq!(replies, 16);
}

fn gate_command(args: &[&std::ffi::OsStr]) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_horsegirl-bench"))
        .current_dir(root())
        .arg("gate")
        .args(args)
        .output()
        .expect("the binary runs")
}

#[test]
fn the_command_line_gate_holds_the_scores_the_runs_and_the_history() {
    let dir = scratch("gate");
    let runs = dir.join("runs");
    fs::create_dir_all(runs.join("hand")).expect("the scratch directory is made");
    for entry in fs::read_dir(root().join("bench/runs/hand")).expect("the hand run") {
        let path = entry.expect("an entry").path();
        fs::copy(
            &path,
            runs.join("hand").join(path.file_name().expect("a name")),
        )
        .expect("a reply is copied");
    }
    let file = dir.join("gate.tsv");
    let base = dir.join("base.tsv");
    // The change touches one done decision, 190.
    let changed = dir.join("changed.txt");
    let decision = fs::read_dir(root().join("cairn/items"))
        .expect("the backlog exists")
        .map(|entry| entry.expect("an entry").path())
        .find(|path| path.to_string_lossy().contains("/ADR-190-"))
        .expect("ADR-190 exists");
    fs::write(&changed, format!("{}\n", decision.display())).expect("the list is written");
    let args = |extra: &[&Path]| {
        let mut args: Vec<&std::ffi::OsStr> = vec!["--runs".as_ref(), runs.as_os_str()];
        for path in extra {
            args.push("--base".as_ref());
            args.push(path.as_os_str());
            args.push("--changed".as_ref());
            args.push(changed.as_os_str());
        }
        args.push(file.as_os_str());
        gate_command(&args)
    };
    // The hand run scores 7, 10, 8 and 8, as its report says.
    fs::write(&file, "hand\tbefore\t7\t10\t8\t8\n").expect("the file is written");
    let output = args(&[]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("No base was given"), "{stdout}");
    assert!(stdout.ends_with("The gate passes.\n"), "{stdout}");

    fs::write(&file, "hand\tbefore\t7\t11\t8\t8\n").expect("the file is written");
    let output = args(&[]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("- hand: Valid after one `fix` is 10, below the threshold of 11\n"),
        "{stdout}"
    );

    // A lower row with no decision fails, though the scores pass.
    fs::write(&base, "hand\tbefore\t7\t11\t8\t8\n").expect("the base is written");
    fs::write(
        &file,
        "hand\tbefore\t7\t11\t8\t8\nhand\tafter\t7\t10\t8\t8\n",
    )
    .expect("the file is written");
    let output = args(&[&base]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("The scores pass."), "{stdout}");
    assert!(stdout.contains("names no decision"), "{stdout}");
    fs::write(
        &file,
        "hand\tbefore\t7\t11\t8\t8\nhand\tafter\t7\t10\t8\t8\t190\n",
    )
    .expect("the file is written");
    let output = args(&[&base]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");

    // A run with no row would go ungated.
    fs::create_dir_all(runs.join("extra")).expect("a run is made");
    let output = args(&[]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("holds the run `extra`"),
        "{output:?}"
    );
    fs::remove_dir_all(runs.join("extra")).expect("the run is removed");

    fs::write(
        &file,
        "hand\tbefore\t7\t10\t8\t8\ngone\tbefore\t7\t11\t8\t8\n",
    )
    .expect("the file is written");
    let output = args(&[]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("is not a directory"));
    fs::remove_dir_all(dir).expect("the scratch directory is removed");
}
