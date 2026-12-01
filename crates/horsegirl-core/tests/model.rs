//! The model that the tree lowers into.

use std::fmt::Write as _;

use horsegirl_core::model::{Fact, Model, Rule, Show, Story, lower};
use horsegirl_core::syntax::parse;

const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");
const CHECKOUT_MODEL: &str = include_str!("checkout.model");

fn model(source: &str) -> Model {
    lower(&parse(source).tree)
}

fn names(model: &Model) -> Vec<&str> {
    model.things.iter().map(|t| t.name.as_str()).collect()
}

/// Each link as `from -> to: labels`.
fn links(model: &Model) -> Vec<String> {
    model
        .links
        .iter()
        .map(|link| {
            format!(
                "{} -> {}: {}",
                model.things[link.from].name,
                model.things[link.to].name,
                link.labels.join(" | ")
            )
        })
        .collect()
}

#[test]
fn the_reference_file_lowers_to_its_counts() {
    let model = model(CHECKOUT);
    let groups = model.groups();
    // A group is a thing too, so the nine things are the ones that hold nothing.
    assert_eq!(model.things.len() - groups.len(), 9, "{:?}", names(&model));
    assert_eq!(model.links.len(), 9, "{:#?}", links(&model));
    assert_eq!(groups.len(), 1);
    assert_eq!(
        model.owners(),
        ["Apps", "Platform", "Commerce", "Growth", "External"]
    );
}

#[test]
fn the_reference_file_lowers_to_its_model() {
    assert_eq!(format!("{:#?}\n", model(CHECKOUT)), CHECKOUT_MODEL);
}

#[test]
fn the_reference_file_keeps_order_groups_and_facts() {
    let model = model(CHECKOUT);
    assert_eq!(
        names(&model),
        [
            "Web app",
            "Mobile app",
            "API gateway",
            "Payments",
            "Postgres",
            "Services",
            "Orders",
            "Notify",
            "Events",
            "Email provider",
        ]
    );
    let services = model.find("Services").unwrap();
    let parts: Vec<&str> = model
        .parts(services)
        .into_iter()
        .map(|id| model.things[id].name.as_str())
        .collect();
    assert_eq!(parts, ["Payments", "Orders", "Notify"]);
    let orders = &model.things[model.find("Orders").unwrap()];
    assert_eq!(
        orders.facts,
        [Fact {
            key: "owner".into(),
            value: "Commerce".into()
        }]
    );
    assert_eq!(
        links(&model)[0],
        "Web app -> API gateway: POST /checkout",
        "the story states this link again with a label"
    );
    assert_eq!(
        model.shows,
        [Show {
            lens: "flow".into(),
            arg: None,
            arg_span: None,
            depth: None,
            select: None,
            dials: Vec::new(),
            span: 551..555,
        }]
    );
}

#[test]
fn a_link_stated_twice_is_one_link() {
    let model = model("A -> B\nA -> B\n\"A\" -> B: x\nA  ->  B: x\nA -> B: y\n");
    assert_eq!(links(&model), ["A -> B: x | y"]);
    assert_eq!(model.links[0].span, 0..6);
    assert_eq!(model.things[0].mentions.len(), 5);
}

#[test]
fn the_opposite_direction_is_another_link() {
    assert_eq!(links(&model("A -> B\nB -> A\n")), ["A -> B: ", "B -> A: "]);
}

#[test]
fn commas_fan_out() {
    assert_eq!(
        links(&model("A, B -> C, D: go\n")),
        ["A -> C: go", "A -> D: go", "B -> C: go", "B -> D: go"]
    );
}

#[test]
fn a_quoted_name_is_the_bare_name() {
    let model = model("\"Web app\" -> API\nWeb   app -> API\n\"Sensors: wind\" -> API\n");
    assert_eq!(names(&model), ["Web app", "API", "Sensors: wind"]);
}

#[test]
fn a_rule_mentions_things_and_makes_no_link() {
    let model = model("A -x B: never\n");
    assert_eq!(names(&model), ["A", "B"]);
    assert_eq!(model.links, []);
}

#[test]
fn a_rule_is_stored_with_its_reason() {
    let model = model("A -x B: the web app never reads the table\nA -x C\n");
    assert_eq!(
        model.rules,
        [
            Rule {
                from: 0,
                to: 1,
                reason: Some("the web app never reads the table".into()),
                span: 0..41,
                guess: false,
                evidence: Vec::new(),
            },
            Rule {
                from: 0,
                to: 2,
                reason: None,
                span: 42..48,
                guess: false,
                evidence: Vec::new(),
            },
        ]
    );
}

