//! The scene: positioned shapes that every backend draws.
//!
//! A backend reads the scene and nothing else. The scene holds each box, line
//! and label with its position, its size, its role and the facts that a theme
//! reads, such as `owner`. It holds owned text and no reference into the model.
//!
//! One model gives two scenes, through the same layout code: one in px for
//! the SVG backend, across, and one in character cells for the text backend,
//! down (SPIKE-187). A terminal is too narrow for a flow across, so the two
//! backends draw the same facts, not the same picture. [`Unit`] says which
//! scene is which.
//!
//! The layout decides where things go and gives a [`Placement`]. [`build`]
//! joins the placement with the model: it names each shape, copies its facts
//! and measures each label.
//!
//! A flow places each thing and each link of the model once. A story picture
//! places each step of a story instead, because a link can repeat in a story,
//! and adds lifelines and activation bars (a sequence), lanes and a box for
//! each step that reaches a thing (lanes), or a track for each thing
//! (storyline). A grid places no box and no line: it places the name of each
//! thing at the head of its row and its column, a mark for each link and
//! each rule, and the guides between the rows and between the columns.

use crate::diff::{Change, Changes};
use crate::sort;
use std::fmt::Write as _;

use crate::model::{Fact, Model, Rule, Story, ThingId};
use crate::text::{self, Style};

/// The room between the border of a group and the top-left corner of its
/// name. The layout must leave this room inside each group.
pub const GROUP_INSET: f64 = 8.0;

/// What a shape is a picture of. A theme styles a shape by its role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// A thing that holds nothing: a box.
    Thing,
    /// A thing that holds other things: a box behind its parts.
    Group,
    /// A link: a line from its first point to its last, with an arrow head at
    /// the last.
    Link,
    /// The text of a thing, a group, a link or a lane.
    Label,
    /// The line of time under the box of a thing in a sequence: a line from
    /// its first point to its last, with no arrow head.
    Lifeline,
    /// A bar on a lifeline from a call to its reply.
    Activation,
    /// The band of one owner across a lanes picture, behind its things.
    Lane,
    /// The square in the cell of a grid that a link fills: in the row of its
    /// start and the column of its end.
    Mark,
    /// The cross in the cell of a grid that a `-x` rule keeps empty, in the
    /// place where the mark of a link would be.
    Rule,
    /// The line of a thing across a storyline, from left to right: a path
    /// through its points, with no arrow head. Tracks can cross each other.
    Track,
    /// A faint line between two rows or two columns of a grid, or at its edge,
    /// from its first point to its last. It names nothing.
    Guide,
}

impl Role {
    /// The role as one lower-case word, as the JSON and a CSS class write it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Thing => "thing",
            Role::Group => "group",
            Role::Link => "link",
            Role::Label => "label",
            Role::Lifeline => "lifeline",
            Role::Activation => "activation",
            Role::Lane => "lane",
            Role::Mark => "mark",
            Role::Rule => "rule",
            Role::Track => "track",
            Role::Guide => "guide",
        }
    }
}

/// The length of an arrow head in pixels. The SVG backend draws the head this
/// long, and the layout keeps it clear of the label of its link.
pub const HEAD_LENGTH: f64 = 8.0;

/// The room between a link label and the line that stops at it, in pixels.
pub const LABEL_CUT: f64 = 3.0;

/// What one unit of a scene is, and so how a label is measured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    /// A pixel. A label is as wide as its text in this style.
    Px(Style),
    /// A character cell of a terminal. A label is as many cells wide as the
    /// columns that a terminal gives its text ([`columns`]) and one cell
    /// high, and every position is a whole number of cells.
    Cell,
}

impl Unit {
    /// The box that one line of `text` fills.
    #[must_use]
    pub fn measure(self, text: &str) -> text::Size {
        match self {
            Unit::Px(style) => text::measure(text, style),
            Unit::Cell => text::Size {
                width: cells(text.chars().map(columns).sum()),
                height: 1.0,
            },
        }
    }

    /// The font size of a label in this unit: the size of the style, or one
    /// cell.
    #[must_use]
    pub fn font_size(self) -> f64 {
        match self {
            Unit::Px(style) => style.size,
            Unit::Cell => 1.0,
        }
    }

