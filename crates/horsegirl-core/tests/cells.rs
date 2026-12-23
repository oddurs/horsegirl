//! The layered layout down, on a grid of character cells, for the reference
//! file and the ten flow diagrams of `spikes/layered-layout/corpus`.
//!
//! The sizes are those of SPIKE-187: a box is its name and four cells wide
//! (a border and a space at each side) and three cells high, a group is as
//! wide as its name and two pads, and a label is its characters wide and one
//! cell high. A position names the cell whose top left corner it is. The
//! grid below draws each picture from its positions alone and finds what
//! one thing draws over another.

use std::collections::BTreeMap;

use horsegirl_core::layout::{End, Layout, Options, layout};
use horsegirl_core::lens::{self, Bound};
use horsegirl_core::model::{Model, lower};
use horsegirl_core::scene::{Rect, Unit};
use horsegirl_core::syntax::parse;
use horsegirl_core::terminal;
use horsegirl_core::text::Style;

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

/// The reference file, then the ten diagrams of the spike.
const DIAGRAMS: [(&str, &str); 11] = [
    ("checkout", include_str!("../../../examples/checkout.horse")),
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

/// Small flows with loops. Down, the label of a loop lies along the rank,
/// and it once lay across the middle of its box, where the other links of
/// the box leave.
const LOOPS: [(&str, &str); 4] = [
    ("one loop", "A -> A: retry\nA -> B: go\n"),
    (
        "loops in a chain",
        "a -> a: retry\na -> b\nb -> b: again\nb -> b: twice\nb -> c\n",
    ),
    (
        "neighbours",
        "a -> b, c\nb -> b: a long retry label\nc -> c: again\nb -> d\nc -> d\n",
    ),
    ("in a group", "Edge { a -> a: retry\n b }\na -> b\nb -> c\n"),
];

/// Flows where a loop and a link to another box leave the same side. The
/// near end of a loop was less than a cell off the middle of its box, so the
/// floor put its arrow head on the column where the other links leave.
const BESIDE: [(&str, &str); 2] = [
    (
        "a loop beside a link back",
        "G { A, B }\nCc -> A: r\nB -> B: x\nA -> Cc: again and again and again\nB -> A: retry\n",
    ),
    (
        "a loop beside a link down",
        "Edge { B, A }\nA -> Cc: a long retry label\nA -> Cc: again and again and again\nCc -> Cc: retry\nCc -> B: retry\n",
    ),
];

/// Flows where a label lies along its line, many cells long across a rank
/// that kept room for the boxes only, and so covered the line of another
/// link: the labels of a fan on one trunk, and two links each way between
/// the same boxes.
const LABELS: [(&str, &str); 3] = [
    (
        "a labelled fan",
        "a -> b, c, d, e: fan out label\nb, c, d, e -> f: back in\na -> f: skip over\n",
    ),
    (
        "two links each way",
        "A -> B: one\nB -> A: two\nA -> B: three\n",
    ),
    (
        "a link back beside a wide group",
        "A very long group name indeed { X }\nX -> Y: go\nY -> X: back\n",
    ),
];

fn chars(text: &str) -> usize {
    text.chars().count()
}

#[expect(clippy::cast_precision_loss, reason = "a count of cells is small")]
fn real(count: usize) -> f64 {
    count as f64
}

/// A whole position as a cell. The test of whole positions runs first.
#[expect(clippy::cast_possible_truncation, reason = "a cell index is small")]
fn cell(value: f64) -> i64 {
    assert!(value.fract() == 0.0, "{value} is not a whole cell");
    value as i64
}

/// A file, bound by the flow lens with every size in cells, and its layout.
struct Picture {
    model: Model,
    bound: Bound,
    layout: Layout,
}

impl Picture {
    fn label(&self, link: usize) -> String {
        self.model.links[self.bound.links[link]].labels.join(", ")
    }
}

fn picture(source: &str) -> Picture {
    let model = lower(&parse(source).tree);
    let mut bound = lens::bind(&model, &lens::FLOW, Style { size: 14.0 });
    let name = |thing: usize| chars(&model.things[thing].name);
    for (node, &thing) in bound.graph.nodes.iter_mut().zip(&bound.nodes) {
        node.width = real(name(thing) + 4);
        node.height = 3.0;
    }
    for (group, &thing) in bound.graph.groups.iter_mut().zip(&bound.groups) {
        group.width = real(name(thing));
    }
    for (size, &id) in bound.graph.labels.iter_mut().zip(&bound.links) {
        if let Some(size) = size {
            size.width = real(chars(&model.links[id].labels.join(", ")));
            size.height = 1.0;
        }
    }
    let layout = layout(&bound.graph, &Options::CELLS, None);
    Picture {
        model,
        bound,
        layout,
    }
}

/// What a cell holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mark {
    /// A cell of the box of a node: a border or its inside.
    Node,
    /// A cell of the label of a link.
    Name,
    /// A cell of the line of a link.
    Line(usize),
    /// The arrow head of a link.
    Head(usize),
}

