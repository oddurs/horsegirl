//! The order phase: sort each rank so that few links cross.
//!
//! Each rank is sorted by the mean position of the neighbours of each item
//! in the rank beside it, forward and back. The order with the fewest
//! crossings is kept. Two neighbours of a rank in that order then exchange
//! their places where that removes a crossing.
//!
//! Two rules keep a group in one piece. In each rank, the items of a group
//! are next to each other. The groups under one parent have one order, and
//! every rank holds it. So one group is above another in every rank that
//! they share, and their boxes need no repair.
//!
//! A second part then keeps each link out of the groups that hold neither of
//! its ends: see [`super::through`].

use crate::sort;
use std::collections::BTreeMap;

use super::through::{keep_out, transpose};
use super::{Earlier, Group, Item, Net, real};

const ROUNDS: usize = 24;

/// The items beside each item in the steps: those of the rank before it, and
/// those of the rank after it.
fn beside(net: &Net) -> (Vec<Vec<usize>>, Vec<Vec<usize>>) {
    let mut before = vec![Vec::new(); net.items.len()];
    let mut after = vec![Vec::new(); net.items.len()];
    for &(a, b) in &net.steps {
        after[a].push(b);
        before[b].push(a);
    }
    (before, after)
}

/// The result is the work of the pass search, and the best order of the
/// sweeps, before the exchange of neighbours and the pass search.
pub(super) fn order(net: &mut Net, groups: &[Group]) -> (usize, Vec<Vec<usize>>) {
    let count = net.items.len();
    let (_, after) = beside(net);

    // The first order: a walk along the links, so that a chain starts out
    // straight.
    let mut seen = vec![false; count];
    let mut stack: Vec<usize> = (0..count).rev().collect();
    for layer in &mut net.layers {
        layer.clear();
    }
    while let Some(v) = stack.pop() {
        if !seen[v] {
            seen[v] = true;
            net.layers[net.items[v].rank].push(v);
            stack.extend(after[v].iter().rev());
        }
    }

    let keys = group_keys(net, groups.len());
    for layer in &mut net.layers {
        let value: Vec<f64> = (0..layer.len()).map(real).collect();
        arrange(layer, &value, &net.items, groups, &keys);
    }
    improve(net, groups, keys)
}

/// Runs the sweeps, the exchange of neighbours and the pass search from the
/// order that the net holds. A sweep or an exchange stays only when it leaves
/// fewer crossings. The pass search can add crossings to remove a pass. The
/// result is that of [`order`].
///
/// `keys` are the numbers that gave the groups their order in the net. The
/// pass search sorts with them again when no sweep finds a better order. Do
/// not read them from the net again: that can give another order.
pub(super) fn improve(
    net: &mut Net,
    groups: &[Group],
    mut keys: Vec<f64>,
) -> (usize, Vec<Vec<usize>>) {
    let count = net.items.len();
    let (before, after) = beside(net);
    let mut best = net.layers.clone();
    let mut best_keys = keys.clone();
    let mut fewest = crossings(&net.layers, &net.steps, count);
    let last = net.layers.len().saturating_sub(1);
    for _ in 0..ROUNDS {
        if fewest == 0 {
            break;
        }
        // One set of keys serves a whole round, and a round sorts every
        // rank, so every rank holds one order of the groups when it ends.
        keys = group_keys(net, groups.len());
        let forward = (1..=last).map(|rank| (rank, &before));
        let backward = (0..last).rev().map(|rank| (rank, &after));
        for (rank, neighbours) in forward.chain(backward) {
            let at = positions(&net.layers, count);
            let value: Vec<f64> = net.layers[rank]
                .iter()
                .map(|&i| {
                    let near = &neighbours[i];
                    if near.is_empty() {
                        at[i]
                    } else {
                        near.iter().map(|&j| at[j]).sum::<f64>() / real(near.len())
                    }
                })
                .collect();
            arrange(&mut net.layers[rank], &value, &net.items, groups, &keys);
        }
        let now = crossings(&net.layers, &net.steps, count);
        if now < fewest {
            fewest = now;
            best.clone_from(&net.layers);
            best_keys.clone_from(&keys);
        }
    }
    net.layers.clone_from(&best);
    // Lanes keep their order. The exchange of neighbours moves a group past
    // another, and the pass search moves groups so that a link misses a
    // group, but a handoff passes through the lanes between its two owners.
    if net.lanes {
        return (0, best);
    }
    // Once, on the best order only. A round that sweeps from untangled ranks
    // takes another path, and the best of those can have more crossings than
    // the best of plain sweeps.
    untangle(net, &before, &after);
    (keep_out(net, groups, &best_keys), best)
}

