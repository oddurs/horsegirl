---
id: 267
uid: c46399b3-1b58-4caf-8e9f-8bc49db49de6
title: The layout reads a seed, and a picture seeded with itself does not move
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-12-01
updated: 2026-12-01
closed_at: 2026-12-01
priority: p2
risk: low
surface: none
area: layout
effort: m
related:
- 75
---

## Problem

`layout::layout` takes a seed and ignores it. Item 0076 needs a seed that holds a picture still. SPIKE-75 found which parts of a picture the seed must carry.

## Proposal

SPIKE-75 measured this design: see its Answer. The prototype is `spikes/stable-layout/prototype.patch`, and this body is the specification.

`layout::Seed` holds what an earlier picture says about the entries of a graph, in the indices of that graph. "Along" is the axis along a rank: y for `Direction::Across`, x for `Direction::Down`. Every number is taken after `to_origin` and before the layout rounds to whole cells.

- `nodes: Vec<Option<(usize, f64)>>`: the rank and the centre along the rank of each node.
- `bends: Vec<Option<Vec<(usize, f64)>>>`: for each link, the rank and the centre along the rank of each bend. `None` means no earlier entry for the link; `Some(vec![])` means an earlier link with no bend.
- `ports: Vec<[Option<f64>; 2]>`: for each link, the centre along the rank of the port at each end that is a group, in the order of the link's two ends in the graph.
- `groups: Vec<Option<(f64, f64)>>`: the top and the bottom edge along the rank of each group.
- `rooms: Vec<f64>`: on cells, the extra label room of each link that `down_on_cells` settled on. Empty in px.
- `complete: bool`: true when the earlier picture had exactly the entries of this graph, no more and no fewer. `Layout::seed` sets it. 0268 sets it when no name is new and none is gone. 0270 draws the kept picture alone only when it is true.

`layout(graph, options, seed: Option<&Seed>)` replaces the unused `Option<&Layout>`. `Layout` gains `pub seed: Seed`, the seed of its own picture. A seed entry with a number that is not finite, or with a rank past the graph, counts as absent.

This item covers a seed that covers the graph: every entry has an earlier value. Item 0269 covers new and removed entries.

1. **Rank.** Each node keeps its earlier rank. Network simplex does not run.
2. **Order.** Each item has a value: its earlier centre, or, for a marker, the middle of its group's earlier edges. Each group's key is its earlier top edge. Each rank is sorted once with `order::arrange` by these values and keys. No sweep, exchange or pass search runs.
3. **Place.** Each item wants its earlier centre, not rounded. A marker wants the mean of its group, kept between the earlier top edge plus the title room and the earlier bottom edge less the pad. The rounds start from the seed, not from `pack`. Each item starts at its earlier centre, and each group top at its earlier top edge. Each variable is then pushed down only where a constraint needs it (`pack` from these starting values).
4. **Route.** As today. With a seed, the second draw of the sweep order (no groups) does not run. The rounds of `down_on_cells` do not run either; cells use `seed.rooms`.

### Moved

0269, 0270, 0076 and 0078 count moved things with one rule. This item adds it as `layout::moved(before: &Layout, after: &Layout, pairs: &[(usize, usize)], direction) -> usize`, where `pairs` names each thing of both pictures by its index in each. A shared thing is **moved** when any of these is true:

- Its rank shift differs from the most common rank shift of the shared things.
- Its shift along the rank, rounded to the nearest half unit, differs from the most common rounded shift. A tie between two shifts goes to the smaller size, then to the larger value.
- Another shared thing that had the same rank before and has the same rank now is on the other side of it along the rank.

Along the rank means y across and x down. A move across the ranks, such as the ranks after a wider corridor moving right as one block, is not counted. The test files also report a raw count with no alignment: things whose centre moved more than half their box in either axis.

A lanes picture has a `Pin`: the pinned ranks win over the seed's ranks, and the lanes keep the order of the graph, not of the seed. Inside a lane, the seed's order holds.

## Acceptance criteria

- [x] `a_layout_seeded_with_its_own_picture_moves_nothing` in `tests/layout.rs` lays out every file of `corpus/horse`, `spikes/layered-layout/corpus` and `examples` with the flow lens, in px and in cells. It seeds each with its own `Layout::seed` and gets an equal `Layout` (SPIKE-75: 250 of 250 in both units).
- [x] The lanes picture of `examples/checkout.horse`, seeded with itself, gives an equal `Layout`.
- [x] A seed with a NaN centre or a rank past the graph counts as absent for that entry, and the layout does not panic.
- [x] With no seed the output equals the unseeded layout: `tests/layout.positions` does not change.
- [x] Unit tests of `moved`: a uniform rank shift gives 0, a uniform shift along the rank gives 0, two things that change sides give 2, and a shift of 0.2 units gives 0.

## Proposed priority: p2 -> p0 (Oddur Sigurdsson, 2026-12-01)

SPIKE-75 split 0076 (p0 in v0.3) into this item; 0076 cannot close without it.

