//! The rank phase: network simplex.
//!
//! The method is the one that Gansner, Koutsofios, North and Vo describe in
//! "A Technique for Drawing Directed Graphs" (1993). It finds the ranks with
//! the smallest sum of link lengths, so few links pass a rank between their
//! ends. This code computes each cut value from the definition. That costs
//! the number of nodes times the number of links for each pivot, which is
//! small for a diagram that a person reads.

use std::collections::{BTreeMap, BTreeSet};

/// Gives each node a rank so that every link goes to a higher rank.
///
/// `links` has no loop and no link from a node to itself. The lowest rank of
/// each connected part is 0.
pub(super) fn rank(count: usize, links: &[(usize, usize)]) -> Vec<usize> {
    let mut ranks = longest_path(count, links);
    let mut tree = tight_tree(&mut ranks, links);
    // A pivot that changes no rank can repeat, so the pivots have a limit.
    // The ranks are valid after every pivot. The search starts after the last
    // link that left, which makes a repeat rare.
    let mut start = 0;
    for _ in 0..4 * count {
        let Some((leave, tail)) = leaving(count, links, &tree, start) else {
            break;
        };
        let entering = links
            .iter()
            .enumerate()
            .filter(|&(_, &(a, b))| !tail[a] && tail[b])
            .min_by_key(|&(e, _)| slack(&ranks, links[e]));
        let Some((enter, _)) = entering else {
            break;
        };
        // The entering link goes into the tail part. Moving every other node
        // to a higher rank by the slack makes the link tight and keeps every
        // link valid.
        let by = slack(&ranks, links[enter]);
        for (v, rank) in ranks.iter_mut().enumerate() {
            if !tail[v] {
                *rank += by;
            }
        }
        tree[leave] = false;
        tree[enter] = true;
        start = leave + 1;
    }
    settle(&mut ranks, links);
    ranks
}

/// Which way each link points in a picture with these ranks: `Some(true)` for
/// a link that turns round. A link with a group on both sides of its other
/// end can point either way, so it points as in `fresh`, the links that turn
/// in the fresh picture. `None` when an end has a node with no earlier rank,
/// or when no node of one end is before a node of the other.
///
/// The answer comes from the ranks and the graph alone, so a picture seeded
/// with itself turns the same links.
pub(super) fn ways(
    links: &[(Vec<usize>, Vec<usize>)],
    earlier: &[Option<usize>],
    fresh: &[bool],
) -> Vec<Option<bool>> {
    let span = |end: &[usize]| -> Option<(usize, usize)> {
        let ranks: Vec<usize> = end.iter().map(|&v| earlier[v]).collect::<Option<_>>()?;
        Some((*ranks.iter().min()?, *ranks.iter().max()?))
    };
    (links.iter().zip(fresh))
        .map(|((from, to), &back)| {
            let (from, to) = (span(from)?, span(to)?);
            match (from.0 < to.1, to.0 < from.1) {
                (true, true) => Some(back),
                (true, false) => Some(false),
                (false, true) => Some(true),
                (false, false) => None,
            }
        })
        .collect()
}

