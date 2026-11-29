---
id: 215
uid: 24076a04-4e78-4dd0-873a-b6f5fa49a732
title: The layered layout takes pinned ranks and lanes
type: feature
status: planned
milestone: v0.2
depends_on:
- 33
- 186
created: 2026-11-29
updated: 2026-11-29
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

- [ ] With `pin: None`, `crates/horsegirl-core/tests/layout.positions` is unchanged and every test in `tests/layout.rs` passes.
- [ ] A pinned graph places each node in its pinned rank. A test in `tests/layout.rs` holds ranks that the rank phase would not give.
- [ ] The lanes graph of `examples/checkout.horse` (8 boxes in ranks 0 to 7, 5 lanes) gives lane boxes with one `x` and one width, from top to bottom in the order Apps, Platform, Commerce, Growth, External, although `Events -> Email provider` passes through two lanes. A test holds this.
- [ ] Two runs give the same positions, natively and under `scripts/task test:core`.

## Proposed priority: p2 -> p0 (Oddur Sigurdsson, 2026-11-29)

LENS-58 is p0 and depends on it

## Proposed risk: low -> medium (Oddur Sigurdsson, 2026-11-29)

It changes the layered layout; with pin None the positions must not move

## Accepted risk: medium (Oddur Sigurdsson, 2026-11-29)

Proposed by Oddur Sigurdsson on 2026-11-29.

## Accepted priority: p0 (Oddur Sigurdsson, 2026-11-29)

Proposed by Oddur Sigurdsson on 2026-11-29.
