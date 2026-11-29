//! SPIKE-187: can a terminal picture of the reference file fit in 100 columns?
//!
//! The program measures three ways to draw `examples/checkout.horse` on a
//! grid of character cells, prints a table, and writes each picture that it
//! draws to `pictures/`. It reads the crate through its public interface and
//! changes nothing in it.
//!
//! - scale: the pixel scene of `horsegirl draw`, divided by a cell size.
//! - across: the layout again, left to right, with each box and label sized
//!   in cells instead of pixels.
//! - down: the same, with the ranks top to bottom. The layout knows only left
//!   to right, so the graph goes in with its two axes swapped and the picture
//!   comes out swapped back.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use horsegirl_core::layout::{self, Graph, Layout};
use horsegirl_core::lens::{self, Bound};
use horsegirl_core::model::{Model, lower};
use horsegirl_core::scene::{Rect, Role, Scene};
use horsegirl_core::syntax::parse;
use horsegirl_core::text::Style;

/// The style of `horsegirl draw`.
const STYLE: Style = Style { size: 14.0 };

/// The width of the terminal that SPIKE-187 asks about.
const LIMIT: usize = 100;

/// The width of one cell of a monospace face at 14 px: 0.6 em, the advance of
/// the common monospace faces of a terminal.
const MONO: f64 = 8.4;

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "../../examples/checkout.horse".to_owned());
    let source = std::fs::read_to_string(&path).expect("the reference file reads");
    let model = lower(&parse(&source).tree);
    let flow = lens::find("flow").expect("flow is a lens");
    let out = Path::new("pictures");
    std::fs::create_dir_all(out).expect("pictures/ can be made");

    let scene = lens::draw(&model, flow, STYLE);
    let bound = lens::bind(&model, flow, STYLE);
    let picture = layout::layout(&bound.graph, None);
    let ranks = picture.ranks.iter().max().map_or(0, |r| r + 1);
    println!(
        "pixel scene: {:.0} x {:.0} px, {ranks} ranks, {} things, {} links",
        scene.width,
        scene.height,
        bound.graph.nodes.len(),
        bound.graph.links.len()
    );
    println!(
        "widest box of each rank, in cells of name + 4: {}",
        widest_boxes(&model, &bound, &picture)
    );
    println!();

    scale(&scene);
    println!();

    println!("| option | px per column | px per row | columns | rows | conflicts |");
    println!("| --- | --- | --- | --- | --- | --- |");
    for column in [6.0, 8.0, 10.0, 12.0] {
        let grid = cells(&model, Direction::Across, column, 12.0);
        let name = format!("across-{column}");
        row(&name, column, 12.0, &grid);
        std::fs::write(out.join(format!("{name}.txt")), grid.render()).expect("write");
    }
    for row_px in [12.0, 24.0, 36.0] {
        let grid = cells(&model, Direction::Down, 12.0, row_px);
        let name = format!("down-{row_px}");
        row(&name, 12.0, row_px, &grid);
        std::fs::write(out.join(format!("{name}.txt")), grid.render()).expect("write");
    }
}

fn row(name: &str, column: f64, row: f64, grid: &Grid) {
    let (width, height) = grid.size();
    println!(
        "| {name} | {column} | {row} | {width} | {height} | {} |",
        grid.conflicts.summary()
    );
}

/// For each rank, the widest box in cells: the name, a space and a border at
/// each side.
fn widest_boxes(model: &Model, bound: &Bound, picture: &Layout) -> String {
    let ranks = picture.ranks.iter().max().map_or(0, |r| r + 1);
    let mut widest = vec![0; ranks];
    for (node, &thing) in bound.nodes.iter().enumerate() {
        let r = picture.ranks[node];
        widest[r] = widest[r].max(model.things[thing].name.chars().count() + 4);
    }
    let sum: usize = widest.iter().sum();
    let parts: Vec<String> = widest.iter().map(ToString::to_string).collect();
    format!("{} = {sum}", parts.join(" + "))
}

