---
id: 248
uid: 20d4f465-1d49-4d5d-a33a-a4e409d35b3a
title: Down on cells, a label has a part of its own line that no other link shares
type: bug
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-11-30
updated: 2026-12-23
closed_at: 2026-12-23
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

- [x] Case 62 above draws down on cells with `skip over` on a part of its line that no other link shares.
- [x] `SHARED_STRETCHES` in `crates/horsegirl-core/tests/cells.rs` is 0, or a lower count with the reason stated.
- [x] `crates/horsegirl-core/tests/layout.positions` does not change.

## 2026-11-30

Owner triage 2026-11-30: moved to v0.3. The terminal picture works, more room does not close this case, and the fix needs a design of its own.

## 2026-11-30

From the review of #175 (BUG-232): when this item lowers SHARED_STRETCHES, also tighten two things in faults of crates/horsegirl-core/tests/cells.rs. (1) A cell that holds the label's own line and another line counts as shared even for a one-cell crossing; count it shared only when a neighbouring cell also holds both lines, and report any other cell as the line of another link. (2) The generated-flow test keeps only line faults; assert that found holds nothing except shared-stretch faults, so arrow-head and group-name faults also fail it. Neither occurs in 3000 flows today.

## 2026-12-23

On cells, a labelled step that is still on a shared line now takes a port of its own: at its box, at the other box, or both, at the height furthest from its other end. A corridor tries at most 8 steps. More room along the rank was not needed.

Evidence:
- Case 62: `skip over` stands in the cell beside the line that only its own link uses (`a_label_between_a_split_and_a_join_is_beside_its_own_line_down`). The label stands beside the line, not across it.
- Generated flows: 0 of 300 (was 9) and 5 of 3000 (was 90) have a label on a shared part. All 5 are flows with a group. No other fault in the 3000.
- `tests/layout.positions` does not change. The WebAssembly package is 294,227 B of 327,680 B.
- Of 251 files drawn as text, `corpus/horse/0102.horse` changes (88x68 to 80x66) and case 62 changes (30 to 34 columns).

The new ports also let a later room round win in `corpus/horse/0092.horse`, at 101 columns, which the text backend refuses. A round now cannot take a picture of 100 columns or less past 100.

`a_new_label_down_on_cells_gets_the_room_it_needs` used `corpus/horse/0060.horse`, whose new label now needs no room. The test uses a flow with a group that still needs room.

The two tighter checks of the review of #175 are in `faults` and the generated test.

## 2026-12-23

Review fixes. A picture with ports that draws past 100 columns, by its boxes, lines or labels, now gives way to the picture with no port. `Seed::no_ports` keeps that picture still when it is seeded. The 100-column cap on the room rounds is gone.

The reviewer's 4256 random files, against `origin/main`: 0 newly past 100 columns, 8 newly inside it, and no layout that moves when seeded with its own seed.

Limits: the layout does not read `--width`, so it holds to the default of 100. A picture past 100 columns is laid out twice. Over the reviewer's files the harness took 18.8 s against 8.4 s for `origin/main`. Two files gain a place where two unrelated links share a line (`c00378`, `c02784`).

This replaces the earlier figure for `corpus/horse/0092.horse`: it now draws with no port.
