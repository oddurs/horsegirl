---
id: 267
uid: c46399b3-1b58-4caf-8e9f-8bc49db49de6
title: The layout reads a seed, and a picture seeded with itself does not move
type: feature
status: backlog
milestone: v0.3
created: 2026-12-01
updated: 2026-12-01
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
- `bends: Vec<Vec<(usize, f64)>>`: for each link, the rank and the centre along the rank of each bend.
- `ports: Vec<[Option<f64>; 2]>`: for each link, the centre along the rank of the port at each end that is a group, in the order of the link's two ends in the graph.
- `groups: Vec<Option<(f64, f64)>>`: the top and the bottom edge along the rank of each group.
- `rooms: Vec<f64>`: on cells, the extra label room of each link that `down_on_cells` settled on. Empty in px.

`layout(graph, options, seed: Option<&Seed>)` replaces the unused `Option<&Layout>`. `Layout` gains `pub seed: Seed`, the seed of its own picture. A seed entry with a number that is not finite, or with a rank past the graph, counts as absent.

This item covers a seed that covers the graph: every entry has an earlier value. Item 0269 covers new and removed entries.

1. **Rank.** Each node keeps its earlier rank. Network simplex does not run.
2. **Order.** Each item has a value: its earlier centre, or, for a marker, the middle of its group's earlier edges. Each group's key is its earlier top edge. Each rank is sorted once with `order::arrange` by these values and keys. No sweep, exchange or pass search runs.
3. **Place.** Each item wants its earlier centre, not rounded. A marker wants the mean of its group, kept between the earlier top edge plus the title room and the earlier bottom edge less the pad. The rounds start from the seed, not from `pack`. Each item starts at its earlier centre, and each group top at its earlier top edge. Each variable is then pushed down only where a constraint needs it (`pack` from these starting values).
4. **Route.** As today. With a seed, the second draw of the sweep order (no groups) does not run. The rounds of `down_on_cells` do not run either; cells use `seed.rooms`.

A lanes picture has a `Pin`: the pinned ranks win over the seed's ranks, and the lanes keep the order of the graph, not of the seed. Inside a lane, the seed's order holds.

## Acceptance criteria

- [ ] `a_layout_seeded_with_its_own_picture_moves_nothing` in `tests/layout.rs` lays out every file of `corpus/horse`, `spikes/layered-layout/corpus` and `examples` with the flow lens, in px and in cells. It seeds each with its own `Layout::seed` and gets an equal `Layout` (SPIKE-75: 250 of 250 in both units).
- [ ] The lanes picture of `examples/checkout.horse`, seeded with itself, gives an equal `Layout`.
- [ ] A seed with a NaN centre or a rank past the graph counts as absent for that entry, and the layout does not panic.
- [ ] With no seed the output equals the unseeded layout: `tests/layout.positions` does not change.

## Proposed priority: p2 -> p0 (Oddur Sigurdsson, 2026-12-01)

SPIKE-75 split 0076 (p0 in v0.3) into this item; 0076 cannot close without it.

## Proposed risk: low -> medium (Oddur Sigurdsson, 2026-12-01)

SPIKE-75: it changes the public layout signature and the place phase start.
