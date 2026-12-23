//! The text backend: a scene in character cells, drawn as lines of text.
//!
//! The backend reads a scene and nothing else. The scene must be in cells,
//! as `lens::draw_in` gives it with `Unit::Cell`: every position is a whole
//! cell, and a position names the cell whose top-left corner it is. The
//! backend draws the shapes in the order of the scene, so a later shape
//! covers an earlier one, and the labels come last.
//!
//! A line is a set of the four sides of its cell that it leaves by, so two
//! lines that meet or cross draw as one joint. A path starts and ends on the
//! border of a box, and the line keeps off both boxes: its first cell is
//! outside the box it leaves, and its arrow head is outside the box it
//! reaches.

use crate::scene::{Point, Rect, Role, Scene, Shape, columns};

/// The characters that a picture draws with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charset {
    /// Printable ASCII only: a box is `+`, `-` and `|`, a group is `.` and
    /// `:`, and an arrow head is `v`, `^`, `<` or `>`.
    Ascii,
    /// The box-drawing characters of Unicode: a box is `┌─┐`, a group has
    /// round corners and dashed sides, and an arrow head is a triangle.
    Boxes,
}

/// The width limit of a picture when the reader names none, in columns.
pub const WIDTH: usize = 100;

/// How the backend draws a scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub charset: Charset,
    /// The most columns that the picture can take.
    pub width: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            charset: Charset::Ascii,
            width: WIDTH,
        }
    }
}

/// A picture that is wider than its limit. The backend gives no picture
/// then, since a cut picture would draw a link to nowhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooWide {
    /// The columns that the picture takes.
    pub width: usize,
    /// The limit that it passes.
    pub limit: usize,
}

/// Draws `scene` as lines of text, each ended by a newline, with no space at
/// the end of a line.
///
/// # Errors
///
/// [`TooWide`] when the picture takes more columns than `options.width`.
pub fn draw(scene: &Scene, options: Options) -> Result<String, TooWide> {
    let mut grid = Grid::around(scene);
    let things: Vec<Area> = scene
        .shapes
        .iter()
        .filter(|shape| matches!(shape.role, Role::Thing | Role::Activation))
        .map(|shape| Area::of(shape.rect))
        .collect();
    let charset = options.charset;
    for shape in &scene.shapes {
        match shape.role {
            Role::Group | Role::Lane => grid.frame(Area::of(shape.rect), group(charset), false),
            Role::Thing | Role::Activation | Role::Mark | Role::Rule => {
                grid.frame(Area::of(shape.rect), thing(charset), true);
            }
            Role::Link => grid.line(&shape.points, &things, Some(charset)),
            Role::Lifeline | Role::Track | Role::Guide => grid.line(&shape.points, &things, None),
            Role::Label => grid.text(shape),
        }
    }
    let picture = grid.render(charset);
    let width = grid.width();
    if width > options.width {
        return Err(TooWide {
            width,
            limit: options.width,
        });
    }
    Ok(picture)
}

/// The side of a cell that a line leaves by.
const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cell {
    Blank,
    /// A line, as the sides that it leaves by.
    Line(u8),
    /// A character that no later line joins: a border or an arrow head.
    Char(char),
    /// A character of a label and the marks that combine with it, as an
    /// index into [`Grid::texts`].
    Text(usize),
    /// The second column of a wide character of a label.
    Covered,
}

/// A box on the grid, in whole cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Area {
    column: usize,
    row: usize,
    width: usize,
    height: usize,
}

impl Area {
    fn of(rect: Rect) -> Self {
        Self {
            column: whole(rect.x),
            row: whole(rect.y),
            width: whole(rect.width),
            height: whole(rect.height),
        }
    }

    fn holds(&self, (column, row): (usize, usize)) -> bool {
        (self.column..self.column + self.width).contains(&column)
            && (self.row..self.row + self.height).contains(&row)
    }
}

/// The characters of a frame: the top-left, top, top-right, side,
/// bottom-left, bottom and bottom-right.
type Frame = [char; 7];

fn thing(charset: Charset) -> Frame {
    match charset {
        Charset::Ascii => ['+', '-', '+', '|', '+', '-', '+'],
        Charset::Boxes => ['┌', '─', '┐', '│', '└', '─', '┘'],
    }
}