    /// The room between the top-left corner of a group and its name. On
    /// cells, the name takes the row under the top border, after a border
    /// cell and a space.
    fn inset(self) -> Point {
        match self {
            Unit::Px(_) => Point {
                x: GROUP_INSET,
                y: GROUP_INSET,
            },
            Unit::Cell => Point { x: 2.0, y: 1.0 },
        }
    }
}

/// The columns of a terminal that `c` takes: 2 for a wide character of East
/// Asian scripts and for an emoji from U+1F300, 0 for a mark that combines
/// with the character before it, for a joiner, a variation selector and a
/// skin tone, and 1 for every other character. A control character counts
/// as 1: the text backend writes U+FFFD in its place. The table holds the
/// common ranges of Unicode 15, not every one, so a rare wide or combining
/// character counts as 1, and so does a symbol from U+2600 to U+27BF, such
/// as `✅`, which a terminal can draw in two.
#[must_use]
pub fn columns(c: char) -> usize {
    const NONE: [(u32, u32); 8] = [
        (0x0300, 0x036F),
        (0x1F3FB, 0x1F3FF),
        (0x1AB0, 0x1AFF),
        (0x1DC0, 0x1DFF),
        (0x200B, 0x200F),
        (0x20D0, 0x20FF),
        (0xFE00, 0xFE0F),
        (0xFE20, 0xFE2F),
    ];
    const WIDE: [(u32, u32); 17] = [
        (0x1100, 0x115F),
        (0x2E80, 0x303E),
        (0x3041, 0x33FF),
        (0x3400, 0x4DBF),
        (0x4E00, 0x9FFF),
        (0xA000, 0xA4CF),
        (0xA960, 0xA97F),
        (0xAC00, 0xD7A3),
        (0xF900, 0xFAFF),
        (0xFE30, 0xFE4F),
        (0xFF00, 0xFF60),
        (0xFFE0, 0xFFE6),
        (0x1F300, 0x1F64F),
        (0x1F680, 0x1F6FF),
        (0x1F900, 0x1F9FF),
        (0x1FA70, 0x1FAFF),
        (0x20000, 0x3FFFD),
    ];
    let code = u32::from(c);
    let within = |ranges: &[(u32, u32)]| {
        ranges
            .iter()
            .any(|&(low, high)| (low..=high).contains(&code))
    };
    if within(&NONE) {
        0
    } else if within(&WIDE) {
        2
    } else {
        1
    }
}

#[expect(clippy::cast_precision_loss, reason = "a count of cells is small")]
fn cells(count: usize) -> f64 {
    count as f64
}

/// A position in pixels, or in cells. `x` grows to the right and `y` grows down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// A box in pixels, or in cells: its top-left corner and its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The step of a story that a shape draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepOf {
    /// The number of the step in its story, from 1.
    pub number: usize,
    /// The step answers the open call between the same two things.
    pub reply: bool,
}

/// One shape of the picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub role: Role,
    /// The names of what the shape draws: one name for a thing, a group or
    /// its label, and the two ends of a link or a rule for its shape and its
    /// label. A
    /// backend can tie a shape to the file with these names.
    pub of: Vec<String>,
    /// The box that holds the shape. For a link, the box around its points.
    /// For a label, the box that its text fills: the text is centred in it.
    pub rect: Rect,
    /// The points of a link, a lifeline, a track or a guide, from the start to
    /// the end, with each bend between. Empty for every other role.
    pub points: Vec<Point>,
    /// The text of a label. Empty for every other role.
    pub text: String,
    /// The facts of what the shape draws, in the order of the model. A lane
    /// has the one fact `owner`.
    pub facts: Vec<Fact>,
    /// The step that the shape draws: set on the link and the label of a
    /// step, on an activation (the step of its call) and on a lanes box (the
    /// step that reaches it). `None` on every shape of a flow.
    pub step: Option<StepOf>,
    /// The link or the rule is a guess: every statement of it ends in `?`. A
    /// backend draws the line of a link dashed and the mark of a grid open, so
    /// that each reads apart from what the file states as true. `false` on every other role.
    pub guess: bool,
    /// In a picture of what changed, the version that alone states the
    /// shape. `None` in every other picture.
    pub change: Option<Change>,
}

/// The fact and the groups of a weight picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Area {
    /// The key of the fact whose number sets the area of each box, such as
    /// `size`.
    pub by: String,
    /// The name of each thing that a group holds, with the name of that group.
    /// The boxes alone do not tell: a tiny box can lie on the border of a
    /// group that does not hold it.
    pub inside: Vec<(String, String)>,
}

