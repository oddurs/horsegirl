---
id: 75
uid: d92f1b3c-2eb3-480a-a94c-28c957158808
title: How does a layout stay put across edits?
type: spike
status: doing
milestone: v0.3
assignee: Oddur Sigurdsson
claimed: 2026-12-01
depends_on:
- 32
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

## Question

How does the layered solver use earlier positions so that a small edit moves few nodes, and where do the earlier positions come from?

## Why it matters

Stability is the property no open tool has. The design decides whether a sidecar file exists, which is a contract.

## Time box

Five days.

## Answer

### Conclusion

The layered solver keeps an earlier picture in three places. The rank phase
keeps each earlier rank. The order phase keeps the earlier order of every entry
of a rank, and puts a new entry at the mean of its neighbours. The place phase
starts at the earlier positions and wants them. After an edit, the solver also
draws two other candidates and keeps the one with the lowest
`crossings + 2 × moved`. With no edit it draws only the kept picture, which is
then exactly the earlier picture.

The earlier positions live in the picture, not in git and not in a sidecar
file. `draw` writes the seed into the SVG it draws. A later `draw` reads it
back from that SVG. `diff a b` takes the seed from its picture of `a`, and the
playground keeps the seed in memory. A seed that the solver recomputes from
git does not work: on the 20 recorded edits it moves more things than no seed
(see the evidence).

### What the seed carries

A picture moves no thing when it is seeded with itself only when the seed
carries all of these, for the entries of the graph:

- For each thing: its rank, and its centre along the rank.
- For each bend of a link: its rank, and its centre along the rank.
- For each end of a link at a group: the centre of its port along the rank.
- For each group: its top and bottom edge along the rank.
- On cells: the extra label room that the layout gave each link.
- Every number before the layout rounds it to whole cells.

The solver also has to start the place phase at the seed. It packs the seed
down where a constraint needs that, and it does not start from a packed
picture.

Measured on 250 diagrams with 2824 things (`corpus/horse`,
`spikes/layered-layout/corpus`, `examples`), the picture seeded with itself
and no edit:

| seed | px: things moved | cells: things moved |
| --- | --- | --- |
| centres of things only (SPIKE-18 prototype, 10 diagrams) | 33 of 189 | not measured |
| things, bends, ports, group edges; the place phase starts packed | 24, in 16 diagrams | not measured |
| things, bends, group edges, no ports; the place phase starts at the seed | 80, in 12 diagrams | 87, in 15 diagrams |
| all, read from the picture after it is rounded to cells | (px is not rounded) | 219, in 84 diagrams |
| all, unrounded, without the label rooms | 0 | 6, in 1 diagram (`0181`) |
| all | **0** | **0** |

Every picture was equal to its seed's picture, byte for byte, in px and in
cells, for all 250 diagrams. The "sweep" candidate below fails this run on one
diagram (11 things, crossings 599 to 615). So the no-edit run must use the
kept picture only.

### The cost functions

20 recorded edits, in four chains of five, are in
`crates/horsegirl-core/tests/edits`. Each picture is seeded with the picture
before it in its chain. For each thing that is in both pictures:

- **rank or order**: it changed rank against the rank shift of most things,
  or it changed sides with another such thing of its rank.
- **along**: it moved along its rank against the shift of most things.
- **crossings added**: crossings of the new picture less those of the picture
  before, summed.

The candidates:

- **fresh**: no seed. The layout of today.
- **order**: the kept picture. Seeded things keep rank and order, new things go
  to the mean of their neighbours, and the place phase wants the seed. Of two
  starts, packed down from the seed and packed up from the seed, it keeps the
  one that leaves fewer seeded things off their seed.
- **sweep**: the sweeps, the exchange and the pass search run from the kept
  order, and keep an order only when it has fewer crossings.
- **choice, w**: the lowest of `crossings + w × moved` over order, sweep and
  fresh, where moved counts things with a change of rank or order or a move
  along. Ties go to order.