fn group(charset: Charset) -> Frame {
    match charset {
        Charset::Ascii => ['.', '.', '.', ':', '.', '.', '.'],
        Charset::Boxes => ['╭', '┄', '╮', '┆', '╰', '┄', '╯'],
    }
}

struct Grid {
    columns: usize,
    cells: Vec<Cell>,
    texts: Vec<String>,
}

impl Grid {
    /// A blank grid that holds every shape and every point of `scene`. A
    /// point can lie on the far border of a box, one cell past the corner of
    /// the scene.
    fn around(scene: &Scene) -> Self {
        let points = scene.shapes.iter().flat_map(|shape| &shape.points);
        let columns = points
            .clone()
            .map(|p| whole(p.x) + 1)
            .fold(whole(scene.width), usize::max);
        let rows = points
            .map(|p| whole(p.y) + 1)
            .fold(whole(scene.height), usize::max);
        Self {
            columns,
            cells: vec![Cell::Blank; columns * rows],
            texts: Vec::new(),
        }
    }

    fn get(&self, (column, row): (usize, usize)) -> Option<Cell> {
        (column < self.columns)
            .then(|| self.cells.get(row * self.columns + column).copied())
            .flatten()
    }

    fn set(&mut self, (column, row): (usize, usize), cell: Cell) {
        if column < self.columns
            && let Some(slot) = self.cells.get_mut(row * self.columns + column)
        {
            *slot = cell;
        }
    }

    /// Draws the border of `area`. A box also clears its inside, so it
    /// covers what an earlier shape drew there; a group keeps its parts.
    fn frame(&mut self, area: Area, frame: Frame, fill: bool) {
        let [
            top_left,
            top,
            top_right,
            side,
            bottom_left,
            bottom,
            bottom_right,
        ] = frame;
        if area.width == 0 || area.height == 0 {
            return;
        }
        let (right, foot) = (area.column + area.width - 1, area.row + area.height - 1);
        for row in area.row..=foot {
            for column in area.column..=right {
                let edge = (column == area.column, column == right);
                let c = match (row == area.row, row == foot, edge) {
                    (true, _, (true, _)) => top_left,
                    (true, _, (_, true)) => top_right,
                    (true, _, _) => top,
                    (_, true, (true, _)) => bottom_left,
                    (_, true, (_, true)) => bottom_right,
                    (_, true, _) => bottom,
                    (_, _, (true, _) | (_, true)) => side,
                    _ if fill => ' ',
                    _ => continue,
                };
                self.set((column, row), Cell::Char(c));
            }
        }
    }

    /// Draws the line of a path through its points, from its first cell
    /// outside a box to its last. With a charset, the last cell is an arrow
    /// head.
    fn line(&mut self, points: &[Point], things: &[Area], head: Option<Charset>) {
        let mut cells = path(points);
        let inside = |p: (usize, usize)| things.iter().any(|area| area.holds(p));
        // The line leaves the box it starts at, so its first cell joins the
        // border it leaves.
        let mut start = 0;
        while cells.len() - start > 2 && inside(cells[start]) {
            start += 1;
        }
        let mut end = cells.len();
        while end - start > 2 && inside(cells[end - 1]) {
            end -= 1;
        }
        let before = start.checked_sub(1).map(|i| cells[i]);
        cells = cells[start..end].to_vec();
        let Some(&last) = cells.last() else { return };
        let mut sides = vec![0; cells.len()];
        if let Some(before) = before {
            sides[0] |= side(cells[0], before);
        }
        for (i, pair) in cells.windows(2).enumerate() {
            sides[i] |= side(pair[0], pair[1]);
            sides[i + 1] |= side(pair[1], pair[0]);
        }
        for (&p, &sides) in cells.iter().zip(&sides) {
            let joined = match self.get(p) {
                Some(Cell::Line(old)) => old | sides,
                _ => sides,
            };
            self.set(p, Cell::Line(joined));
        }
        if let (Some(charset), Some(&from)) = (head, cells.iter().rev().nth(1)) {
            self.set(last, Cell::Char(arrow(charset, side(from, last))));
        }
    }