/// Sorts each rank by the place where each item starts ([`Earlier::values`]),
/// and runs no sweep, exchange or pass search. The groups under one parent
/// stand in the order of their earlier top edges, a new group at the mean of
/// its items. Against what is beside it in a rank, an earlier group stands
/// where its earlier items do: a new item far away does not take the group
/// past things that the edit does not touch. Lanes keep the order of the
/// graph. With `tuck`, a new item stands before the earlier items near the
/// place where it starts, not after them. The result is the number of each
/// group that gave it its place.
pub(super) fn kept(net: &mut Net, groups: &[Group], earlier: &Earlier, tuck: bool) -> Vec<f64> {
    let mut sum = vec![(0.0, 0.0); groups.len()];
    for (item, value) in net.items.iter().zip(&earlier.values) {
        for &g in &item.chain {
            sum[g].0 += value;
            sum[g].1 += 1.0;
        }
    }
    let keys: Vec<f64> = (0..groups.len())
        .map(|g| match earlier.groups[g] {
            _ if net.lanes && groups[g].parent.is_none() => real(g),
            Some((top, _)) => top,
            None if sum[g].1 > 0.0 => sum[g].0 / sum[g].1,
            None => 0.0,
        })
        .collect();
    for layer in &mut net.layers {
        let value: Vec<f64> = (layer.iter())
            .map(|&i| match earlier.items[i] {
                None if tuck => earlier.values[i] - 2.0 * net.items[i].half(),
                _ => earlier.values[i],
            })
            .collect();
        let mut known = vec![(0.0, 0.0); groups.len()];
        // An item that was outside the edges of the group has moved into it,
        // and says nothing about where the group stood.
        for &i in layer.iter() {
            let Some(at) = earlier.items[i] else { continue };
            for &g in &net.items[i].chain {
                let inside = |(top, bottom)| top <= at && at <= bottom;
                if earlier.groups[g].is_some_and(inside) {
                    known[g].0 += at;
                    known[g].1 += 1.0;
                }
            }
        }
        let stands: Vec<Option<f64>> = (known.iter().zip(&earlier.groups))
            .map(|(&(sum, items), edges)| {
                let (top, bottom) = (*edges)?;
                Some(if items > 0.0 {
                    sum / items
                } else {
                    f64::midpoint(top, bottom)
                })
            })
            .collect();
        arrange_at(layer, (&value, &stands), &net.items, groups, &keys);
    }
    pass_beside(net, groups);
    keys
}

/// Puts each bend of a link that passes a group on one side of it. A kept
/// order runs no pass search, and a new bend takes the mean place of its
/// neighbours, which can be across a group from the end of its link. The link
/// then goes through the group (BUG-293).
///
/// The side is that of the ends of the link in the ranks of the group, or of
/// its first bend there. Only bends move, so no thing does. When the two ends
/// are on two sides, the link has to pass, and nothing moves.
fn pass_beside(net: &mut Net, groups: &[Group]) {
    // A handoff passes through the lanes between its two owners.
    if net.lanes {
        return;
    }
    for path in &net.paths {
        let [first, inner @ .., last] = &path[..] else {
            continue;
        };
        for (group, span) in net.spans.iter().enumerate() {
            let Some((low, high)) = *span else { continue };
            let holds = |i: usize| net.items[i].chain.contains(&group);
            let beside = |i: &usize| (low..=high).contains(&net.items[*i].rank);
            if holds(*first) || holds(*last) {
                continue;
            }
            // Whether the item comes after the group in its rank.
            let after = |layers: &[Vec<usize>], i: usize| {
                let layer = &layers[net.items[i].rank];
                let start = layer.iter().position(|&j| holds(j))?;
                Some(layer.iter().position(|&j| j == i)? > start)
            };
            // A bend inside a deeper group than this one moves with the pair
            // of that group and its sibling.
            let sibling = |i: &usize| net.items[*i].chain.last() == groups[group].parent.as_ref();
            let bends: Vec<usize> = (inner.iter().copied())
                .filter(|i| beside(i) && sibling(i))
                .collect();
            let mut ends = [first, last]
                .into_iter()
                .filter(|i| beside(i))
                .filter_map(|&i| after(&net.layers, i));
            let side = match (ends.next(), ends.next()) {
                (Some(one), Some(other)) if one != other => continue,
                (Some(one), _) => Some(one),
                (None, _) => bends.iter().find_map(|&i| after(&net.layers, i)),
            };
            let Some(side) = side else { continue };
            for i in bends {
                if after(&net.layers, i) != Some(!side) {
                    continue;
                }
                let layer = &mut net.layers[net.items[i].rank];
                layer.retain(|&j| j != i);
                let inside = |j: &usize| net.items[*j].chain.contains(&group);
                let to = if side {
                    layer
                        .iter()
                        .rposition(inside)
                        .map_or(layer.len(), |at| at + 1)
                } else {
                    layer.iter().position(inside).unwrap_or(0)
                };
                layer.insert(to, i);
            }
        }
    }
}