/// The ranks after an edit. A node keeps its earlier rank unless a node that
/// links to it needs it to have a higher one. A new node has the rank after
/// the highest node that links to it, or with none the rank before the
/// lowest node that it links to.
///
/// `links` closes no loop. A connected part with an earlier node keeps its
/// ranks, unless a new node needs a rank before 0: then the whole part moves.
/// A part of new nodes alone starts at rank 0.
pub(super) fn kept(earlier: &[Option<usize>], links: &[(usize, usize)]) -> Vec<usize> {
    let count = earlier.len();
    let mut before = vec![Vec::new(); count];
    let mut after = vec![Vec::new(); count];
    for &(a, b) in links {
        after[a].push(b);
        before[b].push(a);
    }
    let mut waiting: Vec<usize> = before.iter().map(Vec::len).collect();
    let mut sorted: Vec<usize> = (0..count).filter(|&v| waiting[v] == 0).collect();
    let mut next = 0;
    while let Some(&v) = sorted.get(next) {
        next += 1;
        for &w in &after[v] {
            waiting[w] -= 1;
            if waiting[w] == 0 {
                sorted.push(w);
            }
        }
    }

    // Each pass forward ranks a new node after what links to it, and each
    // pass back ranks one before what it links to. A node ranked in one pass
    // can give the next pass a place for its neighbours.
    let mut ranks: Vec<Option<isize>> = vec![None; count];
    for &v in &sorted {
        let least = before[v].iter().filter_map(|&w| ranks[w]).max();
        let own = earlier[v].map(usize::cast_signed);
        ranks[v] = own.max(least.map(|rank| rank + 1));
    }
    while let Some(&first) = sorted.iter().find(|&&v| ranks[v].is_none()) {
        let mut found = false;
        for &v in sorted.iter().rev().filter(|&&v| earlier[v].is_none()) {
            if ranks[v].is_none() {
                let most = after[v].iter().filter_map(|&w| ranks[w]).min();
                ranks[v] = most.map(|rank| rank - 1);
                found |= most.is_some();
            }
        }
        for &v in sorted.iter().filter(|&&v| earlier[v].is_none()) {
            if ranks[v].is_none() {
                let least = before[v].iter().filter_map(|&w| ranks[w]).max();
                ranks[v] = least.map(|rank| rank + 1);
                found |= least.is_some();
            }
        }
        // What is left is in parts of new nodes alone.
        if !found {
            ranks[first] = Some(0);
        }
    }
    let ranks: Vec<isize> = ranks.into_iter().flatten().collect();

    let near: Vec<Vec<usize>> = (before.into_iter().zip(after))
        .map(|(before, after)| [before, after].concat())
        .collect();
    let mut settled = vec![None; count];
    for root in 0..count {
        if settled[root].is_some() {
            continue;
        }
        let part = flood(&near, root);
        let members = || (0..count).filter(|&v| part[v]);
        let lowest = members().map(|v| ranks[v]).min().unwrap_or(0);
        let known = members().any(|v| earlier[v].is_some());
        let first = if known { lowest.min(0) } else { lowest };
        for v in members() {
            settled[v] = Some((ranks[v] - first).cast_unsigned());
        }
    }
    let mut settled: Vec<usize> = settled.into_iter().flatten().collect();
    // The next layout closes up the ranks of a seed past this bound. They close
    // up here first, so that this picture holds still.
    if settled.iter().any(|&rank| rank >= most_ranks(count)) {
        let used: BTreeSet<usize> = settled.iter().copied().collect();
        let place: BTreeMap<usize, usize> = used.into_iter().zip(0..).collect();
        for rank in &mut settled {
            *rank = place[rank];
        }
    }
    settled
}

/// How many ranks a graph of `count` nodes can have after edits, empty ones
/// included. Each empty rank makes the picture wider, and a link passes each
/// one with a bend, so many of them are slow to lay out.
pub(super) fn most_ranks(count: usize) -> usize {
    count + 64
}

fn slack(ranks: &[usize], (a, b): (usize, usize)) -> usize {
    ranks[b] - ranks[a] - 1
}

/// The first ranks: each node one rank after the last node that links to it.
fn longest_path(count: usize, links: &[(usize, usize)]) -> Vec<usize> {
    let mut out = vec![Vec::new(); count];
    let mut waiting = vec![0_usize; count];
    for &(a, b) in links {
        out[a].push(b);
        waiting[b] += 1;
    }
    let mut ranks = vec![0; count];
    let mut ready: Vec<usize> = (0..count).filter(|&v| waiting[v] == 0).collect();
    while let Some(v) = ready.pop() {
        for &w in &out[v] {
            ranks[w] = ranks[w].max(ranks[v] + 1);
            waiting[w] -= 1;
            if waiting[w] == 0 {
                ready.push(w);
            }
        }
    }
    ranks
}

