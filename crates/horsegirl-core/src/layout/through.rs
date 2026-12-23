//! The second part of the order phase: keep each link out of the groups
//! that hold neither of its ends.
//!
//! An upright line is in the corridor between two ranks. A group that has
//! both ranks has its box across that corridor. So a link passes through the
//! group when it is above the group in one rank and below it in the next. A
//! sweep sorts one rank at a time and cannot see that, and no sweep moves
//! every item of one link at once or changes the order of two groups. This
//! part makes those moves. It keeps a move when the passes fall, or when the
//! passes stay and the crossings fall, so it ends.
//!
//! It tries one move at a time, so a pass can stay that two moves together
//! would remove. Some passes no order removes: two groups under one parent
//! can each have a link to a third group that only goes through the other.
//! A net with one group ends with no pass: one move puts every item that is
//! outside the group above it. The same move does that for a chain of
//! groups, each inside the one before: it clears each group of the chain in
//! every rank of that group.
//!
//! A move changes some ranks, and the search counts again the steps that
//! start or end in those ranks only. It counts the passes first, and a move
//! that adds a pass fails before the crossings are counted. A move that
//! fails takes back the counts from before it, and the next round skips it
//! while the ranks that it reads keep their order. A group takes another
//! place only when a link passes through it or through a group under the
//! same parent. So a large net with few passes costs little. A large net
//! with hundreds of passes that no order removes gives two moves for each
//! pass in each round. The search has a limit on its work, so such a net can
//! keep a pass that a longer search removes.

use crate::sort;
use std::collections::BTreeMap;

use super::order::{crossed, positions};
use super::{Group, Item, Net, real, shared};

/// A change to the order of the ranks. Each one keeps the two rules of the
/// order phase: a group is in one piece in each rank, and the groups under
/// one parent have one order in every rank.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Move {
    /// A group takes another place among the groups under its parent, in
    /// every rank.
    Shift { group: usize, to: usize },
    /// Every item of a link that is beside a group goes to one side of it:
    /// above it or below it.
    Side {
        link: usize,
        group: usize,
        above: bool,
    },
    /// Every item that is beside a group or beside a group around it goes
    /// to one side of that group, in every rank of that group. `Side` moves
    /// one link, and that can push another link through the group. This
    /// move takes every link at once.
    Clear { group: usize, above: bool },
    /// The entry that ends before a position of a rank and the entry that
    /// starts there exchange their places. An entry is an item, or every
    /// item of one group.
    Transpose { rank: usize, at: usize },
}

/// A step of a link inside the ranks of a group that holds neither end of
/// the link.
struct Check {
    /// The index of the link and the group in `Search::pairs`.
    pair: usize,
    from: usize,
    to: usize,
    /// Whether the step starts on one side of the group and ends on the
    /// other.
    turned: bool,
}

/// The most work that one search does. The unit is one item that the search
/// places again, one step of a rank whose crossings it counts again, one
/// group or one item that a move copies before it runs, and one rank that
/// the search reads to decide whether to skip a move. A dense net of 100 nodes in 10 groups with
/// 390 links needs many times the limit to end. The limit is a count and
/// not a time, so the same input gives the same order on every machine.
const LIMIT: usize = 1_000_000;

struct Search<'a> {
    net: &'a mut Net,
    groups: &'a [Group],
    /// The groups around each group, outermost first, ending with the group.
    chains: Vec<Vec<usize>>,
    /// Each link with each group that holds neither of its ends and that has
    /// two or more of the ranks of the link.
    pairs: Vec<(usize, usize)>,
    /// The steps that leave each rank.
    gaps: Vec<Vec<(usize, usize)>>,
    /// The place of each group among the groups under its parent.
    places: Vec<f64>,
    /// The steps that leave each rank and can pass through a group.
    checks: Vec<Vec<Check>>,
    /// The position of each item in its rank.
    at: Vec<f64>,
    /// The first position of each group in each rank.
    top: Vec<f64>,
    /// How many steps of each pair are turned.
    turns: Vec<usize>,
    /// How many pairs of steps cross after each rank.
    crossings: Vec<usize>,
    /// The passes, then the crossings.
    cost: (usize, usize),
    /// Each check that the last `recount` turned or turned back, by its
    /// corridor and its index there, so that a move that fails can be undone
    /// without a second count.
    flipped: Vec<(usize, usize)>,
    /// The work so far, in the unit of `LIMIT`.
    work: usize,
}

