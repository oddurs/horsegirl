//! The storyline solver: a line for each thing of a story, from left to
//! right, and the two lines of each step pulled together (SPIKE-84).
//!
//! A *line* is a thing of the story. The lines are numbered in the order in
//! which the steps first name them, `from` before `to`. A *slot* is one step.
//! The *pair* of a slot is the `from` and the `to` of its step; a step from a
//! thing to itself has no pair. An *order* is the list of the lines from top
//! to bottom. Two orders compare as lists.
//!
//! The solver has three phases.
//!
//! 1. Order. Each slot gets an order with its pair next to each other. A
//!    *move* puts the pair, as one block, at any place among the other lines
//!    and in either orientation, and keeps every other line in its place
//!    relative to the others. A move costs the crossings it makes. A beam
//!    search of width [`WIDTH`] chooses one move for each slot. The first
//!    slot is free, because the lines come into the picture in its order.
//!    Greedy, which moves one end of the pair next to the other, is the first
//!    candidate, and four beams from different start orders follow. A beam
//!    wins only with fewer crossings, so the result never has more crossings
//!    than greedy. Each tie rule below changes the result on real stories:
//!    without the free first slot the 19 real stories of SPIKE-84 give 68
//!    crossings, not 59.
//! 2. Height. In integer units of 10 px, one slot at a time: the pair 1 unit
//!    apart, any other two neighbours at least 3 units apart, and the least
//!    sum of absolute moves from the slot before. Each line stays within 3
//!    units of its packed height, so the picture is at most 6 units higher
//!    than the packed one, however long the story is.
//! 3. Geometry. Each slot is a flat run as wide as its label and a slope lies
//!    between two runs. A line changes height only on a slope.
//!
//! A picture that keeps an earlier one does not search again. Each step that
//! the earlier picture had keeps its order, and only a new step chooses one
//! ([`order_from`]).
//!
//! The solver iterates no hash map, and the heights are integers, so the
//! same story gives the same bits on every machine. The work is bounded:
//! [`Orders::moves`] counts the moves that the beams evaluate.

use crate::sort;

use crate::model::{Model, ThingId};
use crate::scene::{LABEL_CUT, Placement, Point, Routed, Track};
use crate::text::{self, Style};

/// The orders that a beam keeps for each slot after the first.
pub const WIDTH: usize = 16;
/// The most work that the beams of one story do. The unit is one line that
/// a move places, so a beam costs at most `s (s + 16 (T - 1)) n`, with
/// `s = 2(n - 1)`. A story of 12 things and 40 steps needs 682,176 for its
/// four beams, and a story of 60 things and 200 steps needs 23 million for
/// one. The playground draws on every keystroke, so a story that the budget
/// does not hold gets fewer beams, and greedy alone when no beam fits. The
/// budget is a count and not a time, so the same story gives the same
/// orders on every machine.
pub const BUDGET: usize = 10_000_000;
/// How many later steps greedy reads to choose which end of a pair moves.
const LOOK: usize = 3;
/// The room between the two lines of a pair, in units.
const PAIR: i32 = 1;
/// The least room between two other neighbours, in units.
const APART: i32 = 3;
/// How far a line can be from its packed height in a slot, in units.
const HOLD: i32 = 3;
/// One unit of height, in px.
const UNIT: f64 = 10.0;
/// The width of the rest column before the first slot, where every line
/// starts at the height of its name.
const REST: f64 = 8.0;
/// The width of a slope between two runs.
const SLOPE: f64 = 36.0;
/// The room beside the label of a run, and the least width of a run.
const RUN_PAD: f64 = 8.0;
const RUN_LEAST: f64 = 24.0;
/// Half the width and the depth of the loop of a guessed step from a thing to
/// itself. The next line is at least 30 px below. A wider loop misses the
/// narrowest label, `1.`, with both legs.
const LOOP_HALF: f64 = 8.0;
const LOOP_DEPTH: f64 = 18.0;
/// The room between the name of a line and the start of the line.
const NAME_GAP: f64 = 6.0;

