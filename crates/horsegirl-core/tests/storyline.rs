//! The storyline solver measured as SPIKE-84 measured its prototype
//! (`spikes/storyline/`), on the same stories.
//!
//! The real stories are the reference file, `sign-in` and `fan`, and the 16
//! Mermaid diagrams of `corpus/sequence`. The synthetic stories come from
//! `synthetic`, which is copied from the prototype, so each seed gives the
//! same story here as there. `PROTOTYPE` holds what the prototype gives for
//! each of the 39 stories: its `chosen` method at width 16, with greedy and
//! the moves that its beams evaluate. A change to a tie rule of the beam or
//! of greedy changes some of these numbers, and `DIGEST`, a hash of every
//! order and height, changes with any of them.
//!
//! The files come in with `include_str!`, so the test runs in WebAssembly
//! too, and the digest holds there.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use horsegirl_core::data;
use horsegirl_core::layout::storyline::{
    BUDGET, Lines, Order, crossings, greedy, heights, lines, order, order_from, packed, place,
};
use horsegirl_core::lens::{self, NamedSeed, STORYLINE, SeedUnit};
use horsegirl_core::mermaid::convert;
use horsegirl_core::model::{Model, lower};
use horsegirl_core::overlap::overlaps;
use horsegirl_core::picture::{Version, diffs};
use horsegirl_core::scene::Unit;
use horsegirl_core::scene::{Role, Scene, build};
use horsegirl_core::syntax::parse;
use horsegirl_core::text::Style;
use horsegirl_core::theme::Theme;

const STYLE: Style = Style { size: 14.0 };

const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");
const SIGN_IN: &str = include_str!("stories/sign-in.horse");
const FAN: &str = include_str!("stories/fan.horse");

/// The diagrams of `corpus/sequence`, in name order.
const CORPUS: [(&str, &str); 16] = [
    ("0001", include_str!("../../../corpus/sequence/0001.mmd")),
    ("0002", include_str!("../../../corpus/sequence/0002.mmd")),
    ("0003", include_str!("../../../corpus/sequence/0003.mmd")),
    ("0004", include_str!("../../../corpus/sequence/0004.mmd")),
    ("0005", include_str!("../../../corpus/sequence/0005.mmd")),
    ("0006", include_str!("../../../corpus/sequence/0006.mmd")),
    ("0007", include_str!("../../../corpus/sequence/0007.mmd")),
    ("0008", include_str!("../../../corpus/sequence/0008.mmd")),
    ("0009", include_str!("../../../corpus/sequence/0009.mmd")),
    ("0010", include_str!("../../../corpus/sequence/0010.mmd")),
    ("0011", include_str!("../../../corpus/sequence/0011.mmd")),
    ("0012", include_str!("../../../corpus/sequence/0012.mmd")),
    ("0013", include_str!("../../../corpus/sequence/0013.mmd")),
    ("0014", include_str!("../../../corpus/sequence/0014.mmd")),
    ("0015", include_str!("../../../corpus/sequence/0015.mmd")),
    ("0016", include_str!("../../../corpus/sequence/0016.mmd")),
];

/// For each story of SPIKE-84, in the order of the prototype: its name, the
/// crossings of the chosen orders, the crossings of greedy, and the moves
/// that the beams evaluate.
const PROTOTYPE: [(&str, usize, usize, usize); 39] = [
    ("checkout", 1, 1, 2660),
    ("login", 1, 1, 1260),
    ("fan", 0, 0, 22),
    ("seq0001", 4, 8, 10528),
    ("seq0002", 0, 0, 88),
    ("seq0003", 1, 2, 3132),
    ("seq0004", 6, 9, 9744),
    ("seq0005", 0, 3, 1452),
    ("seq0006", 6, 10, 8352),
    ("seq0007", 7, 7, 7464),
    ("seq0008", 5, 6, 10212),
    ("seq0009", 7, 8, 13716),
    ("seq0010", 3, 4, 4384),
    ("seq0011", 0, 1, 588),
    ("seq0012", 2, 2, 1224),
    ("seq0013", 10, 11, 11316),
    ("seq0014", 0, 0, 46),
    ("seq0015", 1, 1, 2320),
    ("seq0016", 5, 9, 13832),
    ("random-1", 85, 88, 55528),
    ("calls-1", 37, 47, 55528),
    ("random-2", 62, 75, 55528),
    ("calls-2", 40, 49, 55528),
    ("random-3", 65, 87, 55528),
    ("calls-3", 34, 39, 45144),
    ("random-4", 59, 78, 55528),
    ("calls-4", 29, 33, 50320),
    ("random-5", 68, 70, 55528),
    ("calls-5", 29, 32, 50320),
    ("random-6", 61, 74, 55528),
    ("calls-6", 43, 50, 55528),
    ("random-7", 61, 102, 55528),
    ("calls-7", 28, 30, 50320),
    ("random-8", 72, 112, 55528),
    ("calls-8", 29, 39, 45144),
    ("random-9", 74, 85, 55528),
    ("calls-9", 36, 42, 55528),
    ("random-10", 81, 100, 55528),
    ("calls-10", 30, 39, 55528),
];

