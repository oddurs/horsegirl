//! The sequence solver: a column for each thing of a story and a row for each
//! step.
//!
//! Nothing is searched. The columns stand in the order of the things in the
//! model (SPIKE-194), the rows in the order of the steps, and the bars follow
//! from the calls and their replies. Each column is the leftmost place that
//! its constraints allow, and every constraint points right, so one pass from
//! left to right is exact.
//!
//! A label never lies across a lifeline or an activation bar: it takes a gap
//! between them on its arrow, and the column pass moves a column right until
//! the gap next to it holds the label of each step that ends there.

use crate::lens::{BOX_HEIGHT, NAME_PAD};
use crate::model::{Model, ThingId};
use crate::scene::{Activation, HEAD_LENGTH, LABEL_CUT, Placement, Point, Rect, Routed};
use crate::sort;
use crate::text::{self, Style};

/// The least room between two head boxes, and between a column and what the
/// column on its left puts beside its lifeline.
const COLUMN_GAP: f64 = 24.0;
/// The room on each side of a label, between it and what stands in its gap.
const LABEL_PAD: f64 = 12.0;
/// The room between a label and the arrow of the step above.
const ROW_GAP: f64 = 14.0;
/// The width of an activation bar. A nested bar stands half of it further right.
const BAR: f64 = 10.0;
/// The width and the height of the loop of a step from a thing to itself.
const LOOP: (f64, f64) = (28.0, 16.0);
/// The room between the last row and the end of the lifelines.
const TAIL: f64 = 20.0;
/// A sum of sizes can lose its last bits, so a gap that misses the room of a
/// label by less than this holds it.
const SLACK: f64 = 0.01;

/// An activation bar before the columns stand: its left side is `offset` from
/// the lifeline of its thing.
struct Bar {
    thing: ThingId,
    call: usize,
    reply: usize,
    offset: f64,
}

/// Something that a label must not lie across: a lifeline, or a bar beside
/// the label. `left` and `right` are offsets from the lifeline of `column`.
struct Obstacle {
    column: usize,
    left: f64,
    right: f64,
}

/// What the solver knows of the story before the columns stand.
struct Story {
    /// The two ends of each step.
    ends: Vec<(ThingId, ThingId)>,
    /// The column of each thing of the model, `None` for a thing that the
    /// story does not name.
    column: Vec<Option<usize>>,
    /// The width of the label of each step, 0 for a step without one.
    labels: Vec<f64>,
    bars: Vec<Bar>,
}

