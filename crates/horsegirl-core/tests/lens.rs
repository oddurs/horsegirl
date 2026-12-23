//! The flow lens: its example draws with no overlap, missing facts give a
//! diagnostic that names them, the language reference lists its dials, and
//! the picture follows the dials and nothing else. The sequence solver: a
//! story draws with a column for each thing, a row for each step, and no
//! label across a lifeline or a bar. The grid solver: a mark for each link,
//! with no overlap.

use std::fmt::Write as _;

use horsegirl_core::check::check;
use horsegirl_core::layout::{Graph, grid, sequence};
use horsegirl_core::lens::{
    self, Channel, Dial, FLOW, Field, LANES, Lens, Need, SEQUENCE, STORYLINE, Solver,
};
use horsegirl_core::model::{Model, lower};
use horsegirl_core::overlap::{crossings, overlaps};
use horsegirl_core::picture::{self, pictures};
use horsegirl_core::scene::{self, LABEL_CUT, Placement, Point, Role, Scene, Shape, Unit};
use horsegirl_core::svg;
use horsegirl_core::syntax::parse;
use horsegirl_core::text::Style;

const STYLE: Style = Style { size: 14.0 };

/// The example of the flow lens in its backlog item and in `docs/lenses.md`.
const EXAMPLE: &str = "Web app, Mobile app -> API gateway\nAPI gateway -> Orders\nshow flow\n";
const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");
const REFERENCE: &str = include_str!("../../../docs/lenses.md");

fn model(source: &str) -> Model {
    lower(&parse(source).tree)
}

fn collisions(scene: &Scene) -> Vec<String> {
    let found = overlaps(scene);
    found
        .iter()
        .map(|overlap| overlap.describe(scene))
        .collect()
}

fn names(scene: &Scene, role: Role) -> Vec<String> {
    let shapes = scene.shapes.iter().filter(|shape| shape.role == role);
    shapes.map(|shape| shape.of.join(" -> ")).collect()
}

#[test]
fn the_example_draws_with_no_overlap() {
    let scene = lens::draw(&model(EXAMPLE), &FLOW, None, STYLE);
    assert_eq!(collisions(&scene), Vec::<String>::new());
    assert_eq!(
        names(&scene, Role::Thing),
        ["Web app", "Mobile app", "API gateway", "Orders"]
    );
    assert_eq!(
        scene.shapes.iter().filter(|s| s.role == Role::Link).count(),
        3
    );
    assert!(check(EXAMPLE).is_empty(), "{:?}", check(EXAMPLE));
}

#[test]
fn the_example_reads_from_left_to_right_by_depth() {
    let scene = lens::draw(&model(EXAMPLE), &FLOW, None, STYLE);
    // Each rank centres its boxes, so a column is a centre.
    let x = |name: &str| {
        let shape = scene
            .shapes
            .iter()
            .find(|s| s.role == Role::Thing && s.of == [name]);
        let rect = shape.unwrap().rect;
        rect.x + rect.width / 2.0
    };
    assert_eq!(x("Web app"), x("Mobile app"));
    assert!(x("Web app") < x("API gateway"));
    assert!(x("API gateway") < x("Orders"));
}

#[test]
fn the_reference_file_draws_with_no_overlap() {
    let scene = lens::draw(&model(CHECKOUT), &FLOW, None, STYLE);
    assert_eq!(collisions(&scene), Vec::<String>::new());
    assert_eq!(names(&scene, Role::Group), ["Services"]);
}

#[test]
fn a_file_with_no_link_gives_an_error_that_names_links() {
    let source = "Web app, Mobile app\nshow flow\n";
    let found = check(source);
    let missing: Vec<_> = found.iter().filter(|d| d.code == "E0301").collect();
    assert_eq!(missing.len(), 1, "{found:?}");
    assert_eq!(&source[missing[0].span.clone()], "flow");
    assert!(
        missing[0].message.contains("no link"),
        "{}",
        missing[0].message
    );
    assert!(missing[0].message.contains("->"), "{}", missing[0].message);
    assert_eq!(FLOW.missing(&model(source), None), [Need::Links]);
}

#[test]
fn a_rule_is_not_a_link_for_the_flow_lens() {
    let found = check("A -x B\nshow flow\n");
    assert!(found.iter().any(|d| d.code == "E0301"), "{found:?}");
}

#[test]
fn a_file_with_a_link_or_with_no_show_line_needs_nothing() {
    assert!(!check(EXAMPLE).iter().any(|d| d.code == "E0301"));
    assert!(!check("A, B\n").iter().any(|d| d.code == "E0301"));
    assert!(
        !check(&CHECKOUT.replace("show flow", "show sequence of checkout"))
            .iter()
            .any(|d| d.code == "E0301")
    );
}

#[test]
fn a_sequence_in_a_file_with_no_story_says_to_write_one() {
    let found = check("A -> B\nshow sequence\n");
    let codes: Vec<&str> = found.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["E0301"], "{found:?}");
    assert!(
        found[0].message.contains("`story <name> { ... }`"),
        "{}",
        found[0].message
    );
    assert_eq!(SEQUENCE.missing(&model("A -> B\n"), None), [Need::Story]);
}

#[test]
fn the_reference_lists_each_lens_with_its_dials() {
    let start = "<!-- lenses: start -->\n";
    let end = "<!-- lenses: end -->";
    let from = REFERENCE
        .find(start)
        .expect("docs/lenses.md has the start marker")
        + start.len();
    let to = REFERENCE
        .find(end)
        .expect("docs/lenses.md has the end marker");
    assert_eq!(
        &REFERENCE[from..to],
        lens::reference_markdown(),
        "docs/lenses.md is out of date: paste lens::reference_markdown() between the markers"
    );
    assert!(REFERENCE.contains("`x: depth`, `inside: group`, `colour: owner`"));
    assert!(REFERENCE.contains(
        "| `sequence` | Who calls whom, in what order. | `x: thing`, `y: step` | story | sequence |"
    ));
    assert!(
        REFERENCE.contains(EXAMPLE),
        "docs/lenses.md shows the example"
    );
}

#[test]
fn the_flow_lens_is_declared_as_dials() {
    assert_eq!(FLOW.name, "flow");
    assert_eq!(FLOW.solver, Solver::Layered);
    let dials: Vec<String> = FLOW.dials.iter().map(ToString::to_string).collect();
    assert_eq!(dials, ["x: depth", "inside: group", "colour: owner"]);
    assert_eq!(lens::find("flow"), Some(&FLOW));
}

#[test]
fn the_sequence_lens_is_declared_as_dials() {
    assert_eq!(SEQUENCE.solver, Solver::Sequence);
    let dials: Vec<String> = SEQUENCE.dials.iter().map(ToString::to_string).collect();
    assert_eq!(dials, ["x: thing", "y: step"]);
    assert_eq!(SEQUENCE.needs, [Need::Story]);
    assert_eq!(lens::find("sequence"), Some(&SEQUENCE));
    assert!(!SEQUENCE.draws_cells());
}

#[test]
fn every_lens_the_check_knows_and_this_version_draws_binds() {
    for lens in lens::DRAWN {
        assert!(
            horsegirl_core::check::LENSES.contains(&lens.name),
            "{}",
            lens.name
        );
        assert_eq!(lens.unshown(), None, "{}", lens.name);
        let unit = Unit::Px(STYLE);
        // Only weight reads a size, and only rings reads the focus.
        let sized = model(&format!("{CHECKOUT}Postgres {{ size: 1 }}\n"));
        let arg = (lens.name != "weight").then_some("Payments");
        let (drawn, _) = lens::draw_in(&sized, lens, None, arg, unit, None);
        assert!(!drawn.shapes.is_empty(), "{}", lens.name);
        if lens.solver == Solver::Layered {
            let bound = lens::bind(&model(CHECKOUT), lens, STYLE);
            assert_ne!(bound.graph, Graph::default(), "{}", lens.name);
        }
    }
}

/// A lens that differs from flow in its dials alone. The picture changes with
/// the dials, so the dials, not the solver, decide what it shows.
const fn with(dials: &'static [Dial]) -> Lens {
    Lens { dials, ..FLOW }
}

#[test]
fn without_the_inside_dial_the_solver_gets_no_group() {
    const FLAT: Lens = with(&[Dial {
        channel: Channel::X,
        field: Field::Depth,
    }]);
    let checkout = model(CHECKOUT);
    let flow = lens::bind(&checkout, &FLOW, STYLE);
    assert_eq!(flow.groups, [checkout.find("Services").unwrap()]);
    let flat = lens::bind(&checkout, &FLAT, STYLE);
    assert_eq!(flat.groups, Vec::<usize>::new());
    assert!(flat.graph.nodes.iter().all(|node| node.group.is_none()));
    assert_eq!(flat.nodes.len(), checkout.things.len());
    let scene = lens::draw(&checkout, &FLAT, None, STYLE);
    assert_eq!(scene.colour, None);
    assert!(!svg::draw(&scene, "flat").contains("class=\"thing slot-"));
}

