//! A layout keeps its shape across edits: the thresholds of 0076 on random
//! edits of corpus files. `chain` and `adds` are the generators of SPIKE-75.
//!
//! The thresholds and the seeds are written in the item, and the seeds were
//! recorded there before the first run. Change neither to make a test pass.
//!
//! "Unseeded" is the fresh layout of the same text. Native only, because the
//! WebAssembly runner gets no directory.
#![cfg(not(target_family = "wasm"))]

use std::collections::BTreeMap;

use horsegirl_core::layout::{self, Layout, Options};
use horsegirl_core::lens::{self, FLOW, NamedSeed};
use horsegirl_core::model::{Model, lower};
use horsegirl_core::scene::{Point, Rect, Unit};
use horsegirl_core::syntax::parse;
use horsegirl_core::text::Style;

const UNITS: [(&str, Unit, Options); 2] = [
    ("px", Unit::Px(Style { size: 14.0 }), Options::PIXELS),
    ("cells", Unit::Cell, Options::CELLS),
];

const CHAINS: [(&str, u64); 12] = [
    ("0012", 7601),
    ("0024", 7602),
    ("0044", 7603),
    ("0054", 7604),
    ("0071", 7605),
    ("0097", 7606),
    ("0115", 7607),
    ("0130", 7608),
    ("0150", 7609),
    ("0181", 7610),
    ("0193", 7611),
    ("0213", 7612),
];

const LONG_CHAINS: [(&str, u64); 6] = [
    ("0003", 7621),
    ("0128", 7622),
    ("0155", 7623),
    ("0183", 7624),
    ("0204", 7625),
    ("0232", 7626),
];

const SMALL: [(&str, u64); 12] = [
    ("0012", 7631),
    ("0024", 7632),
    ("0044", 7633),
    ("0054", 7634),
    ("0071", 7635),
    ("0097", 7636),
    ("0115", 7637),
    ("0130", 7638),
    ("0150", 7639),
    ("0181", 7640),
    ("0193", 7641),
    ("0213", 7642),
];

const LARGE: [(&str, u64); 6] = [
    ("0142", 7651),
    ("0096", 7652),
    ("0137", 7653),
    ("0182", 7654),
    ("0235", 7655),
    ("0208", 7656),
];

/// How many single additions each file gets.
const ADDITIONS: usize = 100;

/// The multiplier and the increment of the random state.
const STEP: (u64, u64) = (6_364_136_223_846_793_005, 1_442_695_040_888_963_407);

fn source(file: &str) -> String {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus/horse");
    std::fs::read_to_string(format!("{dir}/{file}.horse")).unwrap()
}

fn model(text: &str) -> Model {
    lower(&parse(text).tree)
}

/// The names of the things that the flow lens draws as boxes.
fn names(model: &Model, bound: &lens::Bound) -> Vec<String> {
    (bound.nodes.iter())
        .map(|&thing| model.things[thing].name.clone())
        .collect()
}

fn node_names(text: &str) -> Vec<String> {
    let model = model(text);
    names(&model, &lens::bind_in(&model, &FLOW, Unit::Cell))
}

fn quote(name: &str) -> String {
    let plain = |c: char| c.is_alphanumeric() || matches!(c, ' ' | '.' | '-' | '_');
    if name.chars().all(plain) {
        name.to_owned()
    } else {
        format!("\"{name}\"")
    }
}

