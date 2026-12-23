//! The route phase: where each link turns.
//!
//! A link leaves the right side of a box and enters the left side of the
//! next. Between two ranks is a corridor that holds no box. A step that
//! changes height turns twice in the corridor, so every upright line is in a
//! corridor and no path crosses the box of a node. A corridor can be inside
//! a group, so an upright line crosses a group that its link has no end in
//! when the order phase put the link on two sides of the group.
//!
//! The steps that leave one item at one height share one upright line, their
//! trunk. Two trunks whose heights overlap get different tracks, so no two
//! upright lines lie on each other. A level line must not lie on another
//! either: when a trunk leaves its item at the height where a second trunk
//! arrives, the first trunk gets the track nearer to its item, and it has
//! turned off the line before the second trunk joins.
//!
//! Two links between the same two things leave and arrive in lanes: each at
//! a height of its own near the middle of each box, so that they do not lie
//! on one line. A lane has a trunk of its own, next to the trunk of the line
//! that it runs beside.
//!
//! A label is centred on its path. Two labels of one corridor must not cover
//! each other, and a line of another step must not cross a label. A label
//! first takes the middle of its upright line, or the middle of the corridor
//! when its step is level. When a label or a line is in the way there, the
//! label moves along its upright line, or onto one of the two level lines of
//! its step, to the nearest place that covers no label and that no line
//! crosses. The place also keeps out of the name band and off the borders of
//! the groups that span the corridor. A place on a level line can be past
//! the end of the corridor: the corridor then grows to hold the label.
//!
//! A label also keeps off a part of its line that another step uses too,
//! such as the line that two steps from one item leave on: a label there
//! names two links. When a step joins the line of a label before the item
//! that both reach, and the label finds no other place, the step arrives at
//! the item at a height of its own, so the two lines stay apart up to its
//! last bend. When the step of the label shares a trunk and no part of its
//! path is its own, the step takes a trunk of its own just past that trunk,
//! and the label sits on its own upright line. On cells, a label that is
//! still on a shared line gives its step a port of its own: the step leaves
//! its box, or arrives at the next, at a height that no other step uses, far
//! from its other end. Its own upright line is then longer.

use crate::sort;
use std::collections::{BTreeMap, BTreeSet};

use super::{Kind, Net, Spacing, enters_box, fan_step, real};
use crate::scene::Point;
use crate::text::Size;

/// Where the steps of [`Net::steps`] turn. Each list has one entry for each
/// step.
pub(super) struct Routes {
    /// The width of the corridor after each rank.
    pub gaps: Vec<f64>,
    /// The height where the step leaves its first item.
    pub from: Vec<f64>,
    /// The height where the step reaches its second item.
    pub into: Vec<f64>,
    /// The upright line of a step that changes height, as a distance from the
    /// middle of the corridor.
    pub track: Vec<Option<f64>>,
    /// The centre of the label of a step that holds one. Its `x` is a
    /// distance from the middle of the corridor, like a track.
    pub labels: Vec<Option<Point>>,
}

/// The upright line that the steps from one item share.
struct Trunk {
    /// The height where the trunk leaves its item.
    y: f64,
    /// The steps that change height.
    steps: Vec<usize>,
    top: f64,
    bottom: f64,
}

/// The heights that a label keeps out of, besides lines and other labels.
/// Each is a top and a bottom.
#[derive(Clone, Debug, Default)]
pub(super) struct Bands {
    /// Each border of a group that spans the corridor. Across, the top
    /// border is the band under it that holds the name of the group.
    pub borders: Vec<(f64, f64)>,
    /// Each group that spans the corridor and holds neither end of the link.
    /// A label there reads as a label of that group.
    pub others: Vec<(f64, f64)>,
    /// Each group box that the link stops at the border of, from a port
    /// inside it (ADR-191). The part of the line inside is not drawn, so a
    /// label there is as bad as a label across a border.
    pub cut: Vec<(f64, f64)>,
}

/// The most steps of one corridor that try a port of their own. Each try
/// lays the corridor again, so a limit keeps the work of a wide corridor
/// quadratic.
const PORT_TRIES: usize = 8;

/// Routes every step. `labels` gives, for each step, the size of the label
/// that sits on it, `bands` the heights that the label keeps out of, `loops`
/// the count of the links of each node to itself, and `reversed` each link
/// that the layout turned round.
pub(super) fn route(
    net: &Net,
    centres: &[f64],
    labels: &[Option<Size>],
    bands: &[Bands],
    loops: &[usize],
    reversed: &[bool],
) -> Routes {
    let count = net.steps.len();
    let spacing = &net.spacing;
    let mut routes = Routes {
        gaps: vec![spacing.rank_gap; net.layers.len()],
        from: vec![0.0; count],
        into: net.steps.iter().map(|&(_, to)| centres[to]).collect(),
        track: vec![None; count],
        labels: vec![None; count],
    };
    let mut by_rank = vec![Vec::new(); net.layers.len()];
    for (step, &(from, _)) in net.steps.iter().enumerate() {
        by_rank[net.items[from].rank].push(step);
    }
    let (mut leave, mut arrive, partners) = if net.lanes {
        fans(net, centres, labels)
    } else {
        lanes(net, centres, labels, loops)
    };
    if net.moves.heads {
        heads_apart(net, centres, reversed, (&mut leave, &mut arrive));
    }
    for (into, by) in routes.into.iter_mut().zip(&arrive) {
        *into += by;
    }
    // The height where a link leaves each item. A bend passes its link on at
    // the height where the link arrived.
    let mut leaves = centres.to_vec();
    let mut free = vec![false; count];
    let mut alone = vec![false; count];
    for (rank, steps) in by_rank.iter().enumerate() {
        for &step in steps {
            routes.from[step] = leaves[net.steps[step].0] + leave[step];
        }
        untie(
            net,
            steps,
            (&routes.from, &alone),
            &mut routes.into,
            &mut free,
        );
        // A label that finds no place off every other line can sit where a
        // second step joins its line before the item that both reach. That
        // step then arrives apart, and the corridor is routed again. A move
        // is kept only when fewer labels of the corridor are crossed after
        // it. A kept move frees a step for good, and between two kept moves
        // each step is tried once, so the loop ends.
        //
        // A label can also sit on a shared line because its step shares a
        // trunk and every other part of its path is short or shared too.
        // That step then takes a trunk of its own, on the terms of a move
        // above. A step is tried off its trunk once at most, so this loop
        // ends too.
        let mut tried = BTreeSet::new();
        let mut own = Tried::default();
        let lay = |routes: &mut Routes, free: &[bool], alone: &[bool]| {
            corridor(
                net,
                steps,
                routes,
                (labels, bands, free, &partners, alone),
                rank,
            )
        };
        loop {
            for &step in steps {
                let to = net.steps[step].1;
                if net.items[to].kind == Kind::Bend {
                    leaves[to] = routes.into[step];
                }
            }
            let (joined, shared, crossed) = lay(&mut routes, &free, &alone);
            let mut kept = false;
            for (step, (line, size)) in joined {
                if free[step] || !tried.insert(step) {
                    continue;
                }
                let clear = |y: &f64| {
                    (y - line).abs() >= size.height / 2.0 + spacing.line_space
                        && steps.iter().all(|&other| {
                            let arrives = net.steps[other].1 == net.steps[step].1;
                            (routes.from[other] - y).abs() >= spacing.close
                                && !(arrives && (routes.into[other] - y).abs() < spacing.close)
                        })
                };
                let (from, into) = (routes.from[step], routes.into[step]);
                let Some(y) = shift(net, step, from, into, clear) else {
                    continue;
                };
                (routes.into[step], free[step]) = (y, true);
                let (_, _, after) = lay(&mut routes, &free, &alone);
                if after < crossed {
                    kept = true;
                    // A step that was tried before can help now.
                    tried.clear();
                    break;
                }
                (routes.into[step], free[step]) = (into, false);
            }
            if !kept {
                let corridor = (net, steps.as_slice(), centres, loops);
                let moves = (&mut free[..], &mut alone[..], &mut own);
                kept = own_way(corridor, (&shared, crossed), &mut routes, moves, lay);
            }
            if !kept {
                // A move that was tried and undone left its routes behind.
                lay(&mut routes, &free, &alone);
                break;
            }
        }
    }
    routes
}