- **one step**: the seed is the fresh picture of the version before, as a
  solver that reads only the parent commit from git would get it.

| candidate | px: rank or order | px: along | px: crossings added | cells: rank or order | cells: along | cells: crossings added |
| --- | --- | --- | --- | --- | --- | --- |
| fresh | 77 | 184 | +42 | 77 | 208 | +27 |
| order | 2 | 40 | +33 | 2 | 48 | +45 |
| sweep | 20 | 58 | +23 | 20 | 64 | +21 |
| choice, w = 1 | 9 | 43 | +17 | 9 | 53 | +24 |
| choice, w = 2 | **9** | **41** | **+18** | **9** | **53** | **+16** |
| choice, w = 0.5 | 15 | 48 | +12 | 9 | 53 | +24 |
| one step | 89 | 205 | +42 | 89 | 238 | +31 |

543 things are in both pictures over the 20 edits. Choice with w = 2 moves
about a fifth of what fresh moves and adds fewer crossings than fresh. Order
alone moves least, but its crossings add up along a chain: +14 on one edit of
`drizzle`. Every picture of every candidate, seeded with itself, moved nothing.

Per edit, px, as "rank or order, along, crossings added":

| chain | candidate | 1 | 2 | 3 | 4 | 5 |
| --- | --- | --- | --- | --- | --- | --- |
| checkout | fresh | 0, 0, +0 | 0, 0, +0 | 1, 7, +0 | 0, 1, +0 | 0, 2, +0 |
| checkout | choice, w = 2 | 0, 0, +0 | 0, 0, +0 | 0, 0, +0 | 0, 2, +0 | 0, 0, +0 |
| compiler | fresh | 11, 12, -1 | 0, 2, +0 | 1, 3, +0 | 10, 14, +1 | 0, 4, +0 |
| compiler | choice, w = 2 | 0, 0, +0 | 0, 0, +0 | 1, 0, +0 | 0, 1, +1 | 0, 4, +0 |
| drizzle | fresh | 7, 26, +1 | 7, 10, +9 | 23, 28, -4 | 3, 13, +0 | 0, 20, +6 |
| drizzle | choice, w = 2 | 0, 2, +0 | 0, 0, +14 | 0, 0, -1 | 0, 7, +0 | 7, 13, -7 |
| platform | fresh | 0, 0, +0 | 4, 5, -4 | 2, 13, +3 | 8, 23, +35 | 0, 1, -4 |
| platform | choice, w = 2 | 0, 0, +0 | 0, 0, -4 | 0, 11, +7 | 1, 1, +7 | 0, 0, +1 |

The wider label (checkout, edit 2) changes no rank, no order and no position
along a rank with any candidate. It widens one corridor, so the ranks after it
shift right as one block.

Single additions: 100 random edits that add one thing with one link to or
from a random thing. Choice with w = 2, px:

| file | things | edits that move fewer than three others | mean moved | worst |
| --- | --- | --- | --- | --- |
| `corpus/horse/0142.horse` | 46 | 91 (fresh: 31) | 1.8 | 15 |
| `10-platform.horse` | 34 | 81 (fresh: 40) | 1.6 | 13 |

The edits that move more push the things below or above a new box by one
slot. The two starts of the place phase matter: with the start packed down
only, 60 and 69 of 100 edits moved fewer than three. A new box at the nearer
end of its rank, with the start packed down only, gave 62 of 100 on `0142`:
the box then sits at the end and pushes the whole rank.

Time, release build, `corpus/horse/0208.horse` (88 things): fresh 1.2 to 2.6
ms, kept 0.4 to 1.4 ms, sweep 0.7 to 1.5 ms, on a loaded machine. After an
edit the choice draws three candidates, so a seeded draw costs about two fresh
draws. With no edit it costs one kept draw, which is faster than fresh.

### Where positions live

