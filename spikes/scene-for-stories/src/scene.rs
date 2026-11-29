//! The scene as the Answer of SPIKE-186 sketches it: the crate's scene, plus
//! one link per step, lifelines, activation bars and lane bands.
//!
//! The types copy the crate's names where they mean the same thing. What is
//! new is marked "new".

use std::fmt::Write as _;

use horsegirl_core::model::{Fact, Model, Story, ThingId};
use horsegirl_core::scene::{GROUP_INSET, HEAD_LENGTH, Point, Rect};
use horsegirl_core::text::{self, Style};

// A story picture draws no group; the variant stays as the crate has it.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Thing,
    Group,
    Link,
    Label,
    /// New. The line of time under the box of a thing in a sequence.
    Lifeline,
    /// New. A bar on a lifeline from a call to its reply.
    Activation,
    /// New. The band of one owner across a lanes picture.
    Lane,
}

impl Role {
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

/// New. The step of a story that a shape draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepOf {
    /// The number of the step in its story, from 1.
    pub number: usize,
    /// The step answers the open call between the same two things.
    pub reply: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub role: Role,
    pub of: Vec<String>,
    pub rect: Rect,
    pub points: Vec<Point>,
    pub text: String,
    pub facts: Vec<Fact>,
    /// New. Set on the link and the label of a step, and on an activation
    /// (the step of its call).
    pub step: Option<StepOf>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub width: f64,
    pub height: f64,
    pub font_size: f64,
    pub colour: Option<String>,
    pub shapes: Vec<Shape>,
}

/// New. The path of one step.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Routed {
    pub points: Vec<Point>,
    pub label: Option<Point>,
    pub reply: bool,
}

/// New. A bar on the lifeline of `thing` from the step `call` to the step
/// `reply`, both indexes into the steps of the story.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Activation {
    pub thing: ThingId,
    pub call: usize,
    pub reply: usize,
    pub rect: Rect,
}

/// New. One box of a thing in a picture that draws a thing more than once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Occurrence {
    pub thing: ThingId,
    /// The index of the step that brings this box, or `None` for the box
    /// that the story starts at.
    pub step: Option<usize>,
    pub rect: Rect,
}

/// New. The band of one lane.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    pub owner: String,
    pub rect: Rect,
}

/// The crate's placement, plus what a story picture places.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placement {
    pub things: Vec<Option<Rect>>,
    pub links: Vec<Vec<Point>>,
    pub labels: Vec<Option<Point>>,
    /// New. The story that `steps` draws, as an index into `Model::stories`.
    pub story: Option<usize>,
    /// New. One entry for each step of the story, in step order. A story
    /// picture leaves `links` and `labels` empty.
    pub steps: Vec<Routed>,
    /// New. The top and the bottom of the lifeline of each thing.
    pub lifelines: Vec<Option<[Point; 2]>>,
    /// New. Every activation bar, in the order of the calls.
    pub activations: Vec<Activation>,
    /// New. Every lane, from top to bottom.
    pub lanes: Vec<Band>,
    /// New. The boxes of a picture that draws a thing once for each step
    /// that reaches it. Such a picture leaves `things` empty.
    pub occurrences: Vec<Occurrence>,
}

/// The text of the label of step `index`: lanes number each step, because a
/// reply runs back to the left and x alone does not give the order.
pub fn step_text(story: &Story, index: usize, numbered: bool) -> Option<String> {
    let label = story.steps[index].label.clone();
    if numbered {
        Some(match label {
            Some(label) => format!("{}. {label}", index + 1),
            None => format!("{}.", index + 1),
        })
    } else {
        label
    }
}