/// The heights where `step` can leave and arrive with a port of its own: a
/// new height where it leaves its box, one where it arrives, or both. A new
/// height is apart from the heights of every other step of the corridor, so
/// the step shares no line there and the trunks keep their order. It is the
/// height of the box furthest from the other end of the step, so the upright
/// line that is the step's own gets longer, or else the furthest on the other
/// side.
///
/// A step at a bend goes on to the line of another corridor, and a box with a
/// loop keeps its side for the loop, so neither gets a new height there.
fn ports(
    net: &Net,
    steps: &[usize],
    step: usize,
    routes: &Routes,
    (centres, loops): (&[f64], &[usize]),
) -> Vec<(f64, f64)> {
    let (first, second) = net.steps[step];
    let (from, into) = (routes.from[step], routes.into[step]);
    let apart = |y: f64| {
        steps.iter().all(|&other| {
            let lines = [routes.from[other], routes.into[other]];
            other == step
                || lines
                    .iter()
                    .all(|line| (line - y).abs() >= net.spacing.close)
        })
    };
    let far = |item: usize, side: f64| {
        let reach = net.items[item].height / 2.0 - net.spacing.close;
        [side, -side].into_iter().find_map(|side| {
            let mut by = reach;
            while by >= 1.0 {
                let y = centres[item] + side * by;
                if apart(y) {
                    return Some(y);
                }
                by -= 1.0;
            }
            None
        })
    };
    let side = if from <= into { -1.0 } else { 1.0 };
    let out = (net.items[first].kind == Kind::Node && loops[first] == 0)
        .then(|| far(first, side))
        .flatten();
    let in_ = (net.items[second].kind == Kind::Node)
        .then(|| far(second, -side))
        .flatten();
    [
        out.map(|out| (out, into)),
        in_.map(|in_| (from, in_)),
        out.zip(in_),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The steps of one corridor that have tried a trunk, and a port, of their
/// own.
#[derive(Default)]
struct Tried {
    trunk: BTreeSet<usize>,
    port: BTreeSet<usize>,
}

/// Takes the labels of the `shared` steps off the lines that other steps use:
/// with a trunk of their own, or else, on cells, with a port of their own.
/// A move is kept only when fewer labels than `crossed` are crossed after it.
/// Returns whether a move is kept.
fn own_way(
    (net, steps, centres, loops): (&Net, &[usize], &[f64], &[usize]),
    (shared, crossed): (&[usize], (usize, usize)),
    routes: &mut Routes,
    (free, alone, tried): (&mut [bool], &mut [bool], &mut Tried),
    lay: impl Fn(&mut Routes, &[bool], &[bool]) -> (Joined, Vec<usize>, (usize, usize)),
) -> bool {
    let new: Vec<usize> = (shared.iter().copied())
        .filter(|&step| tried.trunk.insert(step))
        .collect();
    let trunks = own_trunks(&new, alone, crossed, |alone| {
        let (_, still, after) = lay(routes, free, alone);
        (still, after)
    });
    if trunks || !net.moves.ports {
        return trunks;
    }
    for &step in shared {
        if tried.port.len() == PORT_TRIES || !tried.port.insert(step) {
            continue;
        }
        let old = (routes.from[step], routes.into[step]);
        for new in ports(net, steps, step, routes, (centres, loops)) {
            (routes.from[step], routes.into[step]) = new;
            if lay(routes, free, alone).2 < crossed {
                // An arrival off the middle orders no trunk.
                free[step] |= new.1 - old.1 != 0.0;
                return true;
            }
            (routes.from[step], routes.into[step]) = old;
        }
    }
    false
}

/// Gives each step of `new` a trunk of its own where its label gets off the
/// shared line, and keeps those trunks when fewer labels than `crossed` are
/// crossed after it. `lay` lays the corridor and returns the steps whose
/// labels lie on a shared line and the count of the labels crossed. Returns
/// whether the trunks are kept.
///
/// Each step is tried in the same lay, not in a lay of its own: a lay is
/// about quadratic in the corridor, so a lay for each step made the work
/// grow with the cube of the corridor. The steps that keep a trunk are laid
/// again to count what they cross without the others.
fn own_trunks(
    new: &[usize],
    alone: &mut [bool],
    crossed: (usize, usize),
    mut lay: impl FnMut(&[bool]) -> (Vec<usize>, (usize, usize)),
) -> bool {
    if new.is_empty() {
        return false;
    }
    for &step in new {
        alone[step] = true;
    }
    let (still, mut after) = lay(alone);
    let still: BTreeSet<usize> = still.into_iter().collect();
    let off: Vec<usize> = new.iter().copied().filter(|s| !still.contains(s)).collect();
    if off.len() < new.len() {
        for &step in new {
            alone[step] = false;
        }
        if off.is_empty() {
            return false;
        }
        for &step in &off {
            alone[step] = true;
        }
        after = lay(alone).1;
    }
    let kept = after < crossed;
    if !kept {
        for &step in &off {
            alone[step] = false;
        }
    }
    kept
}

/// One end of a link: whether it is a group, and the index of the node or of
/// the group.
type EndOf = (bool, usize);

/// What [`corridor`] reads besides the routes: the size of the label of each
/// step, the bands that each label keeps out of, whether each step is free,
/// the step that each step of a lane runs beside, and whether each step has
/// a trunk of its own.
type Given<'a> = (
    &'a [Option<Size>],
    &'a [Bands],
    &'a [bool],
    &'a [Option<usize>],
    &'a [bool],
);

/// The distance from the middle of its box at which each step leaves its
/// first item, and at which it arrives at its second.
///
/// Two links between the same two ends, such as `a -> b` and `b -> a`, would
/// leave and arrive on the middle of each box and lie on each other there.
/// The reader could not tell the two links or their labels apart. So the
/// second link takes a lane: it leaves and arrives at a height of its own at
/// each end that is a node. A port of a group is an item of its link alone,
/// so the link needs no lane there. The first link keeps the middle, where
/// the other links of the box meet. The next lane is on the side of the
/// middle where fewer other lines of the corridor turn off, so that fewer
/// cross it, and the lanes after it take turns on each side. Lanes are
/// [`Spacing::bend_gap`] apart, or as far as the label of one of the links keeps from
/// a line if that is more, and stay [`Spacing::close`] inside each box.
///
/// The loops of a node stand at the right side of its box, the first above
/// the middle and the second under it. So the lanes that leave a node with
/// one loop are all under the middle, and the links that leave a node with
/// more loops leave on the middle, where only their arrivals can part them.
/// `loops` holds the count of the loops of each node.
///
/// The third list gives each step of a lane the step of the first link
/// that it runs beside, for [`tracks`].
fn lanes(
    net: &Net,
    centres: &[f64],
    labels: &[Option<Size>],
    loops: &[usize],
) -> (Vec<f64>, Vec<f64>, Vec<Option<usize>>) {
    // A port stands for its group: it is the last of its groups.
    let end = |item: usize| -> EndOf {
        match net.items[item].kind {
            Kind::Node => (false, item),
            Kind::Bend | Kind::Marker => (true, *net.items[item].chain.last().expect("a port")),
        }
    };
    let mut by_ends: BTreeMap<(EndOf, EndOf), Vec<usize>> = BTreeMap::new();
    for (link, path) in net.paths.iter().enumerate() {
        if let (Some(&first), Some(&last)) = (path.first(), path.last()) {
            by_ends
                .entry((end(first), end(last)))
                .or_default()
                .push(link);
        }
    }
    let first_step = |link: usize| net.first_steps[link];
    let last_step = |link: usize| net.first_steps[link] + net.paths[link].len() - 2;
    let count = net.steps.len();
    let (mut leave, mut arrive) = (vec![0.0; count], vec![0.0; count]);
    let mut partners = vec![None; count];
    for links in by_ends.values().filter(|links| links.len() > 1) {
        let path = &net.paths[links[0]];
        let (from, to) = (path[0], path[path.len() - 1]);
        let node = |item: usize| net.items[item].kind == Kind::Node;
        let (leaves, arrives) = (node(from) && loops[from] < 2, node(to));
        let under = leaves && loops[from] == 1;
        let ends = [(from, leaves), (to, arrives)];
        let ends = ends.iter().filter(|(_, lane)| *lane).map(|&(item, _)| item);
        let Some(reach) = ends
            .clone()
            .map(|item| net.items[item].height / 2.0 - net.spacing.close)
            .reduce(f64::min)
        else {
            continue;
        };
        // The other lines of the corridor that leave the first node or
        // arrive at the second, by whether they turn up or down there.
        let own: Vec<usize> = links
            .iter()
            .flat_map(|&link| [first_step(link), last_step(link)])
            .collect();
        let (mut up, mut down) = (0_usize, 0_usize);
        for (_, &(a, b)) in net
            .steps
            .iter()
            .enumerate()
            .filter(|(step, _)| !own.contains(step))
        {
            let (middle, other) = match (a == from && leaves, b == to && arrives) {
                (true, _) => (centres[from], centres[b]),
                (_, true) => (centres[to], centres[a]),
                _ => continue,
            };
            up += usize::from(other < middle);
            down += usize::from(other > middle);
        }
        let side = if up < down && !under { -1.0 } else { 1.0 };
        let tallest = links
            .iter()
            .flat_map(|&link| first_step(link)..=last_step(link))
            .filter_map(|step| labels[step])
            .map(|size| size.height / 2.0 + net.spacing.line_space)
            .fold(net.spacing.bend_gap, f64::max);
        // How many lanes a lane is from the middle, and on which side.
        let place = |lane: usize| match (under, lane % 2) {
            (true, _) => (lane, side),
            (false, 1) => (lane.div_ceil(2), side),
            (false, _) => (lane / 2, -side),
        };
        let unit = tallest.min(reach / real(place(links.len() - 1).0));
        for (lane, &link) in links.iter().enumerate() {
            let (out, turn) = place(lane);
            let by = turn * unit * real(out);
            let first = links[0];
            if leaves {
                leave[first_step(link)] = by;
                partners[first_step(link)] = (link != first).then_some(first_step(first));
            }
            if arrives {
                arrive[last_step(link)] = by;
                partners[last_step(link)] = (link != first).then_some(last_step(first));
            }
        }
    }
    (leave, arrive, partners)
}

/// The steps at one side of one box, by the box and by whether paths leave
/// that side: each step, whether a head is there, and the item at its other
/// end.
type Sides = BTreeMap<(usize, bool), Vec<(usize, bool, usize)>>;

/// Takes the arrow heads of a side of a box off the heights where other
/// links leave that side, by moving `leave` and `arrive`.
///
/// A link that the layout turned round has its head where its first step
/// leaves, so one side of a box can hold both a head and the start of a line.
/// On cells the two then share one cell: the line draws over the head, or the
/// head stands on a line that also goes away, and reads as a head of both.
/// The heads move, not the other ends, so they still share one head with each
/// other. They move toward the other ends of their links, so that they cross
/// less, and [`Spacing::bend_gap`] far, or as far as the box has room for.
/// The pictures in pixels keep their ports: a line there passes beside a head
/// and draws over nothing.
fn heads_apart(
    net: &Net,
    centres: &[f64],
    reversed: &[bool],
    (leave, arrive): (&mut [f64], &mut [f64]),
) {
    let mut sides: Sides = BTreeMap::new();
    for (link, path) in net.paths.iter().enumerate() {
        if path.len() < 2 {
            continue;
        }
        let first = net.first_steps[link];
        let last = first + path.len() - 2;
        let ends = [
            (true, first, reversed[link], net.steps[first].1),
            (false, last, !reversed[link], net.steps[last].0),
        ];
        for (leaves, step, head, other) in ends {
            let (from, to) = net.steps[step];
            let item = if leaves { from } else { to };
            if net.items[item].kind == Kind::Node {
                let side = sides.entry((item, leaves)).or_default();
                side.push((step, head, other));
            }
        }
    }
    for ((item, leaves), ends) in sides {
        let by = if leaves { &mut *leave } else { &mut *arrive };
        let taken: Vec<f64> = ends.iter().map(|&(step, ..)| by[step]).collect();
        let tail_at = |y: f64| {
            ends.iter()
                .any(|&(step, head, _)| !head && (by[step] - y).abs() < net.spacing.close)
        };
        let meet: Vec<(usize, usize)> = (ends.iter())
            .filter(|&&(step, head, _)| head && tail_at(by[step]))
            .map(|&(step, _, other)| (step, other))
            .collect();
        if meet.is_empty() {
            continue;
        }
        let toward: f64 = (meet.iter())
            .map(|&(_, other)| centres[other] - centres[item])
            .sum();
        let side = if toward < 0.0 { -1.0 } else { 1.0 };
        let reach = (net.items[item].height / 2.0 - net.spacing.close).floor();
        let far = net.spacing.bend_gap.min(reach);
        let free = |y: &f64| {
            y.abs() <= reach && taken.iter().all(|at| (at - y).abs() >= net.spacing.close)
        };
        for (step, _) in meet {
            let at = by[step];
            let new = [side * far, -side * far, side, -side].map(|d| at + d);
            // Heads that shared a height move to one height again, so the new
            // height is checked against the heights from before the moves.
            if let Some(y) = new.into_iter().find(free) {
                by[step] = y;
            }
        }
    }
}

/// [`lanes`] for a pinned graph. Each link of a pinned graph reaches a box
/// of its own, so no two links share both ends. But a box can start several
/// links, as when a story calls `A -> B` three times: those links would
/// leave on one line and share one trunk, and the reader could not tell
/// them apart, nor which line a label names. So each link that leaves a box
/// with others leaves at a height of its own, and so has a trunk of its own.
///
/// The link whose next item is lowest leaves lowest. Two links that turn
/// the same way then do not cross: [`tracks`] stands the one on the inside
/// of the turn nearer the box. The heights are [`Spacing::bend_gap`] apart,
/// or as far as a label keeps from a line if that is more, and stay
/// [`Spacing::close`] inside the box, which the layout grows to hold them.
/// They are spread evenly round the middle of the box, but a link whose next
/// item is level with the box keeps the middle when the box has room.
fn fans(
    net: &Net,
    centres: &[f64],
    labels: &[Option<Size>],
) -> (Vec<f64>, Vec<f64>, Vec<Option<usize>>) {
    let mut by_box: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (link, path) in net.paths.iter().enumerate() {
        if let [first, _, ..] = path.as_slice() {
            by_box.entry(*first).or_default().push(link);
        }
    }
    let count = net.steps.len();
    let mut leave = vec![0.0; count];
    for (&item, links) in by_box.iter_mut().filter(|(_, links)| links.len() > 1) {
        let onward = |link: usize| centres[net.paths[link][1]];
        sort::by(links, |&a, &b| {
            onward(a).total_cmp(&onward(b)).then(a.cmp(&b))
        });
        let unit = links
            .iter()
            .filter_map(|&link| labels[net.first_steps[link]])
            .map(|size| fan_step(size, &net.spacing))
            .fold(net.spacing.bend_gap, f64::max);
        let reach = net.items[item].height / 2.0 - net.spacing.close;
        let last = real(links.len() - 1);
        // A link whose next item is level with the box keeps the middle, so
        // that its line stays straight, when the box has room for the links
        // on its far side. `layout::fan_room` grows the box of a lane to hold
        // every link on one side of the middle, never closer than `unit`:
        // nearer heights put the label of one link on the lines of the others.
        let level = links
            .iter()
            .position(|&link| (onward(link) - centres[item]).abs() < net.spacing.close)
            .map(real)
            .filter(|&at| at.max(last - at) * unit <= reach);
        let middle = level.unwrap_or(last / 2.0);
        for (at, &link) in links.iter().enumerate() {
            leave[net.first_steps[link]] = (real(at) - middle) * unit;
        }
    }
    (leave, vec![0.0; count], vec![None; count])
}

/// Each step that joins the line of a label that found no place off every
/// other line, with the height of that line and the size of the label.
type Joined = Vec<(usize, (f64, Size))>;

/// Gives each trunk of the corridor after `rank` its track, each label of
/// the corridor its place, and the corridor its width. Returns each step
/// that joins the line of a label that found no place off every other line:
/// the step arrives at the item of the label at the height where the label's
/// step arrives. Each step comes with that height and the size of the label.
/// Then each step whose label lies on a line that another step uses, and
/// the count of the labels that a line crosses and of those that only lie
/// on such a line.
///
/// Neighbouring tracks are [`Spacing::bend_gap`] apart. A label centred on its own
/// track is wider than that, so the line of a neighbouring trunk that runs
/// beside the whole upright line crosses it wherever it goes. The upright
/// line of a link to a group can be short: the link stops at the border of
/// the group (ADR-191). The tracks on each side of such a label then stand
/// out of its reach, and the corridor is placed again. So do the tracks
/// beside a label of such a line that found a place only on a line that
/// another link shares. The wider tracks are kept only when fewer labels
/// lie in a band, or as many and fewer labels are crossed, or as many and
/// fewer labels lie on a shared line.
fn corridor(
    net: &Net,
    steps: &[usize],
    routes: &mut Routes,
    given: Given,
    rank: usize,
) -> (Joined, Vec<usize>, (usize, usize)) {
    let trunks = trunks(net, steps, (&routes.from, given.4), &routes.into);
    let mut glued = beside_lanes(&trunks, routes, given.3);
    glued.extend(beside_trunks(net, &trunks, given.4));
    let gap = net.spacing.bend_gap;
    let tracks = tracks(&trunks, (&routes.into, given.2), &glued, &net.spacing);
    let used = tracks.iter().map(|track| track + 1).max().unwrap_or(0);
    let mut spacing = vec![gap; used.saturating_sub(1)];
    let (joined, shared, crossed, (banded, on_track)) = lay_corridor(
        net,
        steps,
        routes,
        given,
        rank,
        (&trunks, &tracks, &spacing),
    );
    if crossed == (0, 0) {
        return (joined, shared, crossed);
    }
    for (step, size) in on_track {
        let Some(trunk) = trunks.iter().position(|trunk| trunk.steps.contains(&step)) else {
            continue;
        };
        // The label of a neighbouring trunk can need the same short line.
        let other = steps
            .iter()
            .filter(|&&other| other != step)
            .filter_map(|&other| given.0[other])
            .map(|other| f64::midpoint(size.width, other.width) + net.spacing.label_space);
        let reach = other.fold(Obstacles::reach(size, &net.spacing).0, f64::max);
        let track = tracks[trunk];
        for at in [track.checked_sub(1), Some(track)].into_iter().flatten() {
            if let Some(space) = spacing.get_mut(at) {
                *space = space.max(reach);
            }
        }
    }
    if spacing.iter().all(|&space| space - gap == 0.0) {
        return (joined, shared, crossed);
    }
    let before = (
        steps
            .iter()
            .map(|&step| routes.track[step])
            .collect::<Vec<_>>(),
        steps
            .iter()
            .map(|&step| routes.labels[step])
            .collect::<Vec<_>>(),
        routes.gaps[rank],
    );
    let wide = lay_corridor(
        net,
        steps,
        routes,
        given,
        rank,
        (&trunks, &tracks, &spacing),
    );
    if (wide.3.0, wide.2) < (banded, crossed) {
        return (wide.0, wide.1, wide.2);
    }
    for (i, &step) in steps.iter().enumerate() {
        routes.track[step] = before.0[i];
        routes.labels[step] = before.1[i];
    }
    routes.gaps[rank] = before.2;
    (joined, shared, crossed)
}

/// The count of the labels that lie in a band of a border, and each step of
/// a label that a line crosses where the label is centred on the track of
/// the step, or of a label of a cut line that is not clear, with the size of
/// the label.
type Misplaced = (usize, Vec<(usize, Size)>);

/// Places the trunks of a corridor on their tracks, `spacing` apart, and
/// places each label of the corridor, as [`corridor`] describes.
fn lay_corridor(
    net: &Net,
    steps: &[usize],
    routes: &mut Routes,
    (labels, bands, _, _, alone): Given,
    rank: usize,
    (trunks, tracks, spacing): (&[Trunk], &[usize], &[f64]),
) -> (Joined, Vec<usize>, (usize, usize), Misplaced) {
    let mut across = vec![0.0];
    for &space in spacing {
        across.push(across[across.len() - 1] + space);
    }
    let spread = across[across.len() - 1];
    for &step in steps {
        routes.track[step] = None;
    }
    for (trunk, &track) in trunks.iter().zip(tracks) {
        let offset = across[track] - spread / 2.0;
        for &step in &trunk.steps {
            routes.track[step] = Some(offset);
        }
    }
    // A label is centred on a track or on the middle of the corridor, so
    // the corridor holds the label beside the outermost track.
    let widest = steps
        .iter()
        .filter_map(|&step| labels[step])
        .map(|size| size.width)
        .fold(0.0, f64::max);
    let label_room = if widest > 0.0 {
        widest + 2.0 * net.spacing.label_pad + spread
    } else {
        0.0
    };
    let mut gap = net
        .spacing
        .rank_gap
        .max(spread + 2.0 * net.spacing.bend_gap)
        .max(label_room);
    let mut placed: Vec<(Point, Size)> = Vec::new();
    let mut joined = Vec::new();
    let mut shared = Vec::new();
    let mut crossed = (0, 0);
    let mut misplaced = (0, Vec::new());
    let at = |step: usize| (routes.from[step], routes.into[step], routes.track[step]);
    for &step in steps {
        let Some(size) = labels[step] else { continue };
        let others: Vec<Line> = steps
            .iter()
            .filter(|&&other| other != step)
            .flat_map(|&other| lines(at(other)))
            .collect();
        let (centre, cost) = place_label(
            at(step),
            size,
            (&placed, &others, &bands[step]),
            (gap, &net.spacing),
        );
        gap = gap.max(2.0 * (centre.x.abs() + size.width / 2.0 + net.spacing.label_pad));
        placed.push((centre, size));
        routes.labels[step] = Some(centre);
        let half = size.height / 2.0;
        let mut borders = bands[step].borders.iter().chain(&bands[step].cut);
        let banded =
            borders.any(|&(top, bottom)| top - half < centre.y && centre.y < bottom + half);
        misplaced.0 += usize::from(banded);
        if cost == (0, 0) {
            continue;
        }
        crossed.0 += usize::from(cost.0 > 0);
        crossed.1 += usize::from(cost.0 == 0);
        if cost.1 > 0 {
            shared.push(step);
        }
        // A label of a cut line, or of a step with a trunk of its own, that
        // only a shared line can hold could have a place on its own upright
        // line with more room.
        let own = !bands[step].cut.is_empty() || alone[step];
        let short = own && routes.track[step].is_some();
        if short || cost.0 > 0 && routes.track[step] == Some(centre.x) {
            misplaced.1.push((step, size));
        }
        // The line of the label from its track to the item is the place
        // that a joining step takes from it.
        let into = routes.into[step];
        joined.extend(
            steps
                .iter()
                .copied()
                .filter(|&other| {
                    let (from, end, _) = at(other);
                    other != step
                        && net.steps[other].1 == net.steps[step].1
                        && (end - into).abs() < net.spacing.close
                        && from - end != 0.0
                })
                .map(|other| (other, (into, size))),
        );
    }
    routes.gaps[rank] = gap;
    (joined, shared, crossed, misplaced)
}

/// Each trunk that holds a step of a lane, the trunk of the step of the
/// first link that it runs beside, and whether it stands after that trunk.
/// The indices are in `trunks`.
///
/// Two such steps that turn the same way do not cross when the one on the
/// inside of the turn turns first: the lower one when they go down, and the
/// upper one when they go up. Steps that turn two ways, or that change sides,
/// stand where [`tracks`] puts them.
fn beside_lanes(
    trunks: &[Trunk],
    routes: &Routes,
    partners: &[Option<usize>],
) -> Vec<(usize, usize, bool)> {
    let trunk_of = |step: usize| trunks.iter().position(|trunk| trunk.steps.contains(&step));
    let (from, into) = (&routes.from, &routes.into);
    let mut glued = Vec::new();
    for (lane, trunk) in trunks.iter().enumerate() {
        for &step in &trunk.steps {
            let Some(first) = partners[step] else {
                continue;
            };
            let Some(partner) = trunk_of(first) else {
                continue;
            };
            let down = into[step] > from[step];
            let above = from[step] < from[first] && into[step] < into[first];
            let below = from[step] > from[first] && into[step] > into[first];
            if lane != partner && down == (into[first] > from[first]) && (above || below) {
                glued.push((lane, partner, above == down));
            }
        }
    }
    glued
}

/// Each trunk of a step that has a trunk of its own, and the trunk that the
/// step left, in the form of [`beside_lanes`].
///
/// The step stands just after that trunk, further from its item. Its line
/// then goes on past the turn of that trunk, and a wider space after the
/// track of that trunk gives the label a part of the line that is its own.
/// Before that trunk, the line of the trunk would run beside the whole short
/// upright line of the step and cross its label.
fn beside_trunks(net: &Net, trunks: &[Trunk], alone: &[bool]) -> Vec<(usize, usize, bool)> {
    let item = |trunk: &Trunk| net.steps[trunk.steps[0]].0;
    let mut glued = Vec::new();
    for (own, trunk) in trunks.iter().enumerate() {
        if !alone[trunk.steps[0]] {
            continue;
        }
        let left = trunks.iter().position(|other| {
            !alone[other.steps[0]] && item(other) == item(trunk) && other.y - trunk.y == 0.0
        });
        if let Some(left) = left {
            glued.push((own, left, true));
        }
    }
    glued
}

/// A straight part of a path in one corridor. A level part is at the height
/// `at`, from `low` to `high` across the corridor. An upright part is at the
/// distance `at` from the middle of the corridor, from `low` to `high` down
/// the page. A level part that reaches an end of the corridor goes on to an
/// item, so its end there is infinite.
#[derive(Clone, Copy, Debug)]
struct Line {
    level: bool,
    at: f64,
    low: f64,
    high: f64,
}

impl Line {
    /// The line comes nearer than `reach` to a label at `centre`. `reach`
    /// is half the width and half the height of the label, each with the
    /// room it keeps from a line.
    fn crosses(&self, centre: Point, reach: (f64, f64)) -> bool {
        #[cfg(test)]
        tests::count_test();
        let point = Line {
            level: true,
            at: centre.y,
            low: centre.x,
            high: centre.x,
        };
        self.near(&point, reach)
    }

    /// The line comes nearer than `reach` to a label centred anywhere on
    /// `path`.
    fn near(&self, path: &Line, reach: (f64, f64)) -> bool {
        let ((left, right), (top, bottom)) = self.extent();
        let ((path_left, path_right), (path_top, path_bottom)) = path.extent();
        left < path_right + reach.0
            && path_left - reach.0 < right
            && top < path_bottom + reach.1
            && path_top - reach.1 < bottom
    }

    /// The range of the line across the corridor and down the page.
    fn extent(&self) -> ((f64, f64), (f64, f64)) {
        if self.level {
            ((self.low, self.high), (self.at, self.at))
        } else {
            ((self.at, self.at), (self.low, self.high))
        }
    }
}

/// The parts of the path of a step in its corridor. `step` is the height
/// where the step leaves, the height where it arrives and its track.
fn lines((from, into, track): (f64, f64, Option<f64>)) -> Vec<Line> {
    let level = |at: f64, low: f64, high: f64| Line {
        level: true,
        at,
        low,
        high,
    };
    match track {
        Some(x) => vec![
            level(from, f64::NEG_INFINITY, x),
            Line {
                level: false,
                at: x,
                low: from.min(into),
                high: from.max(into),
            },
            level(into, x, f64::INFINITY),
        ],
        None => vec![level(from, f64::NEG_INFINITY, f64::INFINITY)],
    }
}

/// The parts of `others` that do not lie on `own`, and the parts that do.
/// Two links from one item share the line that leaves it, and two links into
/// one item can share the line that reaches it.
fn split(others: &[Line], own: &[Line]) -> (Vec<Line>, Along) {
    let mut pieces: Vec<Line> = others.to_vec();
    let mut along = Vec::new();
    for mine in own {
        pieces = pieces
            .into_iter()
            .flat_map(|line| {
                let on = line.level == mine.level && line.at - mine.at == 0.0;
                if !on || mine.high <= line.low || line.high <= mine.low {
                    return vec![line];
                }
                along.push(Line {
                    low: line.low.max(mine.low),
                    high: line.high.min(mine.high),
                    ..line
                });
                let before = Line {
                    high: mine.low,
                    ..line
                };
                let after = Line {
                    low: mine.high,
                    ..line
                };
                [before, after]
                    .into_iter()
                    .filter(|piece| piece.low < piece.high)
                    .collect()
            })
            .collect();
    }
    let mut union = along.clone();
    sort::by(&mut union, |a, b| {
        (a.level, a.at)
            .partial_cmp(&(b.level, b.at))
            .expect("a line is at a number")
            .then(a.low.total_cmp(&b.low))
    });
    let mut merged: Vec<Line> = Vec::new();
    for line in union {
        match merged.last_mut() {
            Some(last)
                if last.level == line.level
                    && last.at - line.at == 0.0
                    && line.low <= last.high =>
            {
                last.high = last.high.max(line.high);
            }
            _ => merged.push(line),
        }
    }
    (
        pieces,
        Along {
            parts: along,
            union: merged,
        },
    )
}

/// The parts of the lines of other steps that lie on the path of a label.
struct Along {
    /// Each part, once for each step: the label is on each of their links.
    parts: Vec<Line>,
    /// The union of the parts. The steps of one trunk share their lines, so
    /// many parts lie on one line, and the union has a part or two for each
    /// of the three lines of the path.
    union: Vec<Line>,
}

/// The centre of a label that covers none of the labels `placed` in its
/// corridor and that no line of another step crosses. `step` is the height
/// where the step leaves, the height where it arrives and its track,
/// `others` holds the lines of the other steps of the corridor, and `bands`
/// the heights of the borders and of the groups that the label keeps out of.
/// The x of each centre is a distance from the middle of the corridor, and
/// the corridor is `gap` wide.
///
/// The first choice is the middle of the upright line, or of the corridor
/// for a level step. Then each place where the label stands beside a placed
/// label, beside a line or beside a band: on the upright line above or
/// under it, or on a level line to its left or right. A place across no
/// border comes first, then a place outside every other group, then a place
/// that no line crosses, then a place that keeps the corridor as wide as it
/// is, and then the nearer place. Of the places that no line crosses, one
/// from whose ends no line of another step goes on comes first. A place on a
/// level line right of every placed label always covers none, so a place is
/// always found. Some steps
/// have no place that no line crosses: a line of another step can run close
/// beside the whole path. The label then takes the place that the fewest
/// lines cross. The second value is the count of the lines that cross the
/// place and of the lines that lie on it, as [`Obstacles::cost`] gives it.
fn place_label(
    step: (f64, f64, Option<f64>),
    size: Size,
    (placed, others, bands): (&[(Point, Size)], &[Line], &Bands),
    (gap, spacing): (f64, &Spacing),
) -> (Point, (usize, usize)) {
    let (from, into, track) = step;
    // The middle of the part of the upright line that is drawn.
    let (mut top, mut bottom) = (from.min(into), from.max(into));
    for &(low, high) in &bands.cut {
        if (low..=high).contains(&top) {
            top = top.max(high);
        }
        if (low..=high).contains(&bottom) {
            bottom = bottom.min(low);
        }
    }
    let first = Point {
        x: track.unwrap_or(0.0),
        y: f64::midpoint(top, bottom),
    };
    // Every place that the label can take is on its own path, or on cells
    // up to `aside` along the rank from it, so a line that stays out of reach
    // of those can never cross the label. Most lines of a busy corridor are
    // of that kind, and each one would add places to try and work to each
    // place.
    let own = lines(step);
    let aside = if spacing.whole {
        size.height / 2.0 + 1.0
    } else {
        0.0
    };
    // A line that goes on from an end of the label is in reach too.
    let reach = Obstacles::reach(size, spacing);
    let across = reach.0.max(size.width / 2.0 + spacing.close);
    let others: Vec<Line> = others
        .iter()
        .copied()
        .filter(|line| {
            own.iter()
                .any(|part| line.near(part, (across, reach.1 + aside)))
        })
        .collect();
    let (apart, along) = split(&others, &own);
    let obstacles = Obstacles::new(size, placed, (&apart, along), spacing);
    let half = size.height / 2.0;
    let within = |bands: &[(f64, f64)], at: &Point| {
        let mut bands = bands.iter();
        bands.any(|&(top, bottom)| top - half < at.y && at.y < bottom + half)
    };
    let in_bands = |at: &Point| {
        let across = within(&bands.borders, at) || within(&bands.cut, at);
        (across, within(&bands.others, at))
    };
    if obstacles.clear(&first) && in_bands(&first) == (false, false) && !obstacles.goes_on(&first) {
        let cost = obstacles.cost(&first, 1);
        if cost == (0, 0) {
            return (first, cost);
        }
    }
    let mut spots = vec![first];
    // The upright line, from the height where the step leaves to the height
    // where it arrives.
    if let Some(x) = track {
        let (top, bottom) = (from.min(into), from.max(into));
        spots.extend(
            [top, bottom]
                .into_iter()
                .chain(heights(size, placed, (&others, bands), spacing))
                .filter(|y| top <= *y && *y <= bottom)
                .map(|y| Point { x, y }),
        );
    }
    // The level line at the height where the step leaves runs from the left
    // end of the corridor to the track, and the line at the height where it
    // arrives from the track to the right end. A level step has one line
    // across the whole corridor.
    let (left, right) = match track {
        Some(x) => ((from, f64::NEG_INFINITY, x), (into, x, f64::INFINITY)),
        None => (
            (from, f64::NEG_INFINITY, f64::INFINITY),
            (from, f64::NEG_INFINITY, f64::INFINITY),
        ),
    };
    let mut xs = places_across(size, placed, &others, spacing);
    xs.push(first.x);
    // On cells, a box can be too narrow to keep two lanes as far apart as a
    // label is wide, so a label centred on its line covers the line beside
    // it. The label can then move along the rank to one side of its line,
    // as far as the cell beside the line, at each place on a level line.
    let mut offsets = vec![0.0];
    let mut by = 1.0;
    while by <= aside {
        offsets.extend([by, -by]);
        by += 1.0;
    }
    for (y, low, high) in [left, right] {
        for &x in xs.iter().filter(|x| x.is_finite()) {
            let x = x.clamp(low, high);
            spots.extend(offsets.iter().map(|by| Point { x, y: y + by }));
        }
    }
    spots.extend(offsets.iter().map(|by| Point {
        x: first.x,
        y: first.y + by,
    }));
    // The ends of many lines clamp to one corner of the path. A spot after
    // the first at the same place has the same cost, so it can never win.
    let mut seen = BTreeSet::new();
    spots.retain(|at| seen.insert((at.x.to_bits(), at.y.to_bits())));
    let ranked = spots
        .into_iter()
        .map(|at| {
            let grows = 2.0 * (at.x.abs() + size.width / 2.0 + spacing.label_pad) - gap;
            let far = (at.x - first.x).abs() + (at.y - first.y).abs();
            let on = (obstacles.on(&at), obstacles.goes_on(&at));
            (at, (in_bands(&at), on, grows.max(0.0), far))
        })
        .collect();
    choose(ranked, &obstacles)
}

/// The bands that a spot is in, whether it is on a line that another link
/// shares and whether a line of another link goes on from an end of it, how
/// much it widens the corridor and how far it is from the first choice.
type Rank = ((bool, bool), (bool, bool), f64, f64);

/// The best of `spots`: the clear spot of the least [`Rank`] whose bands no
/// line crosses, or else the one of those bands that the fewest lines cross.
/// A line that lies on the path of the label counts for less than any line
/// across it: the SVG backend stops that line at the label, so no line goes
/// through the text, but the label is on two links. The second value is the
/// count of the lines that cross the spot and of those that lie on it.
///
/// Each spot is sorted by its rank first, which leaves out the count of the
/// lines that cross it: that count is the dear one to find. The first clear
/// spot that no line crosses is then the best of its bands, and only when
/// every spot of those bands is crossed must the lines of each be counted.
fn choose(mut spots: Vec<(Point, Rank)>, obstacles: &Obstacles) -> (Point, (usize, usize)) {
    sort::by(
        &mut spots,
        |(_, (bands_a, shared_a, grow_a, far_a)), (_, (bands_b, shared_b, grow_b, far_b))| {
            bands_a
                .cmp(bands_b)
                .then(shared_a.cmp(shared_b))
                .then(grow_a.total_cmp(grow_b))
                .then(far_a.total_cmp(far_b))
        },
    );
    let mut open = spots.into_iter().filter(|(at, _)| obstacles.clear(at));
    let (best, (bands_of_best, ..)) = open
        .next()
        .expect("a place right of every label covers none");
    let mut crossed = Vec::new();
    let same_bands = open.take_while(|(_, (bands, ..))| *bands == bands_of_best);
    for at in std::iter::once(best).chain(same_bands.map(|(at, _)| at)) {
        let cost = obstacles.cost(&at, 1);
        if cost == (0, 0) {
            return (at, cost);
        }
        crossed.push(at);
    }
    let mut best = crossed[0];
    let mut fewest = obstacles.cost(&best, usize::MAX);
    for &at in &crossed[1..] {
        // A count cut at one more than the fewest still loses to it.
        let cost = obstacles.cost(&at, fewest.0 + 1);
        if cost < fewest {
            (best, fewest) = (at, cost);
        }
    }
    (best, fewest)
}

/// The placed labels and the lines that a label of one size can meet, each
/// sorted so that a place is tested only against those near it. Each window
/// is a pixel wider than the reach, so rounding cannot leave out a label or
/// a line in reach.
struct Obstacles<'a> {
    size: Size,
    spacing: &'a Spacing,
    /// The placed labels by height.
    labels: Vec<&'a (Point, Size)>,
    /// How far from a place in height a placed label can cover it.
    window: f64,
    /// The level lines by height.
    level: Vec<Line>,
    /// The upright lines by distance across.
    upright: Vec<Line>,
    /// The parts of the lines that lie on the path of the label.
    along: Along,
}