/// A picture drawn on cells, by row and then column. A cell can hold many
/// marks.
#[derive(Default)]
struct Grid {
    cells: BTreeMap<(i64, i64), Vec<Mark>>,
}

impl Grid {
    fn put(&mut self, (column, row): (i64, i64), mark: Mark) {
        self.cells.entry((row, column)).or_default().push(mark);
    }

    fn marks(&self, (column, row): (i64, i64)) -> &[Mark] {
        self.cells.get(&(row, column)).map_or(&[], Vec::as_slice)
    }

    /// Two links share a part of a line when a cell and a cell beside it
    /// hold both. One cell alone is a crossing.
    fn shared(&self, (column, row): (i64, i64), a: usize, b: usize) -> bool {
        let holds = |cell: (i64, i64)| {
            let marks = self.marks(cell);
            marks.contains(&Mark::Line(a)) && marks.contains(&Mark::Line(b))
        };
        let beside = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        holds((column, row)) && beside.iter().any(|&(x, y)| holds((column + x, row + y)))
    }

    fn width(&self) -> i64 {
        let columns = || self.cells.keys().map(|&(_, column)| column);
        columns().max().unwrap_or(0) - columns().min().unwrap_or(0) + 1
    }
}

fn holds(r: &Rect, (column, row): (i64, i64)) -> bool {
    let (x, y) = (cell(r.x), cell(r.y));
    (x..x + cell(r.width)).contains(&column) && (y..y + cell(r.height)).contains(&row)
}

/// Draws the picture, and gives each fault in words: no room for the name
/// of a group, a label on an arrow head or on the line of another link, and a
/// label before the first row or column.
fn faults(picture: &Picture) -> (Grid, Vec<String>) {
    let (model, bound, at) = (&picture.model, &picture.bound, &picture.layout);
    let mut grid = Grid::default();
    for r in at.groups.iter().flatten() {
        // The borders count toward the width of the picture.
        grid.put((cell(r.x), cell(r.y)), Mark::Line(usize::MAX));
        let right = cell(r.x + r.width) - 1;
        grid.put((right, cell(r.y)), Mark::Line(usize::MAX));
    }
    for r in &at.nodes {
        for column in cell(r.x)..cell(r.x + r.width) {
            for row in cell(r.y)..cell(r.y + r.height) {
                grid.put((column, row), Mark::Node);
            }
        }
    }
    for (link, path) in at.paths.iter().enumerate() {
        let mut cells: Vec<(i64, i64)> = Vec::new();
        for pair in path.windows(2) {
            let (a, b) = (
                (cell(pair[0].x), cell(pair[0].y)),
                (cell(pair[1].x), cell(pair[1].y)),
            );
            let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs());
            for s in 0..=steps {
                let t = |from: i64, to: i64| from + (to - from).signum() * s.min((to - from).abs());
                let p = (t(a.0, b.0), t(a.1, b.1));
                if cells.last() != Some(&p) {
                    cells.push(p);
                }
            }
        }
        // A path starts and ends on a border, and the line keeps off both
        // boxes.
        let inside = |p: (i64, i64)| at.nodes.iter().any(|r| holds(r, p));
        while cells.len() > 2 && inside(cells[0]) {
            cells.remove(0);
        }
        while cells.len() > 2 && inside(cells[cells.len() - 1]) {
            cells.pop();
        }
        let last = cells.len() - 1;
        for (i, &p) in cells.iter().enumerate() {
            let mark = if i == last {
                Mark::Head(link)
            } else {
                Mark::Line(link)
            };
            grid.put(p, mark);
        }
    }
    let mut found = Vec::new();
    // The name of a group is in the row under its top border, with a space
    // at each side, where the row holds no box and no line.
    for (g, &thing) in bound.groups.iter().enumerate() {
        let Some(r) = at.groups[g] else { continue };
        let name = &model.things[thing].name;
        let n = i64::try_from(chars(name)).expect("a name is short");
        let (row, right) = (cell(r.y) + 1, cell(r.x + r.width) - 1);
        let free = (cell(r.x) + 2..=right - 1 - n).any(|start| {
            (start - 1..=start + n).all(|column| grid.marks((column, row)).is_empty())
        });
        if !free {
            found.push(format!(
                "no box and no line leaves room for the name {name}"
            ));
        }
    }
    for (link, centre) in at.labels.iter().enumerate() {
        let Some(centre) = centre else {
            continue;
        };
        let text = picture.label(link);
        let n = i64::try_from(chars(&text)).expect("a label is short");
        let start = cell(centre.x) - n / 2;
        for column in start..start + n {
            let p = (column, cell(centre.y));
            if column < 0 || p.1 < 0 {
                found.push(format!(
                    "the label {text:?} lies before the picture at {p:?}"
                ));
            }
            for &mark in grid.marks(p) {
                let fault = match mark {
                    Mark::Head(_) => "an arrow head",
                    Mark::Line(other)
                        if other != link && other != usize::MAX && grid.shared(p, link, other) =>
                    {
                        "a line that its own link shares with another link"
                    }
                    Mark::Line(other) if other != link && other != usize::MAX => {
                        "the line of another link"
                    }
                    _ => continue,
                };
                found.push(format!("the label {text:?} covers {fault} at {p:?}"));
            }
            grid.put(p, Mark::Name);
        }
    }
    (grid, found)
}