#[test]
fn a_rule_fans_out_and_is_stored_once() {
    let model = model("A, B -x C: no\nA -x C: no\nA -x C: later\n");
    let rules: Vec<_> = model
        .rules
        .iter()
        .map(|r| (r.from, r.to, r.reason.as_deref()))
        .collect();
    assert_eq!(
        rules,
        [
            (0, 2, Some("no")),
            (1, 2, Some("no")),
            (0, 2, Some("later"))
        ]
    );
}

#[test]
fn a_final_question_mark_marks_a_guessed_rule() {
    let model = model("A -x B ?\nC -x D: why ?\nE -x F\n");
    let guesses: Vec<bool> = model.rules.iter().map(|r| r.guess).collect();
    assert_eq!(guesses, [true, true, false]);
    assert_eq!(model.rules[1].reason.as_deref(), Some("why"));
}

#[test]
fn a_firm_statement_makes_a_guessed_rule_firm() {
    let model = model("A -x B ?\nA -x B\nC -x D\nC -x D ?\n");
    assert_eq!(model.rules.len(), 2);
    assert!(!model.rules[0].guess);
    assert!(!model.rules[1].guess);
}

#[test]
fn a_final_question_mark_marks_a_guess() {
    let model = model("A -> B ?\nC -> D: maybe ?\nE -> F ? @ a.rs:3\nG -> H\n");
    let guesses: Vec<bool> = model.links.iter().map(|l| l.guess).collect();
    assert_eq!(guesses, [true, true, true, false]);
    assert_eq!(model.links[1].labels, ["maybe"]);
}

#[test]
fn a_question_mark_inside_a_label_is_not_a_guess() {
    let model = model("A -> B: ok?\nC -> D: is it ok ?x\nIs it? -> E\n");
    assert!(model.links.iter().all(|l| !l.guess), "{:?}", model.links);
    assert_eq!(model.links[0].labels, ["ok?"]);
}

#[test]
fn one_firm_statement_makes_a_guess_firm() {
    let model = model("A -> B ?\nA -> B\nC -> D\nC -> D ?\nE -> F ?\nE -> F ?\n");
    let guesses: Vec<bool> = model.links.iter().map(|l| l.guess).collect();
    assert_eq!(guesses, [false, false, true]);
}

#[test]
fn a_bad_line_states_nothing() {
    let parse = parse("A -> B -> C\nD\n");
    assert_eq!(parse.diagnostics.len(), 1, "{:?}", parse.diagnostics);
    assert_eq!(names(&lower(&parse.tree)), ["D"]);
}

#[test]
fn facts_belong_to_every_name_before_the_braces() {
    let model = model("A, B { owner: X, note: \"a, b\" }\nA { owner: X }\n");
    for thing in &model.things {
        assert_eq!(
            thing.facts,
            [
                Fact {
                    key: "owner".into(),
                    value: "X".into()
                },
                Fact {
                    key: "note".into(),
                    value: "a, b".into()
                },
            ]
        );
    }
    assert_eq!(model.groups(), []);
}

#[test]
fn groups_nest_and_hold_their_links() {
    let model = model("Outer {\n  Inner {\n    A -> B\n  }\n  owner: X\n}\nA -> Outer\n");
    let id = |name| model.find(name).unwrap();
    assert_eq!(model.things[id("Inner")].parent, Some(id("Outer")));
    assert_eq!(model.things[id("A")].parent, Some(id("Inner")));
    assert_eq!(model.things[id("B")].parent, Some(id("Inner")));
    assert_eq!(model.groups(), [id("Outer"), id("Inner")]);
    assert_eq!(model.owners(), ["X"]);
    assert_eq!(links(&model), ["A -> B: ", "A -> Outer: "]);
}

#[test]
fn a_thing_keeps_its_first_group() {
    let model = model("G { A }\nH { A }\n");
    let id = |name| model.find(name).unwrap();
    assert_eq!(model.things[id("A")].parent, Some(id("G")));
    assert_eq!(model.parts(id("H")), []);
}

#[test]
fn groups_never_hold_each_other() {
    let model = model("A { B }\nB { A }\nC { C }\n");
    let id = |name| model.find(name).unwrap();
    assert_eq!(model.things[id("B")].parent, Some(id("A")));
    assert_eq!(model.things[id("A")].parent, None);
    assert_eq!(model.things[id("C")].parent, None);
}

#[test]
fn a_story_gives_plain_links_and_no_thing() {
    let model = model("story checkout {\n  A -> B: go\n  owner: X\n}\n");
    assert_eq!(names(&model), ["A", "B"]);
    assert_eq!(links(&model), ["A -> B: go"]);
    assert_eq!(model.owners(), [""; 0]);
}