/// Option 1: keep the pixel scene and divide every position by a cell size.
///
/// A name fits its box when the box is at least its characters and two
/// borders wide. A link label fits when its box in the scene, which the layout
/// kept clear, holds its characters.
fn scale(scene: &Scene) {
    // Each name and link label: the px of its box, and the cells it needs.
    let labels: Vec<(f64, usize, &str)> = scene
        .shapes
        .iter()
        .filter_map(|shape| match shape.role {
            Role::Thing => Some((shape.rect.width, chars(&shape.of[0]) + 2, &*shape.of[0])),
            Role::Label if shape.of.len() == 2 => {
                Some((shape.rect.width, chars(&shape.text), &*shape.text))
            }
            _ => None,
        })
        .collect();
    let overflow = |cell: f64| -> Vec<String> {
        labels
            .iter()
            .filter_map(|&(room, need, text)| {
                let have = (room / cell).floor();
                (have < real(need)).then(|| format!("{text} ({have}/{need})"))
            })
            .collect()
    };
    let (largest, tightest) = labels
        .iter()
        .map(|&(room, need, text)| (room / real(need), text))
        .fold((f64::INFINITY, ""), |a, b| if b.0 < a.0 { b } else { a });
    let fit = scene.width / real(LIMIT);
    println!("option scale ({} labels):", labels.len());
    for (what, cell) in [("a monospace face at 14 px", MONO), ("100 columns", fit)] {
        let over = overflow(cell);
        println!(
            "  {what}: {cell:.2} px per column, {:.0} columns, {} labels overflow: {}",
            (scene.width / cell).ceil(),
            over.len(),
            over.join(", ")
        );
    }
    println!(
        "  every label fits at {largest:.2} px per column or less, set by `{tightest}`: {:.0} columns",
        (scene.width / largest).ceil()
    );
    println!(
        "  at 100 columns two upright lines {} px apart are {:.2} columns apart, so they can share a column",
        layout::BEND_GAP,
        layout::BEND_GAP / fit
    );
}

#[derive(Clone, Copy, PartialEq)]
enum Direction {
    /// Ranks are columns, as `horsegirl draw` gives them.
    Across,
    /// Ranks are rows.
    Down,
}

/// Options 2 and 3: run the layout again with every size in cells.
///
/// The layout is in px and its gaps are constants, so a cell is a number of
/// px on each axis: `column` px wide and `row` px high. A box is its name
/// plus four cells wide and three cells high; a label is its characters wide
/// and one cell high.
fn cells(model: &Model, direction: Direction, column: f64, row: f64) -> Grid {
    let flow = lens::find("flow").expect("flow is a lens");
    let mut bound = lens::bind(model, flow, STYLE);
    // The layout reads x as the axis of the ranks. Down swaps the axes.
    let (ax, ay) = match direction {
        Direction::Across => (column, row),
        Direction::Down => (row, column),
    };
    let size = |across: usize, high: usize| match direction {
        Direction::Across => (real(across) * ax, real(high) * ay),
        Direction::Down => (real(high) * ax, real(across) * ay),
    };
    let graph: &mut Graph = &mut bound.graph;
    for (node, &thing) in graph.nodes.iter_mut().zip(&bound.nodes) {
        let (w, h) = size(chars(&model.things[thing].name) + 4, 3);
        node.width = w;
        node.height = h;
    }
    for (group, &thing) in graph.groups.iter_mut().zip(&bound.groups) {
        // The layout keeps a group as wide as its name along x. Down has no
        // such room: the name is along y, and the picture shows whether it
        // fits.
        group.width = match direction {
            Direction::Across => real(chars(&model.things[thing].name) + 2) * ax,
            Direction::Down => ax,
        };
    }
    for (label, &id) in graph.labels.iter_mut().zip(&bound.links) {
        if let Some(label) = label {
            let (w, h) = size(chars(&model.links[id].labels.join(", ")), 1);
            label.width = w;
            label.height = h;
        }
    }
    let picture = layout::layout(graph, None);

    // From the layout's px to a cell: (column, row). Cell k covers the px
    // from k cells to k + 1 cells, so the middle of a box three cells high
    // is on its middle row, and a point on a right border is just outside.
    let at = |x: f64, y: f64| -> (i64, i64) {
        match direction {
            Direction::Across => (floor(x / ax), floor(y / ay)),
            Direction::Down => (floor(y / ay), floor(x / ax)),
        }
    };
    let rect = |r: Rect, width: i64, height: i64| -> Area {
        let (column, row) = at(r.x, r.y);
        Area {
            column,
            row,
            width,
            height,
        }
    };
    let mut grid = Grid::default();
    for (g, &thing) in bound.groups.iter().enumerate() {
        let Some(r) = picture.groups[g] else { continue };
        let (w, h) = match direction {
            Direction::Across => (r.width / ax, r.height / ay),
            Direction::Down => (r.height / ay, r.width / ax),
        };
        let area = rect(r, cell(w), cell(h));
        grid.group(area, &model.things[thing].name);
    }
    let things: Vec<Area> = bound
        .nodes
        .iter()
        .enumerate()
        .map(|(node, &thing)| {
            rect(
                picture.nodes[node],
                count(chars(&model.things[thing].name) + 4),
                3,
            )
        })
        .collect();
    for (link, path) in picture.paths.iter().enumerate() {
        let points: Vec<(i64, i64)> = path.iter().map(|p| at(p.x, p.y)).collect();
        grid.link(link, &points, &things);
    }
    for (area, &thing) in things.iter().zip(&bound.nodes) {
        grid.thing(*area, &model.things[thing].name);
    }
    for (link, &id) in bound.links.iter().enumerate() {
        if let Some(centre) = picture.labels[link] {
            let text = model.links[id].labels.join(", ");
            grid.label(link, at(centre.x, centre.y), &text);
        }
    }
    grid
}