#[test]
fn every_position_down_on_cells_is_a_whole_number() {
    let at = picture(DIAGRAMS[0].1).layout;
    let whole = |v: f64| v.fract() == 0.0;
    let rect = |r: &Rect| whole(r.x) && whole(r.y) && whole(r.width) && whole(r.height);
    for (node, r) in at.nodes.iter().enumerate() {
        assert!(rect(r), "box {node}: {r:?}");
    }
    for (group, r) in at.groups.iter().enumerate() {
        assert!(r.as_ref().is_none_or(rect), "group {group}: {r:?}");
    }
    let points = at.bends.iter().chain(&at.paths).flatten();
    for p in points.chain(at.labels.iter().flatten()) {
        assert!(whole(p.x) && whole(p.y), "{p:?}");
    }
}

#[test]
fn no_box_covers_a_group_name_and_no_label_covers_a_head_or_a_line_down() {
    let mut all = Vec::new();
    for (name, source) in DIAGRAMS.into_iter().chain(LOOPS).chain(LABELS) {
        let (_, found) = faults(&picture(source));
        all.extend(found.into_iter().map(|fault| format!("{name}: {fault}")));
    }
    assert!(all.is_empty(), "{}", all.join("\n"));
}

// Case 62 of the generated flows: `skip over` is 9 cells long, and the split
// at `N1` and the join at `N2` left its line 6 cells of its own.
#[test]
fn a_label_between_a_split_and_a_join_is_beside_its_own_line_down() {
    let picture =
        picture("N1 -> N2: skip over\nN1 -> N3: go\nN4 -> N3: retry\nN5 -> N4\nN0 -> N2\n");
    let (grid, found) = faults(&picture);
    assert!(found.is_empty(), "{}", found.join("\n"));
    let centre = picture.layout.labels[0].expect("the link has a label");
    let n = i64::try_from(chars(&picture.label(0))).expect("a label is short");
    let start = cell(centre.x) - n / 2;
    let lines: Vec<usize> = (start - 1..=start + n)
        .flat_map(|column| grid.marks((column, cell(centre.y))))
        .filter_map(|&mark| match mark {
            Mark::Line(link) => Some(link),
            _ => None,
        })
        .collect();
    assert!(!lines.is_empty(), "the label is away from every line");
    assert!(lines.iter().all(|&link| link == 0), "{lines:?}");
}