/// The whole picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    /// The size of the picture. Every shape lies between the origin and this
    /// corner.
    pub width: f64,
    pub height: f64,
    /// The font size of every label, in pixels. A scene in cells has 1.
    pub font_size: f64,
    /// The key of the fact whose value picks the palette slot of a thing, as
    /// the lens binds `colour`. `None` draws every thing in one colour.
    pub colour: Option<String>,
    /// The key of the fact whose number sets the width of each link, as a
    /// `show` line binds `thickness`. `None` draws every link 1 wide. See
    /// [`Scene::thickness`].
    pub thickness: Option<String>,
    /// The name of the story that the picture draws. `None` for a flow.
    pub story: Option<String>,
    /// The thing at the centre of a rings picture. `None` for every other
    /// lens.
    pub focus: Option<String>,
    /// The key of the fact that a seams picture draws a box for each value
    /// of, such as `owner`. `None` for every other lens.
    pub by: Option<String>,
    /// What changed between the two versions that the picture draws. `None`
    /// for a picture of one file.
    pub changes: Option<Changes>,
    /// What a weight picture sizes its boxes by. `None` for every other lens.
    pub area: Option<Area>,
    /// Every shape in the order to draw it: a later shape covers an earlier
    /// one. Guides come first, then lanes, then groups, outer before inner,
    /// then lifelines, activations, tracks, links, marks, rules, things, and then
    /// labels.
    pub shapes: Vec<Shape>,
}

/// The width of the line of the link with the largest number, when a scene
/// binds thickness, in px. Wider, and the line would hide its arrow head,
/// which is [`HEAD_LENGTH`] across.
pub const THICKEST: f64 = 6.0;

/// The width of the line of a link whose number is small, or is no number,
/// when a scene binds thickness, in px. Thinner, and the line is hard to see.
pub const THINNEST: f64 = 1.0;

impl Scene {
    /// The width of the line of `shape`, when it is a link and the scene binds
    /// thickness: in proportion to its number, with the largest number of
    /// the scene [`THICKEST`] wide, and never thinner than [`THINNEST`]. A
    /// link with no number is `THINNEST` wide. `None` when the scene binds no
    /// thickness, or when no link has a number above 0.
    #[must_use]
    pub fn thickness(&self, shape: &Shape) -> Option<f64> {
        let key = self.thickness.as_deref()?;
        if shape.role != Role::Link {
            return None;
        }
        let value = |shape: &Shape| {
            let fact = shape.facts.iter().find(|fact| fact.key == key);
            fact.and_then(|fact| crate::data::number(&fact.value))
        };
        let links = self.shapes.iter().filter(|s| s.role == Role::Link);
        let largest = links.filter_map(value).fold(0.0, f64::max);
        if largest <= 0.0 {
            return None;
        }
        // Divide first: `THICKEST * n` overflows to infinity near `f64::MAX`.
        let width = value(shape).map_or(0.0, |n| n / largest * THICKEST);
        Some(width.max(THINNEST))
    }
}

/// Where the layout put each part of a model.
///
/// `things`, `links`, `labels` and `lifelines` have one entry for each thing
/// or link of the model, at the same index. `None`, or a link with fewer than
/// two points, is not drawn. A flow sets only the first three. A story
/// picture leaves `links` and `labels` empty and sets `story` and `steps`; a
/// lanes picture leaves `things` empty too and sets `occurrences`. A grid
/// sets only `headers`, `marks`, `rules` and `guides`, and a storyline leaves `things` empty and
/// sets `tracks`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placement {
    /// The box of each thing, groups included.
    pub things: Vec<Option<Rect>>,
    /// The points of each link, from its start to its end.
    pub links: Vec<Vec<Point>>,
    /// The centre of the label of each link. A link without a label needs none.
    pub labels: Vec<Option<Point>>,
    /// The story that `steps` draws, as an index into `Model::stories`.
    pub story: Option<usize>,
    /// One entry for each step of the story, in step order.
    pub steps: Vec<Routed>,
    /// The top and the bottom of the lifeline of each thing.
    pub lifelines: Vec<Option<[Point; 2]>>,
    /// Every activation bar, in the order of the calls.
    pub activations: Vec<Activation>,
    /// Every lane, from top to bottom.
    pub lanes: Vec<Band>,
    /// The boxes of a picture that draws a thing once for each step that
    /// reaches it.
    pub occurrences: Vec<Occurrence>,
    /// The centre of each name at the head of a row or a column of a grid,
    /// with the thing that it names. A thing can have two.
    pub headers: Vec<(ThingId, Point)>,
    /// The mark of each link in a grid, at the index of the link in the model.
    pub marks: Vec<Rect>,
    /// The mark of each rule in a grid, at the index of the rule in the
    /// model. `None` when a link or an earlier rule has the cell.
    pub rules: Vec<Option<Rect>>,
    /// The two ends of each guide of a grid, the guides of the rows from top
    /// to bottom and then those of the columns from left to right.
    pub guides: Vec<[Point; 2]>,
    /// The track of each thing of a storyline, from top to bottom at its
    /// start.
    pub tracks: Vec<Track>,
}

