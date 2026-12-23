//! The seed: what an earlier picture says about the entries of a graph, so
//! that the layout can keep that picture (SPIKE-75).
//!
//! A picture moves nothing when it is seeded with itself only when the seed
//! holds every number below, taken after `to_origin` and before the layout
//! rounds to whole cells. A seed of the centres of the boxes alone moved 33
//! of 189 things in the spike.

use super::rank::most_ranks;
use super::{Direction, Graph, Kind, Layout, Net, Options, ROOM_ROUNDS, label, real};
use crate::scene::Rect;
use crate::sort;

/// What an earlier picture says about each entry of a graph, in the indices
/// of that graph. "Along" is the axis along a rank: y for
/// [`Direction::Across`], x for [`Direction::Down`].
///
/// A seed can come from a file that anyone wrote, or from a picture that was
/// much larger than the graph is now. An entry is absent when a number of it
/// is not finite. A room is absent when it is negative or more than the layout
/// ever gives the label. A list shorter than its list of the graph leaves the
/// entries past its end absent.
///
/// Ranks and centres that are too far apart close up and keep their order:
/// the ranks when one is past the number of nodes and 64 more, and the
/// centres and edges when one is further from 0 than twice the longest
/// picture that the graph can have, which is every item, group and label in
/// one column with the largest gap between each.
#[derive(Clone, Debug, Default, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is a fact of its own about the earlier picture"
)]
pub struct Seed {
    /// The rank and the centre along the rank of each node.
    pub nodes: Vec<Option<(usize, f64)>>,
    /// For each link, the rank and the centre along the rank of each bend,
    /// from the start of the link to its end. `None` means that the earlier
    /// picture has no such link; `Some(vec![])` means a link with no bend.
    pub bends: Vec<Option<Vec<(usize, f64)>>>,
    /// For each link, the centre along the rank of the port at each end that
    /// is a group: the start of the link, then its end. An end at a node has
    /// `None`.
    pub ports: Vec<[Option<f64>; 2]>,
    /// The top and the bottom edge along the rank of each group.
    pub groups: Vec<Option<(f64, f64)>>,
    /// On cells, the extra room along the rank of the label of each link,
    /// as the layout settled it. Empty in px.
    pub rooms: Vec<f64>,
    /// On cells, the earlier picture gave no label a port of its own, so the
    /// next one gives none either and holds still.
    pub no_ports: bool,
    /// On cells, the earlier picture left each arrow head in the column of
    /// the other links of its box, so the next one does too and holds still.
    pub no_heads_apart: bool,
    /// The earlier picture had exactly the entries of this graph, no more and
    /// no fewer. The seed of a picture of the graph itself sets it.
    pub complete: bool,
    /// The layout returns the kept picture, whatever it crosses and however
    /// large it is. A picture of a change sets it: there, a thing that moved
    /// must be a thing that the change moved.
    pub keep: bool,
}

impl Seed {
    /// The seed with no rank that is too high for `graph`: see
    /// [`most_ranks`]. When one is, the ranks close up, so that each rank of a
    /// node of the graph follows the one before it.
    pub(super) fn close_ranks(&self, graph: &Graph) -> Self {
        let mut seed = self.clone();
        seed.nodes.truncate(graph.nodes.len());
        // An entry with no finite centre is absent, so its rank says nothing.
        for node in &mut seed.nodes {
            node.take_if(|(_, at)| !at.is_finite());
        }
        let mut used: Vec<usize> = seed.nodes.iter().flatten().map(|node| node.0).collect();
        used.sort_unstable();
        used.dedup();
        let pinned = graph.pin.iter().flat_map(|pin| &pin.ranks).max();
        let most = most_ranks(graph.nodes.len()).max(pinned.map_or(0, |rank| rank + 1));
        if used.last().is_some_and(|&rank| rank >= most) {
            let place = |rank: usize| used.partition_point(|&other| other < rank);
            for (rank, _) in seed.nodes.iter_mut().flatten() {
                *rank = place(*rank);
            }
            for (rank, _) in seed.bends.iter_mut().flatten().flatten() {
                *rank = place(*rank);
            }
        }
        seed
    }