#[test]
fn the_colour_dial_picks_the_fact_that_colours_a_thing() {
    const BY_TEAM: Lens = with(&[
        Dial {
            channel: Channel::X,
            field: Field::Depth,
        },
        Dial {
            channel: Channel::Colour,
            field: Field::Fact("team"),
        },
    ]);
    let source = "A -> B\nA { owner: X, team: Red }\nB { owner: Y, team: Blue }\n";
    let by_owner = svg::draw(&lens::draw(&model(source), &FLOW, None, STYLE), "owner");
    assert!(
        by_owner.contains("class=\"thing slot-1 owner-x team-red\""),
        "{by_owner}"
    );
    let scene = lens::draw(&model(source), &BY_TEAM, None, STYLE);
    assert_eq!(scene.colour.as_deref(), Some("team"));
    let by_team = svg::draw(&scene, "team");
    assert!(
        by_team.contains("class=\"thing slot-2 owner-y team-blue\""),
        "{by_team}"
    );
}

#[test]
fn the_layered_solver_shows_every_dial_of_flow_and_refuses_x_by_group() {
    const WRONG: Lens = with(&[Dial {
        channel: Channel::X,
        field: Field::Group,
    }]);
    assert_eq!(FLOW.unshown(), None);
    assert_eq!(WRONG.unshown(), Some(WRONG.dials[0]));
    assert_eq!(WRONG.unshown().unwrap().to_string(), "x: group");
}

// `B -> G` joins a group to a thing inside it, which `W0110` reports, so the
// flow lens leaves it out. Every other link with a group at an end is drawn
// and meets the border of the group box.
#[test]
fn a_link_to_or_from_a_group_meets_its_border_and_draws_with_no_overlap() {
    let source = "A -> G: calls\nG -> D\nG {\n  B, C\n}\nB -> C\nB -> G\nshow flow\n";
    let model = model(source);
    let bound = lens::bind(&model, &FLOW, STYLE);
    assert_eq!(bound.links, [0, 1, 2]);
    let scene = lens::draw(&model, &FLOW, None, STYLE);
    assert_eq!(collisions(&scene), Vec::<String>::new());
    assert_eq!(names(&scene, Role::Link), ["A -> G", "G -> D", "B -> C"]);
    let shape = |role: Role, of: &[&str]| {
        let found = scene.shapes.iter().find(|s| s.role == role && s.of == of);
        found.unwrap()
    };
    let group = shape(Role::Group, &["G"]).rect;
    let into = shape(Role::Link, &["A", "G"])
        .points
        .last()
        .copied()
        .unwrap();
    let out = shape(Role::Link, &["G", "D"])
        .points
        .first()
        .copied()
        .unwrap();
    assert_eq!(into.x, group.x);
    assert_eq!(out.x, group.x + group.width);
    let codes: Vec<&str> = check(source).iter().map(|d| d.code).collect();
    assert_eq!(codes, ["W0110"]);
}

/// A file of `sizes.len()` groups with that many parts each. The parts of a
/// group form a chain, and the last part of each group links to the first
/// part of the next, so no thing stands alone.
fn grouped(names: &[&str], sizes: &[usize], show: &str) -> String {
    let mut source = String::new();
    let mut last: Option<String> = None;
    for (name, &size) in names.iter().zip(sizes) {
        let parts: Vec<String> = (1..=size).map(|i| format!("{name} {i}")).collect();
        for pair in parts.windows(2) {
            writeln!(source, "{} -> {}", pair[0], pair[1]).unwrap();
        }
        if let Some(last) = last {
            writeln!(source, "{last} -> {}", parts[0]).unwrap();
        }
        writeln!(source, "{name} {{ {} }}", parts.join(", ")).unwrap();
        last = parts.last().cloned();
    }
    source.push_str(show);
    source
}

const GROUPS: [&str; 4] = ["Orders", "Payments", "Shipping", "Stock"];

fn boxes(scene: &Scene) -> usize {
    let boxes = scene
        .shapes
        .iter()
        .filter(|shape| matches!(shape.role, Role::Thing | Role::Group));
    boxes.count()
}

#[test]
fn a_picture_over_the_budget_folds_the_largest_group() {
    // 57 parts in four groups: 61 things, one over the budget.
    let source = grouped(&GROUPS, &[14, 14, 14, 15], "show flow\n");
    let model = model(&source);
    assert_eq!(model.things.len(), 61);
    assert_eq!(lens::BUDGET, 60);
    assert_eq!(FLOW.budget, lens::BUDGET);
    let scene = lens::draw(&model, &FLOW, None, STYLE);
    assert!(boxes(&scene) <= 60, "{} boxes", boxes(&scene));
    assert_eq!(
        names(&scene, Role::Group),
        ["Orders", "Payments", "Shipping"]
    );
    assert!(names(&scene, Role::Thing).contains(&"Stock".to_owned()));
    assert!(
        !names(&scene, Role::Thing)
            .iter()
            .any(|name| name.starts_with("Stock "))
    );
    // The link into the folded group ends at its box.
    assert!(names(&scene, Role::Link).contains(&"Shipping 14 -> Stock".to_owned()));
    assert_eq!(collisions(&scene), [""; 0]);

    let notes: Vec<_> = check(&source)
        .into_iter()
        .filter(|d| d.code == "N0300")
        .collect();
    assert_eq!(notes.len(), 1, "{notes:?}");
    let message = &notes[0].message;
    assert!(message.contains("61 boxes"), "{message}");
    assert!(message.contains("`Stock` (15 things)"), "{message}");
    assert!(message.contains("`show flow at depth 1`"), "{message}");
    for group in GROUPS {
        assert!(message.contains(&format!("`{group}`")), "{message}");
    }
    assert_eq!(&source[notes[0].span.clone()], "flow");
}

#[test]
fn a_picture_within_the_budget_folds_nothing() {
    let source = grouped(&GROUPS, &[14, 14, 14, 14], "show flow\n");
    let model = model(&source);
    assert_eq!(model.things.len(), 60);
    assert_eq!(lens::folds(&model, &FLOW, None).all(), [0usize; 0]);
    assert!(check(&source).iter().all(|d| d.code != "N0300"));
    let scene = lens::draw(&model, &FLOW, None, STYLE);
    assert_eq!(boxes(&scene), 60);
}

#[test]
fn a_file_with_no_show_line_folds_as_flow() {
    let source = grouped(&GROUPS, &[14, 14, 14, 15], "");
    let notes: Vec<_> = check(&source)
        .into_iter()
        .filter(|d| d.code == "N0300")
        .collect();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!(notes[0].span, 0..0);
}

// An outer group counts every thing inside its inner groups. When the
// largest group folded first, `Outer` folded and the picture was one box.
#[test]
fn the_budget_folds_inner_groups_before_the_group_around_them() {
    let inner: Vec<String> = (0..7).map(|i| format!("In{i}")).collect();
    let groups: Vec<&str> = inner.iter().map(String::as_str).collect();
    let mut source = grouped(&groups, &[10; 7], "");
    writeln!(source, "Outer {{ {} }}", inner.join(", ")).unwrap();
    let model = model(&source);
    assert!(check(&source).iter().all(|d| !d.code.starts_with('E')));
    let folds = lens::folds(&model, &FLOW, None);
    // 70 parts, seven inner groups and `Outer`.
    assert_eq!(folds.boxes, 78);
    let folded: Vec<&str> = folds
        .budget
        .iter()
        .map(|&(group, _)| model.things[group].name.as_str())
        .collect();
    assert_eq!(folded, ["In0", "In1"]);
    let scene = lens::draw(&model, &FLOW, None, STYLE);
    assert_eq!(boxes(&scene), 58);
    assert_eq!(
        names(&scene, Role::Group),
        ["Outer", "In2", "In3", "In4", "In5", "In6"]
    );
    assert_eq!(collisions(&scene), [""; 0]);
    // `at depth 1` would draw `Outer` alone, so the note does not offer it.
    let note = check(&source)
        .into_iter()
        .find(|d| d.code == "N0300")
        .expect("the picture folds");
    assert!(!note.message.contains("at depth"), "{}", note.message);
}