/// The path of one step of a story.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Routed {
    /// The points of the step, from its start to its end.
    pub points: Vec<Point>,
    /// The centre of its label. A step without a label needs none.
    pub label: Option<Point>,
    /// The step answers the open call between the same two things.
    pub reply: bool,
}

/// A bar on the lifeline of `thing` from the step `call` to the step `reply`,
/// both indexes into the steps of the story.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Activation {
    pub thing: ThingId,
    pub call: usize,
    pub reply: usize,
    pub rect: Rect,
}

/// The line of one thing across a storyline.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub thing: ThingId,
    /// The points of the line, from left to right.
    pub points: Vec<Point>,
    /// The centre of the name of the thing, left of the start of the line.
    pub name: Point,
}

/// The band of the lane of one owner.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    pub owner: String,
    pub rect: Rect,
}

/// One box of a thing in a picture that draws a thing more than once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Occurrence {
    pub thing: ThingId,
    /// The index of the step that reaches this box, or `None` for the box
    /// that the story starts at.
    pub step: Option<usize>,
    pub rect: Rect,
}

/// Joins a placement in px with the model that it places.
///
/// The scene is moved so that its top-left shape touches the origin.
#[must_use]
pub fn build(model: &Model, placement: &Placement, style: Style) -> Scene {
    build_in(model, placement, Unit::Px(style))
}

/// Joins a placement with the model that it places, with each label measured
/// in `unit`.
///
/// The scene is moved so that its top-left shape touches the origin.
#[must_use]
pub fn build_in(model: &Model, placement: &Placement, unit: Unit) -> Scene {
    let groups = groups(model, placement);
    let leaves = leaves(model, placement);
    let steps = steps(model, placement);
    let story = placement.story.and_then(|s| model.stories.get(s));

    let mut shapes: Vec<Shape> = placement.guides.iter().map(guide).collect();
    shapes.extend(placement.lanes.iter().map(lane));
    for &(id, rect) in &groups {
        shapes.push(thing(model, id, Role::Group, rect, None));
    }
    for (id, line) in placement.lifelines.iter().enumerate() {
        if let (Some(points), Some(_)) = (line, model.things.get(id)) {
            let mut shape = thing(model, id, Role::Lifeline, around(&points[..]), None);
            shape.points = points.to_vec();
            shapes.push(shape);
        }
    }
    for bar in &placement.activations {
        if bar.thing < model.things.len() {
            let step = StepOf {
                number: step_number(story, bar.call),
                reply: false,
            };
            shapes.push(thing(
                model,
                bar.thing,
                Role::Activation,
                bar.rect,
                Some(step),
            ));
        }
    }
    for index in 0..model.links.len() {
        if let Some(points) = placement.links.get(index).filter(|p| p.len() >= 2) {
            shapes.push(link(model, index, points, None));
        }
    }
    shapes.extend(placed(model, &placement.tracks).map(|track| {
        let mut shape = thing(model, track.thing, Role::Track, around(&track.points), None);
        shape.points.clone_from(&track.points);
        shape
    }));
    for &(index, routed, _, step) in steps.iter().filter(|s| s.1.points.len() >= 2) {
        shapes.push(link(model, index, &routed.points, Some(step)));
    }
    let marks = placement.marks.iter().take(model.links.len());
    shapes.extend(
        marks
            .enumerate()
            .map(|(index, &rect)| mark(model, index, rect)),
    );
    for (rule, rect) in model.rules.iter().zip(&placement.rules) {
        shapes.extend(rect.map(|rect| cross(model, rule, rect)));
    }
    for &(id, rect, step) in &leaves {
        shapes.push(thing(model, id, Role::Thing, rect, step));
    }

    shapes.extend(names(model, placement, unit, &groups, &leaves));
    for (index, link) in model.links.iter().enumerate() {
        let drawn = placement.links.get(index).is_some_and(|p| p.len() >= 2);
        let at = placement.labels.get(index).copied().flatten();
        let Some(at) = at.filter(|_| drawn && !link.labels.is_empty()) else {
            continue;
        };
        // A link stated with two labels shows both.
        let text = link.labels.join(", ");
        shapes.push(link_label(model, index, &text, at, unit, None));
    }
    // A step shows the label of its own line of the story, not every label
    // of its link.
    for &(index, routed, text, step) in &steps {
        if let (Some(at), Some(text)) = (routed.label, text) {
            shapes.push(link_label(model, index, text, at, unit, Some(step)));
        }
    }

    origin(Scene {
        width: 0.0,
        height: 0.0,
        font_size: unit.font_size(),
        colour: None,
        thickness: None,
        story: story.map(|story| story.name.clone()),
        focus: None,
        by: None,
        changes: None,
        area: None,
        shapes,
    })
}

