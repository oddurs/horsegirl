---
id: 215
uid: 24076a04-4e78-4dd0-873a-b6f5fa49a732
title: The layered layout takes pinned ranks and lanes
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 33
- 186
created: 2026-11-29
updated: 2026-11-29
closed_at: 2026-11-29
priority: p0
risk: medium
surface: none
effort: m
area: layout
---

## Problem

The layered layout ranks each node by its links, and the order phase moves groups to cross few links and to keep links out of groups. Lanes needs the rank of each box fixed by its step, and one band for each owner, in a fixed order, across every rank. SPIKE-186 showed that the order, place and route phases do this with three guards, and that the rank phase is skipped (`spikes/scene-for-stories/build.rs`, `PATCH`, eight replacements).

## Proposal

`Graph` gains `pin: Option<Pin>`, with `Pin { ranks: Vec<usize> }`. For a pinned graph:

- the rank phase does not run, and node `i` has rank `ranks[i]`;
- every top-level group spans every rank, so each lane box is as wide as the picture;
- the groups keep the order of `Graph::groups` in every rank: `group_keys` returns that order, and `untangle` and `keep_out` do not run.

Every link of a pinned graph goes to a higher rank or is a link from a node to itself. Lanes with one box for each step meets this.

## Acceptance criteria

- [x] With `pin: None`, `crates/horsegirl-core/tests/layout.positions` is unchanged and every test in `tests/layout.rs` passes.
- [x] A pinned graph places each node in its pinned rank. A test in `tests/layout.rs` holds ranks that the rank phase would not give.
- [x] The lanes graph of `examples/checkout.horse` (8 boxes in ranks 0 to 7, 5 lanes) gives lane boxes with one `x` and one width, from top to bottom in the order Apps, Platform, Commerce, Growth, External, although `Events -> Email provider` passes through two lanes. A test holds this.
- [x] Two runs give the same positions, natively and under `scripts/task test:core`.

## Proposed priority: p2 -> p0 (Oddur Sigurdsson, 2026-11-29)

LENS-58 is p0 and depends on it

## Proposed risk: low -> medium (Oddur Sigurdsson, 2026-11-29)

It changes the layered layout; with pin None the positions must not move

## Accepted risk: medium (Oddur Sigurdsson, 2026-11-29)

Proposed by Oddur Sigurdsson on 2026-11-29.

## Accepted priority: p0 (Oddur Sigurdsson, 2026-11-29)

Proposed by Oddur Sigurdsson on 2026-11-29.

## 2026-11-29

Criterion 1: with pin None, cargo test -p horsegirl-core --test layout printed 51 passed, 1 ignored (the timing measure), and git diff on crates/horsegirl-core/tests/layout.positions is empty. scripts/task check exited 0.

## 2026-11-29

Criterion 2: a_pinned_graph_places_each_node_in_its_pinned_rank passes: the rank phase gives [0, 1, 0], the pin [2, 5, 3] gives picture.ranks [2, 5, 3] and the boxes stand left to right in that order.

## 2026-11-29

Criterion 3: the_lanes_of_checkout_span_the_picture_in_the_order_of_the_story passes: 8 boxes in ranks 0-7, 5 lanes, each lane x 0 and width 1274.38, top to bottom Apps, Platform, Commerce, Growth, External. With the early return in order removed the order assertion failed; with the span of every rank removed the widths differed ((235.46, 941.45) against (0, 111.78)). The layout drawn as an SVG and looked at with webshot.

## 2026-11-29

Criterion 4: a_pinned_graph_gives_the_same_positions_on_two_runs passes natively and in wasm32-wasip1 under scripts/task test:core (exit 0).

## 2026-11-29

Review round 1: a pinned graph widened a top-level group with no node to every rank, so the group got a box, and an empty pinned graph panicked in add_markers. build() now widens only a span that is set. New tests a_pinned_lane_that_holds_no_node_has_no_box and a_pinned_graph_with_no_node_lays_out_an_empty_lane fail without the fix (2 failed) and pass with it; cargo test --test layout: 53 passed, 1 ignored; scripts/task check exit 0.