/// The lines of one slot, from top to bottom.
pub type Order = Vec<usize>;

/// A story as lines and pairs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lines {
    /// The thing of each line, in the order of first mention.
    pub things: Vec<ThingId>,
    /// The `from` and the `to` of each step, as line numbers.
    pub pairs: Vec<(usize, usize)>,
}

/// The order of each slot, and the work that found them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Orders {
    pub orders: Vec<Order>,
    /// The moves that the beams evaluated. For `n` lines and `T` steps, each
    /// beam evaluates at most `s + s^2 + 16 (T - 2) s` moves, with
    /// `s = 2(n - 1)`, and at most four beams run.
    pub moves: usize,
}

/// The lines and pairs of story `story` of `model`.
///
/// # Panics
///
/// When `story` is not an index into `model.stories`.
#[must_use]
pub fn lines(model: &Model, story: usize) -> Lines {
    let mut things: Vec<ThingId> = Vec::new();
    let mut number = |thing: ThingId| {
        things.iter().position(|&t| t == thing).unwrap_or_else(|| {
            things.push(thing);
            things.len() - 1
        })
    };
    let pairs = model.stories[story]
        .steps
        .iter()
        .map(|step| {
            let link = &model.links[step.link];
            let from = number(link.from);
            (from, number(link.to))
        })
        .collect();
    Lines { things, pairs }
}

/// Places story `story` of `model` as a storyline: a track for each thing of
/// the story with its name at its left end, and for each step a line from
/// the track of `from` to the track of `to` in the middle of its run.
///
/// A step label sits `LABEL_CUT` above the upper track of its pair, centred
/// on its run. A step from a thing to itself has no points, and its label
/// sits over its track. A guessed one has a small loop under its track,
/// because a guess is a property of a line and draws dashed. The solver measures each label as the model states
/// it, so a lens that numbers the steps writes the numbers into the model
/// first, as lanes does.
///
/// # Panics
///
/// When `story` is not an index into `model.stories`.
#[must_use]
pub fn place(model: &Model, story: usize, style: Style) -> Placement {
    let Lines { things, pairs } = lines(model, story);
    let orders = order(things.len(), &pairs).orders;
    place_orders(model, story, style, &orders)
}

/// [`place`], with the order of each slot given, as [`order_from`] gives it
/// for a picture that keeps an earlier one.
///
/// # Panics
///
/// As [`place`], and when `orders` does not hold one order of every line for
/// each step.
#[must_use]
pub fn place_orders(model: &Model, story: usize, style: Style, orders: &[Order]) -> Placement {
    let Lines { things, pairs } = lines(model, story);
    let mut placement = Placement {
        story: Some(story),
        ..Placement::default()
    };
    if pairs.is_empty() {
        return placement;
    }
    let heights = heights(orders, &pairs);
    let least = heights.iter().flatten().copied().min().unwrap_or(0);
    let y = |slot: usize, line: usize| f64::from(heights[slot][line] - least) * UNIT;

    let steps = &model.stories[story].steps;
    let mut runs: Vec<(f64, f64)> = Vec::with_capacity(steps.len());
    let mut x = REST;
    for step in steps {
        let label = step
            .label
            .as_deref()
            .map_or(0.0, |label| text::measure(label, style).width);
        let left = x + SLOPE;
        x = left + (label + RUN_PAD).max(RUN_LEAST);
        runs.push((left, x));
    }

    for (line, &thing) in things.iter().enumerate() {
        let start = y(0, line);
        let mut points = vec![Point { x: 0.0, y: start }, Point { x: REST, y: start }];
        for (k, &(left, right)) in runs.iter().enumerate() {
            let at = y(k + 1, line);
            points.push(Point { x: left, y: at });
            points.push(Point { x: right, y: at });
        }
        let width = text::measure(&model.things[thing].name, style).width;
        placement.tracks.push(Track {
            thing,
            points,
            name: Point {
                x: -NAME_GAP - width / 2.0,
                y: start,
            },
        });
    }

    for (k, (step, &(a, b))) in steps.iter().zip(&pairs).enumerate() {
        let middle = f64::midpoint(runs[k].0, runs[k].1);
        let (from, to) = (y(k + 1, a), y(k + 1, b));
        let points = if a != b {
            vec![Point { x: middle, y: from }, Point { x: middle, y: to }]
        } else if model.links[step.link].guess {
            let (left, right) = (middle - LOOP_HALF, middle + LOOP_HALF);
            let below = from + LOOP_DEPTH;
            vec![
                Point { x: left, y: from },
                Point { x: left, y: below },
                Point { x: right, y: below },
                Point { x: right, y: from },
            ]
        } else {
            Vec::new()
        };
        let label = step.label.as_deref().map(|label| Point {
            x: middle,
            y: from.min(to) - LABEL_CUT - text::measure(label, style).height / 2.0,
        });
        placement.steps.push(Routed {
            points,
            label,
            reply: false,
        });
    }
    placement
}