/// Each track of a thing that the model holds.
fn placed<'a>(model: &Model, tracks: &'a [Track]) -> impl Iterator<Item = &'a Track> {
    let count = model.things.len();
    tracks.iter().filter(move |track| track.thing < count)
}

fn depth(model: &Model, id: usize) -> usize {
    std::iter::successors(model.things[id].parent, |&p| model.things[p].parent).count()
}

/// A shape of the thing `id`: its box, its lifeline or one of its bars.
fn thing(model: &Model, id: usize, role: Role, rect: Rect, step: Option<StepOf>) -> Shape {
    Shape {
        role,
        of: vec![model.things[id].name.clone()],
        rect,
        points: Vec::new(),
        text: String::new(),
        facts: model.things[id].facts.clone(),
        step,
        guess: false,
        change: None,
    }
}

fn link(model: &Model, index: usize, points: &[Point], step: Option<StepOf>) -> Shape {
    Shape {
        role: Role::Link,
        of: ends(model, index),
        rect: around(points),
        points: points.to_vec(),
        text: String::new(),
        facts: model.links[index].facts.clone(),
        step,
        guess: model.links[index].guess,
        change: None,
    }
}

/// A guide of a grid. It draws no part of the model, so it names nothing.
fn guide(points: &[Point; 2]) -> Shape {
    Shape {
        role: Role::Guide,
        of: Vec::new(),
        rect: around(points),
        points: points.to_vec(),
        text: String::new(),
        facts: Vec::new(),
        step: None,
        guess: false,
        change: None,
    }
}

/// The mark of the link `index` in a cell of a grid.
fn mark(model: &Model, index: usize, rect: Rect) -> Shape {
    Shape {
        role: Role::Mark,
        of: ends(model, index),
        rect,
        points: Vec::new(),
        text: String::new(),
        facts: Vec::new(),
        step: None,
        guess: model.links[index].guess,
        change: None,
    }
}

/// The mark of `rule` in a cell of a grid. It stands for each rule with the
/// same ends, and one firm rule makes it firm.
fn cross(model: &Model, rule: &Rule, rect: Rect) -> Shape {
    let name = |id: ThingId| model.things[id].name.clone();
    Shape {
        role: Role::Rule,
        of: vec![name(rule.from), name(rule.to)],
        rect,
        points: Vec::new(),
        text: String::new(),
        facts: Vec::new(),
        step: None,
        guess: (model.rules.iter())
            .filter(|other| (other.from, other.to) == (rule.from, rule.to))
            .all(|other| other.guess),
        change: None,
    }
}

/// The name of the thing `id` in the box `rect`.
fn label(model: &Model, id: usize, rect: Rect) -> Shape {
    let thing = &model.things[id];
    Shape {
        role: Role::Label,
        of: vec![thing.name.clone()],
        rect,
        points: Vec::new(),
        text: thing.name.clone(),
        facts: thing.facts.clone(),
        step: None,
        guess: false,
        change: None,
    }
}