impl<'a> Obstacles<'a> {
    fn new(
        size: Size,
        placed: &'a [(Point, Size)],
        (lines, along): (&[Line], Along),
        spacing: &'a Spacing,
    ) -> Self {
        let mut labels: Vec<&(Point, Size)> = placed.iter().collect();
        sort::by(&mut labels, |(a, _), (b, _)| a.y.total_cmp(&b.y));
        let tallest = placed.iter().map(|(_, s)| s.height).fold(0.0, f64::max);
        let (mut level, mut upright): (Vec<Line>, Vec<Line>) =
            lines.iter().partition(|line| line.level);
        sort::by(&mut level, |a, b| a.at.total_cmp(&b.at));
        sort::by(&mut upright, |a, b| a.at.total_cmp(&b.at));
        Self {
            size,
            spacing,
            labels,
            window: f64::midpoint(size.height, tallest) + spacing.label_space + 1.0,
            level,
            upright,
            along,
        }
    }

    /// Half the width and half the height of a label of `size`, each with
    /// the room that it keeps from a line.
    fn reach(size: Size, spacing: &Spacing) -> (f64, f64) {
        (
            size.width / 2.0 + spacing.line_space,
            size.height / 2.0 + spacing.line_space,
        )
    }

    /// A label at `at` covers none of the placed labels.
    fn clear(&self, at: &Point) -> bool {
        let start = self
            .labels
            .partition_point(|(other, _)| other.y <= at.y - self.window);
        let near = self.labels[start..]
            .iter()
            .take_while(|(other, _)| other.y < at.y + self.window);
        near.into_iter().all(|(other, other_size)| {
            #[cfg(test)]
            tests::count_test();
            let space = self.spacing.label_space;
            let wide = f64::midpoint(self.size.width, other_size.width) + space;
            let high = f64::midpoint(self.size.height, other_size.height) + space;
            (at.x - other.x).abs() >= wide || (at.y - other.y).abs() >= high
        })
    }