/// FNV-1a, 64 bits, over the orders and the heights of the 39 stories. The
/// orders and the heights of the prototype (`chosen` at width 16 and
/// `y_home` with a slack of 30, in units of 10) give the same value.
const DIGEST: u64 = 0x5a01_10d3_ec81_1434;

/// A story by name, as line numbers.
struct Story {
    name: String,
    lines: usize,
    pairs: Vec<(usize, usize)>,
}

fn model(source: &str) -> Model {
    lower(&parse(source).tree)
}

/// The one story of `source`, named `name`.
fn story(name: &str, source: &str) -> Story {
    let model = model(source);
    assert_eq!(model.stories.len(), 1, "{name}");
    let Lines { things, pairs } = lines(&model, 0);
    Story {
        name: name.to_owned(),
        lines: things.len(),
        pairs,
    }
}

/// The 19 real stories of SPIKE-84.
fn real() -> Vec<Story> {
    let mut out = vec![
        story("checkout", CHECKOUT),
        story("login", SIGN_IN),
        story("fan", FAN),
    ];
    for (stem, source) in CORPUS {
        let converted = convert(source, stem).expect("each corpus diagram converts");
        out.push(story(&format!("seq{stem}"), &converted.text));
    }
    out
}

/// A story of `t` steps among `n` things, copied from the prototype. With
/// `calls` false each step picks two things at random; with `calls` true the
/// steps follow a call stack, and a reply returns to the caller.
fn synthetic(seed: u64, things: usize, length: usize, calls: bool) -> Story {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut rnd = |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        usize::try_from(state % below as u64).expect("below the limit")
    };
    let mut steps = Vec::new();
    let mut stack: Vec<(usize, usize)> = Vec::new();
    let mut at = 0;
    while steps.len() < length {
        if calls && !stack.is_empty() && rnd(3) == 0 {
            let (back, there) = stack.pop().expect("the stack is not empty");
            steps.push((there, back));
            at = back;
            continue;
        }
        let from = if calls { at } else { rnd(things) };
        let mut to = rnd(things);
        if to == from {
            to = (to + 1) % things;
        }
        steps.push((from, to));
        if calls {
            stack.push((from, to));
            at = to;
        }
    }
    // Lines in the order of first mention, as a real story gives.
    let mut map: Vec<Option<usize>> = vec![None; things];
    let mut next = 0;
    let mut pairs = Vec::new();
    for (from, to) in steps {
        for thing in [from, to] {
            if map[thing].is_none() {
                map[thing] = Some(next);
                next += 1;
            }
        }
        pairs.push((map[from].expect("mapped"), map[to].expect("mapped")));
    }
    Story {
        name: format!("{}-{seed}", if calls { "calls" } else { "random" }),
        lines: next,
        pairs,
    }
}

/// The 20 synthetic stories of SPIKE-84: 12 things, 40 steps, seeds 1 to 10.
fn synthetic_set() -> Vec<Story> {
    (1..=10)
        .flat_map(|seed| {
            [
                synthetic(seed, 12, 40, false),
                synthetic(seed, 12, 40, true),
            ]
        })
        .collect()
}