/// Each step of a story as `from -> to: label`.
fn steps(model: &Model, story: &Story) -> Vec<String> {
    story
        .steps
        .iter()
        .map(|step| {
            let link = &model.links[step.link];
            format!(
                "{} -> {}: {}",
                model.things[link.from].name,
                model.things[link.to].name,
                step.label.as_deref().unwrap_or("")
            )
        })
        .collect()
}

#[test]
fn the_reference_file_lowers_to_one_story_in_source_order() {
    let model = model(CHECKOUT);
    let [story] = model.stories.as_slice() else {
        panic!("one story expected: {:#?}", model.stories);
    };
    assert_eq!(story.name, "checkout");
    assert_eq!(&CHECKOUT[story.span.clone()], "story checkout");
    assert_eq!(
        steps(&model, story),
        [
            "Web app -> API gateway: POST /checkout",
            "API gateway -> Orders: create",
            "Orders -> Payments: charge",
            "Orders -> Postgres: save",
            "Payments -> Notify: paid",
            "Notify -> Events: publish",
            "Events -> Email provider: send",
        ]
    );
    // Each step points at its own line.
    assert_eq!(
        &CHECKOUT[story.steps[2].span.clone()],
        "Orders -> Payments: charge"
    );
    // A story link still counts as a plain link.
    assert_eq!(links(&model)[0], "Web app -> API gateway: POST /checkout");
}

#[test]
fn a_link_written_twice_in_a_story_is_two_steps_and_one_link() {
    let model = model("story s {\n  A -> B: ask\n  B -> A: answer\n  A -> B: ask again\n}\n");
    assert_eq!(links(&model), ["A -> B: ask | ask again", "B -> A: answer"]);
    let story = &model.stories[0];
    assert_eq!(
        steps(&model, story),
        ["A -> B: ask", "B -> A: answer", "A -> B: ask again"]
    );
    assert_eq!(story.steps[0].link, story.steps[2].link);
}

#[test]
fn a_list_in_a_story_expands_sources_outside_and_targets_inside() {
    let model = model("story s {\n  A, B -> C\n  D -> E, F\n}\n");
    assert_eq!(
        steps(&model, &model.stories[0]),
        ["A -> C: ", "B -> C: ", "D -> E: ", "D -> F: "]
    );
}

#[test]
fn a_fact_in_a_story_stays_a_fact_and_is_no_step() {
    let model = model("story s {\n  A -> B\n  A { owner: X }\n  A -x C\n}\n");
    assert_eq!(steps(&model, &model.stories[0]), ["A -> B: "]);
    assert_eq!(model.owners(), ["X"]);
    assert_eq!(model.rules.len(), 1);
}

#[test]
fn a_story_inside_braces_is_no_story_and_keeps_its_links() {
    let model = model(
        "story s {\n  A -> B\n  story t {\n    B -> C\n  }\n}\nG {\n  story u { C -> D }\n}\n",
    );
    let names: Vec<&str> = model.stories.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["s"]);
    assert_eq!(steps(&model, &model.stories[0]), ["A -> B: "]);
    assert_eq!(links(&model), ["A -> B: ", "B -> C: ", "C -> D: "]);
    // The links of a story in the braces of a group are plain links in those
    // braces, so their names are parts of the group.
    let g = model.find("G").unwrap();
    let parts: Vec<&str> = model
        .parts(g)
        .into_iter()
        .map(|id| model.things[id].name.as_str())
        .collect();
    assert_eq!(parts, ["C", "D"]);
}

#[test]
fn two_stories_with_one_name_are_both_kept() {
    let model = model("story s { A -> B }\nstory \"s\" { B -> C }\n");
    let names: Vec<&str> = model.stories.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["s", "s"]);
}

#[test]
fn a_show_line_keeps_its_argument() {
    let model = model("show sequence of checkout\nshow rings from \"API: v2\"\n");
    assert_eq!(
        model.shows,
        [
            Show {
                lens: "sequence".into(),
                arg: Some(("of".into(), "checkout".into())),
                arg_span: Some(17..25),
                depth: None,
                select: None,
                dials: Vec::new(),
                span: 5..13,
            },
            Show {
                lens: "rings".into(),
                arg: Some(("from".into(), "API: v2".into())),
                arg_span: Some(42..51),
                depth: None,
                select: None,
                dials: Vec::new(),
                span: 31..36,
            },
        ]
    );
}