## Proposed risk: low -> medium (Oddur Sigurdsson, 2026-12-01)

SPIKE-75: it changes the public layout signature and the place phase start.

## 2026-12-01

Decisions (owner delegated them). 1) Rank: the earlier ranks are used only when every node has a valid earlier rank and those ranks keep in order every pair that orient orders. Otherwise rank::rank runs, so a seed from elsewhere cannot give a link with no path. orient still runs with the file-order loop rule: for a seed of the picture itself it gives the same turns as the prototype's seeded-way rule, which belongs to 0269. 2) Order and the seeded start of the place phase run only when the seed covers the net: every node, bend and port has an earlier centre, and every group with a node has earlier edges. Otherwise order::order and pack run as with no seed, and only the per-item wishes read the seed. 0269 replaces these two fallbacks with the neighbour-mean rules. 3) The seed is captured from the centres of the place phase less the to_origin shift, with each rank read from the net. The prototype read box centres, guessed the rank of a bend from the nearest column, and took a port from the end of the drawn path; the production capture takes the centre of the port item, as the spec says. 4) Layout::seed is a field, so Layout equality covers the seed too; complete is true for the seed of a picture of the graph itself, the empty graph included. 5) A bend entry matches the bend of the same rank, not of the same index. 6) A non-finite room counts as 0; a cells seed with fewer rooms than links pads with 0; down in px keeps rooms empty. 7) The 250-file test reads files at run time, and the WebAssembly runner gets no directory, so it is native only; a second test runs the same check on the eleven diagrams that tests/layout.rs includes, on every target.

## 2026-12-01

Evidence, commit 0262260. scripts/task test:core passed natively and in wasm32-wasip1 (exit 0, 50 test binaries ok). 1) a_layout_seeded_with_its_own_picture_moves_nothing lays out 250 files (corpus/horse 239, spikes/layered-layout/corpus 10, examples 1) with the flow lens in px and cells and asserts an equal Layout, the seed included: passes. It is native only, because the wasm runner gets no directory; the_diagrams_of_this_file_seeded_with_themselves_move_nothing runs the same check on 11 diagrams in wasm too. 2) the_lanes_of_checkout_seeded_with_themselves_move_nothing passes. 3) a_seed_entry_that_is_not_finite_or_past_the_graph_counts_as_absent (NaN, infinity and rank = node count, for nodes, bends, ports, groups and rooms, px and cells, equal to the seed without the entry) and a_seed_from_elsewhere_does_not_panic pass. 4) tests/layout.positions and every golden file are unchanged; the_same_input_gives_the_same_positions_on_every_run passes. 5) seed::tests: uniform rank shift 0, uniform along shift 0, two things that change sides 2, a 0.2 shift 0, plus down-is-x and the tie rule. Ablations, each run against the new tests and then reverted: seed ignored (the code before this change) fails a_seed_keeps_ranks_and_an_order...; no label rooms fails 3 cells files (0044, 0102, 0181); a packed start of the place phase fails 11 diagrams and more in px and cells; no ports fails many files (0182 px: 18 moved). The self-seeded tests pass trivially when the seed is ignored, so the ablations, not the old code, show what they hold.

## 2026-12-01

Correction to the evidence note: the packed-start ablation failed one of the eleven included diagrams (2 moved in px and in cells) and corpus files such as 0014, 0035, 0050, 0054, 0063, 0066 and 0102, not '11 diagrams'.

## 2026-12-01

Review fixes, commit fc01ddb. 1) route::trunks keyed trunks by y.to_bits(); a negative height sorted after the positive ones and in reverse, so a kept picture above 0 routed differently from the same picture moved down (0088, 0096 in px, up to 6 px). The key now keeps the numeric order (route::in_order). The capture still subtracts the to_origin shift, as the spec says; the root cause was the key, not the shift. 2) New test a_picture_kept_from_a_mirrored_seed_holds_still: on all 250 files in px and cells, a mirrored seed must stand every rank the other way up, and the kept picture seeded with its own seed must be equal. It failed on 0088 and 0096 before the fix, and it fails with the seed ignored. 3) Seed ranks are bounded by the ranks of the net, not the node count (test a_pin_with_more_ranks_than_nodes_keeps_the_order_of_its_seed fails with the old bound). 4) A centre or edge with |value| > reach is absent, where reach is twice the sum over items of their size plus the largest gap, plus group widths and label sizes; a room is absent outside [0, ROOM_ROUNDS x ceil(label width / 2)]. 5) moved has a test for one thing jumping past a still thing (2, and 1 without the swap rule). Wish::Within and the seed.is_none() guard on the second draw were removed: only a partial seed reaches them, and 0269 defines that. 6) The corpus tests report moved and raw counts. Ablations after the fix, each failing a new test: seed ignored (3 tests), node-count rank bound, no centre bound, no room bound, no swap rule, plain-bits trunk key. scripts/task fmt, lint and test:core (native and wasm) exit 0; no golden changed.
