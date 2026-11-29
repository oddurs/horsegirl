---
id: 203
uid: 39c915ed-a36c-41cb-9303-6d913798f12a
title: The layered layout ranks top to bottom on a grid of whole cells
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: medium
surface: none
effort: m
area: layout
related:
- 187
---

## Problem

A flow on a terminal must rank top to bottom: left to right, the boxes of `examples/checkout.horse` alone take 89 of 100 columns, and the picture needs at least 142 (SPIKE-187). The layered layout in `crates/horsegirl-core/src/layout.rs` ranks left to right only, and its gaps are px constants (`NODE_GAP`, `RANK_GAP`, `BEND_GAP`, `GROUP_PAD`, `GROUP_TITLE`, `LABEL_PAD`, `HEAD_LENGTH`). The SPIKE-187 prototype swaps the two axes of the graph and divides by 12 px. That gives a 35-column picture, with three faults:

- The room for the name of a group is on the wrong axis, so a box covers the name (`Services` shows as `S` in `spikes/terminal/pictures/down-12.txt`).
- A gap of less than one cell collapses: `LABEL_PAD` is 11 px and `HEAD_LENGTH` is 8 px, so a label covers an arrow head or the line of another link (6 cells in `down-12`).
- Positions are rounded after the layout, so two lines that the layout keeps apart can share a cell.

## Proposal

Give `layout::layout` a direction (left to right or top to bottom) and a set of spacings, in place of the px constants. Left to right with the current spacings gives the same positions as today. Top to bottom with spacings in whole cells (1 unit = 1 cell) puts the title room of a group at its top and keeps every gap a whole number of cells. The text backend (0063) asks for that layout; the SVG backend keeps its own.

## Acceptance criteria

- [x] `crates/horsegirl-core/tests/layout.positions` does not change: the SVG of every file is byte for byte the same.
- [x] Top to bottom with whole-cell spacings, every box, bend, path point and label centre of `examples/checkout.horse` is a whole number.
- [x] Top to bottom, no box covers the name of a group, and no label covers an arrow head or the line of another link in `examples/checkout.horse` and in the ten files of `spikes/layered-layout/corpus`.
- [x] Top to bottom, `examples/checkout.horse` is at most 40 cells wide, and a test holds it.

## Proposed priority: p2 -> p1 (Oddur Sigurdsson, 2026-11-29)

The text backend 0063 is p1 in v0.2 and cannot fit 100 columns without this layout (SPIKE-187).

## Proposed risk: low -> medium (Oddur Sigurdsson, 2026-11-29)

It changes the signature of layout::layout and every px constant of the layout; the held positions catch a slip, but a review must read each phase.

## Accepted risk: medium (Oddur Sigurdsson, 2026-11-29)

Proposed by Oddur Sigurdsson on 2026-11-29.

## Accepted priority: p1 (Oddur Sigurdsson, 2026-11-29)

Proposed by Oddur Sigurdsson on 2026-11-29.

## 2026-11-29

Criterion 1: scripts/task check exited 0 at 1991090 (491 tests passed, 0 failed). cargo test -p horsegirl-core --test layout: 53 passed. git diff --quiet crates/horsegirl-core/tests/layout.positions: no change. Options::PIXELS keeps every float operation of the old constants (30.max(14) = 30, start + end = 2 * border).

## 2026-11-29

Criterion 2: tests/cells.rs every_position_down_on_cells_is_a_whole_number passed: every box, group, bend, path point and label centre of examples/checkout.horse is whole. Spacing::CELLS has whole spacings, and the layout floors each position at the end. A box of whole size keeps its size, and a whole distance that the phases keep stays at least that distance after the floor.

## 2026-11-29

Criterion 3: tests/cells.rs no_box_covers_a_group_name_and_no_label_covers_a_head_or_a_line_down passed on checkout and the ten corpus files. The test draws each picture on cells and fails on a box cell on a group name cell, or a label cell on any arrow head or on a line cell of another link. Before the change to route::shift it failed: 'checkout: the label "charge" covers the line of another link at (13, 34)'. shift now tries every height inside the box, nearest first, not only 2 units each way; layout.positions did not change. Lines still cross the name of a group (Services reads |ervice|); filed BUG-231.

## 2026-11-29

Criterion 4: tests/cells.rs the_reference_file_down_on_cells_is_at_most_40_columns_wide passed. A drawer copied from spikes/terminal measured checkout at 37 x 68 cells; corpus widths 35 to 96, 10-platform 230.

## 2026-11-29

Review round 1: down on cells, the label of a loop lay across the middle of its box, where the other links leave ('A -> A: retry / A -> B: go'). loops() now moves the label off the middle by half its length and the line space, and the box keeps that room along the rank (Item::margin). to_origin counts label tops down, so no label lies before column 0; before, 'POST /checkout' in examples/checkout.horse started at column -2. cargo test -p horsegirl-core --test cells: 4 passed, with 4 loop fixtures that failed before the change. cargo test --workspace: no failure, layout.positions unchanged. The fan, both-ways and long-group-name faults are filed as BUG-232.

## 2026-11-29

Review round 2: scripts/task check exited 0 with the loop fix: 670 tests run, 670 passed, 1 skipped (the ignored test that main has too). layout.positions unchanged.

## 2026-11-29

Review round 3: down on cells, reach() gave the near end of a loop less than 1 cell off the middle, so the floor put the loop head on the column of the other links. The near end is now at least 1 unit off the middle. New test cells.rs no_arrow_head_of_a_loop_lies_on_the_line_of_another_link_down: before the change it printed 'a loop beside a link back: the head of loop 1 lies on another line at (5, 11)' and 'a loop beside a link down: the head of loop 1 lies on another line at (15, 19)'; after it, cargo test --test cells --test layout printed 5 passed and 53 passed, layout.positions did not change, and the SVG of the first input is byte for byte the same.
