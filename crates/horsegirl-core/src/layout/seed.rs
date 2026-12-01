//! The seed: what an earlier picture says about the entries of a graph, so
//! that the layout can keep that picture (SPIKE-75).
//!
//! A picture moves nothing when it is seeded with itself only when the seed
//! holds every number below, taken after `to_origin` and before the layout
//! rounds to whole cells. A seed of the centres of the boxes alone moved 33
//! of 189 things in the spike.

use super::{Direction, Kind, Layout, Net, real};
use crate::scene::Rect;

/// What an earlier picture says about each entry of a graph, in the indices
/// of that graph. "Along" is the axis along a rank: y for
/// [`Direction::Across`], x for [`Direction::Down`].
///
/// A number that is not finite, or a rank that is not less than the number
/// of nodes of the graph, makes its entry absent. A list shorter than its
/// list of the graph leaves the entries past its end absent.
#[derive(Clone, Debug, Default, PartialEq)]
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
    /// The earlier picture had exactly the entries of this graph, no more and
    /// no fewer. The seed of a picture of the graph itself sets it.
    pub complete: bool,
}

impl Seed {
    /// The rank and the centre of node `node`, in a graph of `count` nodes.
    fn node(&self, node: usize, count: usize) -> Option<(usize, f64)> {
        let (rank, at) = self.nodes.get(node).copied().flatten()?;
        (rank < count && at.is_finite()).then_some((rank, at))
    }

    /// The centre of the bend of `link` in `rank`, in a graph of `count`
    /// nodes.
    fn bend(&self, link: usize, rank: usize, count: usize) -> Option<f64> {
        let bends = self.bends.get(link)?.as_ref()?;
        bends
            .iter()
            .find(|&&(at_rank, at)| at_rank == rank && at_rank < count && at.is_finite())
            .map(|&(_, at)| at)
    }

    /// The centre of the port at `end` of `link`: 0 for its start, 1 for its
    /// end.
    fn port(&self, link: usize, end: usize) -> Option<f64> {
        let at = self.ports.get(link)?[end]?;
        at.is_finite().then_some(at)
    }

    fn group(&self, group: usize) -> Option<(f64, f64)> {
        let (top, bottom) = self.groups.get(group).copied().flatten()?;
        (top.is_finite() && bottom.is_finite()).then_some((top, bottom))
    }

    /// The ranks of the nodes when every node has an earlier rank and the
    /// earlier ranks keep each pair of `apart` in order. Otherwise the rank
    /// phase must run: a link against the earlier ranks has no path.
    pub(super) fn ranks(&self, count: usize, apart: &[(usize, usize)]) -> Option<Vec<usize>> {
        let ranks: Vec<usize> = (0..count)
            .map(|node| self.node(node, count).map(|(rank, _)| rank))
            .collect::<Option<_>>()?;
        apart
            .iter()
            .all(|&(a, b)| ranks[a] < ranks[b])
            .then_some(ranks)
    }

    /// The extra room of the label of each of `links` links. An absent room
    /// is none.
    pub(super) fn rooms(&self, links: usize) -> Vec<f64> {
        (0..links)
            .map(|link| {
                let room = self.rooms.get(link).copied().unwrap_or(0.0);
                if room.is_finite() { room } else { 0.0 }
            })
            .collect()
    }
}

/// The seed in the terms of the net: the earlier centre of each item, and
/// the earlier edges of each group.
pub(super) struct Earlier {
    /// `None` for a marker, and for an item that the seed has no entry for.
    pub(super) items: Vec<Option<f64>>,
    pub(super) groups: Vec<Option<(f64, f64)>>,
    /// Every item but a marker has an earlier centre, and every group with
    /// a node has earlier edges. Only then do the order phase and the start
    /// of the place phase read the seed.
    pub(super) covers: bool,
}

impl Earlier {
    /// `nodes` is the number of nodes of the graph: the first items of the
    /// net. `reversed` marks each link that the layout turned round.
    pub(super) fn new(seed: &Seed, net: &Net, nodes: usize, reversed: &[bool]) -> Self {
        let mut items = vec![None; net.items.len()];
        for (node, slot) in items.iter_mut().enumerate().take(nodes) {
            *slot = seed.node(node, nodes).map(|(_, at)| at);
        }
        for (link, path) in net.paths.iter().enumerate() {
            let (Some(&first), Some(&last)) = (path.first(), path.last()) else {
                continue;
            };
            for &i in &path[1..path.len() - 1] {
                items[i] = seed.bend(link, net.items[i].rank, nodes);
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
        let groups: Vec<Option<(f64, f64)>> = (0..net.spans.len()).map(|g| seed.group(g)).collect();
        let covers = items
            .iter()
            .zip(&net.items)
            .all(|(at, item)| item.kind == Kind::Marker || at.is_some())
            && net
                .spans
                .iter()
                .zip(&groups)
                .all(|(span, edges)| span.is_none() || edges.is_some());
        Self {
            items,
            groups,
            covers,
        }
    }

    /// The earlier centre of item `i`. A marker has the middle of the
    /// earlier edges of its group.
    pub(super) fn value(&self, net: &Net, i: usize) -> Option<f64> {
        self.items[i].or_else(|| {
            let item = &net.items[i];
            let &g = item.chain.last().filter(|_| item.kind == Kind::Marker)?;
            let (top, bottom) = self.groups[g]?;
            Some(f64::midpoint(top, bottom))
        })
    }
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
        complete: true,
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
    let along = |r: &Rect| match direction {
        Direction::Across => r.y + r.height / 2.0,
        Direction::Down => r.x + r.width / 2.0,
    };
    let rank_shifts: Vec<f64> = pairs
        .iter()
        .map(|&(i, j)| real(after.ranks[j]) - real(before.ranks[i]))
        .collect();
    let shifts: Vec<f64> = pairs
        .iter()
        .map(|&(i, j)| ((along(&after.nodes[j]) - along(&before.nodes[i])) * 2.0).round() / 2.0)
        .collect();
    let (rank_shift, shift) = (most_common(&rank_shifts), most_common(&shifts));
    let swapped = |&(i, j): &(usize, usize)| {
        pairs.iter().any(|&(k, l)| {
            let beside =
                k != i && before.ranks[k] == before.ranks[i] && after.ranks[l] == after.ranks[j];
            let was = along(&before.nodes[k]) < along(&before.nodes[i]);
            let now = along(&after.nodes[l]) < along(&after.nodes[j]);
            beside && was != now
        })
    };
    (pairs.iter().enumerate())
        .filter(|&(n, pair)| {
            rank_shifts[n] - rank_shift != 0.0 || shifts[n] - shift != 0.0 || swapped(pair)
        })
        .count()
}

/// The value that `values` holds most often. Of two values held as often,
/// the smaller size wins, then the larger value. 0 when `values` is empty.
fn most_common(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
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
