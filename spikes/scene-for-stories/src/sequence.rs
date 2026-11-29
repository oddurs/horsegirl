//! The sequence solver: one column for each thing of the story, one row for
//! each step. Nothing is searched: the order of the columns is the order of
//! the things in the model (SPIKE-194), the order of the rows is the order of
//! the steps, and each column is as far right as the widest label that must
//! fit between it and a column on its left.

use horsegirl_core::lens::{BOX_HEIGHT, NAME_PAD};
use horsegirl_core::model::{Model, ThingId};
use horsegirl_core::scene::{HEAD_LENGTH, LABEL_CUT, Point, Rect};
use horsegirl_core::text::{self, Style};

use crate::scene::{Activation, Placement, Routed, step_text};

/// The least room between two head boxes.
const COLUMN_GAP: f64 = 24.0;
/// The room on each side of a label, between it and the ends of its arrow.
const LABEL_PAD: f64 = 12.0;
/// The room between a label and the arrow of the step above.
const ROW_GAP: f64 = 14.0;
/// The width of an activation bar, and how far a nested bar moves right.
const BAR: f64 = 10.0;
/// The width and the height of the loop of a step from a thing to itself.
const LOOP: (f64, f64) = (28.0, 16.0);
/// The room between the last row and the end of the lifelines.
const TAIL: f64 = 20.0;

/// Which steps are replies, and the activation bars, as `(thing, call,
/// reply)`. A step `B -> A` answers the open call on top of the stack when
/// that call is `A -> B`. A step to the same thing is no call.
pub fn replies(model: &Model, story: usize) -> (Vec<bool>, Vec<(ThingId, usize, usize)>) {
    let steps = &model.stories[story].steps;
    let ends = |k: usize| {
        let link = &model.links[steps[k].link];
        (link.from, link.to)
    };
    let mut open: Vec<usize> = Vec::new();
    let mut reply = vec![false; steps.len()];
    let mut bars = Vec::new();
    for k in 0..steps.len() {
        let (from, to) = ends(k);
        if from == to {
            continue;
        }
        match open.last() {
            Some(&call) if ends(call) == (to, from) => {
                open.pop();
                reply[k] = true;
                bars.push((from, call, k));
            }
            _ => open.push(k),
        }
    }
    bars.sort_by_key(|&(_, call, _)| call);
    (reply, bars)
}

