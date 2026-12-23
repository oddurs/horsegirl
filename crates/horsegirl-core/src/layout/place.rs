//! The place phase: the position of each item along its rank.
//!
//! The order of each rank and the gaps are difference constraints: one
//! position is at least a gap below another. The first solution packs
//! everything toward the top of the page. Each round then moves every item
//! toward the place it wants, as far as the constraints allow. A constraint
//! holds after every move, so two neighbours of one rank are never closer
//! than their gap.

use super::{Earlier, Group, Kind, Net, Size, laned, real, shared};
use crate::sort;

const ROUNDS: usize = 80;

/// `position[below] - position[above] >= gap`, stored at both ends.
struct Limits {
    above: Vec<Vec<(usize, f64)>>,
    below: Vec<Vec<(usize, f64)>>,
}

impl Limits {
    fn add(&mut self, above: usize, below: usize, gap: f64) {
        self.above[below].push((above, gap));
        self.below[above].push((below, gap));
    }

    /// The highest position on the page that `v` can have.
    fn top(&self, v: usize, at: &[f64]) -> Option<f64> {
        self.above[v]
            .iter()
            .map(|&(a, gap)| at[a] + gap)
            .reduce(f64::max)
    }

    /// The lowest position on the page that `v` can have.
    fn bottom(&self, v: usize, at: &[f64]) -> Option<f64> {
        self.below[v]
            .iter()
            .map(|&(b, gap)| at[b] - gap)
            .reduce(f64::min)
    }
}

/// The variables: the centre of each item, then the top and the bottom edge
/// of each group.
struct Vars {
    items: usize,
}

impl Vars {
    fn top(&self, group: usize) -> usize {
        self.items + 2 * group
    }

    fn bottom(&self, group: usize) -> usize {
        self.items + 2 * group + 1
    }
}

/// Returns the centre of each item, and the top and the bottom of each group.
///
/// A group that holds no node has no constraint, and its two numbers mean
/// nothing.
///
/// With a seed, an item with an earlier centre wants that centre, and the
/// rounds start at the earlier picture and not at the packed one. They run
/// twice: from the earlier picture pushed down the page where a constraint
/// needs it, and from the same picture pushed up. The run that leaves fewer
/// items off their earlier centre stays.
pub(super) fn place(
    net: &Net,
    groups: &[Group],
    (labels, chains): (&[Option<Size>], &[Vec<usize>]),
    earlier: Option<&Earlier>,
) -> (Vec<f64>, Vec<(f64, f64)>) {
    let vars = Vars {
        items: net.items.len(),
    };
    let limits = limits(net, groups, labels, &vars);
    let mut wishes = wishes(net);
    if let Some(earlier) = earlier {
        for (wish, centre) in wishes.iter_mut().zip(&earlier.items) {
            if let &Some(centre) = centre {
                *wish = Wish::At(centre);
            }
        }
    }
    // Groups with a node, outermost first.
    let mut outer_first: Vec<usize> = (0..groups.len())
        .filter(|&g| net.spans[g].is_some())
        .collect();
    sort::by_key(&mut outer_first, |&g| chains[g].len());

    let settled = |start: Vec<f64>| {
        let mut at = start;
        rounds(net, &limits, &vars, (&outer_first, &wishes), &mut at);
        at
    };
    let mut at = match earlier {
        None => settled(pack(&limits)),
        Some(earlier) => {
            let down = settled(pack_from(&limits, start(net, earlier, f64::NEG_INFINITY)));
            let off = strayed(net, earlier, &down);
            if off == 0 {
                down
            } else {
                let up = settled(pack_up(&limits, start(net, earlier, f64::INFINITY)));
                if strayed(net, earlier, &up) < off {
                    up
                } else {
                    down
                }
            }
        }
    };
    let edges = (0..groups.len())
        .map(|g| (at[vars.top(g)], at[vars.bottom(g)]))
        .collect();
    at.truncate(vars.items);
    (at, edges)
}

