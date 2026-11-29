---
id: 168
uid: 8fef6d5c-d55c-4ca8-ba13-4d87d17772f5
title: Fewer crossings between ranks never give more crossings in the drawing
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-26
updated: 2026-11-29
closed_at: 2026-11-29
priority: p2
risk: low
surface: none
area: layout
effort: m
related:
- 122
- 166
---

## Problem

`untangle` in `crates/horsegirl-core/src/layout/order.rs` (item 0122) exchanges neighbouring entries of a rank until no exchange removes a crossing. It counts the crossings of straight steps between ranks. The drawing routes a link through dummy points and tracks, so the drawing can have more crossings than the order phase counts. On some graphs with no group and no label, `untangle` lowers the count of the order phase and raises the count of the drawing.

The review of pull request 67 found this graph. It has 18 nodes and no group. The widths are [110, 40, 40, 120, 100, 50, 40, 150, 140, 110, 120, 120, 140, 120, 110, 70, 60, 110] and every height is 36. The links are (5,15), (9,14), (6,8), (11,8), (4,9), (11,10), (6,17), (3,9), (13,16), (9,2), (2,8), (6,4), (4,2), (13,3), (11,12), (17,5), (0,8), (6,17), (13,2), (4,14), (10,17), (12,0), (16,12), (9,4).

- The drawing has 8 crossings on `main` before 0122 and 11 after it.
- With the call to `untangle` turned off, the drawing has 8.
- The order phase counts 8 before `untangle` and 7 after it.

On 2000 generated graphs with no group and no label (seed 5, up to 51 nodes, up to 3 links per node), 92 graphs draw more crossings than before 0122, and 41 of them by 5 or more. The worst goes from 604 to 646. The total falls from 187426 to 173280.

Item 0166 owns the rise on graphs with groups. This item owns the graphs with no group.

## Acceptance criteria

- [x] The graph above draws with 8 crossings or fewer, and a test in `crates/horsegirl-core/tests/layout.rs` holds that number.
- [x] On the 2000 generated graphs above, no graph draws more than a stated number of crossings above its count with `untangle` turned off, and the item states the number.
- [x] The total on those 2000 graphs stays at 173280 or below.
- [x] No number in `the_crossings_of_each_corpus_diagram_do_not_rise` rises.

## 2026-11-29

Fix: with no group, lay_out in crates/horsegirl-core/src/layout.rs draws the best order of the sweeps as well as the order after untangle, when the two differ, and keeps the picture with fewer drawn crossings (a tie keeps the untangled one). Graphs with groups are unchanged: a pass through a group must be weighed first, item 0166. Cost: on the 2000 seed-5 graphs below, layout time in a release build went from 1.80 s to 2.42 s in total.

## 2026-11-29

Criterion 1: the new test the_exchange_of_neighbours_does_not_add_crossings_to_a_graph_with_no_group in tests/layout.rs asserts 8 or fewer. With the src change stashed it failed with '11 crossings'; with the change and the bound set to 0 as a probe it printed '8 crossings'; with the bound 8, cargo test --release -p horsegirl-core --test layout: 43 passed, 1 ignored.

## 2026-11-29

Criteria 2 and 3. The generator of the review is not in the repository, so I rebuilt it from its words: sequence(5) of tests/layout.rs, count = 1 + next(51), widths 40 + 10 * next(12), height 36, next(3 * count) links of (next(count), next(count)), no group, no label, 2000 graphs. Main at be97dc0 gives 170843 drawn crossings in total (the review's 173280 came from an older main and maybe another reading of its words). With untangle turned off (a temporary env switch, not committed): 182385, and 122 graphs drew more crossings with untangle than without, the worst graph 246 by 34. With this change: 170040 in total, and 0 graphs draw more than with untangle turned off. The stated number is 0: the change keeps the picture with fewer crossings of the two orders, so no graph can be above its count without untangle. With labels on a quarter of the links (next(4) == 0) the same holds: 181139 against 181933 on main and 194295 with untangle off, 0 graphs above untangle off.

## 2026-11-29

Criterion 4: the_crossings_of_each_corpus_diagram_do_not_rise passes unchanged with [0, 0, 0, 1, 0, 0, 4, 1, 11, 0, 18]. tests/layout.positions is unchanged: every corpus diagram but checkout has groups, and on checkout the change keeps the same picture.

## 2026-11-29

Correction to the note on criterion 4: 03-order-states, 05-sign-in, 08-module-deps and 09-incident have no group, so the change does draw the second order for them. On each the untangled picture has no more crossings than the order of the sweeps, so it stays, and tests/layout.positions does not change.

## 2026-11-29

scripts/task check exited 0 on the commit 3e9d09a (format, lint, the full suite natively and in WebAssembly, the site build).

## 2026-11-29

Criterion 3 reads 173280, a total the review took on an older main with its own generator. On the rebuilt generator the change gives 170040, below both 173280 and the 170843 of the current main.

## 2026-11-29

Picture checked: a .horse file with the 18-node graph's links drew with horsegirl draw -o into the scratch folder, before and after, and webshot showed both; horsegirl describe printed 20 crossings on main and 17 with the change.