/// Exchanges two neighbouring entries of a rank where that leaves fewer
/// crossings, until no exchange does. An entry is an item, or every item of
/// one group, so the links of a group count as one unit. A sweep gives each
/// entry the mean place of its neighbours, and two entries with many shared
/// neighbours can stand the wrong way round after it.
///
/// Each exchange that stays removes a crossing, so the loop ends.
fn untangle(net: &mut Net, before: &[Vec<usize>], after: &[Vec<usize>]) {
    let mut at = positions(&net.layers, net.items.len());
    // The crossings among the steps of the items of one part of a rank.
    // An exchange changes no other crossing: every other step keeps its
    // place, and the two entries keep the positions between them.
    let cost = |part: &[usize], at: &[f64]| {
        let below: Vec<(f64, f64)> = part
            .iter()
            .flat_map(|&i| before[i].iter().map(move |&j| (at[j], at[i])))
            .collect();
        let above: Vec<(f64, f64)> = part
            .iter()
            .flat_map(|&i| after[i].iter().map(move |&j| (at[i], at[j])))
            .collect();
        crossed(&below) + crossed(&above)
    };
    let mut improved = true;
    while improved {
        improved = false;
        for layer in &mut net.layers {
            for index in 1..layer.len() {
                let Some((start, end)) = transpose(layer, &net.items, index) else {
                    continue;
                };
                // The positions are still the ones before the exchange.
                let was = cost(&layer[start..end], &at);
                renumber(&mut at, layer, start, end);
                if cost(&layer[start..end], &at) < was {
                    improved = true;
                } else {
                    layer[start..end].rotate_right(index - start);
                    renumber(&mut at, layer, start, end);
                }
            }
        }
    }
}

/// Writes the positions of one part of a rank.
fn renumber(at: &mut [f64], layer: &[usize], start: usize, end: usize) {
    for (index, &i) in layer.iter().enumerate().take(end).skip(start) {
        at[i] = real(index);
    }
}

/// The index of each item in its rank.
pub(super) fn positions(layers: &[Vec<usize>], count: usize) -> Vec<f64> {
    let mut at = vec![0.0; count];
    for layer in layers {
        for (index, &i) in layer.iter().enumerate() {
            at[i] = real(index);
        }
    }
    at
}

/// One number for each group: how far down its ranks its items are, as a
/// mean. The groups under one parent keep the order of these numbers.
///
/// Lanes stand in the order of the groups of the graph.
fn group_keys(net: &Net, groups: usize) -> Vec<f64> {
    if net.lanes {
        return (0..groups).map(real).collect();
    }
    let mut sum = vec![(0.0, 0.0); groups];
    for layer in &net.layers {
        for (index, &i) in layer.iter().enumerate() {
            for &g in &net.items[i].chain {
                sum[g].0 += real(index) / real(layer.len());
                sum[g].1 += 1.0;
            }
        }
    }
    sum.iter()
        .map(|&(total, items)| if items > 0.0 { total / items } else { 0.0 })
        .collect()
}

/// Sorts one rank by `value`, which gives a number for each position.
///
/// A group sorts as one entry with the mean of the values of its items. The
/// groups under one parent then exchange their values, so that they stand in
/// the order of their keys and a node between two groups keeps its place.
pub(super) fn arrange(
    layer: &mut [usize],
    value: &[f64],
    items: &[Item],
    groups: &[Group],
    keys: &[f64],
) {
    arrange_at(
        layer,
        (value, &vec![None; groups.len()]),
        items,
        groups,
        keys,
    );
}