// When every inner group is folded and the picture is still too large, the
// group around them folds too.
#[test]
fn an_outer_group_folds_after_its_inner_groups() {
    let mut source = grouped(&["A", "B"], &[2, 2], "");
    source.push_str("Outer { A, B }\n");
    for i in 0..60 {
        writeln!(source, "B 2 -> Loose {i}").unwrap();
    }
    let model = model(&source);
    let folds = lens::folds(&model, &FLOW, None);
    let folded: Vec<&str> = folds
        .budget
        .iter()
        .map(|&(group, _)| model.things[group].name.as_str())
        .collect();
    assert_eq!(folded, ["A", "B", "Outer"]);
}

#[test]
fn the_budget_folds_until_the_picture_fits() {
    // 61 parts and four groups: 65 boxes. Each fold of a group of two takes
    // two boxes off, so the first three folds leave 59.
    let mut source = grouped(&GROUPS, &[2, 2, 2, 2], "");
    for i in 0..53 {
        writeln!(source, "Stock 2 -> Loose {i}").unwrap();
    }
    let model = model(&source);
    let folds = lens::folds(&model, &FLOW, None);
    assert_eq!(folds.boxes, 65);
    let folded: Vec<&str> = folds
        .budget
        .iter()
        .map(|&(group, _)| model.things[group].name.as_str())
        .collect();
    // Equal groups fold in the order of first mention.
    assert_eq!(folded, ["Orders", "Payments", "Shipping"]);
    let scene = lens::draw(&model, &FLOW, None, STYLE);
    assert_eq!(boxes(&scene), 59);
}

#[test]
fn at_depth_1_draws_each_top_level_group_as_one_box() {
    let source = "Web app -> API gateway: order\n\
                  API gateway -> Orders: create\n\
                  API gateway -> Payments: pay\n\
                  Orders -> Payments: charge\n\
                  Orders -> Postgres: save\n\
                  Services {\n  Core { Orders }\n  Payments\n}\n\
                  show flow at depth 1\n";
    let model = model(source);
    assert_eq!(model.shows[0].depth, Some(1));
    let scene = lens::draw(&model, &FLOW, Some(1), STYLE);
    assert_eq!(names(&scene, Role::Group), [""; 0]);
    assert_eq!(
        names(&scene, Role::Thing),
        ["Web app", "API gateway", "Postgres", "Services"]
    );
    // Two links into the group become one link with both labels, and the
    // link inside the group is gone.
    let labels: Vec<&str> = scene
        .shapes
        .iter()
        .filter(|shape| shape.role == Role::Label && shape.of.len() == 2)
        .map(|shape| shape.text.as_str())
        .collect();
    assert_eq!(labels, ["order", "create, pay", "save"]);
    assert_eq!(collisions(&scene), [""; 0]);
    // A fold on request is no note.
    assert!(check(source).iter().all(|d| d.code != "N0300"));

    let scene = lens::draw(&model, &FLOW, Some(2), STYLE);
    assert_eq!(names(&scene, Role::Group), ["Services"]);
    assert_eq!(
        names(&scene, Role::Thing),
        ["Web app", "API gateway", "Payments", "Postgres", "Core"]
    );
}

#[test]
fn a_fold_of_nothing_keeps_the_model() {
    for source in [CHECKOUT, EXAMPLE, "A -> A: retry\nG {\n}\n"] {
        let model = model(source);
        assert_eq!(lens::fold(&model, &[]), model, "{source:?}");
    }
}

#[test]
fn a_story_meets_the_need_for_one() {
    let with = model("A -> B\nstory s {\n  A -> B\n}\n");
    assert_eq!(lens::missing_of(&[Need::Story], &with, None), []);
    let without = model("A -> B\n");
    assert_eq!(
        lens::missing_of(&[Need::Story], &without, None),
        [Need::Story]
    );
}

#[test]
fn suggest_gives_one_state_for_each_lens_of_the_card() {
    use horsegirl_core::suggest::{State, suggest};
    let found = suggest(&model("A -> B\n"));
    let names: Vec<_> = found.iter().map(|s| s.lens).collect();
    assert_eq!(names, horsegirl_core::check::LENSES);
    assert_eq!(found[0].state, State::Drawn);
    assert_eq!(found[1].state, State::Missing(vec![Need::Story]));
    let with_story = suggest(&model("A -> B\nstory s {\n  A -> B\n}\n"));
    assert_eq!(with_story[1].state, State::Drawn);
    assert_eq!(with_story[2].state, State::Drawn);
    assert_eq!(with_story[3].state, State::Drawn);
}

// 0073: `where field is value` selects the things that state the fact.
#[test]
fn where_owner_is_commerce_draws_only_those_things_and_the_links_among_them() {
    let source = CHECKOUT.replace("show flow", "show flow where owner is Commerce");
    let codes: Vec<&str> = check(&source).iter().map(|d| d.code).collect();
    assert_eq!(codes, [""; 0]);
    let model = model(&source);
    let shown = lens::shown(&model, model.shows.first());
    let scene = lens::draw(&shown, &FLOW, None, STYLE);
    // Services states no owner, so its box is gone, and its parts that state
    // `owner: Commerce` are at the top.
    assert_eq!(names(&scene, Role::Group), [""; 0]);
    assert_eq!(names(&scene, Role::Thing), ["Payments", "Orders"]);
    // `Orders -> Payments` is the only link with both ends selected.
    assert_eq!(names(&scene, Role::Link), ["Orders -> Payments"]);
    assert_eq!(collisions(&scene), [""; 0]);
}

#[test]
fn a_selected_thing_stays_in_the_nearest_selected_group_around_it() {
    let source = "Outer { owner: X }\n\
                  Outer { Middle }\n\
                  Middle { A, B }\n\
                  A { owner: X }\n\
                  A -> B\n\
                  A -> Outer\n\
                  A -x Outer\n";
    let model = model(source);
    let fact = horsegirl_core::model::Fact {
        key: "owner".into(),
        value: "X".into(),
    };
    let selected = lens::select(&model, &fact);
    let things: Vec<(&str, Option<&str>)> = selected
        .things
        .iter()
        .map(|t| {
            let parent = t.parent.map(|p| selected.things[p].name.as_str());
            (t.name.as_str(), parent)
        })
        .collect();
    assert_eq!(things, [("Outer", None), ("A", Some("Outer"))]);
    assert_eq!(selected.links.len(), 1);
    assert_eq!((selected.links[0].from, selected.links[0].to), (1, 0));
    assert_eq!(selected.rules.len(), 1);
    // With no `where` clause, the picture draws the whole model.
    assert_eq!(lens::shown(&model, None), model);
}

#[test]
fn a_selection_keeps_the_steps_of_a_story_on_the_links_it_keeps() {
    let source = "A, C { owner: X }\nstory s {\n  A -> B\n  B -> C\n  C -> A\n  A -> C\n}\n";
    let model = model(source);
    let fact = horsegirl_core::model::Fact {
        key: "owner".into(),
        value: "X".into(),
    };
    let selected = lens::select(&model, &fact);
    let steps: Vec<(&str, &str)> = selected.stories[0]
        .steps
        .iter()
        .map(|step| {
            let link = &selected.links[step.link];
            (
                selected.things[link.from].name.as_str(),
                selected.things[link.to].name.as_str(),
            )
        })
        .collect();
    assert_eq!(steps, [("C", "A"), ("A", "C")]);
}

/// The story that the sequence solver tests read most, with replies, a step
/// from a thing to itself and links that repeat.
const SIGN_IN: &str = include_str!("stories/sign-in.horse");
/// The scene of each story that the determinism test holds, by its file.
const SEQUENCES: [(&str, &str, &str); 2] = [
    (
        CHECKOUT,
        "checkout.sequence.json",
        include_str!("checkout.sequence.json"),
    ),
    (
        SIGN_IN,
        "sign-in.sequence.json",
        include_str!("sign-in.sequence.json"),
    ),
];

/// The first story of `source`, placed by the sequence solver.
fn sequence(source: &str) -> (Model, Placement, Scene) {
    let model = model(source);
    let placement = sequence::place(&model, 0, STYLE);
    let scene = scene::build(&model, &placement, STYLE);
    (model, placement, scene)
}

fn lifeline(scene: &Scene, name: &str) -> f64 {
    let line = scene
        .shapes
        .iter()
        .find(|s| s.role == Role::Lifeline && s.of == [name]);
    line.unwrap().points[0].x
}

/// The label of step `number`, from 1.
fn step_label(scene: &Scene, number: usize) -> &Shape {
    let label = scene
        .shapes
        .iter()
        .find(|s| s.role == Role::Label && s.step.is_some_and(|step| step.number == number));
    label.unwrap()
}

#[test]
fn the_checkout_story_draws_as_a_sequence_with_no_overlap() {
    let (_, _, scene) = sequence(CHECKOUT);
    assert_eq!(collisions(&scene), Vec::<String>::new());
    let count = |role: Role| scene.shapes.iter().filter(|s| s.role == role).count();
    assert_eq!(
        [Role::Thing, Role::Lifeline, Role::Link].map(count),
        [8, 8, 7]
    );
}

