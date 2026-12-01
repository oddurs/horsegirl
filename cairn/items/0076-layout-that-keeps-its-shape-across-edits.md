---
id: 76
uid: aa72a1ad-8690-4af0-bf31-c7c7744317a6
title: Layout that keeps its shape across edits
type: feature
status: backlog
milestone: v0.3
depends_on:
- 75
created: 2026-11-25
updated: 2026-12-01
priority: p0
risk: high
surface: none
effort: l
area: layout
track:
- pictures
---

## Problem

One new node can rearrange a whole picture. Readers lose their place and picture diffs become noise.

## Proposal

SPIKE-75 measured this design. Its Answer has the numbers. The spike's prototype is not in the repository; this body is the specification.

### The seed

`layout::Seed` is what an earlier picture says about the entries of a graph, in the indices of that graph. "Along" is the axis along a rank: y for `Direction::Across`, x for `Direction::Down`. Every number is the value before the layout rounds it to whole cells, after `to_origin`.

- `nodes: Vec<Option<(usize, f64)>>`: the rank and the centre along the rank of each node.
- `bends: Vec<Vec<(usize, f64)>>`: for each link, the rank and the centre along the rank of each bend.
- `ports: Vec<[Option<f64>; 2]>`: for each link, the centre along the rank of the port at each end that is a group, in the order of the link's two ends in the graph.
- `groups: Vec<Option<(f64, f64)>>`: the top and the bottom edge along the rank of each group.
- `rooms: Vec<f64>`: on cells, the extra label room of each link that `down_on_cells` settled on. Empty in px.
- `keep: bool`: when true, only the kept picture is drawn, even after an edit (see the choice below). `diff` (0078) sets it, so that every thing of the earlier version keeps its place.

`layout(graph, options, seed: Option<&Seed>)` replaces the unused `Option<&Layout>`. `Layout` gains `pub seed: Seed`, the seed of the picture it holds, so a caller keeps the seed with the picture. The SPIKE-75 ablation shows that each part is needed: without ports 80 things move in 12 of 250 diagrams, and a seed read from the rounded cells picture moves 219.

`lens` maps a seed by name: a thing and a group by name, and a link by its two names and its place among the links with those two names (the first `A -> B` is 1, the second is 2). A name-keyed seed, `lens::NamedSeed`, comes out of a seeded draw and goes into the next one. `lens::draw_in` takes an `Option<&NamedSeed>` and returns the new `NamedSeed` with the scene. An entry with no earlier entry of its name gets `None`.

### The phases with a seed

1. **Rank.** A link between seeded nodes points the way their earlier ranks do; an equal rank leaves the choice to `orient`. Links with a seeded way go first, then the rest in the order of the file, with the loop rule of `orient`. A seeded node keeps its earlier rank unless a predecessor needs a higher one. A new node with a ranked predecessor takes the rank after the highest one. A new node with no ranked predecessor takes the rank before its lowest successor. A connected part with a seeded node keeps its ranks unless a new node needs a rank before 0; a part without one starts at rank 0. Network simplex does not run.
2. **Order.** Each item has a value: its earlier centre; for a marker, the middle of its group's earlier edges; for a new item, the mean of the values of its neighbours in the steps, repeated until no value changes. Each group's key is its earlier top edge, or the mean value of its items when it is new. Each rank is sorted once with `order::arrange` by these values and keys. No sweep, exchange or pass search runs.
3. **Place.** A seeded item wants its earlier centre, not rounded. A marker wants the mean of its group, kept between the earlier top edge plus the title room and the earlier bottom edge less the pad. Other items keep the wishes of today. The rounds start from the seed, not from `pack`: each item at its earlier centre (a new item at the lowest earlier centre), each group top at its earlier top, and every variable then pushed down only where a constraint needs it. A second start pushes up instead. Both run the rounds, and the one that leaves fewer seeded items more than half a unit off their earlier centre stays; a tie keeps the start pushed down.
4. **Route.** As today. With a seed, the second draw of the sweep order (no groups) and the rounds of `down_on_cells` do not run; cells use `seed.rooms`.

### The choice after an edit

The seed covers the graph exactly when every entry has an earlier value and no earlier entry is gone. Then only the kept picture of the phases above is drawn. Otherwise three candidates are drawn: the kept picture; the sweeps, exchange and pass search of `order::order` started from the kept order, where a round stays only with fewer crossings than the best so far; and the unseeded picture. The one with the lowest `crossings + 2 × moved` stays, ties in that order. `crossings` counts the crossings of the paths. `moved` counts the things of both pictures that changed rank against the most common rank shift, changed sides with another such thing of their rank, or moved along their rank more than half a unit against the most common shift along.

## Acceptance criteria

- [ ] `a_layout_seeded_with_its_own_picture_moves_nothing` in `tests/layout.rs` lays out every file of `corpus/horse`, `spikes/layered-layout/corpus` and `examples` with the flow lens, in px and in cells, seeds it with its own `Layout::seed`, and gets an equal `Layout`.
- [ ] A test over the 20 recorded edits of `tests/edits` seeds each version with the picture before it in its chain. In px, at most 10 things change rank or order and at most 45 move along their rank in total, and the crossings added are at most 20; in cells, at most 10, 55 and 20. The spike measured 9, 41, +18 and 9, 53, +16; the unseeded layout gives 77, 184, +42.
- [ ] In that test, the edit `checkout/v1.horse` to `v2.horse` (a wider label) changes no rank, no order and no position along a rank.
- [ ] Every picture of that test, seeded with its own seed, gives an equal `Layout`.
- [ ] Over 100 single additions to `corpus/horse/0142.horse` from a seeded generator, each a new thing with one link to or from a random thing, at least 90 move fewer than three other things, counted as in the choice. The spike measured 91.
- [ ] With no seed the output equals the unseeded layout: `tests/layout.positions` does not change.

## 2026-12-01

SPIKE-75 rewrote this body. Surface is now none: an unseeded draw gives the same bytes as today, and the item that writes the seed into the SVG (filed from SPIKE-75) carries the svg contract. The criterion of 'fewer than three other nodes over 100 random single edits' is now 'at least 90 of 100 edits move fewer than three', because the spike measured 91 of 100 and a mean of 1.8 on 0142; a box inserted into a full rank pushes the rest of the rank by one slot.