/// Changes the order of the ranks until no move removes a pass or a
/// crossing, or until the work reaches `LIMIT`.
///
/// `keys` are the numbers that gave the groups of `net.layers` their order.
/// A net with no pass keeps its order. The result is the work that the
/// search did, so a test can see that the search stopped at `LIMIT`.
pub(super) fn keep_out(net: &mut Net, groups: &[Group], keys: &[f64]) -> usize {
    let Some(last) = net.layers.len().checked_sub(1) else {
        return 0;
    };
    let mut pairs = Vec::new();
    let mut checks: Vec<Vec<Check>> = net.layers.iter().map(|_| Vec::new()).collect();
    for (link, path) in net.paths.iter().enumerate() {
        let (Some(&first), Some(&last)) = (path.first(), path.last()) else {
            continue;
        };
        let (from, to) = (&net.items[first], &net.items[last]);
        for (group, span) in net.spans.iter().enumerate() {
            let around = from.chain.contains(&group) || to.chain.contains(&group);
            if let Some((low, high)) = *span
                && !around
                && low.max(from.rank) < high.min(to.rank)
            {
                for step in path.windows(2) {
                    let rank = net.items[step[0]].rank;
                    if low <= rank && rank < high {
                        checks[rank].push(Check {
                            pair: pairs.len(),
                            from: step[0],
                            to: step[1],
                            turned: false,
                        });
                    }
                }
                pairs.push((link, group));
            }
        }
    }
    let mut gaps = vec![Vec::new(); net.layers.len()];
    for &(a, b) in &net.steps {
        gaps[net.items[a].rank].push((a, b));
    }
    let mut order: Vec<usize> = (0..groups.len()).collect();
    // The indices start in order, and the sort is stable.
    sort::by(&mut order, |&a, &b| keys[a].total_cmp(&keys[b]));
    let mut places = vec![0.0; groups.len()];
    for (place, &group) in order.iter().enumerate() {
        places[group] = real(place);
    }
    let mut search = Search {
        groups,
        chains: super::chains(groups),
        turns: vec![0; pairs.len()],
        pairs,
        gaps,
        places,
        checks,
        at: vec![0.0; net.items.len()],
        top: vec![f64::INFINITY; groups.len() * net.layers.len()],
        crossings: vec![0; net.layers.len()],
        cost: (0, 0),
        flipped: Vec::new(),
        work: 0,
        net,
    };
    search.recount(0, last, usize::MAX);
    if search.cost.0 == 0 {
        return search.work;
    }
    let mut tried = 0;
    // A move that failed fails again while the ranks that it reads keep
    // their order, unless a move elsewhere changed another step of a link
    // that it can clear. The next round skips it: a search with hundreds of
    // passes tries most moves in every round, and few of them change. Each
    // kept move has a number, and each rank the number of the last kept move
    // that changed it. A `Shift` reads the places of the groups too, and
    // every kept `Shift` changes those.
    let mut kept = 0;
    let mut kept_at = vec![0; search.net.layers.len()];
    let mut shifted = 0;
    let mut failed: BTreeMap<Move, usize> = BTreeMap::new();
    loop {
        let before = search.cost;
        for change in search.moves() {
            // Each move is kept or undone, so the order is whole here.
            if search.work > LIMIT {
                return search.work;
            }
            let (low, high) = search.ranks(change);
            // The count of a move reads the corridors on each side of its
            // ranks.
            let read = low.saturating_sub(1)..=(high + 1).min(last);
            search.work += read.end() - read.start() + 1;
            if let Some(&when) = failed.get(&change) {
                let still = kept_at[read].iter().all(|&at| at <= when);
                if still && !(matches!(change, Move::Shift { .. }) && shifted > when) {
                    continue;
                }
            }
            tried += 1;
            debug_assert!(
                tried * search.places.len() <= LIMIT + search.places.len(),
                "the limit does not count a move that the search tried"
            );
            if let Some((first, end)) = search.attempt(change, low, high) {
                kept += 1;
                kept_at[first..=end].fill(kept);
                if matches!(change, Move::Shift { .. }) {
                    shifted = kept;
                }
            } else {
                failed.insert(change, kept);
            }
        }
        if search.cost == before {
            return search.work;
        }
    }
}