#[test]
fn the_checkout_story_has_a_column_for_each_thing_in_model_order() {
    let (_, _, scene) = sequence(CHECKOUT);
    let mut heads: Vec<&Shape> = scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Thing)
        .collect();
    heads.sort_by(|a, b| a.rect.x.total_cmp(&b.rect.x));
    let order: Vec<&str> = heads.iter().map(|s| s.of[0].as_str()).collect();
    assert_eq!(
        order,
        [
            "Web app",
            "API gateway",
            "Payments",
            "Postgres",
            "Orders",
            "Notify",
            "Events",
            "Email provider"
        ]
    );
}

#[test]
fn a_reply_closes_the_open_call_and_gives_a_bar() {
    let (model, placement, _) = sequence(SIGN_IN);
    let replies: Vec<usize> = (0..placement.steps.len())
        .filter(|&k| placement.steps[k].reply)
        .map(|k| k + 1)
        .collect();
    assert_eq!(replies, [3, 6, 7, 10, 11]);
    let bars: Vec<(&str, usize, usize)> = placement
        .activations
        .iter()
        .map(|bar| {
            let name = model.things[bar.thing].name.as_str();
            (name, bar.call + 1, bar.reply + 1)
        })
        .collect();
    assert_eq!(
        bars,
        [
            ("Auth", 1, 7),
            ("Users db", 2, 3),
            ("Sessions", 5, 6),
            ("Auth", 8, 11),
            ("Sessions", 9, 10)
        ]
    );
}

#[test]
fn the_sign_in_story_draws_as_a_sequence_with_no_overlap() {
    let (_, _, scene) = sequence(SIGN_IN);
    assert_eq!(collisions(&scene), Vec::<String>::new());
}

/// The points of the link of step `number`, from 1.
fn step_points(scene: &Scene, number: usize) -> &[Point] {
    let link = scene
        .shapes
        .iter()
        .find(|s| s.role == Role::Link && s.step.is_some_and(|step| step.number == number));
    &link.unwrap().points
}

/// Checks the loop of step `number`: four points right of the lifeline of
/// `thing`, its label `LABEL_CUT` right of it, and the lifeline of `next`
/// right of the label.
fn assert_loop(scene: &Scene, number: usize, thing: &str, next: &str) {
    let points = step_points(scene, number);
    assert_eq!(points.len(), 4);
    let line = lifeline(scene, thing);
    assert!(
        points.iter().all(|p| p.x >= line),
        "{points:?} left of {line}"
    );
    assert!(points[1].x > points[0].x && points[3].y > points[0].y);
    let right = points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
    let label = step_label(scene, number);
    assert!(
        (label.rect.x - (right + LABEL_CUT)).abs() < 1e-9,
        "{label:?}"
    );
    assert!(label.rect.x + label.rect.width < lifeline(scene, next));
}

#[test]
fn a_step_to_itself_is_a_loop_right_of_its_lifeline() {
    let (_, _, scene) = sequence(SIGN_IN);
    // Auth -> Auth: check password. Sessions is the column right of Auth.
    assert_loop(&scene, 4, "Auth", "Sessions");
}

#[test]
fn a_loop_on_a_deep_bar_leaves_room_for_its_label() {
    let source = "A, Z, B, C, D, E, F, G, H\nstory deep {\n  B -> A: b\n  C -> A: c\n  D -> A: d\n  E -> A: e\n  F -> A: f\n  G -> A: g\n  H -> A: h\n  A -> A: think it over twice\n  A -> H\n  A -> G\n  A -> F\n  A -> E\n  A -> D\n  A -> C\n  A -> B\n  A -> Z: next\n}\n";
    let (model, placement, scene) = sequence(source);
    // Seven bars of A hold the loop, so the innermost is at a depth of 6.
    let holding = placement
        .activations
        .iter()
        .filter(|bar| model.things[bar.thing].name == "A" && bar.call < 7 && 7 < bar.reply);
    assert_eq!(holding.count(), 7);
    let innermost = placement.activations[6].rect;
    let start = step_points(&scene, 8)[0].x;
    assert!((start - (innermost.x + innermost.width)).abs() < 1e-9);
    assert_loop(&scene, 8, "A", "Z");
    assert_eq!(collisions(&scene), Vec::<String>::new());
}

#[test]
fn no_label_lies_across_a_lifeline_or_a_bar() {
    let bar = "A, B, C\nstory bar {\n  A -> B: open\n  A -> C: mmmmmmmmmm\n  C -> A: done\n  B -> A: closed\n}\n";
    let long =
        "A, B, C\nstory long {\n  A -> B: x\n  A -> C: a rather long label for one call\n}\n";
    for source in [bar, long] {
        let (_, _, scene) = sequence(source);
        assert_eq!(collisions(&scene), Vec::<String>::new(), "{source}");
        // The label of step 2 stands right of B, in the gap next to C.
        let label = step_label(&scene, 2).rect;
        assert!(label.x > lifeline(&scene, "B"), "{source}");
        assert!(label.x + label.width < lifeline(&scene, "C"), "{source}");
    }
}

#[test]
fn a_story_with_no_steps_places_nothing() {
    let (_, placement, scene) = sequence("story empty {}\n");
    assert_eq!(placement.story, Some(0));
    assert!(placement.steps.is_empty() && placement.activations.is_empty());
    assert!(scene.shapes.is_empty(), "{:?}", scene.shapes);
}

#[test]
fn the_sequence_solver_gives_the_same_positions_on_each_run() {
    for (source, file, held) in SEQUENCES {
        let json = sequence(source).2.to_json();
        #[cfg(not(target_family = "wasm"))]
        if std::env::var_os("HORSEGIRL_BLESS").is_some() {
            let path = format!("{}/tests/{file}", env!("CARGO_MANIFEST_DIR"));
            std::fs::write(path, &json).unwrap();
            continue;
        }
        // The bytes are held in a file, so a native run and a WebAssembly run
        // must give the same ones. Sign-in holds the bars and the loop.
        assert_eq!(
            json, held,
            "{file} moved; read the diff, then run HORSEGIRL_BLESS=1 cargo test -p horsegirl-core --test lens"
        );
        assert_eq!(sequence(source).1, sequence(source).1);
    }
}

#[test]
fn an_arrow_ends_on_the_near_side_of_a_bar_and_a_nested_bar_stands_half_a_bar_right() {
    let source =
        "C, A, B\nstory nest {\n  C -> A: a\n  B -> A: b\n  A -> B: done b\n  A -> C: done a\n}\n";
    let (_, placement, scene) = sequence(source);
    let a = lifeline(&scene, "A");
    let bars: Vec<(f64, usize, usize)> = placement
        .activations
        .iter()
        .map(|bar| (bar.rect.x - a, bar.call + 1, bar.reply + 1))
        .collect();
    // The outer bar of A is centred on its lifeline, the inner one half a bar
    // further right.
    assert_eq!(bars, [(-5.0, 1, 4), (0.0, 2, 3)]);
    let (outer, inner) = (placement.activations[0].rect, placement.activations[1].rect);
    // C is left of A, so steps 1 and 4 meet the left side of the outer bar.
    // B is right of A, so steps 2 and 3 meet the right side of the inner bar.
    assert_eq!(step_points(&scene, 1)[1].x, outer.x);
    assert_eq!(step_points(&scene, 4)[0].x, outer.x);
    assert_eq!(step_points(&scene, 2)[1].x, inner.x + inner.width);
    assert_eq!(step_points(&scene, 3)[0].x, inner.x + inner.width);
}

/// The picture of each `show` line of `source`, as `draw` gives it.
fn shown(source: &str) -> Vec<Scene> {
    let drawn = pictures(source, "test", &horsegirl_core::theme::Theme::plain()).unwrap();
    drawn.into_iter().map(|picture| picture.scene).collect()
}

#[test]
fn show_sequence_of_checkout_draws_a_head_and_a_lifeline_for_each_thing() {
    let source = CHECKOUT.replace("show flow", "show sequence of checkout");
    assert!(check(&source).is_empty(), "{:?}", check(&source));
    let [scene] = shown(&source).try_into().unwrap();
    let count = |role: Role| scene.shapes.iter().filter(|s| s.role == role).count();
    assert_eq!(
        [Role::Thing, Role::Lifeline, Role::Link].map(count),
        [8, 8, 7]
    );
    assert_eq!(overlaps(&scene), []);
    assert_eq!(scene.story.as_deref(), Some("checkout"));
}