/// A box on the grid, in cells.
#[derive(Clone, Copy)]
struct Area {
    column: i64,
    row: i64,
    width: i64,
    height: i64,
}

impl Area {
    fn holds(&self, (c, r): (i64, i64)) -> bool {
        c >= self.column
            && c < self.column + self.width
            && r >= self.row
            && r < self.row + self.height
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mark {
    Empty,
    GroupBorder,
    Border,
    Inside,
    Across(usize),
    Up(usize),
    Corner(usize),
    Text(Option<usize>),
}

/// What a cell held before something else was drawn over it, counted.
#[derive(Default)]
struct Conflicts {
    /// A line drawn over a box: a border or its inside.
    line_in_box: usize,
    /// A line drawn along a line of another link.
    shared_line: usize,
    /// A character of a label drawn over a line of another link.
    label_on_line: usize,
    /// A character of a label drawn over a box, a border or another label.
    label_on_shape: usize,
    /// A name with more characters than its box has room for.
    overflow: usize,
}

impl Conflicts {
    fn summary(&self) -> String {
        format!(
            "{} line in box, {} shared line, {} label on line, {} label on shape, {} overflow",
            self.line_in_box,
            self.shared_line,
            self.label_on_line,
            self.label_on_shape,
            self.overflow
        )
    }
}

#[derive(Default)]
struct Grid {
    /// Each cell that holds something, by row and then column. A label of
    /// the first rank can start left of every box, so a cell can be negative.
    cells: BTreeMap<(i64, i64), (char, Mark)>,
    conflicts: Conflicts,
}

impl Grid {
    fn get(&self, at: (i64, i64)) -> Mark {
        self.cells.get(&(at.1, at.0)).map_or(Mark::Empty, |x| x.1)
    }

    fn put(&mut self, (c, r): (i64, i64), ch: char, mark: Mark) {
        self.cells.insert((r, c), (ch, mark));
    }

    fn frame(&mut self, a: Area, mark: Mark, [h, v, corner]: [char; 3]) {
        for c in a.column..a.column + a.width {
            for r in a.row..a.row + a.height {
                let edge_c = c == a.column || c == a.column + a.width - 1;
                let edge_r = r == a.row || r == a.row + a.height - 1;
                let ch = match (edge_c, edge_r) {
                    (true, true) => corner,
                    (false, true) => h,
                    (true, false) => v,
                    (false, false) => {
                        if mark == Mark::Border {
                            self.put((c, r), ' ', Mark::Inside);
                        }
                        continue;
                    }
                };
                self.put((c, r), ch, mark);
            }
        }
    }

    fn group(&mut self, a: Area, name: &str) {
        self.frame(a, Mark::GroupBorder, ['.', ':', '.']);
        for (i, ch) in name.chars().enumerate() {
            let at = (a.column + 2 + count(i), a.row + 1);
            self.text(at, ch, None);
        }
    }

    fn thing(&mut self, a: Area, name: &str) {
        self.frame(a, Mark::Border, ['-', '|', '+']);
        let room = a.width - 4;
        let n = count(chars(name));
        if n > room {
            self.conflicts.overflow += 1;
        }
        let start = a.column + 2 + (room - n).max(0) / 2;
        for (i, ch) in name.chars().enumerate() {
            let at = (start + count(i), a.row + 1);
            self.put(at, ch, Mark::Text(None));
        }
    }

    fn text(&mut self, at: (i64, i64), ch: char, link: Option<usize>) {
        match self.get(at) {
            Mark::Empty | Mark::GroupBorder => {}
            Mark::Across(l) | Mark::Up(l) | Mark::Corner(l) => {
                if Some(l) != link {
                    self.conflicts.label_on_line += 1;
                }
            }
            Mark::Border | Mark::Inside | Mark::Text(_) => self.conflicts.label_on_shape += 1,
        }
        self.put(at, ch, Mark::Text(link));
    }

    fn label(&mut self, link: usize, (c, r): (i64, i64), text: &str) {
        let n = count(chars(text));
        let start = c - n / 2;
        for (i, ch) in text.chars().enumerate() {
            self.text((start + count(i), r), ch, Some(link));
        }
    }

    fn link(&mut self, link: usize, points: &[(i64, i64)], things: &[Area]) {
        let mut cells: Vec<(i64, i64)> = Vec::new();
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs());
            for s in 0..=steps {
                let t = |from: i64, to: i64| from + (to - from).signum() * s.min((to - from).abs());
                let p = (t(a.0, b.0), t(a.1, b.1));
                if cells.last() != Some(&p) {
                    cells.push(p);
                }
            }
        }
        // A path starts and ends on a border; the line keeps off both boxes.
        let inside = |p: (i64, i64)| things.iter().any(|a| a.holds(p));
        while cells.len() > 2 && inside(cells[0]) {
            cells.remove(0);
        }
        while cells.len() > 2 && inside(cells[cells.len() - 1]) {
            cells.pop();
        }
        let last = cells.len() - 1;
        for (i, &p) in cells.iter().enumerate() {
            let prev = if i > 0 { Some(cells[i - 1]) } else { None };
            let next = cells.get(i + 1).copied();
            let level = |q: Option<(i64, i64)>| q.is_some_and(|q| q.1 == p.1);
            let upright = |q: Option<(i64, i64)>| q.is_some_and(|q| q.0 == p.0);
            let (ch, mark) = if i == last {
                let from = prev.expect("a path has two cells");
                let head = match (p.0 - from.0, p.1 - from.1) {
                    (d, 0) if d > 0 => '>',
                    (d, 0) if d < 0 => '<',
                    (0, d) if d > 0 => 'v',
                    _ => '^',
                };
                let mark = if level(prev) {
                    Mark::Across(link)
                } else {
                    Mark::Up(link)
                };
                (head, mark)
            } else if (level(prev) || i == 0) && (level(next) || i == last) {
                ('-', Mark::Across(link))
            } else if (upright(prev) || i == 0) && (upright(next) || i == last) {
                ('|', Mark::Up(link))
            } else {
                ('+', Mark::Corner(link))
            };
            let before = self.get(p);
            let ch = match (before, mark) {
                (Mark::Border | Mark::Inside, _) => {
                    self.conflicts.line_in_box += 1;
                    ch
                }
                (Mark::Across(l), Mark::Across(_)) | (Mark::Up(l), Mark::Up(_)) if l != link => {
                    self.conflicts.shared_line += 1;
                    ch
                }
                (Mark::Across(l), Mark::Up(_)) | (Mark::Up(l), Mark::Across(_)) if l != link => '+',
                _ => ch,
            };
            self.put(p, ch, mark);
        }
    }