pub fn build(model: &Model, placement: &Placement, style: Style, numbered: bool) -> Scene {
    let story = placement.story.map(|s| &model.stories[s]);
    let mut shapes = Vec::new();
    let names = |thing: ThingId| vec![model.things[thing].name.clone()];
    for band in &placement.lanes {
        shapes.push(Shape {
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
        });
    }
    for (thing, line) in placement.lifelines.iter().enumerate() {
        if let Some([top, bottom]) = line {
            shapes.push(Shape {
                role: Role::Lifeline,
                of: names(thing),
                rect: around(&[*top, *bottom]),
                points: vec![*top, *bottom],
                text: String::new(),
                facts: model.things[thing].facts.clone(),
                step: None,
            });
        }
    }
    for bar in &placement.activations {
        shapes.push(Shape {
            role: Role::Activation,
            of: names(bar.thing),
            rect: bar.rect,
            points: Vec::new(),
            text: String::new(),
            facts: model.things[bar.thing].facts.clone(),
            step: Some(StepOf {
                number: bar.call + 1,
                reply: false,
            }),
        });
    }
    let ends = |index: usize| {
        let story = story.expect("steps come with a story");
        let link = &model.links[story.steps[index].link];
        vec![
            model.things[link.from].name.clone(),
            model.things[link.to].name.clone(),
        ]
    };
    for (index, routed) in placement.steps.iter().enumerate() {
        shapes.push(Shape {
            role: Role::Link,
            of: ends(index),
            rect: around(&routed.points),
            points: routed.points.clone(),
            text: String::new(),
            facts: Vec::new(),
            step: Some(StepOf {
                number: index + 1,
                reply: routed.reply,
            }),
        });
    }
    for (thing, rect) in placement.things.iter().enumerate() {
        if let Some(rect) = rect {
            shapes.push(Shape {
                role: Role::Thing,
                of: names(thing),
                rect: *rect,
                points: Vec::new(),
                text: String::new(),
                facts: model.things[thing].facts.clone(),
                step: None,
            });
        }
    }
    for o in &placement.occurrences {
        shapes.push(Shape {
            role: Role::Thing,
            of: names(o.thing),
            rect: o.rect,
            points: Vec::new(),
            text: String::new(),
            facts: model.things[o.thing].facts.clone(),
            step: o.step.map(|k| StepOf {
                number: k + 1,
                reply: false,
            }),
        });
    }
    for band in &placement.lanes {
        let size = text::measure(&band.owner, style);
        let at = Point {
            x: band.rect.x + GROUP_INSET + size.width / 2.0,
            y: band.rect.y + GROUP_INSET + size.height / 2.0,
        };
        shapes.push(label(
            &band.owner,
            at,
            vec![band.owner.clone()],
            style,
            None,
        ));
    }
    for (thing, rect) in placement.things.iter().enumerate() {
        if let Some(r) = rect {
            let at = Point {
                x: r.x + r.width / 2.0,
                y: r.y + r.height / 2.0,
            };
            let name = &model.things[thing].name;
            shapes.push(label(name, at, names(thing), style, None));
        }
    }
    for o in &placement.occurrences {
        let r = o.rect;
        let at = Point {
            x: r.x + r.width / 2.0,
            y: r.y + r.height / 2.0,
        };
        shapes.push(label(
            &model.things[o.thing].name,
            at,
            names(o.thing),
            style,
            None,
        ));
    }
    for (index, routed) in placement.steps.iter().enumerate() {
        let story = story.expect("steps come with a story");
        if let (Some(at), Some(text)) = (routed.label, step_text(story, index, numbered)) {
            let step = Some(StepOf {
                number: index + 1,
                reply: routed.reply,
            });
            shapes.push(label(&text, at, ends(index), style, step));
        }
    }
    origin(Scene {
        width: 0.0,
        height: 0.0,
        font_size: style.size,
        colour: Some("owner".to_owned()),
        shapes,
    })
}

fn label(text: &str, at: Point, of: Vec<String>, style: Style, step: Option<StepOf>) -> Shape {
    let size = text::measure(text, style);
    Shape {
        role: Role::Label,
        of,
        rect: Rect {
            x: at.x - size.width / 2.0,
            y: at.y - size.height / 2.0,
            width: size.width,
            height: size.height,
        },
        points: Vec::new(),
        text: text.to_owned(),
        facts: Vec::new(),
        step,
    }
}

