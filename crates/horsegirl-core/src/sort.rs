//! The sort of the core.
//!
//! The compiler makes a copy of the sort of the standard library for each
//! comparison, about 6 KB each. In WebAssembly those copies were a quarter of
//! the code of the package. There, every sort shares one copy, which sorts
//! indices through a call for each comparison. Other targets have no limit of
//! size, so they keep the sort of the standard library. Both sorts are stable,
//! so both give the same order.

use std::cmp::Ordering;

/// Sorts `items` by `order`. Two equal items keep their order.
pub(crate) fn by<T>(items: &mut [T], mut order: impl FnMut(&T, &T) -> Ordering) {
    if cfg!(target_family = "wasm") {
        shared(items, &mut order);
    } else {
        items.sort_by(order);
    }
}

/// Sorts `items` by the key of each. Two items with equal keys keep their
/// order.
pub(crate) fn by_key<T, K: Ord>(items: &mut [T], key: impl Fn(&T) -> K) {
    by(items, |a, b| key(a).cmp(&key(b)));
}

/// [`by`], with one copy of the sort for every type and comparison.
fn shared<T>(items: &mut [T], order: &mut impl FnMut(&T, &T) -> Ordering) {
    let mut from = sorted(items.len(), &mut |a, b| order(&items[a], &items[b]));
    // `from[at]` is the index of the item that belongs at `at`. Each round of
    // the outer loop moves the items of one cycle.
    for start in 0..from.len() {
        let mut at = start;
        loop {
            let next = std::mem::replace(&mut from[at], at);
            if next == start || next == at {
                break;
            }
            items.swap(at, next);
            at = next;
        }
    }
}

/// The indices below `count`, sorted by `order`. The function is not generic,
/// so the package holds one copy of it.
fn sorted(count: usize, order: &mut dyn FnMut(usize, usize) -> Ordering) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..count).collect();
    indices.sort_by(|&a, &b| order(a, b));
    indices
}

#[cfg(test)]
mod tests {
    use super::shared;

    // Few different keys, so most items have an equal: the second number shows
    // whether equal items keep their order.
    #[test]
    fn the_shared_sort_gives_the_order_of_the_standard_sort() {
        let mut state: u32 = 287;
        for count in 0..200 {
            let mut items: Vec<(u32, usize)> = (0..count)
                .map(|index| {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    ((state >> 16) % 7, index)
                })
                .collect();
            let mut expected = items.clone();
            expected.sort_by_key(|item| item.0);
            shared(&mut items, &mut |a, b| a.0.cmp(&b.0));
            assert_eq!(items, expected, "{count} items");
        }
    }
}