    /// The seed has an entry that counts for a node of `graph`.
    pub(super) fn knows_a_node(&self, graph: &Graph) -> bool {
        (0..graph.nodes.len()).any(|node| self.node(node).is_some())
    }

    fn node(&self, node: usize) -> Option<(usize, f64)> {
        let entry = self.nodes.get(node).copied().flatten();
        entry.filter(|(_, at)| at.is_finite())
    }

    /// The centre of the bend of `link` in `rank`.
    fn bend(&self, link: usize, rank: usize) -> Option<f64> {
        let bends = self.bends.get(link)?.as_ref()?;
        let found = bends
            .iter()
            .find(|&&(at_rank, at)| at_rank == rank && at.is_finite());
        found.map(|&(_, at)| at)
    }

    /// The centre of the port at `end` of `link`: 0 for its start, 1 for its
    /// end.
    fn port(&self, link: usize, end: usize) -> Option<f64> {
        self.ports.get(link)?[end].filter(|at| at.is_finite())
    }

    fn group(&self, group: usize) -> Option<(f64, f64)> {
        let edges = self.groups.get(group).copied().flatten();
        edges.filter(|(top, bottom)| top.is_finite() && bottom.is_finite())
    }

    /// The ranks of the `count` nodes of a graph with no pin, when every node
    /// has an earlier rank and those ranks keep each pair of `apart` in order.
    /// Otherwise [`super::rank::kept`] must run: a link against the earlier
    /// ranks has no path.
    pub(super) fn ranks(&self, count: usize, apart: &[(usize, usize)]) -> Option<Vec<usize>> {
        let ranks: Vec<usize> = self.known_ranks(count).into_iter().collect::<Option<_>>()?;
        apart
            .iter()
            .all(|&(a, b)| ranks[a] < ranks[b])
            .then_some(ranks)
    }

    /// The earlier rank of each of the `count` nodes.
    pub(super) fn known_ranks(&self, count: usize) -> Vec<Option<usize>> {
        (0..count)
            .map(|node| self.node(node).map(|(rank, _)| rank))
            .collect()
    }

    /// How many of the `known` nodes moved in `picture`, as [`moved`] judges
    /// it.
    pub(super) fn moved(&self, picture: &Layout, known: &[bool], options: &Options) -> usize {
        let entries = known.iter().zip(&self.nodes).enumerate();
        let pairs: Vec<Pair> = entries
            .filter_map(|(node, (&known, &entry))| {
                let (rank, mut at) = entry.filter(|_| known)?;
                let r = &picture.nodes[node];
                if options.spacing.whole {
                    // The picture has whole positions, and a seed has the
                    // centres before the layout rounds them. A seed has no
                    // earlier size, so a box that changed its size by an odd
                    // number of cells can be half a cell off here.
                    let half = match options.direction {
                        Direction::Across => r.height / 2.0,
                        Direction::Down => r.width / 2.0,
                    };
                    at = (at - half).floor() + half;
                }
                Some(Pair {
                    was: (rank, at),
                    now: (picture.ranks[node], along(r, options.direction)),
                })
            })
            .collect();
        count_moved(&pairs)
    }

    /// The earlier picture has this link.
    pub(super) fn has_link(&self, link: usize) -> bool {
        self.bends.get(link).is_some_and(Option::is_some)
    }

    /// The extra room of the label of each link of `graph`. `down_on_cells`
    /// gives a label at most half its length, rounded up, in each of its
    /// rounds, so a room outside that counts as none, and so does the room of
    /// a link that the earlier picture does not have.
    pub(super) fn rooms(&self, graph: &Graph) -> Vec<f64> {
        (0..graph.links.len())
            .map(|link| {
                let room = self.rooms.get(link).copied().unwrap_or(0.0);
                let half = label(graph, link).map_or(0.0, |size| (size.width / 2.0).ceil());
                let most = real(ROOM_ROUNDS) * half;
                if self.has_link(link) && (0.0..=most).contains(&room) {
                    room
                } else {
                    0.0
                }
            })
            .collect()
    }
}