/// The order of each slot for `lines` lines and the steps `pairs`.
///
/// Greedy is the first candidate. Then a beam runs from the order
/// `0, 1, ..., n - 1` and from the last order of greedy, and once more from
/// the last and the middle order (slot `T / 2`) of the best so far. A start
/// that was tried is skipped. A candidate replaces the best only with fewer
/// crossings, so on a tie the earlier one wins, and greedy before all.
///
/// Only as many beams run as [`BUDGET`] holds at the worst case of one
/// beam. A story over the budget for one beam gets the orders of greedy.
#[must_use]
pub fn order(lines: usize, pairs: &[(usize, usize)]) -> Orders {
    let mut moves = 0;
    if pairs.is_empty() {
        return Orders {
            orders: Vec::new(),
            moves,
        };
    }
    let first = greedy(lines, pairs);
    let mut best = (crossings(&first), first);
    let side = 2 * lines.saturating_sub(1);
    let work = side * (side + WIDTH * (pairs.len() - 1)) * lines;
    let mut beams = BUDGET.checked_div(work).unwrap_or(usize::MAX);
    let mut tried: Vec<Order> = Vec::new();
    let mut starts: Vec<Order> = vec![(0..lines).collect(), last(&best.1).clone()];
    for round in 0..2 {
        if round == 1 {
            starts = vec![last(&best.1).clone(), best.1[best.1.len() / 2].clone()];
        }
        for start in &starts {
            if tried.contains(start) {
                continue;
            }
            if beams == 0 {
                break;
            }
            beams -= 1;
            tried.push(start.clone());
            let candidate = beam(start, pairs, &mut moves);
            if candidate.0 < best.0 {
                best = candidate;
            }
        }
    }
    Orders {
        orders: best.1,
        moves,
    }
}