#[test]
fn the_real_stories_give_at_most_59_crossings_and_never_more_than_greedy() {
    let stories = real();
    assert_eq!(stories.len(), 19);
    let mut total = 0;
    for (story, expected) in stories.iter().zip(&PROTOTYPE) {
        assert_eq!(story.name, expected.0);
        let found = crossings(&order(story.lines, &story.pairs).orders);
        let first = crossings(&greedy(story.lines, &story.pairs));
        assert!(found <= first, "{}: {found} > greedy {first}", story.name);
        assert_eq!((found, first), (expected.1, expected.2), "{}", story.name);
        total += found;
    }
    assert_eq!(total, 59);
}

#[test]
fn the_synthetic_stories_give_at_most_1023_crossings() {
    let mut total = 0;
    for (story, expected) in synthetic_set().iter().zip(&PROTOTYPE[19..]) {
        assert_eq!(story.name, expected.0);
        let found = crossings(&order(story.lines, &story.pairs).orders);
        let first = crossings(&greedy(story.lines, &story.pairs));
        assert_eq!((found, first), (expected.1, expected.2), "{}", story.name);
        total += found;
    }
    assert_eq!(total, 1023);
}

#[test]
fn checkout_and_sign_in_each_give_one_crossing() {
    for (name, source) in [("checkout", CHECKOUT), ("sign-in", SIGN_IN)] {
        let story = story(name, source);
        assert_eq!(
            crossings(&order(story.lines, &story.pairs).orders),
            1,
            "{name}"
        );
    }
}

/// Every order of a slot holds each line once and its pair next to each
/// other; the pair is 1 unit (10 px) apart and every other two neighbours at
/// least 3 units (30 px).
fn assert_gaps(story: &Story, orders: &[Order], heights: &[Vec<i32>]) {
    assert_eq!(orders.len(), story.pairs.len(), "{}", story.name);
    assert_eq!(heights.len(), story.pairs.len() + 1, "{}", story.name);
    for (k, (order, &(a, b))) in orders.iter().zip(&story.pairs).enumerate() {
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(
            sorted,
            (0..story.lines).collect::<Vec<_>>(),
            "{}",
            story.name
        );
        let y = &heights[k + 1];
        for pair in order.windows(2) {
            let (upper, lower) = (pair[0], pair[1]);
            let gap = y[lower] - y[upper];
            if a != b && ((upper, lower) == (a, b) || (upper, lower) == (b, a)) {
                assert_eq!(gap, 1, "{} slot {k}: the pair is not 10 apart", story.name);
            } else {
                assert!(
                    gap >= 3,
                    "{} slot {k}: {upper} and {lower} are {gap}0 apart",
                    story.name
                );
            }
        }
        if a != b {
            assert_eq!(y[a].abs_diff(y[b]), 1, "{} slot {k}", story.name);
        }
    }
}

#[test]
fn each_pair_is_10_apart_and_every_other_neighbour_at_least_30() {
    for seed in 1..=120_u64 {
        let size = usize::try_from(seed).expect("small");
        let n = 2 + size % 11;
        let t = 1 + (size * 7) % 40;
        for calls in [false, true] {
            let story = synthetic(seed + 1000, n, t, calls);
            let orders = order(story.lines, &story.pairs).orders;
            assert_gaps(&story, &orders, &heights(&orders, &story.pairs));
        }
    }
}

#[test]
fn every_line_stays_within_30_of_its_packed_height() {
    for story in synthetic_set() {
        let orders = order(story.lines, &story.pairs).orders;
        let heights = heights(&orders, &story.pairs);
        assert_gaps(&story, &orders, &heights);
        for (k, (order, &(a, b))) in orders.iter().zip(&story.pairs).enumerate() {
            let home = packed(order, (a != b).then_some((a, b)));
            for (line, (&y, &h)) in heights[k + 1].iter().zip(&home).enumerate() {
                assert!(y.abs_diff(h) <= 3, "{} slot {k} line {line}", story.name);
            }
        }
        let flat = heights.iter().flatten();
        let span = flat.clone().max().expect("lines") - flat.min().expect("lines");
        let packed_height = i32::try_from(story.lines - 1).expect("small") * 3;
        // 1.5 times the packed height, in whole units: 2 x span <= 3 x packed.
        assert!(
            2 * span <= 3 * packed_height,
            "{}: {span}0 against packed {packed_height}0",
            story.name
        );
    }
}