/// Moves every item toward the place it wants, round after round.
fn rounds(
    net: &Net,
    limits: &Limits,
    vars: &Vars,
    (outer_first, wishes): (&[usize], &[Wish]),
    at: &mut [f64],
) {
    for round in 0..ROUNDS {
        // Open each group as far as what is around it allows, so that its
        // items can move. The side that opens first alternates, so that two
        // groups share the room between them.
        for side in [round % 2, 1 - round % 2] {
            for &g in outer_first {
                if side == 0 {
                    let top = limits.top(vars.top(g), at);
                    at[vars.top(g)] = top.unwrap_or(f64::NEG_INFINITY);
                } else {
                    let bottom = limits.bottom(vars.bottom(g), at);
                    at[vars.bottom(g)] = bottom.unwrap_or(f64::INFINITY);
                }
            }
        }
        let mut sequence: Vec<usize> = net.layers.iter().flatten().copied().collect();
        if round % 2 == 1 {
            sequence.reverse();
        }
        for i in sequence {
            // A wish is a whole pixel. A middle of two middles would halve the
            // distance for ever, and the last bits of a position would be
            // noise that keeps a straight link from being exactly straight.
            // An earlier centre is not rounded: the earlier picture put it
            // there, and a rounded one would move it.
            let wanted = match &wishes[i] {
                Wish::Stay => at[i].round(),
                Wish::Middle(of) => {
                    let mut ys: Vec<f64> = of.iter().map(|&j| at[j]).collect();
                    sort::by(&mut ys, f64::total_cmp);
                    f64::midpoint(ys[(ys.len() - 1) / 2], ys[ys.len() / 2]).round()
                }
                Wish::Mean(of) => (of.iter().map(|&j| at[j]).sum::<f64>() / real(of.len())).round(),
                Wish::At(centre) => *centre,
            };
            let top = limits.top(i, at).unwrap_or(f64::NEG_INFINITY);
            let bottom = limits.bottom(i, at).unwrap_or(f64::INFINITY);
            at[i] = wanted.max(top).min(bottom);
        }
        // Close each group around what it holds again, innermost first.
        for &g in outer_first.iter().rev() {
            if let Some(top) = limits.bottom(vars.top(g), at) {
                at[vars.top(g)] = top;
            }
            if let Some(bottom) = limits.top(vars.bottom(g), at) {
                at[vars.bottom(g)] = bottom;
            }
        }
    }
}

fn limits(net: &Net, groups: &[Group], labels: &[Option<Size>], vars: &Vars) -> Limits {
    let count = vars.items + 2 * groups.len();
    let mut limits = Limits {
        above: vec![Vec::new(); count],
        below: vec![Vec::new(); count],
    };
    let spacing = &net.spacing;
    // Down, the name of a group is at the start of its first rank, and its
    // width is along the ranks: the box is as wide as the name and a pad on
    // each side.
    let (title, pad) = (net.title_along().max(spacing.group_pad), spacing.group_pad);
    for (i, item) in net.items.iter().enumerate() {
        if let Some(&g) = item.chain.last() {
            limits.add(vars.top(g), i, title + item.half());
            limits.add(i, vars.bottom(g), pad + item.half());
        }
    }
    if net.down {
        name_rooms(net, groups, labels, vars, &mut limits);
    }
    for (g, group) in groups.iter().enumerate() {
        if net.down && net.spans[g].is_some() {
            limits.add(vars.top(g), vars.bottom(g), group.width + 2.0 * pad);
        }
        if let Some(parent) = group.parent
            && net.spans[g].is_some()
        {
            limits.add(vars.top(parent), vars.top(g), title);
            limits.add(vars.bottom(g), vars.bottom(parent), pad);
        }
    }
    for layer in &net.layers {
        for pair in layer.windows(2) {
            let (a, b) = (&net.items[pair[0]], &net.items[pair[1]]);
            // What to keep apart: for each of the two, the outermost group
            // that the other is not in, or the item when no such group is.
            let shared = shared(&a.chain, &b.chain);
            let (upper, upper_half) = match a.chain.get(shared) {
                Some(&g) => (vars.bottom(g), 0.0),
                None => (pair[0], a.half()),
            };
            let (lower, lower_half) = match b.chain.get(shared) {
                Some(&g) => (vars.top(g), 0.0),
                None => (pair[1], b.half()),
            };
            // A marker is the only item of its group in its rank, so one side
            // of a pair with a marker is the edge of a group, and the pair
            // gets the node gap.
            let two_items = shared == a.chain.len() && shared == b.chain.len();
            let gap = if two_items && (a.kind == Kind::Bend || b.kind == Kind::Bend) {
                spacing.bend_gap
            } else {
                spacing.node_gap
            };
            limits.add(upper, lower, gap + upper_half + lower_half);
        }
    }
    limits
}