/// The order of each slot for a story that an earlier picture drew in part.
///
/// `earlier` holds, for each step, the order that the step had, or `None` for
/// a new step. An earlier order keeps every line that it names where it was,
/// even when a new search would cross less, because a reader follows the
/// lines that they know. A line that it does not name goes to the bottom. A
/// new step takes the move from the order before it that crosses least,
/// counting the crossings to the next kept order; on a tie the first move of
/// [`moves`]. A story with no earlier order gets [`order`].
///
/// # Panics
///
/// When `earlier` does not hold one entry for each step.
#[must_use]
pub fn order_from(lines: usize, pairs: &[(usize, usize)], earlier: &[Option<Order>]) -> Orders {
    assert_eq!(earlier.len(), pairs.len(), "one entry for each step");
    let complete = |kept: &Order| {
        let mut out = kept.clone();
        out.extend((0..lines).filter(|line| !kept.contains(line)));
        out
    };
    let kept: Vec<Option<Order>> = earlier
        .iter()
        .map(|order| order.as_ref().map(complete))
        .collect();
    let Some(mut before) = kept.iter().flatten().next().cloned() else {
        return order(lines, pairs);
    };
    let mut count = 0;
    let mut orders = Vec::with_capacity(pairs.len());
    for (k, &pair) in pairs.iter().enumerate() {
        before = kept[k].clone().unwrap_or_else(|| {
            let next = kept[k + 1..].iter().flatten().next();
            moves(&before, pair, &mut count)
                .into_iter()
                .min_by_key(|(order, cost)| cost + next.map_or(0, |next| inversions(order, next)))
                .map(|(order, _)| order)
                .expect("a slot has a move")
        });
        orders.push(before.clone());
    }
    Orders {
        orders,
        moves: count,
    }
}

fn last(orders: &[Order]) -> &Order {
    orders.last().expect("a story with steps has a slot")
}

/// The orders of greedy: from `0, 1, ..., n - 1`, each slot moves one end of
/// its pair next to the other, on the side that it comes from, so that it
/// crosses only the lines between them. Which end moves follows from the
/// next `LOOK` steps; on a tie the `to` moves.
#[must_use]
pub fn greedy(lines: usize, pairs: &[(usize, usize)]) -> Vec<Order> {
    let mut current: Order = (0..lines).collect();
    let mut out = Vec::with_capacity(pairs.len());
    for (k, &(a, b)) in pairs.iter().enumerate() {
        if a != b && !neighbours(&current, a, b) {
            let move_b = next_to(&current, b, a);
            let move_a = next_to(&current, a, b);
            let ahead = &pairs[k + 1..];
            current = if ahead_cost(move_a.clone(), ahead) < ahead_cost(move_b.clone(), ahead) {
                move_a
            } else {
                move_b
            };
        }
        out.push(current.clone());
    }
    out
}

/// The lines that greedy passes in the next `LOOK` steps from `order`.
fn ahead_cost(mut order: Order, ahead: &[(usize, usize)]) -> usize {
    let mut cost = 0;
    for &(a, b) in ahead.iter().take(LOOK) {
        if a != b && !neighbours(&order, a, b) {
            let at = positions(&order);
            cost += at[a].abs_diff(at[b]) - 1;
            order = next_to(&order, b, a);
        }
    }
    cost
}

/// The crossings of a layout: the inversions between each two neighbouring
/// slots.
#[must_use]
pub fn crossings(orders: &[Order]) -> usize {
    orders.windows(2).map(|w| inversions(&w[0], &w[1])).sum()
}

fn inversions(a: &Order, b: &Order) -> usize {
    let at = positions(b);
    let mut count = 0;
    for (i, &x) in a.iter().enumerate() {
        count += a[i + 1..].iter().filter(|&&y| at[x] > at[y]).count();
    }
    count
}

/// The place of each line in `order`.
fn positions(order: &Order) -> Vec<usize> {
    let mut at = vec![0; order.len()];
    for (i, &line) in order.iter().enumerate() {
        at[line] = i;
    }
    at
}

fn neighbours(order: &Order, a: usize, b: usize) -> bool {
    let at = positions(order);
    at[a].abs_diff(at[b]) == 1
}

/// `order` with `line` moved next to `beside`, on the side of `beside` that
/// `line` comes from.
fn next_to(order: &Order, line: usize, beside: usize) -> Order {
    let at = positions(order);
    let mut out: Order = order.iter().copied().filter(|&x| x != line).collect();
    let place = out
        .iter()
        .position(|&x| x == beside)
        .expect("each line is in the order");
    out.insert(place + usize::from(at[line] > at[beside]), line);
    out
}