- **Not git.** "one step" seeds each version with the fresh picture of the
  version before it. It moves more than no seed at all (89 and 205 against 77
  and 184), because the picture that a reader saw was itself seeded and is not
  the fresh picture. To get the reader's picture from git, the solver must
  replay every version of the file from its first commit. That fails on a
  shallow clone, which is the default checkout in GitHub Actions, and a
  rebase, a squash or a merge changes the result.
- **Not a sidecar file.** A second file next to each diagram is a new contract,
  and it can drift from the picture that a reader sees.
- **In the picture.** The SVG that `draw` writes holds the seed in a
  `<metadata>` element, keyed by names. A picture and its seed cannot drift
  apart, and a repository that commits no picture needs no seed: the action and
  `diff` have both versions at hand, and the playground holds the last seed in
  memory. A draw seeded with its own picture gives the same bytes, so
  `draw -o x.svg` can read `x.svg` back every time.

The seed is keyed by name: a thing and a group by their names, and a link by
its two names and its place among the links with those two names. So a renamed
thing is a new thing to the seed and loses its place.

### How it was measured

The prototype was a change to `layout.rs`, `layout/order.rs` and
`layout/place.rs`, and a harness that maps the seed by name. The harness binds
each file with the flow lens, in px across and in cells down, without folds.
The prototype is not in the repository: item 0076 builds the real one. The
recorded edits stay, for the tests of 0076.

## Acceptance criteria

- [x] The Answer section states a conclusion and the evidence for it.
- [x] Follow-up items exist for the work the answer implies.
- [x] The answer compares at least two cost functions on 20 recorded edits, by nodes moved and by crossings added.
- [x] A layout seeded with its own picture, with no edit, moves no thing on every corpus diagram, and the answer names what the seed carries to make that true.
- [x] The answer says where positions live: derived from git history, or a committed sidecar.

## 2026-11-25

From the review of SPIKE-18: the prototype seeded with its own picture and no edit moves 33 of 189 things (04-data-pipeline 6, 05-sign-in 2, 07-compiler 6, 08-module-deps 4, 10-platform 15) and crossings go from 80 to 99. The seed held centres of things only, and the bends had none. Measure the no-edit run first: 'cargo run --release -- seed' in spikes/layered-layout prints it. A cost function is not comparable until this run moves nothing.

## 2026-12-01

Criterion 4: the prototype (saved outside the repository) laid out 250 diagrams (corpus/horse 239, spikes/layered-layout/corpus 10, examples 1; 2824 things) with the flow lens in px and in cells, seeded each with its own picture, and got an equal Layout for all 250 in both units: '0 moved in 0 diagrams, 0 pictures not equal, crossings 599 -> 599' (px) and '603 -> 603' (cells). The seed carries rank and centre of each thing, rank and centre of each bend, the port of each end at a group, the edges of each group, the label rooms on cells, all before rounding; the place phase starts at the seed.

## 2026-12-01

Criterion 3: 20 recorded edits (crates/horsegirl-core/tests/edits, four chains of five), each version seeded with the picture before it. Cost functions compared: fresh, order (kept), sweep (crossings-first from the seed), choice of crossings + w x moved for w = 0.5, 1, 2, and one step (git parent). px totals over 543 shared things, rank-or-order / along / crossings added: fresh 77/184/+42, order 2/40/+33, sweep 20/58/+23, choice w=2 9/41/+18, one step 89/205/+42. Cells: fresh 77/208/+27, choice w=2 9/53/+16. Every chained picture of every candidate, seeded with itself, moved nothing.

## 2026-12-01

Decisions: positions live in the picture (an SVG metadata element), not in git and not in a sidecar file; 'one step' from git moves more than no seed. The choice weight is 2 because it gave the fewest along moves in px and the fewest crossings in cells among the weights tried. The place phase tries a start pushed down and a start pushed up and keeps the one that leaves fewer seeded things off their seed; it raised the single additions on 0142 that move fewer than three others from 60 to 91 of 100. Follow-ups: 0076 and 0078 rewritten, 0261 (seed in the SVG) and 0262 (playground) filed. Known limit: a renamed thing loses its place.