impl Search<'_> {
    /// Makes a move that changes the ranks from `low` to `high` at most, and
    /// keeps it when the cost falls. The result is the first and the last
    /// rank that a kept move changed, or `None` when the move is undone.
    fn attempt(&mut self, change: Move, low: usize, high: usize) -> Option<(usize, usize)> {
        let cost = self.cost;
        let layers = self.net.layers[low..=high].to_vec();
        let places = self.places.clone();
        // A move that changes no rank still costs these copies, so each move
        // counts before it runs. A net with hundreds of groups in a line
        // gives one `Shift` for each pair, and most change nothing.
        self.work += places.len() + layers.iter().map(Vec::len).sum::<usize>();
        self.apply(change);
        // Most moves change few of the ranks that they can change.
        let changed = |rank: &usize| self.net.layers[*rank] != layers[*rank - low];
        let Some((first, end)) = (low..=high).find(changed).zip((low..=high).rfind(changed)) else {
            self.places = places;
            return None;
        };
        let crossings = self.crossings[first.saturating_sub(1)..=end].to_vec();
        let whole = self.recount(first, end, cost.0);
        debug_assert!(
            !whole || self.cost == self.count(),
            "the cost of the ranks of a move is not the whole cost"
        );
        if whole && self.cost < cost {
            return Some((first, end));
        }
        self.net.layers[first..=end].clone_from_slice(&layers[first - low..=end - low]);
        self.places = places;
        self.undo(first, end, cost, &crossings);
        debug_assert_eq!(cost, self.count(), "an undone move leaves another cost");
        None
    }

    /// Counts again what an order of the ranks from `low` to `high` changes:
    /// the positions in those ranks, and the passes and the crossings of the
    /// steps that start or end there. So a move costs what it touches, and
    /// not the whole net.
    ///
    /// A move with more passes than `most` fails whatever its crossings, so
    /// the count then stops before the crossings, and the result is false.
    /// The cost is then whole for the passes only, and `undo` must follow.
    fn recount(&mut self, low: usize, high: usize, most: usize) -> bool {
        let ranks = self.net.layers.len();
        self.flipped.clear();
        for rank in low..=high {
            self.place(rank);
        }
        let gaps = low.saturating_sub(1)..=high;
        for gap in gaps.clone() {
            for (index, check) in self.checks[gap].iter_mut().enumerate() {
                let group = self.pairs[check.pair].1;
                let above = |i: usize, rank: usize| self.at[i] < self.top[group * ranks + rank];
                let turned = above(check.from, gap) != above(check.to, gap + 1);
                if turned == check.turned {
                    continue;
                }
                check.turned = turned;
                self.flipped.push((gap, index));
                let turns = &mut self.turns[check.pair];
                if turned {
                    *turns += 1;
                    self.cost.0 += usize::from(*turns == 1);
                } else {
                    *turns -= 1;
                    self.cost.0 -= usize::from(*turns == 0);
                }
            }
        }
        if self.cost.0 > most {
            return false;
        }
        // The crossings of a corridor take a sort of its steps, and most of
        // the time of a search.
        for gap in gaps {
            self.work += self.gaps[gap].len();
            let steps = self.gaps[gap].iter();
            let now = crossed(
                &steps
                    .map(|&(a, b)| (self.at[a], self.at[b]))
                    .collect::<Vec<_>>(),
            );
            self.cost.1 = self.cost.1 + now - self.crossings[gap];
            self.crossings[gap] = now;
        }
        true
    }

    /// Writes the position of each item of a rank, and the first position of
    /// each group in it.
    fn place(&mut self, rank: usize) {
        let ranks = self.net.layers.len();
        self.work += self.net.layers[rank].len();
        for group in 0..self.groups.len() {
            self.top[group * ranks + rank] = f64::INFINITY;
        }
        for (index, &i) in self.net.layers[rank].iter().enumerate() {
            self.at[i] = real(index);
            for &g in &self.net.items[i].chain {
                let slot = &mut self.top[g * ranks + rank];
                *slot = slot.min(real(index));
            }
        }
    }

    /// Undoes the last `recount` once the ranks from `low` to `high` have
    /// their order back. A count of the crossings sorts every step of a
    /// corridor, so the corridors take back the counts from before, and each
    /// check that turned turns back.
    fn undo(&mut self, low: usize, high: usize, cost: (usize, usize), crossings: &[usize]) {
        for rank in low..=high {
            self.place(rank);
        }
        self.crossings[low.saturating_sub(1)..=high].copy_from_slice(crossings);
        for &(gap, index) in &self.flipped {
            let check = &mut self.checks[gap][index];
            check.turned = !check.turned;
            let turns = &mut self.turns[check.pair];
            if check.turned {
                *turns += 1;
            } else {
                *turns -= 1;
            }
        }
        self.flipped.clear();
        self.cost = cost;
    }

    /// The passes, then the crossings, counted from nothing. It checks
    /// `recount` in a debug build.
    fn count(&self) -> (usize, usize) {
        let net = &*self.net;
        let at = positions(&net.layers, net.items.len());
        let ranks = net.layers.len();
        let mut top = vec![f64::INFINITY; self.groups.len() * ranks];
        for (i, item) in net.items.iter().enumerate() {
            for &g in &item.chain {
                let slot = &mut top[g * ranks + item.rank];
                *slot = slot.min(at[i]);
            }
        }
        let above = |i: usize, group: usize| at[i] < top[group * ranks + net.items[i].rank];
        let passes = |&&(link, group): &&(usize, usize)| {
            let (low, high) = net.spans[group].unwrap_or((0, 0));
            net.paths[link].windows(2).any(|step| {
                let inside = low <= net.items[step[0]].rank && net.items[step[1]].rank <= high;
                inside && above(step[0], group) != above(step[1], group)
            })
        };
        let crossings = self
            .gaps
            .iter()
            .map(|gap| crossed(&gap.iter().map(|&(a, b)| (at[a], at[b])).collect::<Vec<_>>()));
        (self.pairs.iter().filter(passes).count(), crossings.sum())
    }

    /// The groups with a node under the parent of `group`, in their order.
    fn family(&self, group: usize) -> Vec<usize> {
        let parent = self.groups[group].parent;
        let member = |&g: &usize| self.groups[g].parent == parent && self.net.spans[g].is_some();
        let mut family: Vec<usize> = (0..self.groups.len()).filter(member).collect();
        sort::by(&mut family, |&a, &b| {
            self.places[a].total_cmp(&self.places[b])
        });
        family
    }

    /// Every move to try in one round, in a fixed order.
    fn moves(&self) -> Vec<Move> {
        let passes = self.pairs.iter().zip(&self.turns);
        let passes: Vec<(usize, usize)> = passes
            .filter(|&(_, &turns)| turns > 0)
            .map(|(&pair, _)| pair)
            .collect();
        let mut through = vec![false; self.groups.len()];
        for &(_, group) in &passes {
            through[group] = true;
        }
        // Another place for a group removes a pass through the group, or
        // through a group under the same parent. So the other groups keep
        // their places, and a net with few passes has few moves.
        let mut moves = Vec::new();
        let mut tried = vec![false; self.groups.len()];
        for group in (0..self.groups.len()).filter(|&g| through[g]) {
            if tried[group] {
                continue;
            }
            let family = self.family(group);
            for &member in &family {
                tried[member] = true;
                let places = (0..family.len()).filter(|&to| family[to] != member);
                moves.extend(places.map(|to| Move::Shift { group: member, to }));
            }
        }
        for &(link, group) in &passes {
            moves.extend([true, false].map(|above| Move::Side { link, group, above }));
        }
        // A pass through a group can need a clear side at a group inside
        // it: the link that passes has an end beside the inner group.
        let around = |&g: &usize| self.chains[g].iter().any(|&outer| through[outer]);
        for group in (0..self.groups.len()).filter(around) {
            moves.extend([true, false].map(|above| Move::Clear { group, above }));
        }
        for (rank, layer) in self.net.layers.iter().enumerate() {
            moves.extend((1..layer.len()).map(|at| Move::Transpose { rank, at }));
        }
        moves
    }

    /// The first and the last rank that a move changes.
    fn ranks(&self, change: Move) -> (usize, usize) {
        let net = &*self.net;
        match change {
            // A rank that the group has no item in keeps its order.
            Move::Shift { group, .. } => net.spans[group].unwrap_or((0, 0)),
            // The outermost group has every rank of the groups inside it.
            Move::Clear { group, .. } => net.spans[self.chains[group][0]].unwrap_or((0, 0)),
            Move::Side { link, .. } => {
                let path = &net.paths[link];
                (
                    net.items[path[0]].rank,
                    net.items[path[path.len() - 1]].rank,
                )
            }
            Move::Transpose { rank, .. } => (rank, rank),
        }
    }

    fn apply(&mut self, change: Move) {
        let items = &self.net.items;
        match change {
            Move::Shift { group, to } => {
                let mut family = self.family(group);
                let mut values: Vec<f64> = family.iter().map(|&g| self.places[g]).collect();
                sort::by(&mut values, f64::total_cmp);
                family.retain(|&g| g != group);
                family.insert(to, group);
                for (g, value) in family.into_iter().zip(values) {
                    self.places[g] = value;
                }
                let (low, high) = self.net.spans[group].unwrap_or((0, 0));
                let chain = &self.chains[group];
                for layer in &mut self.net.layers[low..=high] {
                    #[cfg(debug_assertions)]
                    let mut sorted = layer.clone();
                    reorder(layer, items, &chain[..chain.len() - 1], &self.places);
                    #[cfg(debug_assertions)]
                    {
                        let value: Vec<f64> = (0..sorted.len()).map(real).collect();
                        super::order::arrange(
                            &mut sorted,
                            &value,
                            items,
                            self.groups,
                            &self.places,
                        );
                        debug_assert_eq!(*layer, sorted, "reorder does not sort as arrange does");
                    }
                }
            }
            Move::Side { link, group, above } => {
                for &i in &self.net.paths[link] {
                    let layer = &mut self.net.layers[items[i].rank];
                    beside(layer, items, i, &self.chains[group], above);
                }
            }
            Move::Clear { group, above } => {
                let chain = &self.chains[group];
                // An item beside a group around this one has links to the
                // items beside this one. So each group of the chain gets a
                // clear side in each of its own ranks, or those links pass
                // through this group or through a group around it.
                for depth in 1..=chain.len() {
                    let Some((low, high)) = self.net.spans[chain[depth - 1]] else {
                        continue;
                    };
                    for layer in &mut self.net.layers[low..=high] {
                        clear(layer, items, &chain[..depth], above);
                    }
                }
            }
            Move::Transpose { rank, at } => {
                transpose(&mut self.net.layers[rank], items, at);
            }
        }
    }
}