/// The versions of a random chain of `edits` edits from `text`. An edit adds
/// a thing with a link, adds a link, removes a link, or puts a new thing
/// between two things.
fn chain(text: &str, seed: u64, edits: usize) -> Vec<String> {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut random = |below: usize| {
        state = state.wrapping_mul(STEP.0).wrapping_add(STEP.1);
        usize::try_from(state >> 33).unwrap() % below.max(1)
    };
    let mut current = text.to_owned();
    let mut versions = vec![current.clone()];
    let mut added = 0;
    while versions.len() <= edits {
        let things = node_names(&current);
        let next = match random(4) {
            0 => {
                let other = quote(&things[random(things.len())]);
                added += 1;
                if random(2) == 0 {
                    format!("{current}\n{other} -> Added {added}\n")
                } else {
                    format!("{current}\nAdded {added} -> {other}\n")
                }
            }
            1 => {
                let (a, b) = (random(things.len()), random(things.len()));
                if a == b {
                    continue;
                }
                let (a, b) = (quote(&things[a]), quote(&things[b]));
                format!("{current}\n{a} -> {b}\n")
            }
            2 => {
                let lines: Vec<&str> = current.lines().collect();
                let removable: Vec<usize> = (0..lines.len())
                    .filter(|&i| {
                        let line = lines[i];
                        line.contains(" -> ")
                            && !line.starts_with(' ')
                            && !line.contains([',', '{', '}'])
                    })
                    .collect();
                if removable.is_empty() {
                    continue;
                }
                let gone = removable[random(removable.len())];
                (lines.iter().enumerate())
                    .filter(|&(i, _)| i != gone)
                    .flat_map(|(_, line)| [line, "\n"])
                    .collect()
            }
            _ => {
                let (a, b) = (random(things.len()), random(things.len()));
                added += 1;
                if a == b {
                    continue;
                }
                let (a, b) = (quote(&things[a]), quote(&things[b]));
                format!("{current}\n{a} -> Added {added}\nAdded {added} -> {b}\n")
            }
        };
        if node_names(&next).is_empty() {
            continue;
        }
        current = next;
        versions.push(current.clone());
    }
    versions
}

/// `text` with one new thing that has one link to or from a thing of
/// `things`, [`ADDITIONS`] times over.
fn adds(text: &str, things: &[String], seed: u64) -> Vec<String> {
    let mut state = seed;
    (0..ADDITIONS)
        .map(|k| {
            state = state.wrapping_mul(STEP.0).wrapping_add(STEP.1);
            let pick = usize::try_from(state >> 33).unwrap() % things.len();
            let other = quote(&things[pick]);
            if (state >> 13).is_multiple_of(2) {
                format!("{text}\n{other} -> New thing {k}\n")
            } else {
                format!("{text}\nNew thing {k} -> {other}\n")
            }
        })
        .collect()
}

/// A picture of one version, the names of its boxes, and its seed.
struct Picture {
    layout: Layout,
    names: Vec<String>,
    seed: NamedSeed,
}

/// The flow picture of `text`, seeded with the picture `before` as
/// `lens::draw_in` seeds it.
fn draw(text: &str, unit: Unit, options: &Options, before: Option<&Picture>) -> Picture {
    let model = model(text);
    let bound = lens::bind_in(&model, &FLOW, unit);
    let seed = before.and_then(|before| before.seed.map(&model, &bound, &FLOW, unit));
    let layout = layout::layout(&bound.graph, options, seed.as_ref());
    Picture {
        seed: NamedSeed::from_seed(&model, &bound, &FLOW, unit, &layout.seed),
        names: names(&model, &bound),
        layout,
    }
}

/// The index in `before` and in `after` of each thing that both draw.
fn shared(before: &Picture, after: &Picture) -> Vec<(usize, usize)> {
    let old: BTreeMap<&str, usize> = (before.names.iter())
        .enumerate()
        .map(|(i, name)| (name.as_str(), i))
        .collect();
    (after.names.iter())
        .enumerate()
        .filter_map(|(j, name)| old.get(name.as_str()).map(|&i| (i, j)))
        .collect()
}

fn moved(before: &Picture, after: &Picture, options: &Options) -> usize {
    let pairs = shared(before, after);
    layout::moved(&before.layout, &after.layout, &pairs, options.direction)
}

/// How many shared things have a centre that moved by more than half their
/// earlier box in either axis, with no alignment.
fn raw(before: &Picture, after: &Picture) -> usize {
    let centre = |r: &Rect| (r.x + r.width / 2.0, r.y + r.height / 2.0);
    (shared(before, after).into_iter())
        .filter(|&(i, j)| {
            let was = &before.layout.nodes[i];
            let (old, new) = (centre(was), centre(&after.layout.nodes[j]));
            (new.0 - old.0).abs() > was.width / 2.0 || (new.1 - old.1).abs() > was.height / 2.0
        })
        .count()
}

/// The points where a level part of one path and an upright part of another
/// cross, as the layout counts them.
fn crossings(picture: &Picture) -> i64 {
    let mut level: Vec<(usize, Point, Point)> = Vec::new();
    let mut upright: Vec<(usize, Point, Point)> = Vec::new();
    for (link, path) in picture.layout.paths.iter().enumerate() {
        for pair in path.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if a.y - b.y == 0.0 {
                level.push((link, a, b));
            } else if a.x - b.x == 0.0 {
                upright.push((link, a, b));
            }
        }
    }
    let mut count = 0;
    for &(one, a, b) in &level {
        for &(other, c, d) in &upright {
            let across = a.x.min(b.x) < c.x && c.x < a.x.max(b.x);
            let down = c.y.min(d.y) < a.y && a.y < c.y.max(d.y);
            count += i64::from(one != other && across && down);
        }
    }
    count
}