#[test]
fn no_arrow_head_of_a_loop_lies_on_the_line_of_another_link_down() {
    let mut all = Vec::new();
    for (name, source) in DIAGRAMS.into_iter().chain(LOOPS).chain(BESIDE) {
        let picture = picture(source);
        let (grid, _) = faults(&picture);
        let graph = &picture.bound.graph;
        let is_loop =
            |link: usize| matches!(graph.links[link], (End::Node(a), End::Node(b)) if a == b);
        for (&(row, column), marks) in &grid.cells {
            for &mark in marks {
                let Mark::Head(link) = mark else { continue };
                let other = marks
                    .iter()
                    .any(|&m| matches!(m, Mark::Line(o) if o != link && o != usize::MAX));
                if is_loop(link) && other {
                    all.push(format!(
                        "{name}: the head of loop {link:?} lies on another line at {:?}",
                        (column, row)
                    ));
                }
            }
        }
    }
    assert!(all.is_empty(), "{}", all.join("\n"));
}

// A head on the line of another link is gone from the terminal picture, or
// reads as a head of both links.
#[test]
fn no_arrow_head_lies_on_the_line_of_another_link_in_the_spike_diagrams_down() {
    let mut all = Vec::new();
    for (name, source) in DIAGRAMS {
        let (grid, _) = faults(&picture(source));
        for (&(row, column), marks) in &grid.cells {
            for &mark in marks {
                let Mark::Head(link) = mark else { continue };
                let other = marks.iter().find_map(|&m| match m {
                    Mark::Line(o) if o != link && o != usize::MAX => Some(o),
                    _ => None,
                });
                if let Some(other) = other {
                    all.push(format!(
                        "{name}: the head of link {link} lies on the line of link {other} at {:?}",
                        (column, row)
                    ));
                }
            }
        }
    }
    assert!(all.is_empty(), "{}", all.join("\n"));
}

// A head in the column where a link leaves the same box sits on a line that
// goes away from that box too, and the two read as one link with two heads.
#[test]
fn no_arrow_head_lies_where_a_link_from_that_box_starts_in_the_spike_diagrams_down() {
    let mut all = Vec::new();
    for (name, source) in DIAGRAMS {
        let picture = picture(source);
        let (grid, _) = faults(&picture);
        let nodes = &picture.layout.nodes;
        for (link, path) in picture.layout.paths.iter().enumerate() {
            let [from, next, ..] = path.as_slice() else {
                continue;
            };
            // A path starts on the border of its box, so its first cell is
            // the first one on the way that is outside the box.
            let toward = |a: f64, b: f64| (cell(b) - cell(a)).signum();
            let step = (toward(from.x, next.x), toward(from.y, next.y));
            let mut at = (cell(from.x), cell(from.y));
            while nodes.iter().any(|r| holds(r, at)) {
                at = (at.0 + step.0, at.1 + step.1);
            }
            for &mark in grid.marks(at) {
                if let Mark::Head(other) = mark
                    && other != link
                {
                    all.push(format!(
                        "{name}: the head of link {other} lies where link {link} starts, at {at:?}"
                    ));
                }
            }
        }
    }
    assert!(all.is_empty(), "{}", all.join("\n"));
}

/// Each two links with no end in common that share a part of a line, with a
/// cell where they do.
fn unrelated(picture: &Picture) -> Vec<(usize, usize, (i64, i64))> {
    let (grid, _) = faults(picture);
    let ends = &picture.bound.graph.links;
    let mut found = Vec::new();
    for (&(row, column), marks) in &grid.cells {
        let lines: Vec<usize> = (marks.iter())
            .filter_map(|&mark| match mark {
                Mark::Line(link) if link != usize::MAX => Some(link),
                _ => None,
            })
            .collect();
        for &a in &lines {
            for &b in lines.iter().filter(|&&b| a < b) {
                let (x, y) = (ends[a], ends[b]);
                let apart = x.0 != y.0 && x.1 != y.1 && x.0 != y.1 && x.1 != y.0;
                if apart && grid.shared((column, row), a, b) {
                    found.push((a, b, (column, row)));
                }
            }
        }
    }
    found
}

