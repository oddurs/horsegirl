//! Lanes through the layered layout: each owner is a group that spans every
//! rank, and the groups keep the order in which the story first meets each
//! owner. The rank phase does not run: the lens pins the rank of each box.
//! Order, place and route run as they do for a flow. The patch to the
//! layered layout is `PATCH` in `build.rs`.
//!
//! Two ways to give the boxes are drawn, so the Answer can compare them:
//!
//! - `Boxes::PerThing`: one box for each thing, in the rank of the order in
//!   which the story first meets it. A step can run back to the left.
//! - `Boxes::PerStep`: one box for each step, in the rank of the step, for the
//!   thing that the step reaches; rank 0 holds the source of the first step.
//!   A step runs from the latest box of its source, so every step runs right.

use horsegirl_core::lens::{BOX_HEIGHT, NAME_PAD};
use horsegirl_core::model::{Model, ThingId};
use horsegirl_core::text::{self, Style};

use crate::layered::{End, Graph, Group, Node, Pin};
use crate::scene::{Band, Occurrence, Placement, Routed, step_text};

/// The lane of a thing with no owner. `check` warns with W0221.
pub const NO_OWNER: &str = "no owner";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boxes {
    PerThing,
    PerStep,
}

pub fn place(model: &Model, story: usize, style: Style, boxes: Boxes) -> Placement {
    let steps = &model.stories[story].steps;
    let ends = |k: usize| {
        let link = &model.links[steps[k].link];
        (link.from, link.to)
    };
    // Each box: its thing, and the step that brings it (`None` for the box
    // that the story starts at, or for every box of `PerThing`).
    let mut nodes: Vec<(ThingId, Option<usize>)> = Vec::new();
    let mut links: Vec<(usize, usize)> = Vec::new();
    match boxes {
        Boxes::PerThing => {
            let at = |nodes: &mut Vec<(ThingId, Option<usize>)>, t: ThingId| {
                nodes.iter().position(|&(x, _)| x == t).unwrap_or_else(|| {
                    nodes.push((t, None));
                    nodes.len() - 1
                })
            };
            for k in 0..steps.len() {
                let (a, b) = ends(k);
                let (a, b) = (at(&mut nodes, a), at(&mut nodes, b));
                links.push((a, b));
            }
        }
        Boxes::PerStep => {
            // The latest box of each thing.
            let mut latest: Vec<Option<usize>> = vec![None; model.things.len()];
            for k in 0..steps.len() {
                let (a, b) = ends(k);
                let from = latest[a].unwrap_or_else(|| {
                    nodes.push((a, None));
                    nodes.len() - 1
                });
                nodes.push((b, Some(k)));
                let to = nodes.len() - 1;
                latest[a] = Some(from);
                latest[b] = Some(to);
                links.push((from, to));
            }
        }
    }
    let owner = |t: ThingId| {
        model.things[t]
            .facts
            .iter()
            .find(|f| f.key == "owner")
            .map_or(NO_OWNER.to_owned(), |f| f.value.clone())
    };
    let mut owners: Vec<String> = Vec::new();
    for &(t, _) in &nodes {
        if !owners.contains(&owner(t)) {
            owners.push(owner(t));
        }
    }
    // PerThing: the order of first meeting. PerStep: a box that a step
    // reaches is in the rank after that step, and a box that the story starts
    // at is in the rank of the first step that leaves it.
    let ranks: Vec<usize> = (0..nodes.len())
        .map(|i| match (boxes, nodes[i].1) {
            (Boxes::PerThing, _) => i,
            (Boxes::PerStep, Some(k)) => k + 1,
            (Boxes::PerStep, None) => links
                .iter()
                .position(|&(from, _)| from == i)
                .expect("a start box leaves"),
        })
        .collect();
    let graph = Graph {
        nodes: nodes
            .iter()
            .map(|&(t, _)| Node {
                width: text::measure(&model.things[t].name, style).width + 2.0 * NAME_PAD,
                height: BOX_HEIGHT,
                group: owners.iter().position(|o| *o == owner(t)),
            })
            .collect(),
        groups: owners
            .iter()
            .map(|o| Group {
                parent: None,
                width: text::measure(o, style).width,
            })
            .collect(),
        links: links
            .iter()
            .map(|&(a, b)| (End::Node(a), End::Node(b)))
            .collect(),
        labels: (0..steps.len())
            .map(|k| step_text(&model.stories[story], k, true).map(|t| text::measure(&t, style)))
            .collect(),
        pin: Some(Pin { ranks }),
    };
    let picture = crate::layered::layout(&graph, None);

    let mut placement = Placement {
        story: Some(story),
        ..Placement::default()
    };
    for (i, &(thing, step)) in nodes.iter().enumerate() {
        placement.occurrences.push(Occurrence {
            thing,
            step,
            rect: picture.nodes[i],
        });
    }
    // A band is the group box as the layout gives it. The gap between two
    // bands is where a handoff crosses, and the router puts its label there,
    // off every border.
    for (g, rect) in picture.groups.iter().enumerate() {
        placement.lanes.push(Band {
            owner: owners[g].clone(),
            rect: rect.expect("a lane holds a box"),
        });
    }
    for k in 0..steps.len() {
        placement.steps.push(Routed {
            points: picture.paths[k].clone(),
            label: picture.labels[k],
            reply: false,
        });
    }
    placement
}