/// The box of the name of a group or a lane: at its top-left corner.
fn corner(name: &str, rect: Rect, unit: Unit) -> Rect {
    let size = unit.measure(name);
    let inset = unit.inset();
    let at = Point {
        x: rect.x + inset.x + size.width / 2.0,
        y: rect.y + inset.y + size.height / 2.0,
    };
    centred(name, at, unit)
}

/// The first column of the name of a group on cells, `name` at its corner,
/// where the name and a space at each side cross no line. The layout keeps
/// such a stretch at one end of the row (`layout::place`), so the first
/// column is the one at the corner when no stretch is free.
fn free_start(name: Rect, group: Rect, links: &[Vec<Point>]) -> f64 {
    let row = name.y;
    let mut taken: Vec<(f64, f64)> = Vec::new();
    for pair in links.iter().flat_map(|points| points.windows(2)) {
        let (a, b) = (pair[0], pair[1]);
        if a.y.min(b.y) <= row && row <= a.y.max(b.y) {
            taken.push((a.x.min(b.x), a.x.max(b.x)));
        }
    }
    let last = group.x + group.width - 2.0 - name.width;
    let mut start = name.x;
    while start <= last {
        let (left, right) = (start - 1.0, start + name.width);
        if taken.iter().all(|&(from, to)| to < left || right < from) {
            return start;
        }
        start += 1.0;
    }
    name.x
}

/// The box of each placed group. A group is drawn before its parts, so an
/// outer group comes before an inner one. Depth orders them; the sort is
/// stable, so ties keep the order of first mention.
/// The name of each lane, group, thing, grid header and track, in the order
/// to draw them.
fn names(
    model: &Model,
    placement: &Placement,
    unit: Unit,
    groups: &[(ThingId, Rect)],
    leaves: &[(ThingId, Rect, Option<StepOf>)],
) -> Vec<Shape> {
    let mut shapes = Vec::new();
    for band in &placement.lanes {
        let mut name = lane(band);
        name.role = Role::Label;
        name.rect = corner(&band.owner, band.rect, unit);
        name.text.clone_from(&band.owner);
        shapes.push(name);
    }
    for &(id, rect) in groups {
        let name = &model.things[id].name;
        let mut at = corner(name, rect, unit);
        if unit == Unit::Cell {
            at.x = free_start(at, rect, &placement.links);
        }
        shapes.push(label(model, id, at));
    }
    for &(id, rect, _) in leaves {
        let at = Point {
            x: rect.x + rect.width / 2.0,
            y: rect.y + rect.height / 2.0,
        };
        shapes.push(label(model, id, centred(&model.things[id].name, at, unit)));
    }
    for &(id, at) in placement
        .headers
        .iter()
        .filter(|(id, _)| *id < model.things.len())
    {
        shapes.push(label(model, id, centred(&model.things[id].name, at, unit)));
    }
    shapes.extend(placed(model, &placement.tracks).map(|track| {
        let name = &model.things[track.thing].name;
        label(model, track.thing, centred(name, track.name, unit))
    }));
    shapes
}

fn groups(model: &Model, placement: &Placement) -> Vec<(ThingId, Rect)> {
    let mut ordered = model.groups();
    sort::by_key(&mut ordered, |&id| depth(model, id));
    ordered
        .into_iter()
        .filter_map(|id| placement.things.get(id).copied().flatten().map(|r| (id, r)))
        .collect()
}

/// The box of each placed thing that holds nothing, then each occurrence,
/// with the step that reaches it.
fn leaves(model: &Model, placement: &Placement) -> Vec<(ThingId, Rect, Option<StepOf>)> {
    let groups = model.groups();
    let placed = (0..model.things.len())
        .filter(|id| !groups.contains(id))
        .filter_map(|id| {
            placement
                .things
                .get(id)
                .copied()
                .flatten()
                .map(|r| (id, r, None))
        });
    let occurrences = placement
        .occurrences
        .iter()
        .filter(|o| o.thing < model.things.len());
    let story = placement.story.and_then(|s| model.stories.get(s));
    let occurrences = occurrences.map(|o| {
        let step = o.step.map(|k| StepOf {
            number: step_number(story, k),
            reply: false,
        });
        (o.thing, o.rect, step)
    });
    placed.chain(occurrences).collect()
}