// Two links that swap heights at a bend once lay on each other there, and the
// reader could not tell which box each line went to.
#[test]
fn no_two_unrelated_links_share_a_part_of_a_line_down() {
    let swap = "N4 -> N3\nN8 -> N5\nN7 -> N8: retry\nN4 -> N10\nN10 -> N1\nN2 -> N5: ok\n\
                N8 -> N4: validate the request\nN5 -> N0\nN1 -> N9\nN1 -> N0: wide 漢字 label\n\
                N4 -> N5\nN5 -> N6\nN8 -> N7\nN0 -> N8\nN0 -> N2\nN7 -> N4\nN0 -> N9\n";
    let mut random = Random(0x2545_F491_4F6C_DD1D);
    let generated = (0..300).map(|_| flow(&mut random));
    let mut all = Vec::new();
    for source in std::iter::once(swap.to_owned()).chain(generated) {
        let found = unrelated(&picture(&source));
        if !found.is_empty() {
            all.push(format!("{source}{found:?}"));
        }
    }
    assert!(all.is_empty(), "{}", all.join("\n\n"));
}

// The name of a group keeps a row of its own free of lines, and that takes
// 42 columns for the reference file. It took 37 when the name lay on lines.
#[test]
fn the_reference_file_down_on_cells_is_at_most_45_columns_wide() {
    let (grid, _) = faults(&picture(DIAGRAMS[0].1));
    let width = grid.width();
    assert!(width <= 45, "{width} columns");
}

// A round with more room for a label once took this flow from 82 columns to
// 101, and the text backend refuses a picture wider than 100.
#[test]
fn more_room_for_a_label_keeps_a_flow_inside_a_terminal_down() {
    let (grid, _) = faults(&picture(include_str!("../../../corpus/horse/0092.horse")));
    let width = grid.width();
    assert!(width <= 100, "{width} columns");
}

// Ports of their own for its labels once took this flow past 100 columns,
// by its labels and lines and not by its boxes.
#[test]
fn a_port_for_a_label_keeps_a_flow_inside_a_terminal_down() {
    let (grid, _) = faults(&picture(
        "N3 -> N6: a long retry label\nN3 -> N6: fan out\n\
         N1 -> N6: an extremely long label that goes on and on\nN1 -> N0: send\n",
    ));
    let width = grid.width();
    assert!(width <= 100, "{width} columns");
}

// The picture of this flow gives up the ports to stay narrow, and its own
// seed must give the same picture again.
#[test]
fn a_picture_with_no_ports_for_its_width_holds_still_down() {
    let source = "N1 -> N0: go\nN3 -> N3: wide 漢字 label\nN2 -> N3: validate the request\n\
                  N1 -> N3: validate the request\n\
                  N1 -> N3: an extremely long label that goes on and on\nN2 -> N0: retry\n";
    let first = picture(source);
    let again = layout(
        &first.bound.graph,
        &Options::CELLS,
        Some(&first.layout.seed),
    );
    assert!(
        first.layout.seed.no_ports,
        "the flow no longer gives up its ports"
    );
    assert_eq!(again.paths, first.layout.paths);
    assert_eq!(again.labels, first.layout.labels);
}

// A column of their own for its arrow heads once took this flow from 75
// columns to 101, and the text backend refused a file that it drew before.
#[test]
fn a_column_for_a_head_keeps_a_flow_inside_a_terminal_down() {
    let source = "N4 -> N2\nN2 -> N0: validate the request\nN1 -> N2: a long retry label\n\
                  N0 -> N4: an extremely long label that goes on and on\nN0 -> N4: retry\n";
    let first = picture(source);
    let width = faults(&first).0.width();
    assert!(width <= 100, "{width} columns");
    assert!(
        first.layout.seed.no_heads_apart,
        "the flow no longer gives up the column of its heads"
    );
    let again = layout(
        &first.bound.graph,
        &Options::CELLS,
        Some(&first.layout.seed),
    );
    assert_eq!(again.paths, first.layout.paths);
    assert_eq!(again.labels, first.layout.labels);
}