    /// The first and last column and row that hold something.
    fn bounds(&self) -> (i64, i64, i64, i64) {
        let filled = || {
            self.cells
                .iter()
                .filter(|(_, c)| c.0 != ' ')
                .map(|(k, _)| *k)
        };
        let rows = filled().map(|k| k.0);
        let columns = filled().map(|k| k.1);
        (
            columns.clone().min().unwrap_or(0),
            columns.max().unwrap_or(0),
            rows.clone().min().unwrap_or(0),
            rows.max().unwrap_or(0),
        )
    }

    fn size(&self) -> (i64, i64) {
        let (left, right, top, bottom) = self.bounds();
        (right - left + 1, bottom - top + 1)
    }

    fn render(&self) -> String {
        let (left, right, top, bottom) = self.bounds();
        let mut out = String::new();
        for r in top..=bottom {
            let line: String = (left..=right)
                .map(|c| self.cells.get(&(r, c)).map_or(' ', |x| x.0))
                .collect();
            writeln!(out, "{}", line.trim_end()).expect("a String takes any write");
        }
        out
    }
}

fn count(n: usize) -> i64 {
    i64::try_from(n).expect("a count of cells is small")
}

fn chars(text: &str) -> usize {
    text.chars().count()
}

#[expect(clippy::cast_precision_loss, reason = "a count of cells is small")]
fn real(count: usize) -> f64 {
    count as f64
}

#[expect(clippy::cast_possible_truncation, reason = "a cell index is small")]
fn floor(value: f64) -> i64 {
    value.floor() as i64
}

#[expect(clippy::cast_possible_truncation, reason = "a cell count is small")]
fn cell(value: f64) -> i64 {
    value.round() as i64
}
