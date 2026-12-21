//! The text backend: the reference file and the ten flow diagrams of
//! `spikes/layered-layout/corpus`, drawn down on character cells.
//!
//! The checks read the scene and the printed text. They find the cells of
//! each box, border, line and arrow head from the scene by their own walk,
//! and then read what the text holds in those cells.

use horsegirl_core::lens::{self, FLOW};
use horsegirl_core::model::lower;
use horsegirl_core::picture::texts;
use horsegirl_core::scene::{Rect, Role, Scene, Unit, columns};
use horsegirl_core::syntax::parse;
use horsegirl_core::terminal::{self, Charset, Options, TooWide};

macro_rules! spike {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!(
                "../../../spikes/layered-layout/corpus/",
                $name,
                ".horse"
            )),
        )
    };
}

const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");

/// The reference file, then the ten diagrams of the spike.
const DIAGRAMS: [(&str, &str); 11] = [
    ("checkout", CHECKOUT),
    spike!("01-checkout"),
    spike!("02-ci-pipeline"),
    spike!("03-order-states"),
    spike!("04-data-pipeline"),
    spike!("05-sign-in"),
    spike!("06-cluster-request"),
    spike!("07-compiler"),
    spike!("08-module-deps"),
    spike!("09-incident"),
    spike!("10-platform"),
];

/// Small flows where a name or a label once covered a line or a border on
/// cells: a group name across a line that enters the group, a group name
/// across a line that arrives off the middle of its box, a label of a
/// lane across the line of the link beside it, a label across the line of
/// a third link, a label wider than its group, and a label on a line that
/// its link shares with another.
const SMALL: [(&str, &str); 14] = [
    (
        "a long group name",
        "A very long group name indeed { A }\nA -> B\nC -> A\n",
    ),
    ("a link back with a label", "A -> B\nB -> A: back\n"),
    ("two labels", "A -> B: forth\nB -> A: back\n"),
    (
        "a group name over two lines",
        "G { A, B }\nC -> A\nC -> B\n",
    ),
    (
        "a group name over a lane",
        "Ops { B }\nC -> B\nB -> C\nC -> A\n",
    ),
    (
        "a longer group name over a lane",
        "Services { A }\nB -> A\nA -> B\nB -> C\n",
    ),
    (
        "a label of a lane beside a third link",
        "B -> C: back\nA -> C\nC -> B\n",
    ),
    (
        "a long label of a lane beside a third link",
        "B -> A: a longer label\nB -> C\nA -> B\n",
    ),
    (
        "a label wider than its group",
        "Q { A, B }\nA -> B: a longer label\n",
    ),
    (
        "two labelled lanes into a group",
        "G { A }\nB -> A: one\nB -> A: two\n",
    ),
    (
        "a label beside a shared line, across a third link",
        "G -> A\nG -> C: abcdefghijkl\nD -> G\nC -> D\nE -> C\nA -> G: ok\n",
    ),
    (
        "a wide label beside a shared line, across a third link",
        "G -> A\nG -> C: 支付支付支付\nD -> G\nC -> D\nE -> C\nA -> G: ok\n",
    ),
    (
        "a label on a line that two links share",
        "A -> B: a longer label\nA -> C\nD -> B\n",
    ),
    (
        "a group name beside a line that arrives off the middle",
        "C -> Gateway: abcdefghijabcdefghij\nA -> F\nC -> Dee\nA -> Gateway: x\nF -> H\nC -> H\nA very long group name { Gateway }\n",
    ),
];

/// The snapshots that `horsegirl draw --to text` prints, held by the tests
/// of the command line.
const ASCII: &str = include_str!("../../horsegirl/tests/golden/checkout.txt");
const BOXES: &str = include_str!("../../horsegirl/tests/golden/checkout.boxes.txt");

const WIDE: Options = Options {
    charset: Charset::Ascii,
    width: 300,
};

fn scene(source: &str) -> Scene {
    lens::draw_in(
        &lower(&parse(source).tree),
        &FLOW,
        None,
        None,
        Unit::Cell,
        None,
    )
    .0
}

/// A position of the scene as a cell index.
#[expect(clippy::cast_possible_truncation, reason = "a cell index is small")]
fn cell(value: f64) -> i64 {
    assert!(value.fract() == 0.0, "{value} is not a whole cell");
    value as i64
}

fn holds(r: &Rect, (column, row): (i64, i64)) -> bool {
    let (x, y) = (cell(r.x), cell(r.y));
    (x..x + cell(r.width)).contains(&column) && (y..y + cell(r.height)).contains(&row)
}