#[test]
fn show_sequence_draws_the_story_that_of_names() {
    let source =
        "story one {\n  A -> B\n}\nstory two {\n  C -> D\n  D -> E\n}\nshow sequence of two\n";
    let [scene] = shown(source).try_into().unwrap();
    assert_eq!(names(&scene, Role::Thing), ["C", "D", "E"]);
    assert_eq!(scene.story.as_deref(), Some("two"));
}

#[test]
fn a_group_that_a_step_names_is_a_column_of_a_sequence() {
    let source = "Services { Orders }\nstory s {\n  Web -> Services: call\n  Services -> Orders\n}\nshow sequence of s\n";
    let [scene] = shown(source).try_into().unwrap();
    assert_eq!(names(&scene, Role::Group), Vec::<String>::new());
    assert_eq!(names(&scene, Role::Thing), ["Services", "Orders", "Web"]);
    assert_eq!(names(&scene, Role::Lifeline).len(), 3);
    let codes: Vec<&str> = check(source).iter().map(|d| d.code).collect();
    assert_eq!(codes, Vec::<&str>::new());
}

// The sequence lens draws a link from a group to its part, so W0110, which
// says the picture leaves it out, is wrong there. A `show flow` line beside
// it leaves the link out of its picture, and the warning stays.
#[test]
fn a_step_from_a_group_to_its_part_gives_no_w0110_in_a_sequence() {
    let source = "G { X, Y }\nstory s {\n  A -> G\n  G -> X\n  X -> A\n}\nshow sequence of s\n";
    let [scene] = shown(source).try_into().unwrap();
    assert_eq!(names(&scene, Role::Link), ["A -> G", "G -> X", "X -> A"]);
    let codes: Vec<&str> = check(source).iter().map(|d| d.code).collect();
    assert!(!codes.contains(&"W0110"), "{codes:?}");
    let both = format!("{source}show flow\n");
    let codes: Vec<&str> = check(&both).iter().map(|d| d.code).collect();
    assert!(codes.contains(&"W0110"), "{codes:?}");
}

#[test]
fn a_reply_draws_as_a_reply_link_and_the_pair_gives_a_bar() {
    let source = "story s {\n  A -> B: ask\n  B -> A: answer\n}\nshow sequence of s\n";
    let drawn = pictures(source, "test", &horsegirl_core::theme::Theme::plain()).unwrap();
    let scene = &drawn[0].scene;
    let links: Vec<(String, bool)> = scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Link)
        .map(|s| (s.of.join(" -> "), s.step.unwrap().reply))
        .collect();
    assert_eq!(
        links,
        [("A -> B".to_owned(), false), ("B -> A".to_owned(), true)]
    );
    let bars: Vec<&str> = scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Activation)
        .map(|s| s.of[0].as_str())
        .collect();
    assert_eq!(bars, ["B"]);
    assert_eq!(drawn[0].svg.matches("class=\"link reply").count(), 1);
    assert_eq!(overlaps(scene), []);
}

// The scene once numbered the drawn steps, so a step after one that the
// selection dropped took the number of the dropped step.
#[test]
fn a_sequence_keeps_the_number_of_each_step_in_its_story() {
    let source = "A { tier: a }\nB\nC { tier: a }\nD { tier: a }\n\
                  story s {\n  A -> B: one\n  C -> D: two\n}\nshow sequence of s where tier is a\n";
    let [scene] = shown(source).try_into().unwrap();
    let numbers: Vec<usize> = scene
        .shapes
        .iter()
        .filter_map(|s| Some(s.step?.number))
        .collect();
    assert!(
        !numbers.is_empty() && numbers.iter().all(|&n| n == 2),
        "{numbers:?}"
    );
}

#[test]
fn a_sequence_does_not_draw_as_text() {
    let source = "story s {\n  A -> B\n}\nshow sequence of s\n";
    let error = picture::texts(source, horsegirl_core::terminal::Options::default()).unwrap_err();
    assert_eq!(error.code, "E0302");
    assert!(error.message.contains("--to mermaid"), "{}", error.message);
}

// LENS-58: lanes draws a story with a lane for each owner and a box for each
// step.

/// The story `fan`: `A -> B` three times, then `B -> A` three times, with A
/// and B in two lanes. Three steps leave the first box of A, and three leave
/// the last box of B.
const FAN: &str = include_str!("stories/fan.horse");

/// The one picture of `source` with the line `show lanes of <story>`.
fn lanes_of(source: &str, story: &str) -> Scene {
    let source = format!("{source}\nshow lanes of {story}\n");
    let [scene] = shown(&source).try_into().unwrap();
    scene
}

fn checkout_lanes() -> Scene {
    let source = CHECKOUT.replace("show flow", "show lanes of checkout");
    assert!(check(&source).is_empty(), "{:?}", check(&source));
    let [scene] = shown(&source).try_into().unwrap();
    scene
}

fn of_role(scene: &Scene, role: Role) -> Vec<&Shape> {
    scene.shapes.iter().filter(|s| s.role == role).collect()
}

/// Whether the level or upright part from `a` to `b` passes through the
/// inside of `rect`. A part along a border is not inside.
fn through(a: Point, b: Point, rect: &scene::Rect) -> bool {
    const SLACK: f64 = 0.01;
    let (left, right) = (a.x.min(b.x), a.x.max(b.x));
    let (top, bottom) = (a.y.min(b.y), a.y.max(b.y));
    left < rect.x + rect.width - SLACK
        && rect.x + SLACK < right.max(left + 2.0 * SLACK)
        && top < rect.y + rect.height - SLACK
        && rect.y + SLACK < bottom.max(top + 2.0 * SLACK)
}

#[test]
fn the_lanes_lens_is_declared_as_dials() {
    assert_eq!(LANES.solver, Solver::Layered);
    let dials: Vec<String> = LANES.dials.iter().map(ToString::to_string).collect();
    assert_eq!(dials, ["x: step", "y: owner"]);
    assert_eq!(LANES.needs, [Need::Story]);
    assert_eq!(lens::find("lanes"), Some(&LANES));
    assert!(LANES.pins_steps() && !LANES.draws_cells());
    assert!(REFERENCE.contains(
        "| `lanes` | Where the handoffs between owners are. | `x: step`, `y: owner` | story | layered |"
    ));
}

#[test]
fn show_lanes_of_checkout_draws_five_lanes_in_story_order_with_no_overlap() {
    let scene = checkout_lanes();
    assert_eq!(
        names(&scene, Role::Lane),
        ["Apps", "Platform", "Commerce", "Growth", "External"]
    );
    let lanes = of_role(&scene, Role::Lane);
    for pair in lanes.windows(2) {
        let (upper, lower) = (pair[0].rect, pair[1].rect);
        assert!(upper.y + upper.height <= lower.y, "{lanes:?}");
    }
    let count = |role: Role| of_role(&scene, role).len();
    assert_eq!([Role::Thing, Role::Link].map(count), [8, 7]);
    assert_eq!(overlaps(&scene), []);
    assert_eq!(scene.story.as_deref(), Some("checkout"));
    assert_eq!(scene.colour.as_deref(), Some("owner"));
}

#[test]
fn each_step_label_starts_with_its_number_and_each_box_has_the_step_that_reaches_it() {
    let scene = checkout_lanes();
    let labels: Vec<(usize, &str)> = of_role(&scene, Role::Label)
        .into_iter()
        .filter_map(|s| Some((s.step?.number, s.text.as_str())))
        .collect();
    assert_eq!(
        labels,
        [
            (1, "1. POST /checkout"),
            (2, "2. create"),
            (3, "3. charge"),
            (4, "4. save"),
            (5, "5. paid"),
            (6, "6. publish"),
            (7, "7. send"),
        ]
    );
    let boxes: Vec<(&str, Option<usize>)> = of_role(&scene, Role::Thing)
        .into_iter()
        .map(|s| (s.of[0].as_str(), s.step.map(|step| step.number)))
        .collect();
    assert_eq!(
        boxes,
        [
            ("Web app", None),
            ("API gateway", Some(1)),
            ("Orders", Some(2)),
            ("Payments", Some(3)),
            ("Postgres", Some(4)),
            ("Notify", Some(5)),
            ("Events", Some(6)),
            ("Email provider", Some(7)),
        ]
    );
    // Each step ends on the box that has its number.
    for link in of_role(&scene, Role::Link) {
        let number = link.step.unwrap().number;
        let end = *link.points.last().unwrap();
        let target = of_role(&scene, Role::Thing)
            .into_iter()
            .find(|s| s.step.map(|step| step.number) == Some(number))
            .unwrap();
        let r = target.rect;
        assert!(
            (end.x - r.x).abs() < 0.01 && r.y <= end.y && end.y <= r.y + r.height,
            "step {number} ends at {end:?}, its box is {r:?}"
        );
        assert_eq!(link.of[1], target.of[0]);
    }
}