/// Down, keeps the row of the name of each group free of lines.
///
/// The name is in the row under the top border, and every line that crosses
/// that row runs to an item of the first rank of the group: a bend, or a
/// node. A line enters a node at its middle, or off the middle but inside
/// the box: at a lane, or where `route::shift` moves an arrival to clear a
/// label that has no other place. So the name goes at one end of the row,
/// and each item of the first rank keeps the outermost line that can enter
/// it a space past the name. A box can lie under the name, since its row is
/// lower. The end is the one that widens the group less: an end item with a
/// wide room needs little more, and a bend needs the whole name. The scene
/// finds the free stretch of the row and writes the name there.
fn name_rooms(
    net: &Net,
    groups: &[Group],
    labels: &[Option<Size>],
    vars: &Vars,
    limits: &mut Limits,
) {
    let pad = net.spacing.group_pad;
    // The furthest that a line into the item lies from its middle. A lane
    // stays `close` inside the box of a node (`route::lanes`). So does a step
    // that arrives apart, off a label on the line of a second step into the
    // same node (`route::shift`): a node with two steps in and a labelled link
    // to it. Every other line enters a node at its middle, and a line passes
    // a bend up to half the bend gap from it.
    let mut off_middle = vec![false; net.items.len()];
    for (path, _) in net.paths.iter().zip(laned(net)).filter(|(_, laned)| *laned) {
        for &i in [path.first(), path.last()].into_iter().flatten() {
            off_middle[i] = true;
        }
    }
    let mut arrivals = vec![0_usize; net.items.len()];
    for &(_, into) in &net.steps {
        arrivals[into] += 1;
    }
    for (link, path) in net.paths.iter().enumerate() {
        if let (Some(&last), Some(Some(_))) = (path.last(), labels.get(link)) {
            off_middle[last] |= arrivals[last] > 1;
        }
    }
    let ports = |i: usize| {
        let item = &net.items[i];
        match item.kind {
            Kind::Node if off_middle[i] => item.height / 2.0 - net.spacing.close,
            Kind::Node => 0.0,
            Kind::Bend | Kind::Marker => net.spacing.bend_gap / 2.0,
        }
    };
    for (g, group) in groups.iter().enumerate() {
        let Some((low, _)) = net.spans[g] else {
            continue;
        };
        let first: Vec<usize> = net.layers[low]
            .iter()
            .copied()
            .filter(|&i| net.items[i].kind != Kind::Marker && net.items[i].chain.contains(&g))
            .collect();
        let (Some(&start), Some(&end)) = (first.first(), first.last()) else {
            continue;
        };
        // From the left border: a space, the name, a space, then the line.
        // To the right border: the line, a space, the name and a space.
        let (left, right) = (group.width + 3.0, group.width + 4.0);
        let more_left = left + ports(start) - (pad + net.items[start].half());
        let more_right = right + ports(end) - (pad + net.items[end].half());
        for &i in &first {
            if more_left <= more_right {
                limits.add(vars.top(g), i, left + ports(i));
            } else {
                limits.add(i, vars.bottom(g), right + ports(i));
            }
        }
    }
}

/// The first solution: every variable as high on the page as the constraints
/// allow, with the first at 0.
fn pack(limits: &Limits) -> Vec<f64> {
    pack_from(limits, vec![0.0; limits.above.len()])
}

/// Each variable at its value in `at`, or lower on the page where a
/// constraint needs it.
///
/// # Panics
///
/// When the constraints form a loop. The order phase gives the groups under
/// one parent one order in every rank, so no loop exists.
fn pack_from(limits: &Limits, mut at: Vec<f64>) -> Vec<f64> {
    let count = limits.above.len();
    let mut waiting: Vec<usize> = limits.above.iter().map(Vec::len).collect();
    let mut ready: Vec<usize> = (0..count).filter(|&v| waiting[v] == 0).collect();
    let mut solved = 0;
    while let Some(v) = ready.pop() {
        solved += 1;
        for &(w, gap) in &limits.below[v] {
            at[w] = f64::max(at[w], at[v] + gap);
            waiting[w] -= 1;
            if waiting[w] == 0 {
                ready.push(w);
            }
        }
    }
    assert_eq!(
        solved, count,
        "two ranks hold two groups in a different order"
    );
    at
}