/// The right edge of the furthest box times the bottom edge of the lowest.
fn area(picture: &Picture) -> f64 {
    let far = |edge: fn(&Rect) -> f64| picture.layout.nodes.iter().map(edge).fold(0.0, f64::max);
    far(|r| r.x + r.width) * far(|r| r.y + r.height)
}

/// What the method and the unseeded layout did over a set of chains.
#[derive(Default)]
struct Totals {
    moved: [usize; 2],
    raw: [usize; 2],
    added: [i64; 2],
    areas: Vec<f64>,
}

fn run_chains(specs: &[(&str, u64)], edits: usize, unit: Unit, options: &Options) -> Totals {
    let mut totals = Totals::default();
    for &(file, seed) in specs {
        let versions = chain(&source(file), seed, edits);
        let mut kept = draw(&versions[0], unit, options, None);
        let mut fresh = draw(&versions[0], unit, options, None);
        for text in &versions[1..] {
            let next = draw(text, unit, options, Some(&kept));
            let unseeded = draw(text, unit, options, None);
            let pairs = [(&kept, &next), (&fresh, &unseeded)];
            for (n, (before, after)) in pairs.into_iter().enumerate() {
                totals.moved[n] += moved(before, after, options);
                totals.raw[n] += raw(before, after);
                totals.added[n] += crossings(after) - crossings(before);
            }
            totals.areas.push(area(&next) / area(&unseeded));
            kept = next;
            fresh = unseeded;
        }
    }
    totals
}

/// What the method and the unseeded layout did over the additions to a file.
struct Additions {
    moved: [usize; 2],
    /// The additions that move fewer than three other things.
    few: usize,
    /// The crossings of the method's pictures less those of the unseeded ones.
    crossings: i64,
    worst_area: f64,
}

fn run_adds(file: &str, seed: u64, unit: Unit, options: &Options) -> Additions {
    let text = source(file);
    let base = draw(&text, unit, options, None);
    let mut out = Additions {
        moved: [0, 0],
        few: 0,
        crossings: 0,
        worst_area: 0.0,
    };
    for edited in adds(&text, &base.names, seed) {
        let next = draw(&edited, unit, options, Some(&base));
        let unseeded = draw(&edited, unit, options, None);
        let here = moved(&base, &next, options);
        out.moved[0] += here;
        out.moved[1] += moved(&base, &unseeded, options);
        out.few += usize::from(here < 3);
        out.crossings += crossings(&next) - crossings(&unseeded);
        out.worst_area = out.worst_area.max(area(&next) / area(&unseeded));
    }
    out
}

/// The most area that a picture may take, against the unseeded one.
const MOST_AREA: f64 = 1.3;

#[expect(clippy::cast_precision_loss, reason = "the counts are small")]
fn ratio(part: usize, whole: usize) -> f64 {
    part as f64 / whole as f64
}

fn worst(areas: &[f64]) -> f64 {
    areas.iter().copied().fold(0.0, f64::max)
}

/// Prints one measure, and records it when it is past its bound.
fn hold(failed: &mut Vec<String>, holds: bool, measure: String) {
    println!("{} {measure}", if holds { "ok  " } else { "FAIL" });
    if !holds {
        failed.push(measure);
    }
}

fn at_most(failed: &mut Vec<String>, unit: &str, name: &str, got: [usize; 2], bound: f64) {
    let [method, unseeded] = got;
    let share = ratio(method, unseeded);
    let measure = format!("{unit} {name}: {method} against {unseeded}, {share:.3} <= {bound}");
    hold(failed, share <= bound, measure);
}

#[test]
fn chains_move_little_and_cross_little() {
    let mut failed = Vec::new();
    for (unit_name, unit, options) in UNITS {
        let t = run_chains(&CHAINS, 5, unit, &options);
        let (moved_bound, raw_bound) = if options.spacing.whole {
            (0.6, 0.85)
        } else {
            (0.65, 0.65)
        };
        at_most(&mut failed, unit_name, "1 moved", t.moved, moved_bound);
        at_most(&mut failed, unit_name, "1 raw", t.raw, raw_bound);
        let [added, unseeded] = t.added;
        let measure = format!("{unit_name} 2 crossings added: {added} <= {unseeded} + 10");
        hold(&mut failed, added <= unseeded + 10, measure);
        let most = worst(&t.areas);
        let measure = format!("{unit_name} 7 worst area: {most:.3} <= {MOST_AREA}");
        hold(&mut failed, most <= MOST_AREA, measure);
    }
    assert!(failed.is_empty(), "past the bounds of 0076: {failed:#?}");
}