/// Each drawn step of the story: its link, its path, the label of its line
/// in the story and its mark. A step that the story does not hold is not
/// drawn, as a link that the model does not hold is not. A step from a
/// thing to itself with no path, as on a storyline, still has its label.
fn steps<'a>(
    model: &'a Model,
    placement: &'a Placement,
) -> Vec<(usize, &'a Routed, Option<&'a str>, StepOf)> {
    let story = placement.story.and_then(|s| model.stories.get(s));
    story
        .map_or(&[][..], |story| story.steps.as_slice())
        .iter()
        .zip(&placement.steps)
        .filter(|(step, routed)| {
            let to_itself = model.links.get(step.link).is_some_and(|l| l.from == l.to);
            routed.points.len() >= 2 || (to_itself && routed.label.is_some())
        })
        .map(|(step, routed)| {
            let mark = StepOf {
                number: step.number,
                reply: routed.reply,
            };
            (step.link, routed, step.label.as_deref(), mark)
        })
        .collect()
}

/// The number in its story of step `index` of `story`, which counts the
/// steps that a selection dropped, or the position from 1 when the story
/// does not hold that step.
fn step_number(story: Option<&Story>, index: usize) -> usize {
    story
        .and_then(|story| story.steps.get(index))
        .map_or(index + 1, |step| step.number)
}

/// The band of a lane. It has the fact `owner`, so a theme colours it as it
/// colours a thing.
fn lane(band: &Band) -> Shape {
    Shape {
        role: Role::Lane,
        of: vec![band.owner.clone()],
        rect: band.rect,
        points: Vec::new(),
        text: String::new(),
        facts: vec![Fact {
            key: "owner".to_owned(),
            value: band.owner.clone(),
        }],
        step: None,
        guess: false,
        change: None,
    }
}

fn link_label(
    model: &Model,
    index: usize,
    text: &str,
    at: Point,
    unit: Unit,
    step: Option<StepOf>,
) -> Shape {
    Shape {
        role: Role::Label,
        of: ends(model, index),
        rect: centred(text, at, unit),
        points: Vec::new(),
        text: text.to_owned(),
        facts: Vec::new(),
        step,
        guess: false,
        change: None,
    }
}

fn ends(model: &Model, link: usize) -> Vec<String> {
    let link = &model.links[link];
    vec![
        model.things[link.from].name.clone(),
        model.things[link.to].name.clone(),
    ]
}

/// The box of `text` with its centre at `at`.
///
/// On cells the corner is rounded to a whole cell, half up: a label of an
/// odd count of characters has its middle character on the centre, and one
/// of an even count has one more character before the centre than after it.
/// The name of a box of its name and four cells starts at its third cell.
fn centred(text: &str, at: Point, unit: Unit) -> Rect {
    let size = unit.measure(text);
    let corner = |centre: f64, length: f64| match unit {
        Unit::Px(_) => centre - length / 2.0,
        Unit::Cell => (centre - length / 2.0 + 0.5).floor(),
    };
    Rect {
        x: corner(at.x, size.width),
        y: corner(at.y, size.height),
        width: size.width,
        height: size.height,
    }
}

fn around(points: &[Point]) -> Rect {
    let (mut left, mut top) = (f64::INFINITY, f64::INFINITY);
    let (mut right, mut bottom) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in points {
        left = left.min(p.x);
        top = top.min(p.y);
        right = right.max(p.x);
        bottom = bottom.max(p.y);
    }
    Rect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    }
}

/// Moves every shape so that the picture starts at the origin, and sets the
/// size of the picture.
fn origin(mut scene: Scene) -> Scene {
    if scene.shapes.is_empty() {
        return scene;
    }
    let corners = scene.shapes.iter().flat_map(|s| {
        let r = s.rect;
        [
            Point { x: r.x, y: r.y },
            Point {
                x: r.x + r.width,
                y: r.y + r.height,
            },
        ]
    });
    let bounds = around(&corners.collect::<Vec<_>>());
    for shape in &mut scene.shapes {
        shape.rect.x -= bounds.x;
        shape.rect.y -= bounds.y;
        for p in &mut shape.points {
            p.x -= bounds.x;
            p.y -= bounds.y;
        }
    }
    scene.width = bounds.width;
    scene.height = bounds.height;
    scene
}