    /// The count of the lines that cross a label at `at`, up to `limit`, and
    /// of the parts that lie on its path there.
    fn cost(&self, at: &Point, limit: usize) -> (usize, usize) {
        let reach = Self::reach(self.size, self.spacing);
        let across = near(&self.level, at.y, reach.1)
            .chain(near(&self.upright, at.x, reach.0))
            .filter(|line| line.crosses(*at, reach))
            .take(limit)
            .count();
        let along = if self.on(at) {
            let parts = self.along.parts.iter();
            parts.filter(|line| line.crosses(*at, reach)).count()
        } else {
            0
        };
        (across, along)
    }

    /// A level line of another step goes on from an end of a label at `at`,
    /// at its height. The picture then reads as one step with this label, so
    /// such a place ranks after every place that no line goes on from, as a
    /// place on a shared line does. The test is not counted as work: it reads
    /// only the level lines at the height of the label.
    fn goes_on(&self, at: &Point) -> bool {
        let (half_width, half_height) = (self.size.width / 2.0, self.size.height / 2.0);
        let (left, right) = (at.x - half_width, at.x + half_width);
        let close = self.spacing.close;
        near(&self.level, at.y, half_height).any(|line| {
            let past_left = line.low <= left && left - close <= line.high;
            let past_right = line.low <= right + close && right <= line.high;
            (line.at - at.y).abs() < half_height && (past_left || past_right)
        })
    }

