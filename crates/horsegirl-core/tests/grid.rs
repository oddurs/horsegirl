//! The grid solver on generated models: the invariants that hold for every
//! model, checked on many models from a fixed seed, so a failure repeats.
//!
//! A pass shows that the invariants hold for these models. It proves nothing
//! for others: the argument for them is in the comment of `layout::grid`.

use std::fmt::Write as _;

use horsegirl_core::describe::describe;
use horsegirl_core::layout::grid;
use horsegirl_core::model::{Model, lower};
use horsegirl_core::overlap::overlaps;
use horsegirl_core::scene::{self, Placement, Rect, Role, Scene};
use horsegirl_core::svg;
use horsegirl_core::syntax::parse;
use horsegirl_core::text::Style;

const STYLE: Style = Style { size: 14.0 };

/// How many models each property reads.
const ROUNDS: u32 = 300;

/// Names of many widths: one letter, words with spaces, a name wider than
/// most, and characters that the metrics table does not hold.
const NAMES: [&str; 12] = [
    "A",
    "B",
    "Web app",
    "API gateway",
    "Orders",
    "W",
    "an unusually long name for one thing",
    "日本語",
    "Ünïcödé",
    "Postgres",
    "i",
    "MMMM",
];

/// A deterministic run of numbers, each below the bound it is asked for.
fn generated(seed: u32) -> impl FnMut(usize) -> usize {
    let mut state = seed;
    move |below| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 16) as usize % below
    }
}

/// A file of links between names from [`NAMES`], with links from a thing to
/// itself, links stated twice, and a group around some things.
fn source(seed: u32) -> String {
    let mut next = generated(seed);
    let mut text = String::new();
    if next(2) == 0 {
        let mut parts: Vec<&str> = (0..=next(3)).map(|_| NAMES[next(NAMES.len())]).collect();
        parts.sort_unstable();
        parts.dedup();
        writeln!(text, "Group {{ {} }}", parts.join(", ")).unwrap();
    }
    for _ in 0..next(14) {
        let (from, to) = (NAMES[next(NAMES.len())], NAMES[next(NAMES.len())]);
        writeln!(text, "{from} -> {to}").unwrap();
    }
    text
}

fn placed(source: &str) -> (Model, Placement, Scene) {
    let model = lower(&parse(source).tree);
    let placement = grid::place(&model, STYLE);
    let scene = scene::build(&model, &placement, STYLE);
    (model, placement, scene)
}

/// Each property, with the file of each model that breaks it.
fn faults(property: impl Fn(&Model, &Placement, &Scene) -> Option<String>) -> Vec<String> {
    (0..ROUNDS)
        .filter_map(|seed| {
            let source = source(seed);
            let (model, placement, scene) = placed(&source);
            property(&model, &placement, &scene).map(|fault| format!("{source}{fault}"))
        })
        .collect()
}