    /// Writes the text of a label from the top-left cell of its box. A wide
    /// character takes two cells, and a mark that combines stays in the
    /// cell of the character before it, as a terminal shows them. A control
    /// character is written as U+FFFD: a terminal would act on it, so an
    /// escape in a name could set the title of the window or clear the
    /// screen, and a tab would move the rest of the row.
    fn text(&mut self, label: &Shape) {
        let (mut column, row) = (whole(label.rect.x), whole(label.rect.y));
        let mut pending = String::new();
        let mut last: Option<usize> = None;
        for c in label.text.chars() {
            let c = if c.is_control() { '\u{FFFD}' } else { c };
            let width = columns(c);
            if width == 0 {
                match last {
                    Some(i) => self.texts[i].push(c),
                    None => pending.push(c),
                }
                continue;
            }
            pending.push(c);
            let i = self.texts.len();
            self.texts.push(std::mem::take(&mut pending));
            last = Some(i);
            self.set((column, row), Cell::Text(i));
            for more in 1..width {
                self.set((column + more, row), Cell::Covered);
            }
            column += width;
        }
        // A text of marks alone has no character to combine with. A blank
        // cell, or the inside of a box, gives it a space to sit on; a border
        // or a line keeps its glyph, since the text takes no column of its
        // own.
        let seat = self.cells.get(row * self.columns + column);
        if !pending.is_empty() && matches!(seat, Some(Cell::Blank | Cell::Char(' '))) {
            pending.insert(0, ' ');
            let i = self.texts.len();
            self.texts.push(pending);
            self.set((column, row), Cell::Text(i));
        }
    }

    /// The columns of the widest row, up to its last cell that is not blank.
    fn width(&self) -> usize {
        self.cells
            .chunks(self.columns.max(1))
            .filter_map(|row| row.iter().rposition(|&cell| cell != Cell::Blank))
            .map(|last| last + 1)
            .max()
            .unwrap_or(0)
    }

    fn render(&self, charset: Charset) -> String {
        let mut out = String::new();
        let mut lines: Vec<String> = self
            .cells
            .chunks(self.columns.max(1))
            .map(|row| {
                let mut line = String::new();
                for &cell in row {
                    match cell {
                        Cell::Text(i) => line.push_str(&self.texts[i]),
                        Cell::Covered => {}
                        cell => line.push(glyph(cell, charset)),
                    }
                }
                line.trim_end().to_owned()
            })
            .collect();
        while lines.last().is_some_and(String::is_empty) {
            lines.pop();
        }
        for line in lines {
            out.push_str(&line);
            out.push('\n');
        }
        out
    }
}

/// Each cell that a path passes, in order, once. A path runs at right
/// angles, so each step is along one axis.
fn path(points: &[Point]) -> Vec<(usize, usize)> {
    let mut cells: Vec<(usize, usize)> = Vec::new();
    let at = |p: &Point| (whole(p.x), whole(p.y));
    for pair in points.windows(2) {
        let (from, to) = (at(&pair[0]), at(&pair[1]));
        let toward = |a: usize, b: usize, s: usize| {
            if b >= a {
                a + s.min(b - a)
            } else {
                a - s.min(a - b)
            }
        };
        let steps = from.0.abs_diff(to.0).max(from.1.abs_diff(to.1));
        for s in 0..=steps {
            let p = (toward(from.0, to.0, s), toward(from.1, to.1, s));
            if cells.last() != Some(&p) {
                cells.push(p);
            }
        }
    }
    cells
}

/// The side of the cell `from` that leads to the cell `to` beside it.
fn side(from: (usize, usize), to: (usize, usize)) -> u8 {
    if to.1 < from.1 {
        UP
    } else if to.1 > from.1 {
        DOWN
    } else if to.0 < from.0 {
        LEFT
    } else {
        RIGHT
    }
}

/// The arrow head of a line that last moved to the side `toward`.
fn arrow(charset: Charset, toward: u8) -> char {
    match (charset, toward) {
        (Charset::Ascii, UP) => '^',
        (Charset::Ascii, DOWN) => 'v',
        (Charset::Ascii, LEFT) => '<',
        (Charset::Ascii, _) => '>',
        (Charset::Boxes, UP) => '▲',
        (Charset::Boxes, DOWN) => '▼',
        (Charset::Boxes, LEFT) => '◀',
        (Charset::Boxes, _) => '▶',
    }
}