fn on_border(r: &Rect, (column, row): (i64, i64)) -> bool {
    let (x, y) = (cell(r.x), cell(r.y));
    let (right, foot) = (x + cell(r.width) - 1, y + cell(r.height) - 1);
    holds(r, (column, row)) && (column == x || column == right || row == y || row == foot)
}

/// The ends of a link, and the cells of its line.
type Line<'a> = (&'a [String], Vec<(i64, i64)>);

/// The cells of the line of each link, from its first cell outside a box to
/// its arrow head, the last cell.
fn lines(scene: &Scene) -> Vec<Line<'_>> {
    let boxes: Vec<&Rect> = scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Thing)
        .map(|s| &s.rect)
        .collect();
    let inside = |p: (i64, i64)| boxes.iter().any(|r| holds(r, p));
    let mut found = Vec::new();
    for link in scene.shapes.iter().filter(|s| s.role == Role::Link) {
        let mut cells: Vec<(i64, i64)> = Vec::new();
        for pair in link.points.windows(2) {
            let (mut p, to) = (
                (cell(pair[0].x), cell(pair[0].y)),
                (cell(pair[1].x), cell(pair[1].y)),
            );
            loop {
                if cells.last() != Some(&p) {
                    cells.push(p);
                }
                if p == to {
                    break;
                }
                p = (p.0 + (to.0 - p.0).signum(), p.1 + (to.1 - p.1).signum());
            }
        }
        while cells.len() > 2 && inside(cells[0]) {
            cells.remove(0);
        }
        while cells.len() > 2 && inside(cells[cells.len() - 1]) {
            cells.pop();
        }
        found.push((link.of.as_slice(), cells));
    }
    found
}

/// The printed picture as rows of the columns of a terminal, read by column
/// and row. A wide character fills its first column and leaves the second
/// empty, and a mark that combines joins the column before it.
struct Printed(Vec<Vec<String>>);

impl Printed {
    fn new(text: &str) -> Self {
        let row = |line: &str| {
            let mut cells: Vec<String> = Vec::new();
            for c in line.chars() {
                match (columns(c), cells.last_mut()) {
                    (0, Some(last)) => last.push(c),
                    (width, _) => {
                        cells.push(c.to_string());
                        cells.extend((1..width).map(|_| String::new()));
                    }
                }
            }
            cells
        };
        Self(text.lines().map(row).collect())
    }

    fn at(&self, (column, row): (i64, i64)) -> &str {
        let (Ok(column), Ok(row)) = (usize::try_from(column), usize::try_from(row)) else {
            return "\0";
        };
        let row = self.0.get(row).map_or(&[][..], Vec::as_slice);
        row.get(column).map_or(" ", String::as_str)
    }

    fn row(&self, from: (i64, i64), count: i64) -> String {
        (0..count).map(|i| self.at((from.0 + i, from.1))).collect()
    }
}

/// Each fault of the picture of `source`, in words.
fn faults(name: &str, source: &str) -> Vec<String> {
    let scene = scene(source);
    let text = terminal::draw(&scene, WIDE).expect("each diagram fits 300 columns");
    let printed = Printed::new(&text);
    let lines = lines(&scene);
    let mut found = Vec::new();
    for thing in scene.shapes.iter().filter(|s| s.role == Role::Thing) {
        let r = thing.rect;
        let (x, y, width) = (cell(r.x), cell(r.y), cell(r.width));
        let name_of = &thing.of[0];
        let edge = format!("+{}+", "-".repeat(usize::try_from(width - 2).unwrap()));
        let want = [edge.clone(), format!("| {name_of} |"), edge];
        for (row, want) in (y..).zip(&want) {
            let got = printed.row((x, row), width);
            if &got != want {
                found.push(format!(
                    "{name}: the box of {name_of:?} reads {got:?} at row {row}, not {want:?}"
                ));
            }
        }
    }
    let heads: Vec<(i64, i64)> = lines
        .iter()
        .filter_map(|(_, c)| c.last().copied())
        .collect();
    for label in scene.shapes.iter().filter(|s| s.role == Role::Label) {
        let r = label.rect;
        let n = i64::try_from(width(&label.text)).unwrap();
        let start = (cell(r.x), cell(r.y));
        let got = printed.row(start, n);
        if got != label.text {
            found.push(format!(
                "{name}: the label {:?} reads {got:?} at {start:?}",
                label.text
            ));
        }
        // Every label is checked: the label of a link, the name of a group
        // and the name of a box. A name lies inside its own box, so only the
        // other boxes count. A link label is checked against the lines of
        // other links, and a name against every line.
        for column in start.0..start.0 + n {
            let p = (column, start.1);
            let mut fault = |what: &str| {
                found.push(format!(
                    "{name}: the label {:?} covers {what} at {p:?}",
                    label.text
                ));
            };
            for shape in &scene.shapes {
                match shape.role {
                    Role::Thing if shape.of != label.of && holds(&shape.rect, p) => fault("a box"),
                    Role::Group if on_border(&shape.rect, p) => fault("the border of a group"),
                    _ => {}
                }
            }
            if heads.contains(&p) {
                fault("an arrow head");
            }
            // A cell that the line of the label's own link shares with
            // another link counts too: a reader cannot tell which of the two
            // the label names.
            let other = lines
                .iter()
                .any(|(of, cells)| *of != label.of.as_slice() && cells.contains(&p));
            if other {
                fault("the line of another link");
            }
        }
    }
    found
}