// ADR-190: the clauses of a `show` line come in any order.
#[test]
fn a_show_line_keeps_its_clauses_in_any_order() {
    let fact = Fact {
        key: "owner".into(),
        value: "Commerce team".into(),
    };
    for source in [
        "show flow of checkout at depth 2 where owner is Commerce team\n",
        "show flow where owner is Commerce team at depth 2 of checkout\n",
        "show flow at depth 2 of checkout where owner is \"Commerce team\"\n",
    ] {
        let model = model(source);
        let [show] = model.shows.as_slice() else {
            panic!("{source:?} has one show line: {:?}", model.shows);
        };
        assert_eq!(show.lens, "flow", "{source:?}");
        assert_eq!(
            show.arg,
            Some(("of".into(), "checkout".into())),
            "{source:?}"
        );
        assert_eq!(show.depth, Some(2), "{source:?}");
        assert_eq!(show.span, 5..9, "{source:?}");
        let select = show.select.as_ref().expect("a where clause");
        assert_eq!(select.fact, fact, "{source:?}");
        // A check points at the field or the value as the file writes it.
        assert_eq!(&source[select.key.clone()], "owner", "{source:?}");
        let value = &source[select.value.clone()];
        assert!(
            ["Commerce team", "\"Commerce team\""].contains(&value),
            "{source:?}: {value}"
        );
    }
}

#[test]
fn two_runs_give_the_same_model() {
    // Many names, so that a map iterated into the output would show its order.
    let mut source = String::new();
    for i in 0..200 {
        let (to, label, group, owner) = ((i * 7) % 200, i % 3, i % 5, i % 4);
        writeln!(source, "N{i} -> N{to}: l{label}").unwrap();
        writeln!(source, "G{group} {{ N{i} }}").unwrap();
        writeln!(source, "N{i} {{ owner: O{owner} }}").unwrap();
    }
    let first = format!("{:?}", model(&source));
    for _ in 0..5 {
        assert_eq!(format!("{:?}", model(&source)), first);
    }
    assert_eq!(
        format!("{:?}", model(CHECKOUT)),
        format!("{:?}", model(CHECKOUT))
    );
}

// Each link once measured the whole line again: a fan of 20,000 names cost
// the square of the line, and a cross of n names the cube. A fixed limit on
// the time fails on a busy machine, so the test compares four lowerings of a
// fan of a quarter of the size with one lowering of the full fan, in one
// round. Linear lowering takes about as long for each. A quadratic one takes
// four times as long for the full fan. The two measures of a round run back
// to back, so a burst of load falls on both. One round that holds the bound is
// enough. The WebAssembly target has no clock to hold the bound with.
#[cfg(not(target_family = "wasm"))]
#[test]
fn a_long_line_of_names_lowers_in_linear_time() {
    use std::time::{Duration, Instant};
    type Shape = fn(&str) -> String;
    let fan = |count: usize| -> String {
        let names: Vec<String> = (0..count).map(|i| format!("N{i}")).collect();
        names.join(",")
    };
    let (small, large) = (fan(5_000), fan(20_000));
    let shapes: [(&str, Shape); 2] = [
        ("many to one", |f| format!("{f} -> B: go\n")),
        ("one to many", |f| format!("A -> {f}: go\n")),
    ];
    for (shape, write) in shapes {
        let (small_source, large_source) = (write(&small), write(&large));
        let small_tree = parse(&small_source).tree;
        let large_tree = parse(&large_source).tree;
        let time = |tree, times: u32| {
            let start = Instant::now();
            for _ in 0..times {
                drop(lower(tree));
            }
            start.elapsed()
        };
        assert_eq!(lower(&small_tree).links.len(), 5_000);
        // The far bound: a lowering this slow is wrong whatever the ratio says.
        let start = Instant::now();
        let model = lower(&large_tree);
        let once = start.elapsed();
        assert_eq!(model.links.len(), 20_000);
        assert!(once.as_secs() < 5, "{shape} took {once:?}");
        let target = Duration::from_millis(150);
        let times = (target.as_nanos() / once.as_nanos().max(1)).clamp(1, 64) as u32;
        let mut rounds = Vec::new();
        let mut held = false;
        for round in 0..30 {
            // The order alternates, so neither measure always runs first.
            let (small_time, large_time) = if round % 2 == 0 {
                let small_time = time(&small_tree, 4 * times);
                (small_time, time(&large_tree, times))
            } else {
                let large_time = time(&large_tree, times);
                (time(&small_tree, 4 * times), large_time)
            };
            if large_time < 2 * small_time {
                held = true;
                break;
            }
            rounds.push((small_time, large_time));
        }
        assert!(
            held,
            "{shape}: {times} lowerings of 20,000 names took twice as long as {} lowerings of 5,000 in each of 30 rounds: {rounds:?}",
            4 * times
        );
    }
}
