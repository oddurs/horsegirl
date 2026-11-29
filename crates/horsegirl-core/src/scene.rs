//! The scene: positioned shapes that every backend draws.
//!
//! A backend reads the scene and nothing else, so the SVG and the text backend
//! draw the same picture. The scene holds each box, line and label with its
//! position, its size, its role and the facts that a theme reads, such as
//! `owner`. It holds owned text and no reference into the model.
//!
//! The layout decides where things go and gives a [`Placement`]. [`build`]
//! joins the placement with the model: it names each shape, copies its facts
//! and measures each label.
//!
//! A flow places each thing and each link of the model once. A story picture
//! places each step of a story instead, because a link can repeat in a story,
//! and adds lifelines and activation bars (a sequence) or lanes and a box for
//! each step that reaches a thing (lanes).

use std::fmt::Write as _;

use crate::model::{Fact, Model, ThingId};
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
        }
    }
}

/// The length of an arrow head in pixels. The SVG backend draws the head this
/// long, and the layout keeps it clear of the label of its link.
pub const HEAD_LENGTH: f64 = 8.0;

/// The room between a link label and the line that stops at it, in pixels.
pub const LABEL_CUT: f64 = 3.0;

/// A position in pixels. `x` grows to the right and `y` grows down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// A box in pixels: its top-left corner and its size.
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
    /// its label, and the two ends of a link for the link and its label. A
    /// backend can tie a shape to the file with these names.
    pub of: Vec<String>,
    /// The box that holds the shape. For a link, the box around its points.
    /// For a label, the box that its text fills: the text is centred in it.
    pub rect: Rect,
    /// The points of a link or a lifeline, from the start to the end, with
    /// each bend between. Empty for every other role.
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
}

/// The whole picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    /// The size of the picture. Every shape lies between the origin and this
    /// corner.
    pub width: f64,
    pub height: f64,
    /// The font size of every label, in pixels.
    pub font_size: f64,
    /// The key of the fact whose value picks the palette slot of a thing, as
    /// the lens binds `colour`. `None` draws every thing in one colour.
    pub colour: Option<String>,
    /// Every shape in the order to draw it: a later shape covers an earlier
    /// one. Lanes come first, then groups, outer before inner, then
    /// lifelines, activations, links, things, and then labels.
    pub shapes: Vec<Shape>,
}

/// Where the layout put each part of a model.
///
/// `things`, `links`, `labels` and `lifelines` have one entry for each thing
/// or link of the model, at the same index. `None`, or a link with fewer than
/// two points, is not drawn. A flow sets only the first three. A story
/// picture leaves `links` and `labels` empty and sets `story` and `steps`; a
/// lanes picture leaves `things` empty too and sets `occurrences`.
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

/// Joins a placement with the model that it places.
///
/// The scene is moved so that its top-left shape touches the origin.
#[must_use]
pub fn build(model: &Model, placement: &Placement, style: Style) -> Scene {
    let groups = groups(model, placement);
    let leaves = leaves(model, placement);
    let steps = steps(model, placement);

    let mut shapes: Vec<Shape> = placement.lanes.iter().map(lane).collect();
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
                number: bar.call + 1,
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
    for &(index, routed, _, step) in &steps {
        shapes.push(link(model, index, &routed.points, Some(step)));
    }
    for &(id, rect, step) in &leaves {
        shapes.push(thing(model, id, Role::Thing, rect, step));
    }

    for band in &placement.lanes {
        let mut name = lane(band);
        name.role = Role::Label;
        name.rect = corner(&band.owner, band.rect, style);
        name.text.clone_from(&band.owner);
        shapes.push(name);
    }
    for &(id, rect) in &groups {
        let name = &model.things[id].name;
        shapes.push(label(model, id, corner(name, rect, style)));
    }
    for &(id, rect, _) in &leaves {
        let at = Point {
            x: rect.x + rect.width / 2.0,
            y: rect.y + rect.height / 2.0,
        };
        shapes.push(label(model, id, centred(&model.things[id].name, at, style)));
    }
    for (index, link) in model.links.iter().enumerate() {
        let drawn = placement.links.get(index).is_some_and(|p| p.len() >= 2);
        let at = placement.labels.get(index).copied().flatten();
        let Some(at) = at.filter(|_| drawn && !link.labels.is_empty()) else {
            continue;
        };
        // A link stated with two labels shows both.
        let text = link.labels.join(", ");
        shapes.push(link_label(model, index, &text, at, style, None));
    }
    // A step shows the label of its own line of the story, not every label
    // of its link.
    for &(index, routed, text, step) in &steps {
        if let (Some(at), Some(text)) = (routed.label, text) {
            shapes.push(link_label(model, index, text, at, style, Some(step)));
        }
    }

    origin(Scene {
        width: 0.0,
        height: 0.0,
        font_size: style.size,
        colour: None,
        shapes,
    })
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
    }
}

fn link(model: &Model, index: usize, points: &[Point], step: Option<StepOf>) -> Shape {
    Shape {
        role: Role::Link,
        of: ends(model, index),
        rect: around(points),
        points: points.to_vec(),
        text: String::new(),
        facts: Vec::new(),
        step,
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
    }
}

/// The box of the name of a group or a lane: at its top-left corner.
fn corner(name: &str, rect: Rect, style: Style) -> Rect {
    let size = text::measure(name, style);
    let at = Point {
        x: rect.x + GROUP_INSET + size.width / 2.0,
        y: rect.y + GROUP_INSET + size.height / 2.0,
    };
    centred(name, at, style)
}

/// The box of each placed group. A group is drawn before its parts, so an
/// outer group comes before an inner one. Depth orders them; the sort is
/// stable, so ties keep the order of first mention.
fn groups(model: &Model, placement: &Placement) -> Vec<(ThingId, Rect)> {
    let mut ordered = model.groups();
    ordered.sort_by_key(|&id| depth(model, id));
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
    let occurrences = occurrences.map(|o| {
        let step = o.step.map(|k| StepOf {
            number: k + 1,
            reply: false,
        });
        (o.thing, o.rect, step)
    });
    placed.chain(occurrences).collect()
}

/// Each drawn step of the story: its link, its path, the label of its line
/// in the story and its mark. A step that the story does not hold is not
/// drawn, as a link that the model does not hold is not.
fn steps<'a>(
    model: &'a Model,
    placement: &'a Placement,
) -> Vec<(usize, &'a Routed, Option<&'a str>, StepOf)> {
    let story = placement.story.and_then(|s| model.stories.get(s));
    story
        .map_or(&[][..], |story| story.steps.as_slice())
        .iter()
        .zip(&placement.steps)
        .enumerate()
        .filter(|(_, (_, routed))| routed.points.len() >= 2)
        .map(|(index, (step, routed))| {
            let mark = StepOf {
                number: index + 1,
                reply: routed.reply,
            };
            (step.link, routed, step.label.as_deref(), mark)
        })
        .collect()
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
    }
}

fn link_label(
    model: &Model,
    index: usize,
    text: &str,
    at: Point,
    style: Style,
    step: Option<StepOf>,
) -> Shape {
    Shape {
        role: Role::Label,
        of: ends(model, index),
        rect: centred(text, at, style),
        points: Vec::new(),
        text: text.to_owned(),
        facts: Vec::new(),
        step,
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
fn centred(text: &str, at: Point, style: Style) -> Rect {
    let size = text::measure(text, style);
    Rect {
        x: at.x - size.width / 2.0,
        y: at.y - size.height / 2.0,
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
    if matches!(shape.role, Role::Link | Role::Lifeline) {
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