/// Every move of the pair `(a, b)` from `order`, with the crossings that it
/// makes: `|ra - at| + |rb - at|`, plus 1 when `a` and `b` swap, where `ra`
/// and `rb` count the other lines above `a` and `b` before the move and `at`
/// counts the other lines above the block after it. A step with no pair has
/// one move, which keeps the order. Adds the moves to `count`.
fn moves(order: &Order, (a, b): (usize, usize), count: &mut usize) -> Vec<(Order, usize)> {
    if a == b {
        *count += 1;
        return vec![(order.clone(), 0)];
    }
    let at = positions(order);
    let rest: Order = order
        .iter()
        .copied()
        .filter(|&x| x != a && x != b)
        .collect();
    let above = |line: usize, other: usize| at[line] - usize::from(at[other] < at[line]);
    let (ra, rb) = (above(a, b), above(b, a));
    let mut out = Vec::with_capacity(2 * (rest.len() + 1));
    for place in 0..=rest.len() {
        for (top, bottom) in [(a, b), (b, a)] {
            let mut next = Vec::with_capacity(order.len());
            next.extend_from_slice(&rest[..place]);
            next.push(top);
            next.push(bottom);
            next.extend_from_slice(&rest[place..]);
            let swap = usize::from(at[top] > at[bottom]);
            out.push((next, ra.abs_diff(place) + rb.abs_diff(place) + swap));
        }
    }
    *count += out.len();
    out
}

/// One order that a beam keeps: its cost so far and the index of its parent
/// in the layer before.
struct State {
    order: Order,
    cost: usize,
    parent: usize,
}

/// The beam from `start`: the cheapest orders it finds, and their crossings.
///
/// Layer 0 holds every move of `start` at cost 0, sorted as lists, and is
/// never cut. Each later layer extends every order of the layer before, in
/// its order, by every move. A new order keeps the cost and the parent with
/// the lowest cost, and on a tie the parent met first. A stable sort by cost
/// from the orders sorted as lists keeps the first `WIDTH`. The result is the
/// first order of the last layer with the lowest cost, and its parents.
fn beam(start: &Order, pairs: &[(usize, usize)], count: &mut usize) -> (usize, Vec<Order>) {
    // Sorted vectors and not the maps of the standard library, which add
    // several kilobytes to the WebAssembly package for keys of this type.
    let mut first: Vec<Order> = moves(start, pairs[0], count)
        .into_iter()
        .map(|(order, _)| order)
        .collect();
    sort::by(&mut first, Ord::cmp);
    first.dedup();
    let mut layers: Vec<Vec<State>> = vec![
        first
            .into_iter()
            .map(|order| State {
                order,
                cost: 0,
                parent: 0,
            })
            .collect(),
    ];
    for &pair in &pairs[1..] {
        let mut layer: Vec<State> = Vec::new();
        for (parent, state) in last_layer(&layers).iter().enumerate() {
            for (order, cost) in moves(&state.order, pair, count) {
                let cost = state.cost + cost;
                layer.push(State {
                    order,
                    cost,
                    parent,
                });
            }
        }
        // The sort is stable, so of one order at one cost the parent met
        // first stays in front.
        sort::by(&mut layer, |a, b| {
            a.order.cmp(&b.order).then(a.cost.cmp(&b.cost))
        });
        layer.dedup_by(|later, kept| later.order == kept.order);
        sort::by_key(&mut layer, |state| state.cost);
        layer.truncate(WIDTH);
        layers.push(layer);
    }
    let end = last_layer(&layers);
    let cost = end.iter().map(|state| state.cost).min().unwrap_or(0);
    let mut index = end.iter().position(|state| state.cost == cost).unwrap_or(0);
    let mut out = Vec::with_capacity(layers.len());
    for layer in layers.iter().rev() {
        out.push(layer[index].order.clone());
        index = layer[index].parent;
    }
    out.reverse();
    (cost, out)
}

fn last_layer(layers: &[Vec<State>]) -> &[State] {
    layers.last().map_or(&[], Vec::as_slice)
}