    /// A label at `at` is near a part that lies on its path. The union has
    /// a part or two for each line of the path, so this test is not counted
    /// as work.
    fn on(&self, at: &Point) -> bool {
        let reach = Self::reach(self.size, self.spacing);
        let point = Line {
            level: true,
            at: at.y,
            low: at.x,
            high: at.x,
        };
        let mut union = self.along.union.iter();
        union.any(|line| line.near(&point, reach))
    }
}

/// The lines of `lines`, in the order of `at`, whose `at` is within `reach`
/// of `at`, and maybe a few more.
fn near(lines: &[Line], at: f64, reach: f64) -> impl Iterator<Item = &Line> {
    let start = lines.partition_point(|line| line.at <= at - reach - 1.0);
    lines[start..]
        .iter()
        .take_while(move |line| line.at < at + reach + 1.0)
}

/// The heights where a label of `size` stands just above or under a placed
/// label, a band or a line.
fn heights(
    size: Size,
    placed: &[(Point, Size)],
    (others, bands): (&[Line], &Bands),
    spacing: &Spacing,
) -> Vec<f64> {
    let half = size.height / 2.0;
    let mut ys = Vec::new();
    for (other, other_size) in placed {
        let reach = f64::midpoint(size.height, other_size.height) + spacing.label_space;
        ys.extend([other.y - reach, other.y + reach]);
    }
    let clear = spacing.label_clear;
    for &(top, bottom) in bands.borders.iter().chain(&bands.others).chain(&bands.cut) {
        ys.extend([top - half - clear, bottom + half + clear]);
    }
    let reach = half + spacing.line_space;
    for line in others {
        let (top, bottom) = if line.level {
            (line.at, line.at)
        } else {
            (line.low, line.high)
        };
        ys.extend([top - reach, bottom + reach]);
    }
    ys
}