/// Twice the longest picture along the rank that `graph` laid out as `net`
/// can have: every item, group and label in one column, with the largest
/// gap of the spacing between each. A constraint of the place phase keeps two
/// variables at most one such gap and two halves apart.
fn reach(net: &Net, graph: &Graph) -> f64 {
    let spacing = &net.spacing;
    let gap = spacing.node_gap.max(spacing.bend_gap)
        + spacing.group_title.max(spacing.group_pad)
        + spacing.group_pad
        + spacing.line_space
        + spacing.close;
    let items: f64 = net.items.iter().map(|item| 2.0 * item.half() + gap).sum();
    let groups: f64 = (graph.groups.iter())
        .map(|group| group.width + gap + spacing.group_pad)
        .sum();
    let labels: f64 = graph
        .labels
        .iter()
        .flatten()
        .map(|size| size.width + size.height)
        .sum();
    2.0 * (items + groups + labels)
}

/// The seed in the terms of the net.
pub(super) struct Earlier {
    /// The earlier centre of each item. `None` for a marker, and for an item
    /// that the seed has no entry for.
    pub(super) items: Vec<Option<f64>>,
    /// The earlier edges of each group.
    pub(super) groups: Vec<Option<(f64, f64)>>,
    /// Where each item starts: at its earlier centre, or where [`values`]
    /// puts a new one.
    pub(super) values: Vec<f64>,
}

impl Earlier {
    /// `graph` is laid out as `net`, with its nodes at `ranks`. `forward`
    /// holds the two nodes that stand for the ends of each link, the lower
    /// rank first, and `reversed` marks each link that the layout turned
    /// round. `None` when the seed gives no item a centre.
    pub(super) fn new(
        seed: &Seed,
        net: &Net,
        graph: &Graph,
        (forward, reversed): (&[(usize, usize)], &[bool]),
        ranks: &[usize],
    ) -> Option<Self> {
        let mut items = vec![None; net.items.len()];
        for (node, slot) in items.iter_mut().enumerate().take(graph.nodes.len()) {
            *slot = seed.node(node).map(|(_, at)| at);
        }
        for (link, path) in net.paths.iter().enumerate() {
            let (Some(&first), Some(&last)) = (path.first(), path.last()) else {
                continue;
            };
            // The bends move across the ranks with the link: with its first
            // node, or with its last when the first is new.
            let (a, b) = forward[link];
            let moved = [a, b].into_iter().find_map(|node| {
                let (rank, _) = seed.node(node)?;
                Some(ranks[node].cast_signed() - rank.cast_signed())
            });
            for &i in &path[1..path.len() - 1] {
                items[i] = moved
                    .and_then(|by| net.items[i].rank.checked_add_signed(-by))
                    .and_then(|rank| seed.bend(link, rank));
            }
            // A path runs from the lower rank, so a link that turned round
            // starts at the end that the graph names second.
            let (start, end) = if reversed[link] { (1, 0) } else { (0, 1) };
            if net.items[first].kind == Kind::Bend {
                items[first] = seed.port(link, start);
            }
            if net.items[last].kind == Kind::Bend {
                items[last] = seed.port(link, end);
            }
        }
        if items.iter().all(Option::is_none) {
            return None;
        }
        let mut groups: Vec<Option<(f64, f64)>> =
            (0..net.spans.len()).map(|g| seed.group(g)).collect();
        close_up(&mut items, &mut groups, reach(net, graph));
        let values = values(net, &items, &groups);
        Some(Self {
            items,
            groups,
            values,
        })
    }

    /// Every node, bend, port and group has a place in the earlier picture.
    pub(super) fn covers(&self, net: &Net) -> bool {
        let items = self.items.iter().zip(&net.items);
        let groups = self.groups.iter().zip(&net.spans);
        items
            .into_iter()
            .all(|(at, item)| at.is_some() || item.kind == Kind::Marker)
            && groups
                .into_iter()
                .all(|(edges, span)| edges.is_some() || span.is_none())
    }
}