/// Marks a spanning tree of tight links for each connected part, and changes
/// the ranks until one exists. A link is tight when its ends are one rank
/// apart.
fn tight_tree(ranks: &mut [usize], links: &[(usize, usize)]) -> Vec<bool> {
    let count = ranks.len();
    let mut tree = vec![false; links.len()];
    let mut inside = vec![false; count];
    for root in 0..count {
        if inside[root] {
            continue;
        }
        inside[root] = true;
        loop {
            let mut grew = true;
            while grew {
                grew = false;
                for (e, &(a, b)) in links.iter().enumerate() {
                    if inside[a] != inside[b] && slack(ranks, (a, b)) == 0 {
                        inside[a] = true;
                        inside[b] = true;
                        tree[e] = true;
                        grew = true;
                    }
                }
            }
            // The closest link out of the tree. The nodes on the side of its
            // start move to higher ranks until it is tight. Nodes of other
            // parts can move with them, which changes nothing between two
            // nodes of one part.
            let closest = links
                .iter()
                .filter(|&&(a, b)| inside[a] != inside[b])
                .min_by_key(|&&link| slack(ranks, link));
            let Some(&(a, b)) = closest else {
                break;
            };
            let by = slack(ranks, (a, b));
            let start_side = inside[a];
            for v in 0..count {
                if inside[v] == start_side {
                    ranks[v] += by;
                }
            }
        }
    }
    tree
}

/// Finds a tree link that the ranks gain from removing, and the nodes on the
/// side of its start.
///
/// Without the link, the tree of its part falls into a tail part and a head
/// part. The link leaves when more links go from the head part to the tail
/// part than the other way: then moving the two parts together shortens more
/// links than it stretches.
fn leaving(
    count: usize,
    links: &[(usize, usize)],
    tree: &[bool],
    start: usize,
) -> Option<(usize, Vec<bool>)> {
    let from_start = (0..links.len()).map(|offset| (start + offset) % links.len());
    for e in from_start.filter(|&e| tree[e]) {
        let tail = tail_part(count, links, tree, e);
        let out = links.iter().filter(|&&(a, b)| tail[a] && !tail[b]).count();
        let back = links.iter().filter(|&&(a, b)| !tail[a] && tail[b]).count();
        if back > out {
            return Some((e, tail));
        }
    }
    None
}

/// The nodes that the tree joins to the start of `cut` without `cut`.
fn tail_part(count: usize, links: &[(usize, usize)], tree: &[bool], cut: usize) -> Vec<bool> {
    let mut near = vec![Vec::new(); count];
    for (e, &(a, b)) in links.iter().enumerate() {
        if tree[e] && e != cut {
            near[a].push(b);
            near[b].push(a);
        }
    }
    flood(&near, links[cut].0)
}

fn flood(near: &[Vec<usize>], from: usize) -> Vec<bool> {
    let mut reached = vec![false; near.len()];
    reached[from] = true;
    let mut stack = vec![from];
    while let Some(v) = stack.pop() {
        for &w in &near[v] {
            if !reached[w] {
                reached[w] = true;
                stack.push(w);
            }
        }
    }
    reached
}