impl Scene {
    /// The scene as JSON, one field on each line, so a change to a picture
    /// shows as a line diff in review.
    ///
    /// The bytes are the same on every machine: fields come in a fixed order,
    /// facts are a list of pairs in the order of the model, and each number
    /// is rounded to two decimals.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out = format!(
            "{{\n  \"width\": {},\n  \"height\": {},\n  \"font_size\": {},\n",
            number(self.width),
            number(self.height),
            number(self.font_size)
        );
        if let Some(key) = &self.colour {
            writeln!(out, "  \"colour\": {},", string(key)).expect("a String takes any write");
        }
        if let Some(name) = &self.story {
            writeln!(out, "  \"story\": {},", string(name)).expect("a String takes any write");
        }
        if let Some(name) = &self.focus {
            writeln!(out, "  \"focus\": {},", string(name)).expect("a String takes any write");
        }
        if let Some(key) = &self.thickness {
            writeln!(out, "  \"thickness\": {},", string(key)).expect("a String takes any write");
        }
        if let Some(key) = &self.by {
            writeln!(out, "  \"by\": {},", string(key)).expect("a String takes any write");
        }
        if let Some(area) = &self.area {
            writeln!(out, "  \"area\": {},", string(&area.by)).expect("a String takes any write");
        }
        if self.shapes.is_empty() {
            out.push_str("  \"shapes\": []\n}\n");
            return out;
        }
        out.push_str("  \"shapes\": [\n");
        let shapes: Vec<String> = self.shapes.iter().map(shape_json).collect();
        out.push_str(&shapes.join(",\n"));
        out.push_str("\n  ]\n}\n");
        out
    }
}

fn shape_json(shape: &Shape) -> String {
    let r = shape.rect;
    let mut fields = vec![
        format!("\"role\": {}", string(shape.role.as_str())),
        format!("\"of\": [{}]", list(shape.of.iter().map(|n| string(n)))),
        format!(
            "\"rect\": [{}, {}, {}, {}]",
            number(r.x),
            number(r.y),
            number(r.width),
            number(r.height)
        ),
    ];
    if matches!(
        shape.role,
        Role::Link | Role::Lifeline | Role::Track | Role::Guide
    ) {
        let points = shape
            .points
            .iter()
            .map(|p| format!("[{}, {}]", number(p.x), number(p.y)));
        fields.push(format!("\"points\": [{}]", list(points)));
    }
    if shape.role == Role::Label {
        fields.push(format!("\"text\": {}", string(&shape.text)));
    }
    let facts = shape
        .facts
        .iter()
        .map(|f| format!("[{}, {}]", string(&f.key), string(&f.value)));
    fields.push(format!("\"facts\": [{}]", list(facts)));
    // A flow has no step, so its JSON keeps the fields it had before steps.
    if let Some(step) = shape.step {
        fields.push(format!("\"step\": {}", step.number));
        fields.push(format!("\"reply\": {}", step.reply));
    }
    // Only a guess has the field, so a picture with none keeps its bytes.
    if shape.guess {
        fields.push("\"guess\": true".to_owned());
    }
    if let Some(change) = shape.change {
        fields.push(format!("\"change\": {}", string(change.as_str())));
    }
    format!("    {{\n      {}\n    }}", fields.join(",\n      "))
}

fn list(items: impl Iterator<Item = String>) -> String {
    items.collect::<Vec<_>>().join(", ")
}

/// A number rounded to two decimals, with no trailing zero. Two decimals hide
/// the last bits of a sum, which can differ between two orders of the same
/// additions, and are finer than any screen draws.
pub(crate) fn number(value: f64) -> String {
    let fixed = format!("{value:.2}");
    let trimmed = fixed.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// A JSON string.
fn string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                write!(out, "\\u{:04x}", u32::from(c)).expect("a String takes any write");
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::{number, string};

    #[test]
    fn a_number_has_at_most_two_decimals_and_no_trailing_zero() {
        assert_eq!(number(12.0), "12");
        assert_eq!(number(12.5), "12.5");
        assert_eq!(number(0.125_000_1), "0.13");
        assert_eq!(number(-0.001), "0");
        assert_eq!(number(-3.25), "-3.25");
        assert_eq!(number(100.0), "100");
    }

    #[test]
    fn a_string_escapes_quotes_backslashes_and_control_characters() {
        assert_eq!(
            string("a \"b\" \\ c\n\u{1}"),
            "\"a \\\"b\\\" \\\\ c\\n\\u0001\""
        );
    }
}