// The estimate of the width of this flow was one column over, so the layout
// gave up no set of moves for another and drew it at 118 columns.
#[test]
fn a_flow_of_exactly_100_columns_stays_inside_a_terminal_down() {
    let source = "N6 -> N1: back in\nN1 -> N9\nN2 -> N8: validate the request\nN5 -> N0: skip over\n\
                  N6 -> N2: a long retry label\nN4 -> N4: retry\nN7 -> N6\nN5 -> N6: go\n\
                  N0 -> N5: back in\nN9 -> N7: a long retry label\nN4 -> N2: a long retry label\n\
                  N0 -> N7: wide 漢字 label\nN0 -> N7: go\nN4 -> N2: skip over\n\
                  N5 -> N4: an extremely long label that goes on and on\nN2 -> N0: ok\n\
                  N0 -> N7: fan out\nN3 -> N9: wide 漢字 label\nN5 -> N7: ok\nN8 -> N3: skip over\n";
    let (scene, _) = lens::draw_in(
        &lower(&parse(source).tree),
        &lens::FLOW,
        None,
        None,
        Unit::Cell,
        None,
    );
    let drawn = terminal::draw(&scene, terminal::Options::default());
    assert!(drawn.is_ok(), "{drawn:?}");
}

// The boxes of this flow alone are wider than 100 columns, so no set of
// moves fits, and the heads keep their columns for a caller that allows more.
#[test]
fn a_flow_too_wide_for_a_terminal_keeps_the_columns_of_its_heads_down() {
    let name = "a service with a long name ".repeat(2);
    let source = format!("A -> B\nB -> A\nA -> {name}one, {name}two\n");
    let at = picture(&source);
    let (grid, _) = faults(&at);
    assert!(grid.width() > 100, "{} columns", grid.width());
    assert!(!at.layout.seed.no_heads_apart);
    let again = layout(&at.bound.graph, &Options::CELLS, Some(&at.layout.seed));
    assert_eq!(again.paths, at.layout.paths);
}

#[test]
fn the_ranks_run_down_on_cells() {
    let at = picture(DIAGRAMS[0].1).layout;
    for (node, r) in at.nodes.iter().enumerate() {
        for (other, s) in at.nodes.iter().enumerate() {
            if at.ranks[node] < at.ranks[other] {
                assert!(r.y + r.height < s.y, "box {node} is not above box {other}");
            }
        }
    }
}

/// A fixed sequence of numbers, so a failure repeats.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % limit as u64).expect("the limit is a usize")
    }
}

const WORDS: [&str; 8] = [
    "go",
    "retry",
    "fan out",
    "back in",
    "skip over",
    "a long retry label",
    "ok",
    "send",
];

/// A flow of three to eight boxes and up to twelve links, half of them
/// labelled, and now and then a group around two boxes.
fn flow(random: &mut Random) -> String {
    let boxes = 3 + random.below(6);
    let mut lines = Vec::new();
    if random.below(4) == 0 {
        let a = random.below(boxes);
        lines.push(format!("Group {{ N{a}, N{} }}\n", (a + 1) % boxes));
    }
    for _ in 0..boxes + random.below(boxes + 1).min(12 - boxes) {
        let (a, b) = (random.below(boxes), random.below(boxes));
        if a == b {
            continue;
        }
        lines.push(if random.below(2) == 0 {
            format!("N{a} -> N{b}: {}\n", WORDS[random.below(WORDS.len())])
        } else {
            format!("N{a} -> N{b}\n")
        });
    }
    lines.concat()
}

/// The count of the generated flows down on cells where a label lies on a
/// part of its own line that another link shares. Such a part is the line of
/// a split or of a join, where the two links leave or reach a box at one
/// port, and a labelled link then takes a port of its own. Over 3000 flows,
/// 5 still have such a label, all of them flows with a group.
const SHARED_STRETCHES: usize = 0;

#[test]
fn no_label_covers_the_line_of_another_link_in_300_generated_flows_down() {
    let mut random = Random(0x2545_F491_4F6C_DD1D);
    let (mut other_faults, mut shared) = (Vec::new(), 0);
    for case in 0..300 {
        let source = flow(&mut random);
        let (_, found) = faults(&picture(&source));
        let others: Vec<&str> = found
            .iter()
            .map(String::as_str)
            .filter(|fault| !fault.contains("its own link shares"))
            .collect();
        if !others.is_empty() {
            other_faults.push(format!("case {case}:\n{source}{}", others.join("\n")));
        }
        shared += usize::from(
            found
                .iter()
                .any(|fault| fault.contains("its own link shares")),
        );
    }
    assert!(other_faults.is_empty(), "{}", other_faults.join("\n\n"));
    assert_eq!(
        shared, SHARED_STRETCHES,
        "the count of flows with a label on a shared part of its own line"
    );
}