/// Places one story of `model` as a sequence: a head box and a lifeline for
/// each thing of the story, an arrow for each step, and a bar from each call
/// to its reply.
///
/// A step `B -> A` is a reply when the open call on top of the stack is
/// `A -> B`. A step from a thing to itself is no call: it is a loop to the
/// right of its lifeline, with its label `LABEL_CUT` right of the loop.
///
/// # Panics
///
/// When `story` is not an index into `model.stories`.
#[must_use]
pub fn place(model: &Model, story: usize, style: Style) -> Placement {
    let steps = &model.stories[story].steps;
    let ends: Vec<(ThingId, ThingId)> = steps
        .iter()
        .map(|step| {
            let link = &model.links[step.link];
            (link.from, link.to)
        })
        .collect();
    let mut things: Vec<ThingId> = ends.iter().flat_map(|&(a, b)| [a, b]).collect();
    things.sort_unstable();
    things.dedup();
    let mut column = vec![None; model.things.len()];
    for (c, &thing) in things.iter().enumerate() {
        column[thing] = Some(c);
    }
    let measure = |text: &str| text::measure(text, style).width;
    let widths: Vec<f64> = things
        .iter()
        .map(|&thing| measure(&model.things[thing].name) + 2.0 * NAME_PAD)
        .collect();
    let (reply, bars) = bars(&ends);
    let solver = Story {
        labels: steps
            .iter()
            .map(|step| step.label.as_deref().map_or(0.0, measure))
            .collect(),
        ends,
        column,
        bars,
    };
    let centre = solver.columns(&widths);

    let line = text::measure("Mg", style).height;
    let mut row = Vec::with_capacity(steps.len());
    let mut y = BOX_HEIGHT + ROW_GAP;
    for &(a, b) in &solver.ends {
        y += line + LABEL_CUT;
        row.push(y);
        y += if a == b { LOOP.1 + ROW_GAP } else { ROW_GAP };
    }
    let bottom = y + TAIL;

    let mut placement = Placement {
        things: vec![None; model.things.len()],
        lifelines: vec![None; model.things.len()],
        story: Some(story),
        ..Placement::default()
    };
    for (c, &thing) in things.iter().enumerate() {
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
    placement.activations = solver
        .bars
        .iter()
        .map(|bar| Activation {
            thing: bar.thing,
            call: bar.call,
            reply: bar.reply,
            rect: Rect {
                x: centre[solver.at(bar.thing)] + bar.offset,
                y: row[bar.call],
                width: BAR,
                height: row[bar.reply] - row[bar.call],
            },
        })
        .collect();
    for (k, &y) in row.iter().enumerate() {
        let routed = solver.route(k, &centre, y, line, steps[k].label.is_some());
        placement.steps.push(Routed {
            reply: reply[k],
            ..routed
        });
    }
    placement
}

/// Which steps are replies, and the bar of each call that has a reply, in
/// the order of the calls.
fn bars(ends: &[(ThingId, ThingId)]) -> (Vec<bool>, Vec<Bar>) {
    let mut open: Vec<usize> = Vec::new();
    let mut reply = vec![false; ends.len()];
    let mut pairs: Vec<(ThingId, usize, usize)> = Vec::new();
    for (k, &(from, to)) in ends.iter().enumerate() {
        if from == to {
            continue;
        }
        match open.last() {
            Some(&call) if ends[call] == (to, from) => {
                open.pop();
                reply[k] = true;
                pairs.push((from, call, k));
            }
            _ => open.push(k),
        }
    }
    sort::by_key(&mut pairs, |&(_, call, _)| call);
    // The stack nests the bars of one thing, so a bar stands half a bar
    // further right for each earlier bar of its thing that holds it.
    let mut bars: Vec<Bar> = Vec::with_capacity(pairs.len());
    for (thing, call, back) in pairs {
        let offset = bars
            .iter()
            .filter(|bar| bar.thing == thing && bar.call < call && back < bar.reply)
            .fold(-BAR / 2.0, |offset, _| offset + BAR / 2.0);
        bars.push(Bar {
            thing,
            call,
            reply: back,
            offset,
        });
    }
    (reply, bars)
}

impl Story {
    /// The column of a thing of the story.
    fn at(&self, thing: ThingId) -> usize {
        self.column[thing].expect("each end of a step has a column")
    }

    /// The innermost bar of `thing` that holds step `k`.
    fn held(&self, thing: ThingId, k: usize) -> Option<&Bar> {
        self.bars
            .iter()
            .rfind(|bar| bar.thing == thing && bar.call <= k && k <= bar.reply)
    }

    /// Where step `k` meets `thing`, as an offset from its lifeline: the side
    /// of the innermost bar that holds the step, on the right or the left, or
    /// the lifeline where no bar holds it.
    fn side(&self, thing: ThingId, k: usize, right: bool) -> f64 {
        match self.held(thing, k) {
            Some(bar) if right => bar.offset + BAR,
            Some(bar) => bar.offset,
            None => 0.0,
        }
    }

    /// The centre of each column, from left to right.
    fn columns(&self, widths: &[f64]) -> Vec<f64> {
        let mut centre: Vec<f64> = Vec::with_capacity(widths.len());
        for (c, &width) in widths.iter().enumerate() {
            let Some(&left) = centre.last() else {
                centre.push(width / 2.0);
                continue;
            };
            // Room for the two head boxes, and for each bar on the left.
            let mut at = left + f64::midpoint(widths[c - 1], width) + COLUMN_GAP;
            for bar in self.bars.iter().filter(|bar| self.at(bar.thing) == c - 1) {
                at = at.max(left + bar.offset + BAR + COLUMN_GAP + BAR / 2.0);
            }
            for (k, &(a, b)) in self.ends.iter().enumerate() {
                if a == b && self.at(a) + 1 == c {
                    let end = left + self.side(a, k, true) + LOOP.0 + LABEL_CUT + self.labels[k];
                    at = at.max(end + COLUMN_GAP);
                }
            }
            centre.push(at);
            // A wider gap next to this column leaves every other gap as it
            // is, so a label that fits stays fitted when a later step moves
            // the column further right.
            for (k, &(a, b)) in self.ends.iter().enumerate() {
                let (ca, cb) = (self.at(a), self.at(b));
                if a == b || ca.max(cb) != c {
                    continue;
                }
                let need = self.labels[k] + 2.0 * LABEL_PAD;
                if self
                    .gaps(k, &centre)
                    .iter()
                    .any(|g| g.1 - g.0 >= need - SLACK)
                {
                    continue;
                }
                let (low, high) = self.last_gap(k, &centre);
                centre[c] += need - (high - low);
            }
        }
        centre
    }

    /// The two ends of the arrow of step `k` that a label can stand between,
    /// left first: the head is no room for a label.
    fn span(&self, k: usize, centre: &[f64]) -> (f64, f64) {
        let (a, b) = self.ends[k];
        let (ca, cb) = (self.at(a), self.at(b));
        let start = centre[ca] + self.side(a, k, cb > ca);
        let end = centre[cb] + self.side(b, k, ca > cb);
        if start < end {
            (start, end - HEAD_LENGTH)
        } else {
            (end + HEAD_LENGTH, start)
        }
    }

    /// What stands beside the label of step `k` in the columns of `centre`:
    /// each lifeline, and each bar that is open above the label and still
    /// open at the arrow. A bar that opens at step `k` starts below it.
    fn obstacles(&self, k: usize, centre: &[f64]) -> Vec<Obstacle> {
        let lifelines = (0..centre.len()).map(|column| Obstacle {
            column,
            left: 0.0,
            right: 0.0,
        });
        let bars = self
            .bars
            .iter()
            .filter(|bar| bar.call < k && k <= bar.reply)
            .map(|bar| (self.at(bar.thing), bar))
            .filter(|&(column, _)| column < centre.len())
            .map(|(column, bar)| Obstacle {
                column,
                left: bar.offset,
                right: bar.offset + BAR,
            });
        lifelines.chain(bars).collect()
    }

    /// The free stretches of the arrow of step `k`, from left to right.
    fn gaps(&self, k: usize, centre: &[f64]) -> Vec<(f64, f64)> {
        let (low, high) = self.span(k, centre);
        let mut blocked: Vec<(f64, f64)> = self
            .obstacles(k, centre)
            .iter()
            .map(|o| (centre[o.column] + o.left, centre[o.column] + o.right))
            .filter(|&(left, right)| right > low && left < high)
            .collect();
        sort::by(&mut blocked, |p, q| p.0.total_cmp(&q.0));
        let mut gaps = Vec::new();
        let mut from = low;
        for (left, right) in blocked {
            if left > from {
                gaps.push((from, left));
            }
            from = from.max(right);
        }
        if high > from {
            gaps.push((from, high));
        }
        gaps
    }

    /// The stretch of the arrow of step `k` next to its far column: from the
    /// last thing that a column on the left puts in the way to the first that
    /// the far column does. It can be negative, and it grows as the far
    /// column moves right.
    fn last_gap(&self, k: usize, centre: &[f64]) -> (f64, f64) {
        let far = centre.len() - 1;
        let (mut low, mut high) = self.span(k, centre);
        for o in self.obstacles(k, centre) {
            let (left, right) = (centre[o.column] + o.left, centre[o.column] + o.right);
            if o.column == far {
                high = high.min(left);
            } else {
                low = low.max(right);
            }
        }
        (low, high)
    }

    /// The arrow of step `k` at the height `y`, and the centre of its label.
    fn route(&self, k: usize, centre: &[f64], y: f64, line: f64, labelled: bool) -> Routed {
        let (from, to) = self.ends[k];
        let label_width = self.labels[k];
        if from == to {
            let left = centre[self.at(from)] + self.side(from, k, true);
            let right = left + LOOP.0;
            // A loop label sits `LABEL_CUT` right of its loop, as a level
            // label sits `LABEL_CUT` above its arrow, so one rule of the
            // overlap detector holds both.
            let label = labelled.then(|| Point {
                x: right + LABEL_CUT + label_width / 2.0,
                y: y + LOOP.1 / 2.0,
            });
            let below = y + LOOP.1;
            let points = vec![
                Point { x: left, y },
                Point { x: right, y },
                Point { x: right, y: below },
                Point { x: left, y: below },
            ];
            return Routed {
                points,
                label,
                reply: false,
            };
        }
        let (ca, cb) = (self.at(from), self.at(to));
        let start = centre[ca] + self.side(from, k, cb > ca);
        let end = centre[cb] + self.side(to, k, ca > cb);
        let middle = f64::midpoint(start, end);
        let need = label_width + 2.0 * LABEL_PAD;
        let label = labelled.then(|| {
            // The gap nearest the middle of the arrow that holds the label.
            let x = self
                .gaps(k, centre)
                .into_iter()
                .filter(|gap| gap.1 - gap.0 >= need - SLACK)
                .map(|gap| f64::midpoint(gap.0, gap.1))
                .min_by(|p, q| (p - middle).abs().total_cmp(&(q - middle).abs()))
                .expect("the column pass leaves a gap for each label");
            Point {
                x,
                y: y - LABEL_CUT - line / 2.0,
            }
        });
        Routed {
            points: vec![Point { x: start, y }, Point { x: end, y }],
            label,
            reply: false,
        }
    }
}