#[test]
fn the_beams_evaluate_at_most_the_bound_of_moves() {
    let mut most = 0;
    for (story, expected) in synthetic_set().iter().zip(&PROTOTYPE[19..]) {
        let moves = order(story.lines, &story.pairs).moves;
        let side = 2 * (story.lines - 1);
        let t = story.pairs.len();
        let bound = 4 * side * (side + 16 * (t - 1));
        assert!(moves <= bound, "{}: {moves} > {bound}", story.name);
        // The worst case of four beams; the bound adds 4 x 15 x side.
        assert!(moves <= 4 * (side + side * side + 16 * (t - 2) * side));
        assert_eq!(moves, expected.3, "{}", story.name);
        most = most.max(moves);
    }
    assert_eq!(most, 55_528);
    assert_eq!(4 * 22 * (22 + 16 * 39), 56_848);
}

#[test]
fn the_real_stories_evaluate_the_moves_of_the_prototype() {
    for (story, expected) in real().iter().zip(&PROTOTYPE) {
        assert_eq!(
            order(story.lines, &story.pairs).moves,
            expected.3,
            "{}",
            story.name
        );
    }
}

#[test]
fn every_order_and_height_matches_the_prototype() {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut eat = |value: u64| {
        for byte in value.to_le_bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    for story in real().into_iter().chain(synthetic_set()) {
        let orders = order(story.lines, &story.pairs).orders;
        for line in orders.iter().flatten() {
            eat(u64::try_from(*line).expect("small"));
        }
        for y in heights(&orders, &story.pairs).iter().flatten() {
            eat(u64::from(y.cast_unsigned()));
        }
    }
    assert_eq!(hash, DIGEST, "{hash:#x}");
}

#[test]
fn greedy_moves_the_to_on_a_tie() {
    // Nothing follows the step, so both candidates score 0.
    assert_eq!(greedy(3, &[(0, 2)]), vec![vec![0, 2, 1]]);
}

/// A story of 17 things: more than the 16 that the key of the prototype holds.
#[test]
fn a_story_of_17_things_places_and_gives_at_most_the_crossings_of_greedy() {
    for calls in [false, true] {
        let story = synthetic(7, 17, 60, calls);
        let found = crossings(&order(story.lines, &story.pairs).orders);
        assert!(found <= crossings(&greedy(story.lines, &story.pairs)));
    }
    let mut source = String::new();
    for thing in 0..17 {
        writeln!(source, "T{thing}").expect("a String takes any write");
    }
    source.push_str("story wide {\n");
    for (a, b) in synthetic(3, 17, 40, false).pairs {
        writeln!(source, "  T{a} -> T{b}: step").expect("a String takes any write");
    }
    source.push_str("}\n");
    let model = model(&source);
    let placement = place(&model, 0, STYLE);
    assert_eq!(placement.tracks.len(), 17);
    assert_eq!(placement.steps.len(), 40);
}

/// The model with each step label numbered as lanes numbers it.
fn numbered(source: &str) -> Model {
    let mut model = model(source);
    for step in &mut model.stories[0].steps {
        step.label = Some(match &step.label {
            Some(label) => format!("{}. {label}", step.number),
            None => format!("{}.", step.number),
        });
    }
    model
}

#[test]
fn checkout_and_sign_in_draw_with_no_overlap() {
    for (name, source) in [("checkout", CHECKOUT), ("sign-in", SIGN_IN)] {
        let model = numbered(source);
        let scene = build(&model, &place(&model, 0, STYLE), STYLE);
        let found: Vec<String> = overlaps(&scene)
            .iter()
            .map(|o| o.describe(&scene))
            .collect();
        assert!(found.is_empty(), "{name}: {found:#?}");
        let count = |role: Role| scene.shapes.iter().filter(|s| s.role == role).count();
        let story = &model.stories[0];
        assert_eq!(count(Role::Track), lines(&model, 0).things.len(), "{name}");
        // A step from a thing to itself has no link but keeps its label.
        let loops = story
            .steps
            .iter()
            .filter(|s| model.links[s.link].from == model.links[s.link].to)
            .count();
        assert_eq!(count(Role::Link), story.steps.len() - loops, "{name}");
        let names = lines(&model, 0).things.len();
        assert_eq!(count(Role::Label), names + story.steps.len(), "{name}");
    }
}

#[test]
fn a_label_that_touches_a_track_is_an_overlap() {
    let model = numbered(SIGN_IN);
    let mut placement = place(&model, 0, STYLE);
    // Down by the room between a label and its track: the label touches it.
    let label = placement.steps[0]
        .label
        .as_mut()
        .expect("step 1 has a label");
    label.y += 3.0;
    let scene = build(&model, &placement, STYLE);
    let found = overlaps(&scene);
    assert!(
        found
            .iter()
            .any(|o| o.kind == horsegirl_core::overlap::Kind::LabelOnTrack),
        "{found:?}"
    );
}

#[test]
fn two_runs_give_the_same_positions() {
    for source in [CHECKOUT, SIGN_IN, FAN] {
        let model = numbered(source);
        let first = place(&model, 0, STYLE);
        let second = place(&model, 0, STYLE);
        assert_eq!(first, second);
        assert_eq!(
            build(&model, &first, STYLE).to_json(),
            build(&model, &second, STYLE).to_json()
        );
    }
}

#[test]
fn a_story_with_no_steps_places_nothing() {
    let model = model("A\nB\nstory quiet {\n}\n");
    assert_eq!(model.stories.len(), 1);
    let placement = place(&model, 0, STYLE);
    assert_eq!(placement.tracks.len(), 0);
    assert_eq!(placement.steps.len(), 0);
    assert_eq!(build(&model, &placement, STYLE).shapes.len(), 0);
    assert_eq!(order(0, &[]).orders, Vec::<Order>::new());
    assert_eq!(heights(&[], &[]).len(), 0);
}

#[test]
fn a_story_over_the_budget_gets_the_orders_of_greedy() {
    // One beam of 100 things and 300 steps is 198 x (198 + 16 x 299) x 100.
    let story = synthetic(5, 100, 300, false);
    assert_eq!(story.lines, 100);
    const { assert!(198 * (198 + 16 * 299) * 100 > BUDGET) };
    let first = order(story.lines, &story.pairs);
    assert_eq!(first.moves, 0);
    assert_eq!(first.orders, greedy(story.lines, &story.pairs));
    assert_eq!(first, order(story.lines, &story.pairs));
}

#[test]
fn a_story_that_the_budget_holds_in_part_runs_fewer_beams() {
    // One beam of 30 things and 100 steps is 58 x (58 + 16 x 99) x 30,
    // about 2.9 million, so 3 of the 4 beams fit in the budget.
    let story = synthetic(5, 30, 100, false);
    assert_eq!(story.lines, 30);
    let one = 58 * (58 + 16 * 99);
    assert_eq!(BUDGET / (one * 30), 3);
    let found = order(story.lines, &story.pairs);
    assert!(found.moves > 0);
    assert!(found.moves <= 3 * one);
    assert!(crossings(&found.orders) <= crossings(&greedy(story.lines, &story.pairs)));
}

#[test]
fn a_self_step_label_off_its_track_is_off_its_link() {
    let model = numbered(SIGN_IN);
    let mut placement = place(&model, 0, STYLE);
    // Step 4, `Auth -> Auth`, has no link: its label is on its track or off.
    assert_eq!(placement.steps[3].points.len(), 0);
    let label = placement.steps[3]
        .label
        .as_mut()
        .expect("step 4 has a label");
    label.y -= 10.0;
    let scene = build(&model, &placement, STYLE);
    let found = overlaps(&scene);
    assert!(
        found
            .iter()
            .any(|o| o.kind == horsegirl_core::overlap::Kind::LabelOffLink),
        "{found:?}"
    );
}

/// The order of the things of `seed` in each step, without the names of
/// `without`.
fn slots(seed: &NamedSeed, without: &str) -> Vec<Vec<String>> {
    let mut all: Vec<_> = seed.slots.iter().collect();
    all.sort_by_key(|(key, _)| (*key).clone());
    all.into_iter()
        .map(|(_, names)| names.iter().filter(|n| *n != without).cloned().collect())
        .collect()
}

fn drawn(source: &str, seed: Option<&NamedSeed>) -> NamedSeed {
    let model = model(source);
    let unit = Unit::Px(STYLE);
    let (scene, next) = lens::draw_in(&model, &STORYLINE, None, None, unit, seed);
    assert_eq!(overlaps(&scene), [], "{source}");
    next.expect("a storyline gives a seed")
}

#[test]
fn a_step_added_at_the_end_moves_no_line_of_checkout_or_sign_in() {
    for (source, name) in [(CHECKOUT, "checkout"), (SIGN_IN, "sign in")] {
        let before = drawn(source, None);
        let parsed = model(source);
        let Lines { things, .. } = lines(&parsed, 0);
        let mut names: Vec<&str> = things
            .iter()
            .map(|&thing| parsed.things[thing].name.as_str())
            .collect();
        names.push("Audit log");
        // Each step that a writer can add between two things of the story, or
        // between one of them and a new thing.
        for from in &names {
            for to in names.iter().filter(|to| *to != from) {
                let head = format!("story {name} {{\n");
                let end = source[source.find(&head).expect("the story")..]
                    .find("\n}")
                    .expect("the story closes");
                let end = source.find(&head).expect("the story") + end;
                let mut edited = source.to_owned();
                edited.insert_str(end, &format!("\n  {from} -> {to}: added"));
                let after = drawn(&edited, Some(&before));
                assert_eq!(after.slots.len(), before.slots.len() + 1, "{from} -> {to}");
                let mut kept = after.clone();
                kept.slots
                    .retain(|(key, _)| before.slots.iter().any(|(k, _)| k == key));
                assert_eq!(
                    slots(&kept, "Audit log"),
                    slots(&before, "Audit log"),
                    "{from} -> {to}"
                );
            }
        }
    }
}

#[test]
fn the_real_stories_keep_their_orders_and_their_59_crossings_from_their_own_orders() {
    let mut total = 0;
    for story in real() {
        let fresh = order(story.lines, &story.pairs).orders;
        let earlier: Vec<Option<Order>> = fresh.iter().cloned().map(Some).collect();
        let kept = order_from(story.lines, &story.pairs, &earlier).orders;
        assert_eq!(kept, fresh, "{}", story.name);
        total += crossings(&kept);
    }
    assert_eq!(total, 59);
}

#[test]
fn a_new_step_between_two_kept_ones_takes_the_move_that_crosses_least() {
    // From the order before, two moves of (0, 2) cross once: [0, 2, 1] and
    // [1, 0, 2]. Only the second is the next kept order.
    let earlier = [Some(vec![0, 1, 2]), None, Some(vec![1, 0, 2])];
    let found = order_from(3, &[(0, 1), (0, 2), (1, 0)], &earlier).orders;
    assert_eq!(found, [vec![0, 1, 2], vec![1, 0, 2], vec![1, 0, 2]]);
}

#[test]
fn a_story_with_no_earlier_order_gets_the_fresh_orders() {
    let story = story("checkout", CHECKOUT);
    let none = vec![None; story.pairs.len()];
    assert_eq!(
        order_from(story.lines, &story.pairs, &none),
        order(story.lines, &story.pairs)
    );
}

/// The things of the picture of `source` from top to bottom at each step,
/// keyed by what the step says, without its number. Read from the scene, so
/// it does not depend on how a seed keys a step.
fn shown_orders(source: &str, seed: Option<&NamedSeed>) -> BTreeMap<String, Vec<String>> {
    let model = model(source);
    let unit = Unit::Px(STYLE);
    let (scene, _) = lens::draw_in(&model, &STORYLINE, None, None, unit, seed);
    orders_of(&scene)
}

fn orders_of(scene: &Scene) -> BTreeMap<String, Vec<String>> {
    let tracks: Vec<_> = (scene.shapes.iter())
        .filter(|s| s.role == Role::Track)
        .collect();
    let labels = (scene.shapes.iter()).filter(|s| s.role == Role::Label && s.step.is_some());
    labels
        .map(|label| {
            let x = label.rect.x + label.rect.width / 2.0;
            let mut at: Vec<(f64, String)> = tracks
                .iter()
                .map(|track| {
                    let run = (track.points.windows(2))
                        .find(|w| w[0].x <= x && x <= w[1].x)
                        .expect("the track passes each step");
                    (run[0].y, track.of[0].clone())
                })
                .collect();
            at.sort_by(|a, b| a.0.total_cmp(&b.0));
            let said = label.text.split_once(". ").expect("a number").1;
            (
                said.to_owned(),
                at.into_iter().map(|(_, name)| name).collect(),
            )
        })
        .collect()
}

/// A story of repeated pairs, each step with a label of its own.
fn repeated(steps: &[(usize, usize, usize)]) -> String {
    let mut source = String::from("story s {\n");
    for &(from, to, label) in steps {
        writeln!(source, "  T{from} -> T{to}: l{label}").expect("a String takes any write");
    }
    source.push_str("}\n");
    source
}

fn assert_same_steps_keep_their_order(before: &str, after: &str, what: &str) {
    let seed = drawn(before, None);
    let old = shown_orders(before, None);
    let new = shown_orders(after, Some(&seed));
    let mut shared = 0;
    for (step, order) in &old {
        let Some(found) = new.get(step) else {
            continue;
        };
        shared += 1;
        // A thing that only one of the stories names has no line in the other.
        let kept: Vec<&String> = order.iter().filter(|t| found.contains(t)).collect();
        let now: Vec<&String> = found.iter().filter(|t| order.contains(t)).collect();
        assert_eq!(now, kept, "{what}: {step}");
    }
    assert!(shared + 1 >= old.len(), "{what}");
}

#[test]
fn a_step_inserted_or_removed_in_the_middle_moves_no_line_of_another_step() {
    for seed in 1..=4 {
        let story = synthetic(seed, 6, 14, false);
        let steps: Vec<(usize, usize, usize)> = (story.pairs.iter().enumerate())
            .map(|(k, &(a, b))| (a, b, k))
            .collect();
        let before = repeated(&steps);
        for at in 0..steps.len() {
            let mut removed = steps.clone();
            removed.remove(at);
            assert_same_steps_keep_their_order(
                &before,
                &repeated(&removed),
                &format!("story {seed}, step {at} removed"),
            );
            // The same two things as a later step, which a key of the two
            // names alone would take for that step.
            for &(a, b, _) in &steps[at..] {
                let mut added = steps.clone();
                added.insert(at, (a, b, 99));
                assert_same_steps_keep_their_order(
                    &before,
                    &repeated(&added),
                    &format!("story {seed}, T{a} -> T{b} inserted at {at}"),
                );
            }
        }
    }
}

#[test]
fn a_new_line_goes_to_the_bottom_of_the_kept_orders() {
    let earlier = [Some(vec![0, 1]), None];
    let found = order_from(3, &[(0, 1), (1, 2)], &earlier).orders;
    assert_eq!(found, [vec![0, 1, 2], vec![0, 1, 2]]);
}

#[test]
fn a_seed_of_another_lens_or_unit_keeps_no_order_of_a_storyline() {
    let fresh = drawn(CHECKOUT, None);
    let mut turned = fresh.clone();
    for (_, names) in &mut turned.slots {
        names.reverse();
    }
    assert_eq!(drawn(CHECKOUT, Some(&turned)), turned);
    let mut other = turned.clone();
    other.lens = "flow".to_owned();
    assert_eq!(drawn(CHECKOUT, Some(&other)), fresh);
    let mut cells = turned;
    cells.unit = SeedUnit::Cells;
    assert_eq!(drawn(CHECKOUT, Some(&cells)), fresh);
}

#[test]
fn a_diff_of_a_storyline_keeps_the_order_of_the_earlier_steps() {
    let before = CHECKOUT.replace("show flow", "show storyline of checkout");
    let old = shown_orders(&before, None);
    let theme = Theme::plain();
    for from in ["Web app", "Orders", "Email provider"] {
        for to in ["Web app", "Postgres", "Events"] {
            let last = "  Events -> Email provider: send\n";
            let after = before.replace(last, &format!("{last}  {from} -> {to}: added\n"));
            let [was, now] = [&before, &after].map(|source| Version {
                source,
                files: data::NONE,
            });
            let found = diffs(was, now, "checkout", &theme).expect("the diff draws");
            let new = orders_of(&found[0].scene);
            for (step, order) in &old {
                assert_eq!(new.get(step), Some(order), "{from} -> {to}: {step}");
            }
        }
    }
}