/// [`pack_from`] the other way: each variable at its value in `at`, or
/// higher on the page where a constraint needs it.
fn pack_up(limits: &Limits, mut at: Vec<f64>) -> Vec<f64> {
    let mut waiting: Vec<usize> = limits.below.iter().map(Vec::len).collect();
    let mut ready: Vec<usize> = (0..at.len()).filter(|&v| waiting[v] == 0).collect();
    while let Some(v) = ready.pop() {
        for &(w, gap) in &limits.above[v] {
            at[w] = f64::min(at[w], at[v] - gap);
            waiting[w] -= 1;
            if waiting[w] == 0 {
                ready.push(w);
            }
        }
    }
    at
}

/// Where an item wants to be.
enum Wish {
    Stay,
    /// The middle of these items: a node wants the middle of the nodes that
    /// it links to, so that a link can run straight. A bend wants the height
    /// of the node that its link starts at, so that the link turns once.
    Middle(Vec<usize>),
    /// The mean of these items: a marker wants the middle of its group.
    Mean(Vec<usize>),
    /// The centre of the item in the earlier picture.
    At(f64),
}

/// The start of the rounds from a seed: each item near its value, and each
/// group with a node at its earlier edges. `free` stands for an edge that the
/// constraints alone set: above everything for a start pushed down, below
/// everything for one pushed up. A start pushed down leaves each bottom edge
/// free, so that a group can close up.
fn start(net: &Net, earlier: &Earlier, free: f64) -> Vec<f64> {
    let edges =
        (net.spans.iter().zip(&earlier.groups)).flat_map(|(span, edges)| match (span, edges) {
            (None, _) => [0.0, 0.0],
            (Some(_), None) => [free, free],
            (Some(_), &Some((top, _))) if free < 0.0 => [top, free],
            (Some(_), &Some((top, bottom))) => [top, bottom],
        });
    // The order phase can put a new item far from its value: its group stays
    // beside things of the earlier picture. It then starts between the two
    // earlier items around it, so that it pushes them no further than its room.
    let mut items = earlier.values.clone();
    for layer in &net.layers {
        let mut above = f64::NEG_INFINITY;
        for &i in layer {
            above = earlier.items[i].unwrap_or(above);
            items[i] = items[i].max(above);
        }
        let mut below = f64::INFINITY;
        for &i in layer.iter().rev() {
            below = earlier.items[i].unwrap_or(below);
            items[i] = items[i].min(below);
        }
    }
    items.into_iter().chain(edges).collect()
}

/// How many items are more than half a unit off their earlier centre. The
/// top edge of the picture is where `to_origin` puts 0, so a picture that
/// grew upward has every box further down the page by as much.
fn strayed(net: &Net, earlier: &Earlier, at: &[f64]) -> usize {
    let edge = |centre: &dyn Fn(usize) -> Option<f64>| {
        (0..net.items.len())
            .filter_map(|i| Some(centre(i)? - net.items[i].half()))
            .fold(f64::INFINITY, f64::min)
    };
    let grown = (edge(&|i| Some(at[i])) - edge(&|i| earlier.items[i])).min(0.0);
    (earlier.items.iter().zip(at))
        .filter(|(centre, now)| centre.is_some_and(|centre| (centre + grown - *now).abs() > 0.5))
        .count()
}

fn wishes(net: &Net) -> Vec<Wish> {
    let mut linked: Vec<Vec<usize>> = vec![Vec::new(); net.items.len()];
    for path in &net.paths {
        if let (Some(&first), Some(&last)) = (path.first(), path.last()) {
            linked[first].push(last);
            linked[last].push(first);
            for &bend in &path[1..path.len() - 1] {
                linked[bend].push(first);
            }
        }
    }
    let nodes_of = |group: usize| -> Vec<usize> {
        let inside =
            |i: &usize| net.items[*i].kind == Kind::Node && net.items[*i].chain.contains(&group);
        (0..net.items.len()).filter(inside).collect()
    };
    net.items
        .iter()
        .zip(linked)
        .map(|(item, linked)| match (item.kind, item.chain.last()) {
            (Kind::Marker, Some(&group)) => Wish::Mean(nodes_of(group)),
            _ if linked.is_empty() => Wish::Stay,
            _ => Wish::Middle(linked),
        })
        .collect()
}