/// The height of each line in the rest column and then in each slot, in
/// units of 10 px, before the shift that makes the least height 0.
///
/// The rest column holds the order of slot 0 packed. Each slot then holds
/// its pair 1 unit apart and any other two neighbours at least 3 apart, with
/// the least sum of absolute distances to the targets. The target of a line
/// is its height in the column before, clamped to at most 3 units from its
/// packed height in this slot. Each line so stays within 3 units of its
/// packed height. The minimum is per slot, given the slot before, not over
/// the whole story.
#[must_use]
pub fn heights(orders: &[Order], pairs: &[(usize, usize)]) -> Vec<Vec<i32>> {
    let Some(first) = orders.first() else {
        return Vec::new();
    };
    let mut columns = Vec::with_capacity(orders.len() + 1);
    let mut before = packed(first, None);
    for (order, &(a, b)) in orders.iter().zip(pairs) {
        let pair = (a != b).then_some((a, b));
        let home = packed(order, pair);
        let target: Vec<i32> = before
            .iter()
            .zip(&home)
            .map(|(&y, &h)| y.clamp(h - HOLD, h + HOLD))
            .collect();
        let next = column(order, pair, &home, &target);
        columns.push(std::mem::replace(&mut before, next));
    }
    columns.push(before);
    columns
}

/// The packed height of each line of `order`, in units: from 0, the pair 1
/// unit apart and any other two neighbours 3.
#[must_use]
pub fn packed(order: &Order, pair: Option<(usize, usize)>) -> Vec<i32> {
    let mut y = vec![0; order.len()];
    let mut at = 0;
    for (j, &line) in order.iter().enumerate() {
        if j > 0 {
            at += if joined(pair, order[j - 1], line) {
                PAIR
            } else {
                APART
            };
        }
        y[line] = at;
    }
    y
}

fn joined(pair: Option<(usize, usize)>, x: usize, y: usize) -> bool {
    pair.is_some_and(|(a, b)| (x, y) == (a, b) || (x, y) == (b, a))
}

/// A run of neighbouring lines that share one shift from their packed
/// heights: the sorted values of `target - packed`, and the place after its
/// last line.
struct Block {
    values: Vec<i32>,
    end: usize,
}

impl Block {
    /// The lower median: the shift with the least sum of absolute distances.
    fn median(&self) -> i32 {
        self.values[(self.values.len() - 1) / 2]
    }
}

/// The heights of one slot as isotonic median regression by
/// pool-adjacent-violators on `target - home`, from top to bottom. The pair
/// is one item with two values. Each item goes on as a block, then the last
/// two blocks merge while the upper one has the greater median.
fn column(order: &Order, pair: Option<(usize, usize)>, home: &[i32], target: &[i32]) -> Vec<i32> {
    let mut blocks: Vec<Block> = Vec::new();
    let mut j = 0;
    while j < order.len() {
        let size = if j + 1 < order.len() && joined(pair, order[j], order[j + 1]) {
            2
        } else {
            1
        };
        let mut values: Vec<i32> = order[j..j + size]
            .iter()
            .map(|&line| target[line] - home[line])
            .collect();
        sort::by_key(&mut values, |&value| value);
        j += size;
        blocks.push(Block { values, end: j });
        while let [.., upper, lower] = blocks.as_slice()
            && upper.median() > lower.median()
        {
            let lower = blocks.pop().expect("two blocks are there");
            let upper = blocks.last_mut().expect("two blocks are there");
            upper.values.extend(lower.values);
            sort::by_key(&mut upper.values, |&value| value);
            upper.end = lower.end;
        }
    }
    let mut y = vec![0; order.len()];
    let mut start = 0;
    for block in &blocks {
        let shift = block.median();
        for &line in &order[start..block.end] {
            y[line] = home[line] + shift;
        }
        start = block.end;
    }
    y
}