/// Closes up the earlier picture when a place in it is further from 0 than
/// `reach`. The places keep their order, and no two that follow each other
/// stay further apart than their share of `reach`.
fn close_up(items: &mut [Option<f64>], groups: &mut [Option<(f64, f64)>], reach: f64) {
    let edges = (groups.iter_mut().flatten()).flat_map(|(top, bottom)| [top, bottom]);
    let mut places: Vec<&mut f64> = items.iter_mut().flatten().chain(edges).collect();
    if places.iter().all(|at| at.abs() <= reach) {
        return;
    }
    crate::sort::by(&mut places, |a, b| a.total_cmp(b));
    let share = reach / real(places.len());
    let (mut was, mut now) = (*places[0], 0.0);
    for place in places {
        now += (*place - was).min(share);
        was = std::mem::replace(place, now);
    }
}

/// Where each item starts. An item of the earlier picture has its centre
/// there, and a marker has the middle of the earlier edges of its group, or
/// the mean of the things of a new group. A
/// new item has the mean of its neighbours in the steps, repeated until no
/// item gets one. An item that still has none goes after everything of the
/// earlier picture that is in its rank: to the bottom edge of the innermost
/// earlier group around it, or past the last item.
///
/// Lanes stand one below the other, so a neighbour in another lane says
/// nothing about the place inside this one.
fn values(net: &Net, items: &[Option<f64>], groups: &[Option<(f64, f64)>]) -> Vec<f64> {
    let mut near = vec![Vec::new(); items.len()];
    for &(a, b) in &net.steps {
        if !net.lanes || net.items[a].chain.first() == net.items[b].chain.first() {
            near[a].push(b);
            near[b].push(a);
        }
    }
    let mut value = items.to_vec();
    for (at, item) in value.iter_mut().zip(&net.items) {
        if item.kind == Kind::Marker
            && let Some(&g) = item.chain.last()
        {
            *at = groups[g].map(|(top, bottom)| f64::midpoint(top, bottom));
        }
    }
    let mut missing: Vec<usize> = (0..items.len()).filter(|&i| value[i].is_none()).collect();
    loop {
        let waiting = missing.len();
        missing.retain(|&i| {
            let known: Vec<f64> = near[i].iter().filter_map(|&j| value[j]).collect();
            if known.is_empty() {
                return true;
            }
            value[i] = Some(known.iter().sum::<f64>() / real(known.len()));
            false
        });
        if missing.len() == waiting {
            break;
        }
    }
    // The marker of a new group stands at the mean of what the group holds.
    for i in missing {
        if let (Kind::Marker, Some(g)) = (net.items[i].kind, net.items[i].chain.last()) {
            let inside = (value.iter().zip(&net.items))
                .filter(|(_, item)| item.kind == Kind::Node && item.chain.contains(g));
            let known: Vec<f64> = inside.filter_map(|(at, _)| *at).collect();
            if !known.is_empty() {
                value[i] = Some(known.iter().sum::<f64>() / real(known.len()));
            }
        }
    }
    let known = value.iter().flatten().copied();
    let last = known.fold(f64::NEG_INFINITY, f64::max) + 1.0;
    (value.into_iter().zip(&net.items))
        .map(|(at, item)| {
            let around = || item.chain.iter().rev().find_map(|&g| groups[g]);
            at.or_else(|| around().map(|(_, bottom)| bottom))
                .unwrap_or(last)
        })
        .collect()
}

