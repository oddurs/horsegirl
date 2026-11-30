---
id: 248
uid: 20d4f465-1d49-4d5d-a33a-a4e409d35b3a
title: Down on cells, a label has a part of its own line that no other link shares
type: bug
status: backlog
milestone: v0.3
created: 2026-11-30
updated: 2026-11-30
priority: p2
risk: low
surface: none
effort: m
area: layout
related:
- 232
---

## Problem

Down on cells (`Options::CELLS`), two links that leave a box at one port share a line up to their split, and two links that reach a box at one port share a line from their join. A label can then have no part of its line that is its own and as long as the label. The label lies on the shared part, and a reader cannot tell which link it names.

`no_label_covers_the_line_of_another_link_in_300_generated_flows_down` in `crates/horsegirl-core/tests/cells.rs` allows this in `SHARED_STRETCHES` = 9 of its 300 flows. Over 3000 flows of the same generator, 90 have such a label. Case 62 is an example: `N1 -> N2: skip over`, `N1 -> N3: go`, `N4 -> N3: retry`, `N5 -> N4`, `N0 -> N2`. The label `skip over` is 9 cells long, and its own line between the split at `N1` and the join at `N2` is 6 cells long. The placer of `place_label` in `crates/horsegirl-core/src/layout/route.rs` finds every spot `on` a shared part.

More room along the rank does not close it. With 8 rounds of `down_on_cells` and no limit on the width, 52 of the 3000 flows remain, and the pictures are wider.

## Proposal

Down on cells, give a labelled link a port of its own at a box where it would share a port with another link, or move the split or the join so that the part of the line between them is as long as the label and two cells.

## Acceptance criteria

- [ ] Case 62 above draws down on cells with `skip over` on a part of its line that no other link shares.
- [ ] `SHARED_STRETCHES` in `crates/horsegirl-core/tests/cells.rs` is 0, or a lower count with the reason stated.
- [ ] `crates/horsegirl-core/tests/layout.positions` does not change.

## 2026-11-30

Owner triage 2026-11-30: moved to v0.3. The terminal picture works, more room does not close this case, and the fix needs a design of its own.

## 2026-11-30

From the review of #175 (BUG-232): when this item lowers SHARED_STRETCHES, also tighten two things in faults of crates/horsegirl-core/tests/cells.rs. (1) A cell that holds the label's own line and another line counts as shared even for a one-cell crossing; count it shared only when a neighbouring cell also holds both lines, and report any other cell as the line of another link. (2) The generated-flow test keeps only line faults; assert that found holds nothing except shared-stretch faults, so arrow-head and group-name faults also fail it. Neither occurs in 3000 flows today.