#[test]
fn every_name_is_in_its_box_and_no_label_covers_a_shape_a_head_or_another_line() {
    let mut all = Vec::new();
    for (name, source) in DIAGRAMS.into_iter().chain(SMALL) {
        all.extend(faults(name, source));
    }
    assert!(all.is_empty(), "{}", all.join("\n"));
}

/// The columns that a terminal gives a line of text.
fn width(line: &str) -> usize {
    line.chars().map(columns).sum()
}

#[test]
fn a_wide_or_a_combining_character_takes_the_columns_that_a_terminal_gives_it() {
    for (source, name) in [
        ("A, B -> 数据库服务\n", "| 数据库服务 |"),
        ("Cafe\u{301} -> B\n", "| Cafe\u{301} |"),
        ("\u{1F680} -> B\n", "| \u{1F680} |"),
        ("\u{1FA90} -> B\n", "| \u{1FA90} |"),
        ("\u{1F44D}\u{1F3FD} -> B\n", "| \u{1F44D}\u{1F3FD} |"),
    ] {
        let text = terminal::draw(&scene(source), WIDE).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let row = lines.iter().position(|l| l.contains(name)).unwrap();
        let (top, middle, bottom) = (lines[row - 1], lines[row], lines[row + 1]);
        let at = middle.find(name).unwrap();
        let start = width(&middle[..at]);
        let edge = format!("+{}+", "-".repeat(width(name) - 2));
        for border in [top, bottom] {
            let cells: Vec<char> = border.chars().collect();
            let got: String = cells[start..start + width(name)].iter().collect();
            assert_eq!(got, edge, "{source:?}:\n{text}");
        }
        let widest = lines.iter().map(|l| width(l)).max().unwrap();
        let narrow = Options {
            width: 1,
            ..Options::default()
        };
        let Err(TooWide { width: told, .. }) = terminal::draw(&scene(source), narrow) else {
            panic!("{source:?} fits 1 column");
        };
        assert_eq!(told, widest, "{source:?}");
    }
    assert_eq!(width("数据库服务"), 10);
    assert_eq!(width("Cafe\u{301}"), 4);
    assert_eq!(width("\u{1F44D}\u{1F3FD}"), 2);
}

#[test]
fn a_name_of_a_combining_mark_alone_is_written_on_a_space() {
    let text = terminal::draw(&scene("\u{301} -> B\n"), WIDE).unwrap();
    let row = text.lines().nth(1).unwrap();
    assert_eq!(row.trim(), "|  \u{301}|", "{text}");
    assert_eq!(width(row.trim()), 4);
}

/// A flow whose label covers another line in the first round, where more
/// room for the label widened the picture from 79 to 109 columns.
const RETRY_WIDENS: &str = "Ee -> B: retries after a timeout\nH -> B\nEe -> A\nC -> Gateway: create\nGateway -> B\nServices { B, Dee }\nG { H }\n";

#[test]
fn more_room_for_a_label_never_widens_a_flow_past_the_label() {
    let text = terminal::draw(&scene(RETRY_WIDENS), WIDE).unwrap();
    let widest = text.lines().map(width).max().unwrap();
    assert!(widest <= 79 + 23, "{widest} columns:\n{text}");
    assert!(terminal::draw(&scene(RETRY_WIDENS), Options::default()).is_ok());
}