/// The distances from the middle of the corridor where a label of `size`
/// stands just left or right of a placed label or of a line that ends in
/// the corridor, and past all of them on each side.
fn places_across(
    size: Size,
    placed: &[(Point, Size)],
    others: &[Line],
    spacing: &Spacing,
) -> Vec<f64> {
    let (label_space, line_space) = (spacing.label_space, spacing.line_space);
    let ends = others.iter().flat_map(|line| {
        if line.level {
            [line.low, line.high]
        } else {
            [line.at, line.at]
        }
    });
    let ends: Vec<f64> = ends.filter(|end| end.is_finite()).collect();
    let half = size.width / 2.0;
    let rightmost = placed
        .iter()
        .map(|(other, other_size)| other.x + other_size.width / 2.0 + label_space)
        .chain(ends.iter().map(|end| end + line_space))
        .fold(f64::NEG_INFINITY, f64::max);
    let leftmost = placed
        .iter()
        .map(|(other, other_size)| other.x - other_size.width / 2.0 - label_space)
        .chain(ends.iter().map(|end| end - line_space))
        .fold(f64::INFINITY, f64::min);
    let mut xs = vec![rightmost + half, leftmost - half];
    for (other, other_size) in placed {
        let reach = f64::midpoint(size.width, other_size.width) + label_space;
        xs.extend([other.x - reach, other.x + reach]);
    }
    let reach = half + line_space;
    xs.extend(ends.iter().flat_map(|end| [end - reach, end + reach]));
    xs
}