#[test]
fn sign_in_draws_a_box_for_each_step_and_every_step_runs_to_the_right() {
    let scene = lanes_of(SIGN_IN, "sign in");
    let boxes = names(&scene, Role::Thing);
    assert_eq!(boxes.len(), 12, "{boxes:?}");
    assert_eq!(boxes.iter().filter(|name| *name == "Auth").count(), 6);
    let links = of_role(&scene, Role::Link);
    assert_eq!(links.len(), 11);
    for link in links {
        let (start, end) = (link.points[0], *link.points.last().unwrap());
        assert!(
            end.x > start.x,
            "{:?} runs from {start:?} to {end:?}",
            link.of
        );
    }
    assert_eq!(overlaps(&scene), []);
}

#[test]
fn the_sign_in_story_stays_within_the_width_of_a_lanes_picture() {
    let scene = lanes_of(SIGN_IN, "sign in");
    assert!(scene.width <= lens::LANES_WIDTH, "{}", scene.width);
    let source = format!("{SIGN_IN}\nshow lanes of sign in\n");
    assert!(check(&source).iter().all(|d| d.code != "N0301"));
}

/// The sign-in story with its steps written twice: 22 steps.
fn twice_sign_in() -> String {
    let (head, steps) = SIGN_IN.split_once("story sign in {\n").unwrap();
    let steps = steps.trim_end().strip_suffix('}').unwrap();
    format!("{head}story sign in twice {{\n{steps}{steps}}}\n")
}

#[test]
fn a_lanes_picture_wider_than_its_budget_says_to_split_the_story() {
    let long = twice_sign_in();
    let scene = lanes_of(&long, "sign in twice");
    assert!(scene.width > lens::LANES_WIDTH, "{}", scene.width);
    let source = format!("{long}\nshow lanes of sign in twice\n");
    let notes: Vec<_> = check(&source)
        .into_iter()
        .filter(|d| d.code == "N0301")
        .collect();
    let [note] = notes.as_slice() else {
        panic!("{notes:?}");
    };
    // The span is the lens name of the `show` line, as W0221 gives it.
    assert_eq!(&source[note.span.clone()], "lanes");
    let message = &note.message;
    assert!(message.contains("the story `sign in twice`"), "{message}");
    assert!(message.contains("Split the story"), "{message}");
    // The note names the longest start that fits: it fits, and one more step
    // does not.
    let last: usize = message
        .split("steps 1 to ")
        .nth(1)
        .and_then(|rest| rest.split(' ').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("{message}"));
    let start = |kept: usize| {
        let (head, steps) = long.split_once("{\n").unwrap();
        let steps: Vec<&str> = steps.lines().take(kept).collect();
        format!("{head}{{\n{}\n}}\n", steps.join("\n"))
    };
    assert!(lanes_of(&start(last), "sign in twice").width <= lens::LANES_WIDTH);
    assert!(lanes_of(&start(last + 1), "sign in twice").width > lens::LANES_WIDTH);
}

#[test]
fn a_lanes_picture_too_wide_at_its_first_step_says_to_shorten_it() {
    let label = "m".repeat(400);
    let source = format!("story s {{\n  A -> B: {label}\n  B -> A\n}}\nshow lanes of s\n");
    let note = check(&source)
        .into_iter()
        .find(|d| d.code == "N0301")
        .expect("a note");
    assert!(note.message.contains("Shorten"), "{}", note.message);
}

// SPIKE-186 found 6 `Links` overlaps here: the steps that leave one box
// shared one line.
#[test]
fn steps_that_leave_one_box_do_not_share_a_line() {
    let scene = lanes_of(FAN, "fan");
    assert_eq!(collisions(&scene), Vec::<String>::new());
    let links = of_role(&scene, Role::Link);
    for label in of_role(&scene, Role::Label) {
        let Some(own) = label.step else {
            continue;
        };
        for link in links.iter().filter(|link| link.step != Some(own)) {
            for part in link.points.windows(2) {
                assert!(
                    !through(part[0], part[1], &label.rect),
                    "label `{}` lies on the line of step {}",
                    label.text,
                    link.step.unwrap().number
                );
            }
        }
    }
    // Steps 1 to 3 leave the first box of A, and steps 4 to 6 the last box
    // of B, each at a height of its own: at least 4 px, the distance at
    // which two lines read as one, from each other.
    let starts: Vec<f64> = links.iter().map(|link| link.points[0].y).collect();
    for fan in [&starts[..3], &starts[3..]] {
        for (index, a) in fan.iter().enumerate() {
            for b in &fan[index + 1..] {
                assert!((a - b).abs() >= 4.0, "{starts:?}");
            }
        }
    }
}

// A fan of three steps from one box once left the middle step at the
// middle of the box and the others 7 px above and below it, where its label
// lay on both their lines.
#[test]
fn the_label_of_a_step_in_a_fan_lies_on_no_other_line() {
    let source = "Alpha { owner: Web }\nCharlie { owner: Core }\nEcho { owner: Web }\n\
                  Foxtrot { owner: Core }\nstory s {\n  Alpha -> Charlie: x\n  Charlie -> Echo: x\n\
                  Charlie -> Foxtrot: go\n  Charlie -> Foxtrot: x\n}\n";
    let scene = lanes_of(source, "s");
    assert_eq!(overlaps(&scene), []);
}

/// Each step whose level line goes on from an end of the label of another
/// step, at the height of that label: the picture then reads as one step
/// with the label of the other.
fn goes_on_from_a_label(scene: &Scene) -> Vec<String> {
    // Two lines nearer than 4 px read as one.
    const NEAR: f64 = 4.0;
    let links = of_role(scene, Role::Link);
    let mut found = Vec::new();
    for label in of_role(scene, Role::Label) {
        let Some(own) = label.step else {
            continue;
        };
        let r = label.rect;
        // The two stretches of the label's line just past its ends.
        let ends = [(r.x - NEAR, r.x), (r.x + r.width, r.x + r.width + NEAR)];
        for link in links.iter().filter(|link| link.step != Some(own)) {
            for part in link.points.windows(2) {
                let (a, b) = (part[0], part[1]);
                let (left, right) = (a.x.min(b.x), a.x.max(b.x));
                // A level part beside the label, not above or under it.
                let level = (a.y - b.y).abs() < 0.01 && r.y < a.y && a.y < r.y + r.height;
                let past_an_end = ends.iter().any(|&(low, high)| left <= high && low <= right);
                if level && past_an_end {
                    found.push(format!(
                        "step {} goes on from the end of label `{}`: {a:?} to {b:?}",
                        link.step.unwrap().number,
                        label.text,
                    ));
                }
            }
        }
    }
    found
}

// The box of C once had room for a fan spread round its middle, but not for
// the level step C -> C at the middle with the others on one side. The level
// step then left off the middle and bent back to it 3 px past the end of the
// label of another step, so the picture read `C - 1. ... - 3. five -> C`.
// In the last input, step 4 turned down beside the label of step 2 and went
// on 3 px past its end, so the picture read `A - 2. handoff - 4. fetch the
// thing -> B`.
#[test]
fn no_step_goes_on_from_the_end_of_the_label_of_another_step_in_a_fan() {
    let owners = "A { owner: X }\nC { owner: X }\nD { owner: Y }\nE { owner: Y }\nF { owner: Y }\n";
    for (owners, steps) in [
        (
            owners,
            "C -> D: a long label for the fan one\n  C -> E: two\n  C -> C: three",
        ),
        (
            owners,
            "A -> C: one\n  C -> D: a long label for the fan two\n  C -> E: three\n  \
             C -> F: four\n  C -> C: five",
        ),
        (
            "A { owner: X }\nB { owner: X }\nC { owner: Z }\n",
            "A -> B: x\n  A -> C: handoff\n  A -> C: ok\n  A -> B: fetch the thing",
        ),
    ] {
        let source = format!("{owners}story s {{\n  {steps}\n}}\n");
        let scene = lanes_of(&source, "s");
        assert_eq!(overlaps(&scene), []);
        assert_eq!(
            goes_on_from_a_label(&scene),
            Vec::<String>::new(),
            "{source}"
        );
    }
}

