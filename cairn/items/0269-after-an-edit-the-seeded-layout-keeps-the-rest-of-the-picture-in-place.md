---
id: 269
uid: a5eb3590-1a79-4592-b6d0-781fc391e76c
title: After an edit, the seeded layout keeps the rest of the picture in place
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 267
created: 2026-12-01
updated: 2026-12-23
closed_at: 2026-12-23
priority: p2
risk: low
surface: none
area: layout
effort: m
related:
- 75
---

## Problem

After an edit, a seed no longer covers the graph. New things, links and groups have no earlier value, and removed ones leave gaps. The rest of the picture must stay in place.

## Proposal

SPIKE-75 measured this design (Answer, and `spikes/stable-layout/prototype.patch`). This item extends the seeded phases of 0267 to a seed that does not cover the graph. Its output is the **kept picture**. Item 0270 chooses between the kept picture and others.

1. **Rank.** A link between seeded nodes points the way their earlier ranks do; an equal rank leaves the choice to `orient`. Links with a seeded way are oriented first, then the rest in the order of the file, with the loop rule of `orient`. A seeded node keeps its earlier rank unless a predecessor needs a higher one. A new node with a ranked predecessor takes the rank after the highest one. A new node with no ranked predecessor takes the rank before its lowest successor. A connected part with a seeded node keeps its ranks unless a new node needs a rank before 0. A part with no seeded node starts at rank 0.
2. **Order.** A new item's value is the mean of the values of its neighbours in the steps, repeated until no value changes. An item that still has none goes after every seeded item of its rank. A new group's key is the mean value of its items.
3. **Place.** A new item starts at its value from step 2, not at the top of the picture. (Starting it at the top made one recorded edit lift a whole rank by 1040 px.) The rounds run from two starts: every variable pushed down from the starting values where a constraint needs it, and every variable pushed up. The start that leaves fewer seeded items more than half a unit off their earlier centre stays. The count is taken against the top edge of the picture: when a start moves the top edge of the boxes up by `d`, every earlier centre counts as moved up by `d`. A tie keeps the start pushed down. New items keep the wishes of today.

With a `Pin`, the pinned ranks hold, and a new item in a lane goes to the mean of its neighbours inside that lane.

## Acceptance criteria

- [x] A test seeds each version of the 20 recorded edits in `crates/horsegirl-core/tests/edits` with the kept picture before it in its chain. Every one of those pictures, seeded with its own seed, gives an equal `Layout`.
- [x] In that test, the edit `checkout/v1.horse` to `v2.horse` (a label 24 characters wider) changes no rank and no order in px or in cells. In px no thing's centre along its rank changes: the ranks after the wider corridor move right as one block (SPIKE-75: 6 things, 249 px each). In cells only things in the two ranks of the label's link move along their rank: SPIKE-75 found 3.
- [x] In that test, the edit `drizzle/v0.horse` to `v1.horse` makes the px picture at most two slots, 120 px, taller (SPIKE-75: one slot, 2032 to 2092 px; the first prototype grew it to 3072 px).
- [x] On the 20 recorded edits, the kept picture changes rank or order, as `layout::moved` of 0267 judges rank and order, for at most 4 of 543 shared things (SPIKE-75: 2, px and cells).

## Proposed priority: p2 -> p0 (Oddur Sigurdsson, 2026-12-01)

SPIKE-75 split 0076 (p0 in v0.3) into this item; 0076 cannot close without it.

## Proposed risk: low -> high (Oddur Sigurdsson, 2026-12-01)

SPIKE-75: the edit phases change rank, order and place together; the review found one version that lifted a whole rank by 1040 px.

## 2026-12-01

From the review of 0267: with any seed on cells, layout() reads Seed::rooms and the label-room rounds of down_on_cells do not run. A link that is new after an edit has no room entry, so its label gets room 0, even when the fresh layout would give it more. 0269 must decide this: run the rounds for the new links only, or take the room that the fresh rounds give them. Also from 0267: a seed that does not cover the graph now falls back to the rank phase (unless every node has an earlier rank that keeps the links in order), to order::order and to pack. Only the per-item wishes read such a seed. The marker wish inside the earlier group edges (the prototype's Within) was removed from 0267 because only a partial seed needs it; 0269 adds it back with its test.

## 2026-12-22

Built in rank::ways and rank::kept (ranks), seed::values and order::kept (order), and two starts in place::place. Decided for label rooms on cells: only the label of a new link gets more room rounds; an earlier label keeps the room of the seed, so a kept picture holds still. An item with no value goes to the bottom edge of the innermost earlier group around it, not past the whole picture, so that the start pushed down does not stretch the group. The marker wish inside the earlier group edges (Within in the prototype) is not added back: over 2126 pictures (one link taken out of a corpus file and put back, px and cells) it changed none. The second start changed 92 of them and the room for a new label 4; all 2126 held still when seeded with themselves.

## 2026-12-22

Evidence: crates/horsegirl-core/tests/edits.rs, 10 tests. Criteria 1 to 3 also pass on the solver before this change; criterion 4 does not. So each part of the change has its own test, and each of those tests fails with that part turned off.

## 2026-12-23

Second version, after an independent review. (1) A rank could be past the number of nodes and was then dropped, so a kept picture moved when seeded with itself: the bound is now 4 ranks a node and 64, and empty ranks close up only past it. (2) A new source with an earlier and a new target moved its whole part by a rank: ranks now go forward and back until every new node has one. (3) A group went past things that the edit did not touch, because its place in a rank was the mean of all its items: an earlier group now stands where its earlier items do, the marker of a new group stands at the mean of its things, and a new item starts between the two earlier items around it.

## 2026-12-23

Measured on the second version, 72,000 random edits in px, on cells and down in px: no panic, no lost rank, no thing outside its group. In 6 of them the picture seeded with itself was not equal: a path or a group differed, and no box. One new loose thing on each corpus file moves 718 of 10,472 shared things in px, against 2387 for the fresh layout. A new thing in a group that links out of it moves 845 of 3607, against 1435. The kept picture still moves more than the fresh one in 34 of those 262 group edits: 0270 chooses between them.

## 2026-12-23

Third version, after a second review of commit 4ae1da25. (1) A thing that moved into a group took the group past things that the edit did not touch: only the things that were inside the edges of the group now say where it stands. (2) After a large delete, centres further down than the smaller graph can be were dropped, so things changed order. Centres and ranks that are too far apart now close up in their order, and nothing finite is dropped. (3) Many empty ranks were slow, so the bound is now the number of nodes and 64 more. (4) The removal of a link could move a rank through a group on both sides of the other end: a link that has a path in the kept ranks now forces nothing more, and the ranks alone say which links turn. So a kept picture meets its own rules, and no rank moves when it is seeded with itself.

## 2026-12-23

Measured on the third version with the programs of the review. In 122,000 random edits no kept picture seeded with itself moved a rank or a box, and in 8 a path or a group differed. A thing that moves to another group changes the order of an untouched pair in 5 of 37,000 edits (82 before), a new group in 25 (108 before), and a removed link moves no rank (159 of 38,000 before). A group that moves into another group with its things still changes about 650 pairs in 37,000 edits: the things in it count as untouched there.