/// The trunks of one corridor, in the order of their items.
/// `alone` holds whether each step has a trunk of its own.
fn trunks(
    net: &Net,
    steps: &[usize],
    (from, alone): (&[f64], &[bool]),
    into: &[f64],
) -> Vec<Trunk> {
    // The steps that leave one item at one height share a trunk. A step of a
    // lane leaves at a height of its own. A step that ends at a port inside
    // its group box is drawn only down to the border of the box (ADR-191).
    // On a shared trunk, all of its drawn line would lie on the line of
    // another link, so it has a trunk of its own. So does a step whose
    // label found no other part of its path that is its own alone.
    let mut by_item: BTreeMap<(usize, u64, Option<usize>), Trunk> = BTreeMap::new();
    for &step in steps {
        let (y, end) = (from[step], into[step]);
        if y - end == 0.0 {
            continue;
        }
        let own = (alone[step] || enters_box(net, step)).then_some(step);
        let key = (net.steps[step].0, in_order(y), own);
        let trunk = by_item.entry(key).or_insert(Trunk {
            y,
            steps: Vec::new(),
            top: y,
            bottom: y,
        });
        trunk.steps.push(step);
        trunk.top = trunk.top.min(end);
        trunk.bottom = trunk.bottom.max(end);
    }
    by_item.into_values().collect()
}

/// The bits of `y`, in the order of the numbers. The bits of a negative
/// number stand after those of every positive one, and in reverse, so a key
/// of plain bits gives the trunks of a picture above 0 another order than
/// the same picture moved down the page.
fn in_order(y: f64) -> u64 {
    let bits = y.to_bits();
    if bits >> 63 == 1 {
        !bits
    } else {
        bits | 1 << 63
    }
}

/// The step that makes `first` stand before `second`: a step of `second`
/// that arrives at the height where `first` leaves its item. If `second`
/// stood first, that step would lie on the line of `first`, and the picture
/// would show a link from the item of `first` to the end of the step.
fn before(
    first: &Trunk,
    second: &Trunk,
    (into, free): (&[f64], &[bool]),
    close: f64,
) -> Option<usize> {
    #[cfg(test)]
    tests::count_comparison();
    let on_line = |&step: &usize| !free[step] && (into[step] - first.y).abs() < close;
    second.steps.iter().copied().find(on_line)
}

/// Moves arrivals until the trunks of one corridor have an order.
///
/// Two trunks can each arrive at the height where the other leaves, and then
/// no order keeps both lines apart. One step of such a loop then arrives a
/// few pixels from the middle of its box, at a height that no trunk leaves
/// from. A step that was moved, or that has no such height, is `free`: it
/// orders no trunk, so each loop ends.
///
/// One depth-first search finds the loops. A moved step lands clear of every
/// trunk, so freeing it only takes an order away. A trunk that the search
/// finished therefore reaches no loop later, and the search goes on from the
/// step that it freed instead of starting again: the work is quadratic in the
/// trunks, not cubic.
fn untie(
    net: &Net,
    steps: &[usize],
    (from, alone): (&[f64], &[bool]),
    into: &mut [f64],
    free: &mut [bool],
) {
    #[derive(Clone, Copy, PartialEq)]
    enum State {
        New,
        Open,
        Done,
    }
    struct Search<'a> {
        net: &'a Net,
        from: &'a [f64],
        into: &'a mut [f64],
        free: &'a mut [bool],
        trunks: Vec<Trunk>,
        state: Vec<State>,
    }
    impl Search<'_> {
        fn visit(&mut self, first: usize) {
            self.state[first] = State::Open;
            for second in (0..self.trunks.len()).filter(|&second| second != first) {
                // A freed step can leave another step that orders the pair.
                while let Some(step) = before(
                    &self.trunks[first],
                    &self.trunks[second],
                    (self.into, self.free),
                    self.net.spacing.close,
                ) {
                    match self.state[second] {
                        State::Open => self.release(step),
                        State::New => {
                            self.visit(second);
                            break;
                        }
                        State::Done => break,
                    }
                }
            }
            self.state[first] = State::Done;
        }

        fn release(&mut self, step: usize) {
            self.free[step] = true;
            let trunks = &self.trunks;
            let close = self.net.spacing.close;
            let clear = |y: &f64| trunks.iter().all(|trunk| (trunk.y - y).abs() >= close);
            if let Some(y) = shift(self.net, step, self.from[step], self.into[step], clear) {
                self.into[step] = y;
            }
        }
    }
    // A move changes where a step ends, not which trunks there are or where
    // they leave, and `before` reads only that.
    let trunks = trunks(net, steps, (from, alone), into);
    let state = vec![State::New; trunks.len()];
    let mut search = Search {
        net,
        from,
        into,
        free,
        trunks,
        state,
    };
    for trunk in 0..search.trunks.len() {
        if search.state[trunk] == State::New {
            search.visit(trunk);
        }
    }
}

/// A height a few pixels from `into`, where `step` can arrive instead, that
/// `clear` takes. `from` is the height where the step leaves.
fn shift(
    net: &Net,
    step: usize,
    from: f64,
    into: f64,
    clear: impl Fn(&f64) -> bool,
) -> Option<f64> {
    let item = &net.items[net.steps[step].1];
    // An arrival stays inside its box, and a bend stays clear of the bend
    // beside it. On cells that leaves a bend no whole cell, and two links
    // that swap heights there would lie on each other, so it moves one cell.
    let gap = net.spacing.bend_gap;
    let (unit, reach) = match item.kind {
        Kind::Node => (gap / 2.0, item.height / 2.0 - net.spacing.close),
        Kind::Bend | Kind::Marker if net.spacing.whole => (1.0, 1.0),
        Kind::Bend | Kind::Marker => (gap / 2.0 - 1.0, gap / 2.0 - 1.0),
    };
    if unit <= 0.0 {
        return None;
    }
    // The side that the step comes from is the first choice, and a nearer
    // height comes before a farther one. A label on a grid of cells is wide
    // along the rank, so the clear height can be many units away.
    let side = if from < into { -1.0 } else { 1.0 };
    let mut times = 1.0;
    while times * unit <= reach {
        for by in [times, -times] {
            let y = into + by * side * unit;
            if clear(&y) {
                return Some(y);
            }
        }
        times += 1.0;
    }
    None
}