/// The seed of a picture of the net itself: `centres` and `edges` as the
/// place phase gave them, less `shift`, the move along the rank that
/// `to_origin` made.
pub(super) fn capture(
    net: &Net,
    nodes: usize,
    reversed: &[bool],
    (centres, edges): (&[f64], &[(f64, f64)]),
    shift: f64,
) -> Seed {
    let at = |i: usize| (net.items[i].rank, centres[i] - shift);
    let bends = net.paths.iter().zip(reversed).map(|(path, &back)| {
        let inner = path.get(1..path.len().saturating_sub(1)).unwrap_or(&[]);
        let mut bends: Vec<(usize, f64)> = inner.iter().map(|&i| at(i)).collect();
        if back {
            bends.reverse();
        }
        Some(bends)
    });
    let ports = net.paths.iter().zip(reversed).map(|(path, &back)| {
        let mut ends = [None, None];
        let port = |i: &usize| (net.items[*i].kind == Kind::Bend).then(|| at(*i).1);
        ends[usize::from(back)] = path.first().and_then(port);
        ends[usize::from(!back)] = path.last().and_then(port);
        ends
    });
    Seed {
        nodes: (0..nodes).map(|node| Some(at(node))).collect(),
        bends: bends.collect(),
        ports: ports.collect(),
        groups: (net.spans.iter().zip(edges))
            .map(|(span, &(top, bottom))| span.map(|_| (top - shift, bottom - shift)))
            .collect(),
        rooms: Vec::new(),
        no_ports: false,
        no_heads_apart: false,
        complete: true,
        keep: false,
    }
}

/// How many shared things moved between two pictures. `pairs` names each
/// thing of both pictures by its node index in `before` and in `after`.
///
/// A shared thing moved when any of these is true:
///
/// - its rank shift differs from the most common rank shift;
/// - its shift along the rank, rounded to the nearest half unit, differs
///   from the most common rounded shift;
/// - another shared thing that had the same rank before and has the same
///   rank now is on the other side of it along the rank.
///
/// Of two shifts that are equally common, the smaller size is the most
/// common, then the larger value. A move across the ranks, such as the ranks
/// after a wider corridor moving as one block, does not count.
///
/// # Panics
///
/// When a pair names a node that is not in its picture.
#[must_use]
pub fn moved(
    before: &Layout,
    after: &Layout,
    pairs: &[(usize, usize)],
    direction: Direction,
) -> usize {
    let pairs: Vec<Pair> = (pairs.iter())
        .map(|&(i, j)| Pair {
            was: (before.ranks[i], along(&before.nodes[i], direction)),
            now: (after.ranks[j], along(&after.nodes[j], direction)),
        })
        .collect();
    count_moved(&pairs)
}

/// The centre of a box along the rank.
fn along(r: &Rect, direction: Direction) -> f64 {
    match direction {
        Direction::Across => r.y + r.height / 2.0,
        Direction::Down => r.x + r.width / 2.0,
    }
}

/// The rank and the centre along the rank of a thing in two pictures.
struct Pair {
    was: (usize, f64),
    now: (usize, f64),
}

/// The count of [`moved`].
fn count_moved(pairs: &[Pair]) -> usize {
    let rank_shifts: Vec<f64> = (pairs.iter())
        .map(|pair| real(pair.now.0) - real(pair.was.0))
        .collect();
    let shifts: Vec<f64> = (pairs.iter())
        .map(|pair| ((pair.now.1 - pair.was.1) * 2.0).round() / 2.0)
        .collect();
    let (rank_shift, shift) = (most_common(&rank_shifts), most_common(&shifts));
    let swapped = |n: usize| {
        let one = &pairs[n];
        pairs.iter().enumerate().any(|(k, other)| {
            let beside = k != n && other.was.0 == one.was.0 && other.now.0 == one.now.0;
            beside && (other.was.1 < one.was.1) != (other.now.1 < one.now.1)
        })
    };
    (0..pairs.len())
        .filter(|&n| rank_shifts[n] - rank_shift != 0.0 || shifts[n] - shift != 0.0 || swapped(n))
        .count()
}