/// [`arrange`], with a value for some of the groups. A group with `None` has
/// the mean of its items.
fn arrange_at(
    layer: &mut [usize],
    (value, stands): (&[f64], &[Option<f64>]),
    items: &[Item],
    groups: &[Group],
    keys: &[f64],
) {
    // An entry is a group, by its index, or an item, by its index after the
    // groups. The second number of an entry settles equal values.
    let first_item = groups.len();
    let mut entries: BTreeMap<usize, (f64, usize)> = BTreeMap::new();
    let mut members: BTreeMap<usize, f64> = BTreeMap::new();
    for (index, &i) in layer.iter().enumerate() {
        entries.insert(first_item + i, (value[index], layer.len() + index));
        for &g in &items[i].chain {
            entries.entry(g).or_default().0 += value[index];
            *members.entry(g).or_default() += 1.0;
        }
    }
    let mut siblings: BTreeMap<Option<usize>, Vec<usize>> = BTreeMap::new();
    for (&g, &items) in &members {
        let entry = entries.entry(g).or_default();
        entry.0 = stands[g].unwrap_or(entry.0 / items);
        siblings.entry(groups[g].parent).or_default().push(g);
    }
    for family in siblings.values_mut() {
        sort::by(family, |&a, &b| keys[a].total_cmp(&keys[b]).then(a.cmp(&b)));
        let mut values: Vec<f64> = family.iter().map(|g| entries[g].0).collect();
        sort::by(&mut values, f64::total_cmp);
        for (index, (&g, value)) in family.iter().zip(values).enumerate() {
            entries.insert(g, (value, index));
        }
    }

    // An item sorts by its groups from the outside in, then by itself.
    let path = |i: usize| -> Vec<(f64, usize)> {
        let outside_in = items[i].chain.iter().copied().chain([first_item + i]);
        outside_in.map(|entry| entries[&entry]).collect()
    };
    let mut keyed: Vec<(Vec<(f64, usize)>, usize)> = layer.iter().map(|&i| (path(i), i)).collect();
    sort::by(&mut keyed, |(a, _), (b, _)| {
        let step = |(x, y): (&(f64, usize), &(f64, usize))| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1));
        a.iter()
            .zip(b)
            .map(step)
            .find(|order| order.is_ne())
            .unwrap_or(a.len().cmp(&b.len()))
    });
    for (slot, (_, i)) in layer.iter_mut().zip(keyed) {
        *slot = i;
    }
}

/// How many pairs of steps cross between two neighbouring ranks.
fn crossings(layers: &[Vec<usize>], steps: &[(usize, usize)], count: usize) -> usize {
    let at = positions(layers, count);
    let mut rank_of = vec![0; count];
    for (rank, layer) in layers.iter().enumerate() {
        for &i in layer {
            rank_of[i] = rank;
        }
    }
    let mut by_rank: Vec<Vec<(f64, f64)>> = vec![Vec::new(); layers.len()];
    for &(a, b) in steps {
        by_rank[rank_of[a]].push((at[a], at[b]));
    }
    by_rank.iter().map(|gap| crossed(gap)).sum()
}

/// How many pairs cross among the steps between two ranks. A step is the
/// position of its item in each of the two ranks. Two steps that share an
/// item do not cross.
pub(super) fn crossed(gap: &[(f64, f64)]) -> usize {
    let mut steps = gap.to_vec();
    sort::by(&mut steps, |p, q| {
        p.0.total_cmp(&q.0).then(p.1.total_cmp(&q.1))
    });
    let mut ends: Vec<f64> = steps.iter().map(|step| step.1).collect();
    let mut merged = vec![0.0; ends.len()];
    inversions(&mut ends, &mut merged)
}

/// Sorts the values and returns how many pairs were in the wrong order. A
/// merge sort counts them in fewer steps than a look at every pair.
/// `merged` is room for the merge, as long as `values`: the pass search
/// counts the steps of a corridor after each move, and one allocation for
/// each merge cost more than the count.
fn inversions(values: &mut [f64], merged: &mut [f64]) -> usize {
    if values.len() < 2 {
        return 0;
    }
    let half = values.len() / 2;
    let (left, right) = values.split_at_mut(half);
    let (room_left, room_right) = merged.split_at_mut(half);
    let mut count = inversions(left, room_left) + inversions(right, room_right);
    let (mut i, mut j) = (0, 0);
    for slot in merged.iter_mut() {
        if j == right.len() || (i < left.len() && right[j] >= left[i]) {
            *slot = left[i];
            i += 1;
        } else {
            // Every value that is left in the first half is larger.
            count += left.len() - i;
            *slot = right[j];
            j += 1;
        }
    }
    values.copy_from_slice(merged);
    count
}