/// The track of each trunk, counted from the rank that the trunks leave.
///
/// The trunks are put in a row one at a time. The next trunk is one that no
/// waiting trunk must stand before, and among those the one that crosses the
/// fewest lines when it stands before the rest. Two neighbours of the row
/// then exchange their places where that removes a crossing. A trunk then
/// takes the first track after every trunk of the row that is beside it.
///
/// A trunk of a lane in `glued`, from [`beside_lanes`], does not wait: it
/// stands next to the trunk that it runs beside, so the two lines of the
/// lanes cross the same lines as one line would.
fn tracks(
    trunks: &[Trunk],
    (into, free): (&[f64], &[bool]),
    glued: &[(usize, usize, bool)],
    spacing: &Spacing,
) -> Vec<usize> {
    let (gap, close) = (spacing.bend_gap, spacing.close);
    let within = |y: f64, trunk: &Trunk| trunk.top < y && y < trunk.bottom;
    // The crossings of two trunks when `left` has the lower track: the line
    // from the item of `right` crosses `left`, and each line from `left` to
    // an end crosses `right`.
    let crossings = |left: &Trunk, right: &Trunk| {
        let ends = left.steps.iter().filter(|&&step| within(into[step], right));
        usize::from(within(right.y, left)) + ends.count()
    };
    let beside = |a: &Trunk, b: &Trunk| a.top - gap < b.bottom && b.top - gap < a.bottom;
    let holds = |other: usize, trunk: usize| {
        usize::from(before(&trunks[other], &trunks[trunk], (into, free), close).is_some())
    };
    // The crossings that `trunk` adds when it stands before `other`, less
    // those it saves. Counts are whole numbers, so the sums are exact.
    let cost = |trunk: usize, other: usize| {
        let (a, b) = (&trunks[trunk], &trunks[other]);
        crossings(a, b).cast_signed() - crossings(b, a).cast_signed()
    };

    let count = trunks.len();
    // A trunk of a lane that a step of another trunk ties to an order waits
    // like any other trunk, so that every tie holds, and so does a lane
    // beside a lane, so that each glued trunk has a place in the row. Such a
    // lane can cross the line that it runs beside.
    let lanes: Vec<usize> = glued.iter().map(|&(lane, ..)| lane).collect();
    let free_of_ties = |lane: usize, partner: usize| {
        (0..count)
            .filter(|&other| other != lane && other != partner)
            .all(|other| {
                before(&trunks[other], &trunks[lane], (into, free), close).is_none()
                    && before(&trunks[lane], &trunks[other], (into, free), close).is_none()
            })
    };
    let mut beside_of: Vec<Option<(usize, bool)>> = vec![None; count];
    for &(lane, partner, after) in glued {
        if beside_of[lane].is_none() && !lanes.contains(&partner) && free_of_ties(lane, partner) {
            beside_of[lane] = Some((partner, after));
        }
    }
    let mut waiting: Vec<usize> = (0..count).filter(|&t| beside_of[t].is_none()).collect();
    // The key of each waiting trunk against every other waiting trunk. A
    // trunk that leaves the row takes its part out of each key, so a key is
    // not counted again for each place of the row.
    let mut held = vec![0; count];
    let mut costs = vec![0_isize; count];
    for &trunk in &waiting {
        for &other in waiting.iter().filter(|&&other| other != trunk) {
            held[trunk] += holds(other, trunk);
            costs[trunk] += cost(trunk, other);
        }
    }
    let mut row: Vec<usize> = Vec::new();
    while !waiting.is_empty() {
        let key = |&trunk: &usize| (held[trunk], costs[trunk], trunks[trunk].y);
        let next = (0..waiting.len())
            .min_by(|&a, &b| {
                let ((held_a, cost_a, y_a), (held_b, cost_b, y_b)) =
                    (key(&waiting[a]), key(&waiting[b]));
                held_a
                    .cmp(&held_b)
                    .then(cost_a.cmp(&cost_b))
                    .then(y_a.total_cmp(&y_b))
            })
            .expect("a trunk is waiting");
        let placed = waiting.remove(next);
        for &trunk in &waiting {
            held[trunk] -= holds(placed, trunk);
            costs[trunk] -= cost(trunk, placed);
        }
        row.push(placed);
    }
    // The choice above weighs a trunk against every waiting trunk at once,
    // so two neighbours of the row can stand the wrong way round. They
    // exchange their places where that removes a crossing and no step ties
    // them. Each exchange removes a crossing, so the loop ends.
    let mut improved = true;
    while improved {
        improved = false;
        for at in 1..row.len() {
            let (left, right) = (&trunks[row[at - 1]], &trunks[row[at]]);
            if before(left, right, (into, free), close).is_none()
                && crossings(right, left) < crossings(left, right)
            {
                row.swap(at - 1, at);
                improved = true;
            }
        }
    }
    let beside_of = &beside_of;
    let next_to = |trunk: usize, after: bool| {
        let lanes = 0..count;
        lanes.filter(move |&lane| beside_of[lane] == Some((trunk, after)))
    };
    let mut glued_row = Vec::with_capacity(count);
    for &trunk in &row {
        glued_row.extend(next_to(trunk, false));
        glued_row.push(trunk);
        glued_row.extend(next_to(trunk, true));
    }
    let row = glued_row;
    let mut track = vec![0; trunks.len()];
    for (at, &trunk) in row.iter().enumerate() {
        track[trunk] = row[..at]
            .iter()
            .filter(|&&placed| beside(&trunks[placed], &trunks[trunk]))
            .map(|&placed| track[placed] + 1)
            .max()
            .unwrap_or(0);
    }
    track
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::fmt::Write as _;

    use crate::lens::{self, FLOW};
    use crate::model::lower;
    use crate::scene::Role;
    use crate::syntax::parse;
    use crate::text::Style;

    // The trunks of a corridor take the order of their heights, also below
    // 0, where a kept picture can lie.
    #[test]
    fn the_key_of_a_height_keeps_the_order_of_the_heights() {
        let heights = [-165.0, -159.0, -0.5, 0.0, 0.5, 159.0, 165.0];
        let keys: Vec<u64> = heights.iter().map(|&y| super::in_order(y)).collect();
        assert!(keys.is_sorted(), "{keys:?}");
    }

    thread_local! {
        /// How often a place of a label was tested against a line or against
        /// a placed label.
        static TESTS: Cell<usize> = const { Cell::new(0) };
    }

    pub(super) fn count_test() {
        TESTS.with(|tests| tests.set(tests.get() + 1));
    }

    thread_local! {
        /// How often one trunk was compared with another to find their order.
        static COMPARISONS: Cell<usize> = const { Cell::new(0) };
    }

    pub(super) fn count_comparison() {
        COMPARISONS.with(|comparisons| comparisons.set(comparisons.get() + 1));
    }

    /// The comparisons of trunks to lay out two ranks of `count` things,
    /// with links `from i -> to i, to (next i)`. The corridor between the
    /// ranks holds a trunk from each thing of the first rank.
    fn comparisons_for_corridor(count: usize, next: fn(usize, usize) -> usize) -> usize {
        let mut source = String::new();
        for i in 0..count {
            let next = next(i, count);
            writeln!(source, "from {i} -> to {i}, to {next}").expect("a String takes any write");
        }
        let model = lower(&parse(&source).tree);
        let bound = lens::bind(&model, &FLOW, Style { size: 14.0 });
        COMPARISONS.with(|comparisons| comparisons.set(0));
        let picture = crate::layout::layout(&bound.graph, &crate::layout::Options::PIXELS, None);
        assert_eq!(picture.nodes.len(), 2 * count);
        COMPARISONS.with(Cell::get)
    }

    // The order of the trunks once counted the key of every waiting trunk
    // again for each trunk that it put in the row, so the work grew with the
    // cube of the trunks: 3.2 million comparisons for a corridor of 200, and
    // 9 s for a corridor of 1600. The test counts that work, not a clock, so
    // a slow runner cannot fail it.
    #[test]
    fn a_wide_corridor_orders_its_trunks_in_little_work() {
        let comparisons = comparisons_for_corridor(200, |i, count| (i + 1) % count);
        assert!(
            comparisons < 20 * 200 * 200,
            "a corridor of 200 took {comparisons} comparisons"
        );
    }

    // Links `i -> i xor 1` tie the trunks in pairs, `count / 2` loops. The
    // search for loops once started again from the first trunk after it
    // freed each loop, so the work grew with the cube of the trunks here too.
    #[test]
    fn a_corridor_of_tied_pairs_unties_them_in_little_work() {
        let comparisons = comparisons_for_corridor(200, |i, _| i ^ 1);
        assert!(
            comparisons < 20 * 200 * 200,
            "a corridor of 200 took {comparisons} comparisons"
        );
    }

    /// The tests to place the labels of a fan of `count` labelled links out
    /// of one thing and `count` labelled links into another, drawn as
    /// `horsegirl draw` draws it.
    fn tests_for_fan(count: usize) -> usize {
        let mut source = String::new();
        for i in 0..count {
            writeln!(source, "hub -> t{i}: label {i}\nt{i} -> sink: back {i}")
                .expect("a String takes any write");
        }
        tests_to_draw(&source, 2 * count)
    }

    /// The tests to place the labels of `source`, which holds `count`
    /// labelled links, drawn as `horsegirl draw` draws it.
    fn tests_to_draw(source: &str, count: usize) -> usize {
        let model = lower(&parse(source).tree);
        TESTS.with(|tests| tests.set(0));
        let scene = lens::draw(&model, &FLOW, None, Style { size: 14.0 });
        let labels = scene.shapes.iter();
        let labels = labels.filter(|s| s.role == Role::Label && s.of.len() == 2);
        assert_eq!(labels.count(), count);
        TESTS.with(Cell::get)
    }

    // In a fan, each label has the lines and the labels of the whole fan
    // near its path. Each place that it tried was once tested against each
    // of them, so the work grew with the cube of the fan: 838 million tests
    // for a fan of 200. The test counts that work, not a clock, so a slow
    // runner cannot fail it. The links of a fan share their upright line,
    // so each label of the fan out of `hub` moves off it to the level line
    // of its own link, and tries more places on the way: 239 324 tests for
    // a fan of 200 and 940 070 for a fan of 400, so the work still grows
    // with the square.
    #[test]
    fn a_wide_labelled_fan_places_its_labels_in_little_work() {
        let tests = tests_for_fan(200);
        assert!(tests < 6 * 200 * 200, "a fan of 200 took {tests} tests");
    }

    /// The tests to place the labels of `count` hubs, each with three
    /// labelled links: one to a shared sink and one to a thing on each side.
    fn tests_for_hubs(count: usize) -> usize {
        let mut source = String::new();
        for i in 0..count {
            writeln!(
                source,
                "hub{i} -> sink: to sink {i}\nhub{i} -> left{i}: left {i}\nhub{i} -> right{i}: right {i}"
            )
            .expect("a String takes any write");
        }
        tests_to_draw(&source, 3 * count)
    }

    // Each label of a hub lies on the trunk that its link shares with the
    // other two links of the hub. Each step of such a label was once tried
    // on a trunk of its own in a lay of the whole corridor of its own, so
    // the work grew with the fourth power of the hubs: 56.7 million tests
    // for 40 hubs. All of them are now tried in one lay: 4.3 million tests,
    // where 3.3 million place the labels without that try.
    #[test]
    fn many_hubs_place_their_labels_in_little_work() {
        let tests = tests_for_hubs(40);
        assert!(tests < 4_000 * 40 * 40, "40 hubs took {tests} tests");
    }
}