/// The value that `values` holds most often. Of two values held as often,
/// the smaller size wins, then the larger value. 0 when `values` is empty.
fn most_common(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sort::by(&mut sorted, f64::total_cmp);
    let mut best: Option<(usize, f64)> = None;
    for run in sorted.chunk_by(|a, b| a - b == 0.0) {
        let (count, value) = (run.len(), run[0]);
        let better = best.is_none_or(|(most, held)| {
            let size = value.abs().total_cmp(&held.abs());
            count > most || (count == most && size.then(held.total_cmp(&value)).is_lt())
        });
        if better {
            best = Some((count, value));
        }
    }
    best.map_or(0.0, |(_, value)| value)
}

#[cfg(test)]
mod tests {
    use super::{Direction, Layout, most_common, moved};
    use crate::scene::Rect;

    /// A picture across of boxes 10 units square, at these ranks and these
    /// centres along the rank.
    fn picture(things: &[(usize, f64)]) -> Layout {
        Layout {
            nodes: things
                .iter()
                .map(|&(rank, y)| Rect {
                    x: 100.0 * super::real(rank),
                    y: y - 5.0,
                    width: 10.0,
                    height: 10.0,
                })
                .collect(),
            ranks: things.iter().map(|&(rank, _)| rank).collect(),
            ..Layout::default()
        }
    }

    const ALL: [(usize, usize); 4] = [(0, 0), (1, 1), (2, 2), (3, 3)];

    fn before() -> Layout {
        picture(&[(0, 0.0), (0, 40.0), (1, 0.0), (1, 40.0)])
    }

    #[test]
    fn a_uniform_rank_shift_moves_nothing() {
        let after = picture(&[(2, 0.0), (2, 40.0), (3, 0.0), (3, 40.0)]);
        assert_eq!(moved(&before(), &after, &ALL, Direction::Across), 0);
    }

    #[test]
    fn a_uniform_shift_along_the_rank_moves_nothing() {
        let after = picture(&[(0, 30.0), (0, 70.0), (1, 30.0), (1, 70.0)]);
        assert_eq!(moved(&before(), &after, &ALL, Direction::Across), 0);
    }

    // The two things of rank 0 change sides, and each also moves by 40
    // against the most common shift, 0.
    #[test]
    fn two_things_that_change_sides_move() {
        let after = picture(&[(0, 40.0), (0, 0.0), (1, 0.0), (1, 40.0)]);
        assert_eq!(moved(&before(), &after, &ALL, Direction::Across), 2);
    }

    // The first thing of rank 0 jumps past the second, and the third stays
    // after both. The second thing did not move, but the first is now on its
    // other side.
    #[test]
    fn a_thing_that_another_jumps_past_moves() {
        let before = picture(&[(0, 0.0), (0, 40.0), (0, 80.0)]);
        let after = picture(&[(0, 60.0), (0, 40.0), (0, 80.0)]);
        let pairs = [(0, 0), (1, 1), (2, 2)];
        assert_eq!(moved(&before, &after, &pairs, Direction::Across), 2);
    }

    // The along shift is rounded to the nearest half unit, so 0.2 is no
    // shift.
    #[test]
    fn a_shift_of_a_fifth_of_a_unit_moves_nothing() {
        let after = picture(&[(0, 0.2), (0, 40.0), (1, 0.0), (1, 40.2)]);
        assert_eq!(moved(&before(), &after, &ALL, Direction::Across), 0);
    }

    // Down, along the rank is x, so a shift in y is a shift across the
    // ranks and does not count.
    #[test]
    fn down_along_the_rank_is_x() {
        let after = picture(&[(0, 0.0), (0, 90.0), (1, 0.0), (1, 40.0)]);
        assert_eq!(moved(&before(), &after, &ALL, Direction::Down), 0);
        assert_eq!(moved(&before(), &after, &ALL, Direction::Across), 1);
    }

    #[test]
    fn a_tie_goes_to_the_smaller_shift_then_the_larger_value() {
        assert_eq!(most_common(&[3.0, 3.0, -1.0, -1.0]), -1.0);
        assert_eq!(most_common(&[-1.0, 1.0]), 1.0);
        assert_eq!(most_common(&[]), 0.0);
    }
}
