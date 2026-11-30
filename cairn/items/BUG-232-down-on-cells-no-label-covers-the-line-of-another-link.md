---
id: 232
uid: b9a0f718-9b55-43c8-81cd-dbc70e8b1b7b
title: Down on cells, no label covers the line of another link
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-11-30
closed_at: 2026-11-30
priority: p2
risk: low
surface: none
effort: m
area: layout
related:
- 203
- 231
- 176
- 63
---

## Problem

Top to bottom on cells (`Options::CELLS`, item 0203), a label lies along its line, so it is many cells long along the rank and one cell high. The place phase keeps room along the rank for the boxes only. The lanes of `lanes` in `crates/horsegirl-core/src/layout/route.rs` stay inside the box, and `place_label` finds no part of the path that is the label's own. So a label covers the line of another link. Left to right, a label is short along the rank, and the same inputs in px have no such fault.

The test drawer of `crates/horsegirl-core/tests/cells.rs` finds these faults:

- `a -> b, c, d, e: fan out label` / `b, c, d, e -> f: back in` / `a -> f: skip over`: the four `fan out label` labels and `skip over` sit on the one trunk from `a`. The drawer reports 20 faults.
- `A -> B: one` / `B -> A: two` / `A -> B: three`: `one, three` covers the line of `B -> A`. The two lanes are 2 cells apart, and the label is 10 cells long.
- `A very long group name indeed { X }` / `X -> Y: go` / `Y -> X: back`: `back` covers the line of `X -> Y`, which is 2 cells away.

Over 300 random flows, a review of 0203 found a label on another link's line in 173 down on cells, and in 76 across on cells. Item 0203 fixed the label of a loop only: it now keeps off the middle of its box.

## Proposal

Down, keep room along the rank for each label: let the place phase spread the items of a rank so that each label of a fan has a part of its line of its own, and let `lanes` part two links between the same boxes by the length of the label, with the box as wide as the lanes need.

## Acceptance criteria

- [x] The three inputs above are in the fixtures of `no_box_covers_a_group_name_and_no_label_covers_a_head_or_a_line_down` in `crates/horsegirl-core/tests/cells.rs`, and the test passes.
- [x] A test over at least 300 generated flows down on cells finds no label on the line of another link, or states the count it allows and why.
- [x] `crates/horsegirl-core/tests/layout.positions` does not change.

## 2026-11-29

PR #155 (0063, review round 1) lets a label on cells move along the rank off the middle of its line, to the cell beside it. The second and third inputs above now draw with no label on another line: 'one, three ||two' and 'go ||back'. The fan-out input is not checked.

## 2026-11-29

PR #155 (0063, review round 2): on cells each end of a labelled step keeps room along the rank for half the label (label_rooms in layout.rs), an end of a lane keeps room for the whole label, and place_label tries places beside the line at each place on a level line. With the round 2 review generator: 3000 flows, a label on another link's line that is not on its own line went from 366 to 0; 20000 flows, 3 remain (cases 9717, 14099, 19226 of that generator). About 2% of flows have a label on a line that its own link shares with another link. This item does not close: its criteria name tests/cells.rs fixtures and a generated-flow test in the repository.

## 2026-11-29

PR #155 (0063, review round 3): down_on_cells lays a flow on cells out again with more room for each label that lies on another link's line. Generated flows, 12000: 272 had such a label before, 79 after, and all 79 lie on a stretch of their own line that another link shares (a join or a split too close to the label). That case needs taller corridors, not more room along the rank.

## 2026-11-30

Added the three inputs as LABELS to no_box_covers_a_group_name_and_no_label_covers_a_head_or_a_line_down in tests/cells.rs (the renamed every_group_name_has_room_... test). cargo test -p horsegirl-core --test cells: 6 passed. The same file on e5b2f1f^ (before #155) fails: the fan gives the 20 faults the item names, 'one, three' and 'two' cover each other's lines, 'back' covers X -> Y.

## 2026-11-30

no_label_covers_the_line_of_another_link_in_300_generated_flows_down: 300 flows from a fixed seed. It allows 0 labels on a line that is not its own, and at most SHARED_STRETCHES = 9 flows with a label on a part of its own line that another link shares (split or join at one port). It passes; with the bound at 8 it fails with '9 flows have a label on a shared part of its own line'. Over 3000 flows: 90 flows, all with every faulty cell on the label's own line. Tried: widening tracks for shared labels (90 -> 88), 8 room rounds with no width cap (90 -> 52); kept neither. The rest is BUG-248.

## 2026-11-30

git diff main -- crates/horsegirl-core/tests/layout.positions is empty; no layout source changed.

## 2026-11-30

2026-11-30 on the rebased branch: scripts/task check exited 0 (775 tests run, 775 passed, 1 skipped). no_box_covers_a_group_name_and_no_label_covers_a_head_or_a_line_down passed with the three inputs in its fixtures. no_label_covers_the_line_of_another_link_in_300_generated_flows_down passed: it allows 0 labels on the line of another link, and at most SHARED_STRETCHES = 9 flows with a label on a shared part of its own line, the case BUG-248 holds. git diff origin/main -- crates/horsegirl-core/tests/layout.positions prints nothing.