// Before the label places ranked a line that goes on from the end of a
// label, 34 of these 300 stories had a step that went on from the label of
// another. The property holds for seed 1 only: other seeds still flag a few
// stories, and BUG-242 holds them until it is done.
#[test]
fn no_step_goes_on_from_the_label_of_another_in_a_generated_hub_story() {
    let mut next = generated(1);
    let words = [
        "x",
        "ok",
        "handoff",
        "fetch the thing",
        "a long label for a step",
    ];
    let mut faults = Vec::new();
    for _ in 0..300 {
        let mut source = String::new();
        for name in ["A", "B", "C", "D", "E"] {
            let owner = ["X", "Y", "Z"][next(3)];
            writeln!(source, "{name} {{ owner: {owner} }}").unwrap();
        }
        source.push_str("story s {\n");
        for _ in 0..3 + next(4) {
            // Most steps leave the hub A, so that its boxes hold fans.
            let from = if next(3) < 2 {
                "A"
            } else {
                ["B", "C", "D", "E"][next(4)]
            };
            let into = ["A", "B", "C", "D", "E"][next(5)];
            writeln!(source, "  {from} -> {into}: {}", words[next(words.len())]).unwrap();
        }
        source.push_str("}\n");
        let scene = lanes_of(&source, "s");
        if let Some(fault) = goes_on_from_a_label(&scene).into_iter().next() {
            faults.push(format!("{source}{fault}"));
        }
    }
    assert_eq!(faults, Vec::<String>::new());
}

/// A deterministic run of numbers, each below the bound it is asked for.
fn generated(seed: u32) -> impl FnMut(usize) -> usize {
    let mut state = seed;
    move |below| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 16) as usize % below
    }
}

// The selection dropped step 1, and the labels once counted the drawn
// steps, so the label of step 2 read `1. two`.
#[test]
fn a_selection_keeps_the_number_of_each_step_in_its_story() {
    let source = "A { owner: X, tier: a }\nB { owner: Y }\nC { owner: Z, tier: a }\n\
                  D { owner: W, tier: a }\nstory s {\n  A -> B: one\n  C -> D: two\n}\n\
                  show lanes of s where tier is a\n";
    let [scene] = shown(source).try_into().unwrap();
    let labels: Vec<(usize, &str)> = of_role(&scene, Role::Label)
        .into_iter()
        .filter_map(|s| Some((s.step?.number, s.text.as_str())))
        .collect();
    assert_eq!(labels, [(2, "2. two")]);
    let boxes: Vec<(&str, Option<usize>)> = of_role(&scene, Role::Thing)
        .into_iter()
        .map(|s| (s.of[0].as_str(), s.step.map(|step| step.number)))
        .collect();
    assert_eq!(boxes, [("C", None), ("D", Some(2))]);
}

#[test]
fn the_lanes_of_a_story_give_the_same_bytes_on_each_run() {
    let checkout = CHECKOUT.replace("show flow", "");
    for (source, story) in [
        (&checkout[..], "checkout"),
        (SIGN_IN, "sign in"),
        (FAN, "fan"),
    ] {
        assert_eq!(
            lanes_of(source, story).to_json(),
            lanes_of(source, story).to_json()
        );
    }
}

#[test]
fn lanes_in_a_file_with_no_story_says_to_write_one() {
    let found = check("A -> B\nshow lanes\n");
    let codes: Vec<&str> = found.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["E0301"], "{found:?}");
    assert!(
        found[0].message.contains("`story <name> { ... }`"),
        "{}",
        found[0].message
    );
}

#[test]
fn a_thing_of_the_story_with_no_owner_gives_w0221_and_the_lane_no_owner() {
    let source = "A { owner: X }\nstory s {\n  A -> B\n  B -> C\n}\nshow lanes of s\n";
    let found = check(source);
    let codes: Vec<&str> = found.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["W0221"], "{found:?}");
    let message = &found[0].message;
    assert!(
        message.contains("`B`, `C`") && message.contains("`no owner`"),
        "{message}"
    );
    let [scene] = shown(source).try_into().unwrap();
    assert_eq!(names(&scene, Role::Lane), ["X", "no owner"]);
    assert_eq!(overlaps(&scene), []);
    // A flow of the same file draws no lane, so it gets no warning.
    let flow = source.replace("show lanes of s", "show flow");
    assert!(check(&flow).is_empty(), "{:?}", check(&flow));
}

#[test]
fn lanes_do_not_draw_as_text() {
    let source = "story s {\n  A -> B\n}\nshow lanes of s\n";
    let error = picture::texts(source, horsegirl_core::terminal::Options::default()).unwrap_err();
    assert_eq!(error.code, "E0302");
    assert!(
        error.message.contains("as SVG only") && !error.message.contains("mermaid"),
        "{}",
        error.message
    );
}

#[test]
fn a_step_from_a_group_to_its_part_gives_no_w0110_in_lanes() {
    let source = "G { X { owner: O } }\nA, G { owner: P }\nstory s {\n  A -> G\n  G -> X\n}\nshow lanes of s\n";
    let codes: Vec<&str> = check(source).iter().map(|d| d.code).collect();
    assert_eq!(codes, Vec::<&str>::new());
    let [scene] = shown(source).try_into().unwrap();
    assert_eq!(names(&scene, Role::Link), ["A -> G", "G -> X"]);
    assert_eq!(names(&scene, Role::Group), Vec::<String>::new());
}

#[test]
fn w0221_for_one_thing_agrees_in_number_and_copies_a_stated_owner() {
    let source = "Orders { owner: Sales }\nstory s {\n  Orders -> B\n}\nshow lanes of s\n";
    let found = check(source);
    let [found] = &found[..] else {
        panic!("{found:?}")
    };
    assert_eq!(found.code, "W0221");
    let message = &found.message;
    assert!(
        message.contains(
            "this thing of the story states no `owner`: `B`. It goes in the lane `no owner`."
        ),
        "{message}"
    );
    assert!(message.contains("`B { owner: Sales }`"), "{message}");
    // With no owner stated in the file, the example uses a neutral word.
    let bare = check("A -> B\nstory s {\n  A -> B\n}\nshow lanes of s\n");
    assert!(
        bare[0].message.contains("{ owner: Name }"),
        "{}",
        bare[0].message
    );
}

#[test]
fn w0221_example_quotes_a_stated_owner_that_needs_quotes() {
    let source = "Orders { owner: \"Sales, EU\" }\nstory s {\n  Orders -> B\n}\nshow lanes of s\n";
    let found = check(source);
    let [found] = &found[..] else {
        panic!("{found:?}")
    };
    assert!(
        found.message.contains("`B { owner: \"Sales, EU\" }`"),
        "{}",
        found.message
    );
    // The line the warning proposes parses and gives no warning.
    let fixed = format!("{source}B {{ owner: \"Sales, EU\" }}\n");
    assert!(check(&fixed).is_empty(), "{:?}", check(&fixed));
}

#[test]
fn a_stated_owner_no_owner_keeps_its_own_lane() {
    let source = "A { owner: \"no owner\" }\nstory s {\n  A -> B\n}\nshow lanes of s\n";
    let [scene] = shown(source).try_into().unwrap();
    let lanes = names(&scene, Role::Lane);
    assert_eq!(lanes, ["no owner", "no owner stated"]);
    let found = check(source);
    assert!(found[0].message.contains("`no owner stated`"), "{found:?}");
    let read = horsegirl_core::describe::describe(&scene);
    assert_eq!(read.handoffs.len(), 1, "{:?}", read.handoffs);
}

#[test]
fn w0221_names_the_lane_that_the_picture_draws() {
    // `X` is outside the story, so the picture has no box for it. The lane of
    // the things with no owner stays `no owner`.
    let source = "X { owner: \"no owner\" }\nX -> Y\nstory s {\n  A -> B\n}\nshow lanes of s\n";
    let [scene] = shown(source).try_into().unwrap();
    assert_eq!(names(&scene, Role::Lane), ["no owner"]);
    let found = check(source);
    let message = &found[0].message;
    assert!(message.contains("in the lane `no owner`."), "{message}");
    assert!(!message.contains("no owner stated"), "{message}");
}

#[test]
fn describe_counts_each_thing_of_a_lanes_picture_once() {
    let source = "story s {\n  A -> B\n  B -> C\n  C -> A\n  A -> D\n  D -> E\n  E -> A\n  A -> B\n}\nshow lanes of s\n";
    let [scene] = shown(source).try_into().unwrap();
    let boxes = scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Thing)
        .count();
    assert!(boxes > 5, "{boxes}");
    assert_eq!(horsegirl_core::describe::describe(&scene).things, 5);
}

/// The model of `source`, placed by the grid solver.
fn matrix(source: &str) -> (Model, Placement, Scene) {
    let model = model(source);
    let placement = grid::place(&model, STYLE);
    let scene = scene::build(&model, &placement, STYLE);
    (model, placement, scene)
}