/// Puts the groups under one parent in the order of `places`, in one rank.
/// `outside` is the chain around those groups.
///
/// The result is the order that `arrange` gives from the positions of the
/// rank, at less cost. The rank holds the two rules of the order phase, so
/// only the groups under that parent can move. Each takes the mean position
/// of the group that had its place in the order, and an item beside them
/// keeps its position.
fn reorder(layer: &mut [usize], items: &[Item], outside: &[usize], places: &[f64]) {
    let depth = outside.len();
    let inside = |j: &usize| items[*j].chain.starts_with(outside);
    let Some(start) = layer.iter().position(inside) else {
        return;
    };
    let end = layer
        .iter()
        .rposition(inside)
        .map_or(start, |last| last + 1);
    // An entry is an item beside the groups, or every item of one group:
    // its group, if any, and its first position and the position after it.
    let mut entries: Vec<(Option<usize>, usize, usize)> = Vec::new();
    for at in start..end {
        let group = items[layer[at]].chain.get(depth).copied();
        match entries.last_mut() {
            Some((last, _, to)) if group.is_some() && *last == group => *to = at + 1,
            _ => entries.push((group, at, at + 1)),
        }
    }
    let mean = |from: usize, to: usize| (from..to).map(real).sum::<f64>() / real(to - from);
    let mut family: Vec<usize> = entries.iter().filter_map(|entry| entry.0).collect();
    let mut means: Vec<f64> = entries
        .iter()
        .filter(|entry| entry.0.is_some())
        .map(|&(_, from, to)| mean(from, to))
        .collect();
    sort::by(&mut family, |&a, &b| {
        places[a].total_cmp(&places[b]).then(a.cmp(&b))
    });
    sort::by(&mut means, f64::total_cmp);
    // The second number settles equal values as `arrange` does: a group by
    // its place in the order, an item after every group.
    let key = |&(group, from, _): &(Option<usize>, usize, usize)| match group {
        Some(g) => {
            let index = family.iter().position(|&f| f == g).unwrap_or(0);
            (means[index], index)
        }
        None => (real(from), layer.len() + from),
    };
    let mut keyed: Vec<((f64, usize), (usize, usize))> = entries
        .iter()
        .map(|entry| (key(entry), (entry.1, entry.2)))
        .collect();
    sort::by(&mut keyed, |(a, _), (b, _)| {
        a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))
    });
    let region: Vec<usize> = keyed
        .iter()
        .flat_map(|&(_, (from, to))| layer[from..to].iter().copied())
        .collect();
    layer[start..end].copy_from_slice(&region);
}