#[test]
fn long_chains_stay_small_and_keep_their_shape() {
    let mut failed = Vec::new();
    for (unit_name, unit, options) in UNITS {
        let t = run_chains(&LONG_CHAINS, 30, unit, &options);
        at_most(&mut failed, unit_name, "3 moved", t.moved, 0.5);
        let [added, unseeded] = t.added;
        let measure = format!("{unit_name} 3 crossings added: {added} <= {unseeded} + 36");
        hold(&mut failed, added <= unseeded + 36, measure);
        #[expect(clippy::cast_precision_loss, reason = "180 pictures")]
        let mean = t.areas.iter().sum::<f64>() / t.areas.len() as f64;
        let measure = format!("{unit_name} 3 mean area: {mean:.3} <= 1.1");
        hold(&mut failed, mean <= 1.1, measure);
        let most = worst(&t.areas);
        let measure = format!("{unit_name} 7 worst area: {most:.3} <= {MOST_AREA}");
        hold(&mut failed, most <= MOST_AREA, measure);
    }
    assert!(failed.is_empty(), "past the bounds of 0076: {failed:#?}");
}

// In 0137 a long chain lies under two things. A new thing before a thing of
// the chain has room above it. Put below, it makes the kept picture too large,
// and the fresh picture moves a dozen things.
#[test]
fn a_new_thing_takes_the_room_above_its_neighbour() {
    let text = source("0137");
    let (_, unit, options) = UNITS[0];
    let base = draw(&text, unit, &options, None);
    let edited = format!("{text}\nNew thing -> AES-GCM Encrypt Message\n");
    let next = draw(&edited, unit, &options, Some(&base));
    assert!(moved(&base, &next, &options) < 3);
    assert!(area(&next) <= area(&base));
}

#[test]
fn additions_move_few_things() {
    let mut failed = Vec::new();
    for (unit_name, unit, options) in UNITS {
        let (mut few, mut crossed, mut most) = (0, 0, 0.0f64);
        for (file, seed) in SMALL {
            let a = run_adds(file, seed, unit, &options);
            println!(
                "     {unit_name} {file}: {} of {ADDITIONS} move fewer than three; moved {} against {}; crossings {:+}; worst area {:.3}",
                a.few, a.moved[0], a.moved[1], a.crossings, a.worst_area,
            );
            few += a.few;
            crossed += a.crossings;
            most = most.max(a.worst_area);
        }
        let least = if options.spacing.whole { 0.63 } else { 0.7 };
        let all = SMALL.len() * ADDITIONS;
        let share = ratio(few, all);
        let measure =
            format!("{unit_name} 4 fewer than three: {few} of {all}, {share:.3} >= {least}");
        hold(&mut failed, share >= least, measure);

        let mut pooled = [0, 0];
        for (file, seed) in LARGE {
            let a = run_adds(file, seed, unit, &options);
            println!(
                "     {unit_name} {file}: {} of {ADDITIONS} move fewer than three; crossings {:+}; worst area {:.3}",
                a.few, a.crossings, a.worst_area,
            );
            at_most(&mut failed, unit_name, &format!("5 {file}"), a.moved, 1.1);
            pooled[0] += a.moved[0];
            pooled[1] += a.moved[1];
            crossed += a.crossings;
            most = most.max(a.worst_area);
        }
        let bound = if options.spacing.whole { 0.6 } else { 0.7 };
        at_most(&mut failed, unit_name, "5 pooled", pooled, bound);

        let count = (SMALL.len() + LARGE.len()) * ADDITIONS;
        let allowed = i64::try_from(count / 10).unwrap();
        let measure = format!("{unit_name} 6 crossings over unseeded: {crossed} <= {allowed}");
        hold(&mut failed, crossed <= allowed, measure);
        let measure = format!("{unit_name} 7 worst area: {most:.3} <= {MOST_AREA}");
        hold(&mut failed, most <= MOST_AREA, measure);
    }
    assert!(failed.is_empty(), "past the bounds of 0076: {failed:#?}");
}