pub fn place(model: &Model, story: usize, style: Style) -> Placement {
    let steps = &model.stories[story].steps;
    let ends = |k: usize| {
        let link = &model.links[steps[k].link];
        (link.from, link.to)
    };
    let mut columns: Vec<ThingId> = (0..steps.len())
        .flat_map(|k| [ends(k).0, ends(k).1])
        .collect();
    columns.sort_unstable();
    columns.dedup();
    let column = |thing: ThingId| {
        columns
            .iter()
            .position(|&c| c == thing)
            .expect("a thing of the story")
    };
    let widths: Vec<f64> = columns
        .iter()
        .map(|&t| text::measure(&model.things[t].name, style).width + 2.0 * NAME_PAD)
        .collect();
    let label_width = |k: usize| {
        step_text(&model.stories[story], k, false).map_or(0.0, |t| text::measure(&t, style).width)
    };
    let line = text::measure("Mg", style).height;

    // Each column is the leftmost place that every constraint from a column
    // on its left allows. All constraints point right, so one pass is exact.
    let mut centre = vec![0.0; columns.len()];
    centre[0] = widths[0] / 2.0;
    for c in 1..columns.len() {
        let mut at = centre[c - 1] + (widths[c - 1] + widths[c]) / 2.0 + COLUMN_GAP;
        for k in 0..steps.len() {
            let (a, b) = (column(ends(k).0), column(ends(k).1));
            if a == b && a + 1 == c {
                // A loop and its label sit right of the lifeline.
                at = f64::max(
                    at,
                    centre[a] + BAR + LOOP.0 + LABEL_CUT + label_width(k) + COLUMN_GAP,
                );
            } else if a != b && a.max(b) == c {
                let room = label_width(k) + 2.0 * LABEL_PAD + HEAD_LENGTH + 2.0 * BAR;
                at = f64::max(at, centre[a.min(b)] + room);
            }
        }
        centre[c] = at;
    }

    // Rows: the arrow of a step is under its label.
    let mut row = vec![0.0; steps.len()];
    let mut y = BOX_HEIGHT + ROW_GAP;
    for (k, at) in row.iter_mut().enumerate() {
        y += line + LABEL_CUT;
        *at = y;
        let (a, b) = ends(k);
        y += if a == b { LOOP.1 + ROW_GAP } else { ROW_GAP };
    }
    let bottom = y + TAIL;

    let (reply, calls) = replies(model, story);
    // A bar is drawn deeper for each bar of the same thing that it lies in.
    let mut activations: Vec<Activation> = Vec::new();
    for &(thing, call, back) in &calls {
        let depth = activations
            .iter()
            .filter(|bar| bar.thing == thing && bar.call < call && back < bar.reply)
            .count();
        let x = centre[column(thing)] - BAR / 2.0 + depth as f64 * BAR / 2.0;
        activations.push(Activation {
            thing,
            call,
            reply: back,
            rect: Rect {
                x,
                y: row[call],
                width: BAR,
                height: row[back] - row[call],
            },
        });
    }
    // The side of the bar of `thing` at step `k` that faces x `towards`, or
    // the lifeline where no bar holds the step.
    let side = |thing: ThingId, k: usize, towards: f64| {
        let held = activations
            .iter()
            .filter(|bar| bar.thing == thing && bar.call <= k && k <= bar.reply)
            .last();
        let c = centre[column(thing)];
        match held {
            Some(bar) if towards > c => bar.rect.x + bar.rect.width,
            Some(bar) => bar.rect.x,
            None => c,
        }
    };

    let mut placement = Placement {
        things: vec![None; model.things.len()],
        lifelines: vec![None; model.things.len()],
        story: Some(story),
        activations: activations.clone(),
        ..Placement::default()
    };
    for (c, &thing) in columns.iter().enumerate() {
        placement.things[thing] = Some(Rect {
            x: centre[c] - widths[c] / 2.0,
            y: 0.0,
            width: widths[c],
            height: BOX_HEIGHT,
        });
        placement.lifelines[thing] = Some([
            Point {
                x: centre[c],
                y: BOX_HEIGHT,
            },
            Point {
                x: centre[c],
                y: bottom,
            },
        ]);
    }
    for k in 0..steps.len() {
        let (a, b) = ends(k);
        let y = row[k];
        let has_label = steps[k].label.is_some();
        let routed = if a == b {
            let x = side(a, k, f64::INFINITY);
            // A loop label sits `LABEL_CUT` right of its loop, as a level label sits
            // `LABEL_CUT` above its arrow, so one rule of 0214 holds both: a label is on
            // its link when its box, grown by `LABEL_CUT`, meets the link.
            let label = has_label.then(|| Point {
                x: x + LOOP.0 + LABEL_CUT + label_width(k) / 2.0,
                y: y + LOOP.1 / 2.0,
            });
            Routed {
                points: vec![
                    Point { x, y },
                    Point { x: x + LOOP.0, y },
                    Point {
                        x: x + LOOP.0,
                        y: y + LOOP.1,
                    },
                    Point { x, y: y + LOOP.1 },
                ],
                label,
                reply: false,
            }
        } else {
            let (ca, cb) = (centre[column(a)], centre[column(b)]);
            let start = side(a, k, cb);
            let end = side(b, k, ca);
            // The label takes the gap between two lifelines nearest the
            // middle of its arrow that holds it. Where none does, it sits in
            // the middle, across a lifeline, on a halo of the page colour.
            let (lo, hi) = (start.min(end), start.max(end));
            let mut cuts = vec![lo];
            cuts.extend(centre.iter().copied().filter(|&x| lo < x && x < hi));
            cuts.push(hi);
            let middle = f64::midpoint(start, end);
            let x = cuts
                .windows(2)
                .filter(|gap| gap[1] - gap[0] >= label_width(k) + 2.0 * LABEL_PAD)
                .map(|gap| f64::midpoint(gap[0], gap[1]))
                .min_by(|p, q| (p - middle).abs().total_cmp(&(q - middle).abs()))
                .unwrap_or(middle);
            Routed {
                points: vec![Point { x: start, y }, Point { x: end, y }],
                label: has_label.then(|| Point {
                    x,
                    y: y - LABEL_CUT - line / 2.0,
                }),
                reply: reply[k],
            }
        };
        placement.steps.push(routed);
    }
    placement
}