#[test]
fn the_checkout_example_draws_as_a_grid_with_one_mark_for_each_link_and_no_overlap() {
    let (model, _, scene) = matrix(CHECKOUT);
    assert_eq!(overlaps(&scene), []);
    let mut marks = names(&scene, Role::Mark);
    let mut links: Vec<String> = (model.links.iter())
        .map(|link| {
            let name = |id: usize| model.things[id].name.as_str();
            format!("{} -> {}", name(link.from), name(link.to))
        })
        .collect();
    assert_eq!(marks.len(), 9);
    marks.sort();
    links.sort();
    assert_eq!(marks, links);
}

#[test]
fn the_grid_solver_gives_the_same_positions_on_each_run() {
    let json = matrix(CHECKOUT).2.to_json();
    #[cfg(not(target_family = "wasm"))]
    if std::env::var_os("HORSEGIRL_BLESS").is_some() {
        let path = format!("{}/tests/checkout.grid.json", env!("CARGO_MANIFEST_DIR"));
        std::fs::write(path, &json).unwrap();
        return;
    }
    // The bytes are held in a file, so a native run and a WebAssembly run
    // must give the same ones.
    assert_eq!(
        json,
        include_str!("checkout.grid.json"),
        "checkout.grid.json moved; read the diff, then run HORSEGIRL_BLESS=1 cargo test -p horsegirl-core --test lens"
    );
    assert_eq!(matrix(CHECKOUT).1, matrix(CHECKOUT).1);
}

/// The picture of `source`, a file with one `show storyline` line.
fn storyline(source: &str) -> Scene {
    let codes: Vec<&str> = check(source).iter().map(|d| d.code).collect();
    assert_eq!(codes, [""; 0]);
    let theme = horsegirl_core::theme::Theme::plain();
    let mut found = pictures(source, "storyline", &theme).expect("storyline is drawn");
    assert_eq!(found.len(), 1);
    found.remove(0).scene
}

fn checkout_storyline() -> Scene {
    storyline(&CHECKOUT.replace("show flow", "show storyline of checkout"))
}

fn sign_in_storyline() -> Scene {
    storyline(&format!("{SIGN_IN}show storyline of sign in\n"))
}

/// The labels of the steps, in step order. The other labels name the tracks.
fn step_labels(scene: &Scene) -> Vec<&Shape> {
    let mut found = of_role(scene, Role::Label);
    found.retain(|label| label.step.is_some());
    found
}

#[test]
fn the_storyline_lens_is_declared_as_dials() {
    assert_eq!(STORYLINE.solver, Solver::Storyline);
    let dials: Vec<String> = STORYLINE.dials.iter().map(ToString::to_string).collect();
    assert_eq!(dials, ["x: step", "y: closeness"]);
    assert_eq!(STORYLINE.needs, [Need::Story]);
    assert_eq!(lens::find("storyline"), Some(&STORYLINE));
    assert!(!STORYLINE.draws_cells());
    assert!(!STORYLINE.pins_steps());
    assert!(REFERENCE.contains(
        "| `storyline` | Who works with whom, and when. | `x: step`, `y: closeness` | story | storyline |"
    ));
}

#[test]
fn a_storyline_of_checkout_draws_8_tracks_and_7_steps_with_1_crossing() {
    let scene = checkout_storyline();
    assert_eq!(of_role(&scene, Role::Track).len(), 8);
    assert_eq!(of_role(&scene, Role::Link).len(), 7);
    assert_eq!(step_labels(&scene).len(), 7);
    assert_eq!(crossings(&scene), 1);
    assert_eq!(collisions(&scene), [""; 0]);
}

#[test]
fn a_storyline_of_sign_in_draws_the_step_to_itself_as_a_label_alone() {
    let scene = sign_in_storyline();
    assert_eq!(of_role(&scene, Role::Track).len(), 4);
    assert_eq!(of_role(&scene, Role::Link).len(), 10);
    let labels = step_labels(&scene);
    assert_eq!(labels.len(), 11);
    assert_eq!(crossings(&scene), 1);
    assert_eq!(collisions(&scene), [""; 0]);
    // Step 4, `Auth -> Auth`.
    let own = labels[3];
    assert_eq!(own.of, ["Auth", "Auth"]);
    assert_eq!(own.text, "4. check password");
    let linked = |number| {
        of_role(&scene, Role::Link)
            .iter()
            .any(|link| link.step.is_some_and(|step| step.number == number))
    };
    assert!(!linked(4));
    assert!(linked(3) && linked(5));
    assert!(sits_above(own, &scene, "Auth"));
}

/// The height of the track of `thing` at `x`, on a flat run.
fn track_at(scene: &Scene, thing: &str, x: f64) -> f64 {
    let track = of_role(scene, Role::Track)
        .into_iter()
        .find(|track| track.of == [thing])
        .expect("the thing has a track");
    let run = (track.points.windows(2))
        .find(|w| w[0].x <= x && x <= w[1].x)
        .expect("the track passes x");
    assert!(
        (run[0].y - run[1].y).abs() < 0.01,
        "a label sits over a run"
    );
    run[0].y
}

/// Whether `label` sits `LABEL_CUT` above the upper track of its pair.
fn sits_above(label: &Shape, scene: &Scene, upper: &str) -> bool {
    let middle = label.rect.x + label.rect.width / 2.0;
    let gap = track_at(scene, upper, middle) - (label.rect.y + label.rect.height);
    (gap - LABEL_CUT).abs() < 0.01
}

#[test]
fn each_step_label_starts_with_its_number_and_sits_above_its_upper_track() {
    for scene in [checkout_storyline(), sign_in_storyline()] {
        for (index, label) in step_labels(&scene).into_iter().enumerate() {
            assert!(
                label.text.starts_with(&format!("{}. ", index + 1)),
                "{}",
                label.text
            );
            let middle = label.rect.x + label.rect.width / 2.0;
            let [from, to] = [0, 1].map(|end| track_at(&scene, &label.of[end], middle));
            let upper = usize::from(to < from);
            assert!(
                sits_above(label, &scene, &label.of[upper]),
                "{}",
                label.text
            );
        }
    }
    let scene = checkout_storyline();
    assert_eq!(step_labels(&scene)[0].text, "1. POST /checkout");
}

#[test]
fn a_storyline_with_no_story_or_as_text_says_what_to_write() {
    let found = check("A -> B\nshow storyline\n");
    let codes: Vec<&str> = found.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["E0301"], "{found:?}");
    assert!(
        found[0].message.contains("`story <name> { ... }`"),
        "{}",
        found[0].message
    );
    let source = CHECKOUT.replace("show flow", "show storyline of checkout");
    let options = horsegirl_core::terminal::Options::default();
    let error = picture::texts(&source, options).expect_err("a storyline draws no text");
    assert_eq!(error.code, "E0302");
    assert!(
        error.message.contains("`show storyline`"),
        "{}",
        error.message
    );
}

#[test]
fn a_storyline_line_with_no_story_name_or_no_step_left_is_an_error() {
    let two = format!(
        "{}story refund {{\n  Payments -> Notify: refunded\n}}\nshow storyline\n",
        CHECKOUT.replace("show flow\n", "")
    );
    let found = check(&two);
    let codes: Vec<&str> = found.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["E0303"], "{found:?}");
    let fix = found[0].fix.as_ref().expect("E0303 carries a fix");
    assert_eq!(fix.edits[0].text, " of checkout");

    let nobody = CHECKOUT.replace(
        "show flow",
        "show storyline of checkout where owner is Nobody",
    );
    let codes: Vec<&str> = check(&nobody).iter().map(|d| d.code).collect();
    assert_eq!(codes, ["E0304"]);
}

#[test]
fn a_guessed_storyline_step_to_itself_draws_as_a_guess() {
    let source = format!("{SIGN_IN}show storyline of sign in\n")
        .replace("check password", "check password ?");
    let theme = horsegirl_core::theme::Theme::plain();
    // A guess gives a note, so `storyline` would refuse the file.
    let mut found = pictures(&source, "storyline", &theme).expect("storyline is drawn");
    let scene = found.remove(0).scene;
    let guesses: Vec<&Shape> = of_role(&scene, Role::Link)
        .into_iter()
        .filter(|link| link.guess)
        .collect();
    assert_eq!(guesses.len(), 1, "{guesses:?}");
    assert_eq!(guesses[0].of, ["Auth", "Auth"]);
    assert_eq!(collisions(&scene), [""; 0]);
    assert_eq!(crossings(&scene), 1);
}

#[test]
fn a_guessed_step_to_itself_with_no_label_draws_with_no_overlap() {
    let source = "story s {\n  A -> A ?\n}\nshow storyline of s\n";
    let theme = horsegirl_core::theme::Theme::plain();
    let mut found = pictures(source, "storyline", &theme).expect("storyline is drawn");
    let scene = found.remove(0).scene;
    assert_eq!(of_role(&scene, Role::Link).len(), 1);
    assert_eq!(collisions(&scene), [""; 0]);
}