/// Puts item `i` next to a group, above it or below it. `chain` is the chain
/// of the group.
///
/// The item moves when the group has the rank and the item is beside the
/// group or beside a group around it: when the innermost group that holds
/// both holds the item with no other group between. An item in another group
/// stays, because its group has its place.
fn beside(layer: &mut Vec<usize>, items: &[Item], i: usize, chain: &[usize], above: bool) {
    let depth = shared(&items[i].chain, chain);
    if depth < items[i].chain.len() || depth == chain.len() {
        return;
    }
    let holds = |&j: &usize| items[j].chain.get(depth) == Some(&chain[depth]);
    let Some(first) = layer.iter().position(holds) else {
        return;
    };
    let last = layer.iter().rposition(holds).unwrap_or(first);
    let Some(at) = layer.iter().position(|&j| j == i) else {
        return;
    };
    if above && at > last {
        layer.remove(at);
        layer.insert(first, i);
    } else if !above && at < first {
        layer.remove(at);
        layer.insert(last, i);
    }
}

/// Puts every item that is beside a group, under the same parent, above the
/// group or below it. The items keep their order. `chain` is the chain of the
/// group.
fn clear(layer: &mut Vec<usize>, items: &[Item], chain: &[usize], above: bool) {
    let holds = |&j: &usize| items[j].chain.starts_with(chain);
    let Some(first) = layer.iter().position(holds) else {
        return;
    };
    let last = layer.iter().rposition(holds).unwrap_or(first);
    let outside = &chain[..chain.len() - 1];
    let goes = |at: usize, j: usize| {
        items[j].chain == outside && if above { at > last } else { at < first }
    };
    let entries = || layer.iter().copied().enumerate();
    let moved: Vec<usize> = entries()
        .filter(|&(at, j)| goes(at, j))
        .map(|e| e.1)
        .collect();
    let mut rest: Vec<usize> = entries()
        .filter(|&(at, j)| !goes(at, j))
        .map(|e| e.1)
        .collect();
    let to = if above { first } else { last + 1 - moved.len() };
    rest.splice(to..to, moved);
    *layer = rest;
}

/// Exchanges the entry that ends before `at` and the entry that starts at
/// `at`, when one of the two is an item. Two groups keep their order: every
/// rank holds it. Returns the first position of the two entries and the
/// position after their last, or `None` when the rank keeps its order.
pub(super) fn transpose(layer: &mut [usize], items: &[Item], at: usize) -> Option<(usize, usize)> {
    let (upper, lower) = (&items[layer[at - 1]].chain, &items[layer[at]].chain);
    let depth = shared(upper, lower);
    if upper.len() > depth && lower.len() > depth {
        return None;
    }
    let same = |j: usize, chain: &[usize]| {
        chain.len() > depth && items[j].chain.get(depth) == chain.get(depth)
    };
    let mut start = at - 1;
    while start > 0 && same(layer[start - 1], upper) {
        start -= 1;
    }
    let mut end = at + 1;
    while end < layer.len() && same(layer[end], lower) {
        end += 1;
    }
    layer[start..end].rotate_left(at - start);
    Some((start, end))
}