#[test]
fn no_generated_grid_has_an_overlap() {
    let found = faults(|_, _, scene| {
        let found = overlaps(scene);
        (!found.is_empty()).then(|| found[0].describe(scene))
    });
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn each_link_has_one_mark_in_the_row_of_its_start_and_the_column_of_its_end() {
    let found = faults(|model, placement, scene| {
        let marks = scene.shapes.iter().filter(|s| s.role == Role::Mark).count();
        if marks != model.links.len() || placement.marks.len() != model.links.len() {
            return Some(format!("{marks} marks for {} links", model.links.len()));
        }
        let n = model.things.len();
        for (link, mark) in model.links.iter().zip(&placement.marks) {
            let (column, row) = (placement.headers[link.to], placement.headers[n + link.from]);
            let centre = (mark.x + mark.width / 2.0, mark.y + mark.height / 2.0);
            if column.0 != link.to || row.0 != link.from || centre != (column.1.x, row.1.y) {
                return Some(format!("the mark of {link:?} is at {centre:?}"));
            }
        }
        None
    });
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn the_rows_run_down_and_the_columns_run_across_in_model_order() {
    let found = faults(|model, placement, scene| {
        let n = model.things.len();
        let (columns, rows) = placement.headers.split_at(n);
        let things: Vec<usize> = (0..n).collect();
        let ids = |headers: &[(usize, _)]| headers.iter().map(|h| h.0).collect::<Vec<_>>();
        let across = columns.windows(2).all(|pair| pair[0].1.x < pair[1].1.x);
        let down = rows.windows(2).all(|pair| pair[0].1.y < pair[1].1.y);
        // Each thing names one row and one column, and nothing else.
        let labels = scene
            .shapes
            .iter()
            .filter(|s| s.role == Role::Label)
            .count();
        let whole = ids(columns) == things && ids(rows) == things && labels == 2 * n;
        (!(across && down && whole)).then(|| format!("headers {:?}", placement.headers))
    });
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn two_runs_of_a_generated_grid_give_the_same_bytes() {
    let found: Vec<String> = (0..ROUNDS)
        .map(source)
        .filter(|source| {
            let (first, second) = (placed(source), placed(source));
            first.1 != second.1 || first.2.to_json() != second.2.to_json()
        })
        .collect();
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn a_guide_lies_on_both_sides_of_each_row_and_each_column_and_meets_no_name_or_mark() {
    let found = faults(|model, _, scene| {
        let n = model.things.len();
        let guides: Vec<_> = (scene.shapes.iter())
            .filter(|s| s.role == Role::Guide)
            .map(|s| s.rect)
            .collect();
        let expected = if n == 0 { 0 } else { 2 * (n + 1) };
        if guides.len() != expected {
            return Some(format!("{} guides for {n} things", guides.len()));
        }
        // The stroke of a guide is 1 px wide, so it needs half of that clear.
        let meets = |guide: &Rect, shape: &Rect| {
            guide.x - 0.5 < shape.x + shape.width
                && shape.x < guide.x + guide.width + 0.5
                && guide.y - 0.5 < shape.y + shape.height
                && shape.y < guide.y + guide.height + 0.5
        };
        for shape in scene.shapes.iter().filter(|s| s.role != Role::Guide) {
            if let Some(guide) = guides.iter().find(|guide| meets(guide, &shape.rect)) {
                return Some(format!("{guide:?} meets {shape:?}"));
            }
        }
        // Every row name and mark has a level guide above and below it, and
        // every column name an upright guide left and right of it.
        let level: Vec<f64> = (guides.iter())
            .filter(|g| g.height == 0.0)
            .map(|g| g.y)
            .collect();
        let upright: Vec<f64> = (guides.iter())
            .filter(|g| g.width == 0.0)
            .map(|g| g.x)
            .collect();
        let between = |lines: &[f64]| lines.windows(2).all(|pair| pair[0] < pair[1]);
        let whole = level.len() == upright.len() && between(&level) && between(&upright);
        (n > 0 && !whole).then(|| format!("level {level:?}, upright {upright:?}"))
    });
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn a_matrix_of_things_with_no_link_reads_back_as_a_matrix() {
    let (_, _, scene) = placed("A\nB\n");
    let read = describe(&scene).matrix.expect("a matrix");
    assert_eq!(read.order, ["A", "B"]);
    assert_eq!(read.marks, []);
}

#[test]
fn a_model_with_no_thing_places_nothing() {
    let (_, placement, scene) = placed("");
    assert_eq!(placement, Placement::default());
    assert_eq!(scene.shapes, []);
}

#[test]
fn a_link_from_a_thing_to_itself_marks_the_cell_on_the_diagonal() {
    let (_, placement, _) = placed("A -> B\nB -> B\n");
    let mark = placement.marks[1];
    let (column, row) = (placement.headers[1].1, placement.headers[3].1);
    assert_eq!(
        (mark.x + mark.width / 2.0, mark.y + mark.height / 2.0),
        (column.x, row.y)
    );
}

#[test]
fn a_group_is_a_row_and_a_column_and_draws_no_box() {
    let (model, _, scene) = placed("G { A, B }\nA -> G\n");
    assert_eq!(model.things.len(), 3);
    let roles: Vec<Role> = scene.shapes.iter().map(|s| s.role).collect();
    assert!(!roles.contains(&Role::Group) && !roles.contains(&Role::Thing));
    assert_eq!(roles.iter().filter(|&&r| r == Role::Label).count(), 6);
}

#[test]
fn the_svg_draws_each_mark_as_a_square_in_the_ink_colour() {
    let (_, _, scene) = placed("A -> B\nB -> A\n");
    let drawn = svg::draw(&scene, "grid");
    assert_eq!(drawn.matches("<rect class=\"mark\"").count(), 2, "{drawn}");
    assert_eq!(drawn.matches("<path class=\"guide\"").count(), 6, "{drawn}");
    assert!(
        drawn.contains(".horsegirl .guide{fill:none;stroke:"),
        "{drawn}"
    );
    let first = |class: &str| drawn.find(&format!("class=\"{class}\"")).unwrap();
    assert!(first("guide") < first("mark"), "a mark draws over a guide");
    assert!(drawn.contains(".horsegirl .mark{fill:"), "{drawn}");
}