fn glyph(cell: Cell, charset: Charset) -> char {
    let sides = match cell {
        Cell::Blank | Cell::Text(_) | Cell::Covered => return ' ',
        Cell::Char(c) => return c,
        Cell::Line(sides) => sides,
    };
    let upright = sides & (UP | DOWN);
    let level = sides & (LEFT | RIGHT);
    match charset {
        Charset::Ascii if level == 0 => '|',
        Charset::Ascii if upright == 0 => '-',
        Charset::Ascii => '+',
        Charset::Boxes => match sides {
            s if level == 0 && s != 0 => '│',
            s if upright == 0 && s != 0 => '─',
            s if s == DOWN | RIGHT => '┌',
            s if s == DOWN | LEFT => '┐',
            s if s == UP | RIGHT => '└',
            s if s == UP | LEFT => '┘',
            s if s == UP | DOWN | RIGHT => '├',
            s if s == UP | DOWN | LEFT => '┤',
            s if s == LEFT | RIGHT | DOWN => '┬',
            s if s == LEFT | RIGHT | UP => '┴',
            _ => '┼',
        },
    }
}

/// A position of a scene in cells as a cell index. The scene starts at the
/// origin, so no position is below zero.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a position in cells is a small whole number at or above zero"
)]
fn whole(value: f64) -> usize {
    value.round().max(0.0) as usize
}

#[cfg(test)]
mod tests {
    use super::{Charset, Options, TooWide, draw};
    use crate::scene::{Point, Rect, Role, Scene, Shape};

    fn shape(role: Role, rect: Rect, points: Vec<Point>, text: &str) -> Shape {
        Shape {
            role,
            of: Vec::new(),
            rect,
            points,
            text: text.to_owned(),
            facts: Vec::new(),
            step: None,
            guess: false,
            change: None,
        }
    }

    fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    /// Two boxes, one above the other, and a link down between them.
    fn two() -> Scene {
        let point = |x, y| Point { x, y };
        Scene {
            width: 5.0,
            height: 8.0,
            font_size: 1.0,
            colour: None,
            thickness: None,
            story: None,
            focus: None,
            by: None,
            changes: None,
            area: None,
            shapes: vec![
                shape(
                    Role::Link,
                    rect(2.0, 2.0, 0.0, 4.0),
                    vec![point(2.0, 2.0), point(2.0, 5.0)],
                    "",
                ),
                shape(Role::Thing, rect(0.0, 0.0, 5.0, 3.0), Vec::new(), ""),
                shape(Role::Thing, rect(0.0, 5.0, 5.0, 3.0), Vec::new(), ""),
                shape(Role::Label, rect(2.0, 1.0, 1.0, 1.0), Vec::new(), "A"),
                shape(Role::Label, rect(2.0, 6.0, 1.0, 1.0), Vec::new(), "B"),
            ],
        }
    }

    #[test]
    fn a_link_down_draws_a_line_and_a_head_between_two_boxes() {
        let ascii = draw(&two(), Options::default()).unwrap();
        assert_eq!(
            ascii,
            "+---+\n| A |\n+---+\n  |\n  v\n+---+\n| B |\n+---+\n"
        );
        let boxes = Options {
            charset: Charset::Boxes,
            ..Options::default()
        };
        assert_eq!(
            draw(&two(), boxes).unwrap(),
            "┌───┐\n│ A │\n└───┘\n  │\n  ▼\n┌───┐\n│ B │\n└───┘\n"
        );
    }

    #[test]
    fn a_picture_wider_than_its_limit_is_an_error_with_both_numbers() {
        let narrow = Options {
            width: 4,
            ..Options::default()
        };
        assert_eq!(draw(&two(), narrow), Err(TooWide { width: 5, limit: 4 }));
    }

    #[test]
    fn a_control_character_of_a_label_is_written_as_a_replacement_character() {
        let mut scene = two();
        scene.shapes[3].text = "\t".to_owned();
        scene.shapes[4].text = "\u{1b}".to_owned();
        assert_eq!(
            draw(&scene, Options::default()).unwrap(),
            "+---+\n| \u{fffd} |\n+---+\n  |\n  v\n+---+\n| \u{fffd} |\n+---+\n"
        );
    }
}