#[test]
fn a_control_character_in_a_name_reaches_the_terminal_as_a_replacement_character() {
    for (source, name) in [
        ("A\u{1b}]0;title\u{7} -> B\n", "A\u{fffd}]0;title\u{fffd}"),
        ("A\u{1b}[2J -> B\n", "A\u{fffd}[2J"),
        ("A\u{9b}B -> C\n", "A\u{fffd}B"),
    ] {
        let text = terminal::draw(&scene(source), WIDE).unwrap();
        assert!(
            !text.chars().any(|c| c.is_control() && c != '\n'),
            "{source:?}:\n{text:?}"
        );
        let edge = format!("+{}+", "-".repeat(name.chars().count() + 2));
        let lines: Vec<&str> = text.lines().collect();
        let row = lines
            .iter()
            .position(|l| l.contains(&format!("| {name} |")))
            .unwrap_or_else(|| panic!("{source:?}:\n{text}"));
        assert!(lines[row - 1].contains(&edge), "{source:?}:\n{text}");
        assert!(lines[row + 1].contains(&edge), "{source:?}:\n{text}");
    }
}

#[test]
fn the_reference_file_draws_down_in_at_most_45_columns() {
    let text = terminal::draw(&scene(CHECKOUT), Options::default()).unwrap();
    let width = text.lines().map(width).max().unwrap();
    assert!(width <= 45, "{width} columns:\n{text}");
    let row = |name: &str| text.lines().position(|line| line.contains(name)).unwrap();
    assert!(row("API gateway") < row("Orders"));
    assert!(row("Orders") < row("Payments"));
    assert!(row("Events") < row("Email provider"));
}

#[test]
fn the_reference_file_is_the_snapshot_in_ascii_and_in_box_drawing_characters() {
    let draw = |charset| {
        let options = Options {
            charset,
            ..Options::default()
        };
        terminal::draw(&scene(CHECKOUT), options).unwrap()
    };
    let ascii = draw(Charset::Ascii);
    assert!(ascii == ASCII, "the ASCII picture moved:\n{ascii}");
    assert!(ascii.is_ascii());
    let boxes = draw(Charset::Boxes);
    assert!(boxes == BOXES, "the box-drawing picture moved:\n{boxes}");
    assert!(boxes.contains('┌') && boxes.contains('▼'));
}

#[test]
fn two_runs_give_the_same_bytes() {
    for (_, source) in DIAGRAMS {
        let once = terminal::draw(&scene(source), WIDE).unwrap();
        let again = terminal::draw(&scene(source), WIDE).unwrap();
        assert_eq!(once, again);
    }
}

#[test]
fn a_picture_wider_than_its_limit_gives_no_picture_and_names_both_numbers() {
    let platform = DIAGRAMS[10].1;
    let Err(TooWide { width, limit }) = terminal::draw(&scene(platform), Options::default()) else {
        panic!("10-platform fits 100 columns");
    };
    assert_eq!(limit, 100);
    assert!(width > 100, "{width}");
    let error = texts(platform, Options::default()).unwrap_err();
    assert_eq!(error.code, "E0306");
    assert!(
        error.message.contains(&format!("{width} columns wide"))
            && error.message.contains("the limit is 100"),
        "{}",
        error.message
    );
    let narrow = Options {
        width: 20,
        ..Options::default()
    };
    let error = texts(CHECKOUT, narrow).unwrap_err();
    assert!(
        error.message.contains("the limit is 20"),
        "{}",
        error.message
    );
    assert!(
        error
            .message
            .contains("`at depth` or `where` on its `show` line"),
        "{}",
        error.message
    );
    let tiny = Options {
        width: 4,
        ..Options::default()
    };
    let error = texts("A -> B\n", tiny).unwrap_err();
    assert!(
        error.message.contains("add `show flow at depth N`")
            && !error.message.contains("its `show` line"),
        "{}",
        error.message
    );
    let wide = Options {
        width,
        ..Options::default()
    };
    assert!(texts(platform, wide).is_ok());
}

#[test]
fn the_text_backend_uses_nothing_from_the_layout_the_lenses_or_the_model() {
    let source = include_str!("../src/terminal.rs");
    for line in source
        .lines()
        .filter(|l| l.trim_start().starts_with("use "))
    {
        let line = line.trim_start();
        assert!(
            line.starts_with("use crate::scene::") || line.starts_with("use super::"),
            "the text backend reads more than the scene: {line}"
        );
    }
    for module in ["layout", "lens", "model"] {
        assert!(
            !source.contains(&format!("crate::{module}")),
            "the text backend names crate::{module}"
        );
    }
}