pub fn around(points: &[Point]) -> Rect {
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

fn origin(mut scene: Scene) -> Scene {
    let corners: Vec<Point> = scene
        .shapes
        .iter()
        .flat_map(|s| {
            let r = s.rect;
            [
                Point { x: r.x, y: r.y },
                Point {
                    x: r.x + r.width,
                    y: r.y + r.height,
                },
            ]
        })
        .collect();
    let bounds = around(&corners);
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

/// The scene in the crate's types, for the crate's overlap detector, as the
/// Answer measured it: a lane becomes a group, and a lifeline and an
/// activation are left out, as the crate had no role for them then.
pub fn to_core(scene: &Scene) -> horsegirl_core::scene::Scene {
    use horsegirl_core::scene::Role as Core;
    let shapes = scene
        .shapes
        .iter()
        .filter_map(|s| {
            let role = match s.role {
                Role::Thing => Core::Thing,
                Role::Group | Role::Lane => Core::Group,
                Role::Link => Core::Link,
                Role::Label => Core::Label,
                Role::Lifeline | Role::Activation => return None,
            };
            Some(horsegirl_core::scene::Shape {
                role,
                of: s.of.clone(),
                rect: s.rect,
                points: s.points.clone(),
                text: s.text.clone(),
                facts: s.facts.clone(),
                // The measurements of the Answer were taken with the rules
                // for a flow, which a shape with no step keeps.
                step: None,
            })
        })
        .collect();
    horsegirl_core::scene::Scene {
        width: scene.width,
        height: scene.height,
        font_size: scene.font_size,
        colour: scene.colour.clone(),
        shapes,
    }
}

/// A plain SVG of the scene, in the colours of the plain theme. The crate's
/// backend is not used: it knows no lifeline, activation or lane.
pub fn svg(scene: &Scene, title: &str) -> String {
    let margin = 16.0;
    let (w, h) = (scene.width + 2.0 * margin, scene.height + 2.0 * margin);
    let mut owners: Vec<&str> = Vec::new();
    for shape in &scene.shapes {
        for fact in &shape.facts {
            if fact.key == "owner" && !owners.contains(&fact.value.as_str()) {
                owners.push(&fact.value);
            }
        }
    }
    let fills = ["#E8F0FE", "#FDF0E6", "#E9F5EC"];
    let strokes = ["#1A73E8", "#C2620A", "#1E8E3E"];
    let slot = |shape: &Shape| {
        shape
            .facts
            .iter()
            .find(|f| f.key == "owner")
            .and_then(|f| owners.iter().position(|o| *o == f.value))
            .map(|at| at % 3)
    };
    let mut out = String::new();
    writeln!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"{} {} {} {}\" \
         font-size=\"{}\" font-family=\"Arial,'Liberation Sans',Helvetica,sans-serif\">",
        n(w), n(h), n(-margin), n(-margin), n(w), n(h), n(scene.font_size)
    )
    .unwrap();
    writeln!(out, "<title>{}</title>", escape(title)).unwrap();
    let head = n(HEAD_LENGTH);
    let half = n(HEAD_LENGTH / 2.0);
    writeln!(
        out,
        "<defs><marker id=\"head\" viewBox=\"0 0 {head} {head}\" refX=\"{head}\" refY=\"{half}\" \
         markerWidth=\"{head}\" markerHeight=\"{head}\" markerUnits=\"userSpaceOnUse\" orient=\"auto\">\
         <path d=\"M0,0 L{head},{half} L0,{head} z\" fill=\"#1A73E8\"/></marker></defs>"
    )
    .unwrap();
    writeln!(
        out,
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#FFFFFF\"/>",
        n(-margin),
        n(-margin),
        n(w),
        n(h)
    )
    .unwrap();
    let ascent = text::ascent(Style {
        size: scene.font_size,
    });
    for shape in &scene.shapes {
        let r = shape.rect;
        let step = shape
            .step
            .map(|s| format!(" data-step=\"{}\"", s.number))
            .unwrap_or_default();
        match shape.role {
            Role::Lane => {
                let fill = slot(shape).map_or("#F6F8FA", |s| fills[s]);
                writeln!(
                    out,
                    "<rect class=\"lane\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{fill}\" fill-opacity=\"0.5\" stroke=\"#D0D7DE\"/>",
                    n(r.x), n(r.y), n(r.width), n(r.height)
                )
                .unwrap();
            }
            Role::Group | Role::Thing => {
                let (fill, stroke) =
                    slot(shape).map_or(("#FFFFFF", "#57606A"), |s| (fills[s], strokes[s]));
                writeln!(
                    out,
                    "<rect class=\"{}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"4\" fill=\"{fill}\" stroke=\"{stroke}\"/>",
                    shape.role.as_str(), n(r.x), n(r.y), n(r.width), n(r.height)
                )
                .unwrap();
            }
            Role::Lifeline => {
                let [a, b] = [shape.points[0], shape.points[1]];
                writeln!(
                    out,
                    "<path class=\"lifeline\" d=\"M{},{} L{},{}\" stroke=\"#8C959F\" stroke-dasharray=\"4 4\" fill=\"none\"/>",
                    n(a.x), n(a.y), n(b.x), n(b.y)
                )
                .unwrap();
            }
            Role::Activation => {
                writeln!(
                    out,
                    "<rect class=\"activation\"{step} x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#FFFFFF\" stroke=\"#57606A\"/>",
                    n(r.x), n(r.y), n(r.width), n(r.height)
                )
                .unwrap();
            }
            Role::Link => {
                let reply = shape.step.is_some_and(|s| s.reply);
                let d: Vec<String> = shape
                    .points
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        format!("{}{},{}", if i == 0 { 'M' } else { 'L' }, n(p.x), n(p.y))
                    })
                    .collect();
                writeln!(
                    out,
                    "<path class=\"link{}\"{step} d=\"{}\" fill=\"none\" stroke=\"#1F2328\"{} marker-end=\"url(#head)\"/>",
                    if reply { " reply" } else { "" },
                    d.join(" "),
                    if reply { " stroke-dasharray=\"6 4\"" } else { "" }
                )
                .unwrap();
            }
            Role::Label => {
                // A step label sits over lifelines, so it has a halo of the
                // page colour.
                let halo = if shape.step.is_some() {
                    " stroke=\"#FFFFFF\" stroke-width=\"4\" paint-order=\"stroke\""
                } else {
                    ""
                };
                writeln!(
                    out,
                    "<text class=\"label\"{step} x=\"{}\" y=\"{}\" text-anchor=\"middle\" fill=\"#1F2328\"{halo} textLength=\"{}\" lengthAdjust=\"spacingAndGlyphs\">{}</text>",
                    n(r.x + r.width / 2.0), n(r.y + ascent), n(r.width), escape(&shape.text)
                )
                .unwrap();
            }
        }
    }
    out.push_str("</svg>\n");
    out
}

pub fn n(value: f64) -> String {
    let fixed = format!("{value:.2}");
    let trimmed = fixed.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