/// Moves each connected part so that its lowest rank is 0.
fn settle(ranks: &mut [usize], links: &[(usize, usize)]) {
    let mut near = vec![Vec::new(); ranks.len()];
    for &(a, b) in links {
        near[a].push(b);
        near[b].push(a);
    }
    let mut done = vec![false; ranks.len()];
    for root in 0..ranks.len() {
        if done[root] {
            continue;
        }
        let part = flood(&near, root);
        let members = || (0..ranks.len()).filter(|&v| part[v]);
        let lowest = members().map(|v| ranks[v]).min().unwrap_or(0);
        for v in members() {
            ranks[v] -= lowest;
            done[v] = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{kept, rank, ways};

    fn length(ranks: &[usize], links: &[(usize, usize)]) -> usize {
        links.iter().map(|&(a, b)| ranks[b] - ranks[a]).sum()
    }

    #[test]
    fn a_chain_has_one_rank_for_each_node() {
        assert_eq!(rank(3, &[(0, 1), (1, 2)]), [0, 1, 2]);
    }

    #[test]
    fn no_link_gives_rank_zero() {
        assert_eq!(rank(3, &[]), [0, 0, 0]);
        assert_eq!(rank(0, &[]), [0; 0]);
    }

    // The longest path puts node 0 in rank 0, two ranks from node 3.
    #[test]
    fn a_source_moves_next_to_what_it_links_to() {
        assert_eq!(rank(4, &[(0, 3), (1, 2), (2, 3)]), [1, 0, 1, 2]);
    }

    #[test]
    fn each_connected_part_starts_at_rank_zero() {
        assert_eq!(rank(5, &[(0, 1), (1, 2), (3, 4)]), [0, 1, 2, 0, 1]);
    }

    /// The smallest sum of link lengths over every choice of ranks.
    fn smallest(count: usize, links: &[(usize, usize)]) -> usize {
        let mut ranks = vec![0; count];
        let mut best = usize::MAX;
        loop {
            if links.iter().all(|&(a, b)| ranks[a] < ranks[b]) {
                best = best.min(length(&ranks, links));
            }
            let Some(digit) = ranks.iter().position(|&r| r + 1 < count) else {
                return best;
            };
            ranks[..digit].fill(0);
            ranks[digit] += 1;
        }
    }

    // 200 graphs of up to six nodes, from a fixed sequence of numbers. A link
    // goes from a lower index to a higher one, so no graph has a loop.
    #[test]
    fn the_sum_of_the_link_lengths_is_the_smallest() {
        let mut state: u32 = 1;
        let mut next = |below: usize| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 16) as usize % below
        };
        for _ in 0..200 {
            let count = 2 + next(5);
            let links: Vec<(usize, usize)> = (0..=next(9))
                .map(|_| {
                    let a = next(count - 1);
                    (a, a + 1 + next(count - 1 - a))
                })
                .collect();
            let ranks = rank(count, &links);
            assert!(links.iter().all(|&(a, b)| ranks[a] < ranks[b]), "{links:?}");
            assert_eq!(length(&ranks, &links), smallest(count, &links), "{links:?}");
        }
    }

    // Node 1 is new between 0 and 2, so 2 moves on and 3 keeps its rank.
    #[test]
    fn an_earlier_rank_moves_only_when_a_link_needs_it() {
        let earlier = [Some(0), None, Some(1), Some(4)];
        assert_eq!(kept(&earlier, &[(0, 1), (1, 2), (2, 3)]), [0, 1, 2, 4]);
    }

    // Node 0 is new before the first rank, so its part moves by one. The part
    // of node 3 keeps its rank, and the new part 4 -> 5 starts at 0.
    #[test]
    fn a_new_node_before_the_first_rank_moves_its_part_alone() {
        let earlier = [None, Some(0), Some(1), Some(2), None, None];
        assert_eq!(
            kept(&earlier, &[(0, 1), (1, 2), (4, 5)]),
            [0, 1, 2, 2, 0, 1]
        );
    }

    // The chain 0 to 3 is of the earlier picture. Node 4 is new before 3, so
    // it goes just before it, and node 5 goes after 4.
    #[test]
    fn a_new_node_goes_just_before_the_lowest_earlier_node_it_links_to() {
        let earlier = [Some(0), Some(1), Some(2), Some(3), None, None];
        for new in [[(4, 3), (4, 5)], [(4, 5), (4, 3)]] {
            let links = [&[(0, 1), (1, 2), (2, 3)][..], &new].concat();
            assert_eq!(kept(&earlier, &links), [0, 1, 2, 3, 2, 3]);
        }
    }

    #[test]
    fn empty_ranks_close_up_only_past_the_bound() {
        assert_eq!(kept(&[Some(0), Some(50)], &[(0, 1)]), [0, 50]);
        assert_eq!(
            kept(&[Some(0), Some(65), None], &[(0, 1), (1, 2)]),
            [0, 65, 66]
        );
        assert_eq!(
            kept(&[Some(0), Some(66), None], &[(0, 1), (1, 2)]),
            [0, 1, 2]
        );
    }

    #[test]
    fn a_link_points_the_way_of_the_earlier_ranks() {
        let ends = |a: &[usize], b: &[usize]| (a.to_vec(), b.to_vec());
        let earlier = [Some(0), Some(1), Some(1), None];
        let links = [
            ends(&[0], &[1]),
            ends(&[1], &[0]),
            ends(&[1], &[2]),
            ends(&[0], &[3]),
        ];
        assert_eq!(
            ways(&links, &earlier, &vec![false; links.len()]),
            [Some(false), Some(true), None, None]
        );
    }

    #[test]
    fn a_link_stated_twice_stays_valid() {
        assert_eq!(rank(2, &[(0, 1), (0, 1)]), [0, 1]);
    }
}
