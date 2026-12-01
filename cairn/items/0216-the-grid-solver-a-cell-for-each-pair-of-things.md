---
id: 216
uid: de0bc68f-c8ae-4e81-a090-42cf7990d825
title: 'The grid solver: a cell for each pair of things'
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 31
- 186
created: 2026-11-29
updated: 2026-12-01
closed_at: 2026-12-01
priority: p2
risk: low
surface: svg
effort: m
area: layout
---

## Problem

The matrix lens (LENS-82) places a mark in a cell for each link, with a row for each source and a column for each target. Item 0056 was the grid solver for sequence, lanes and matrix. SPIKE-186 found that sequence needs a solver of its own and lanes needs the layered layout with pins, so 0056 became the sequence solver, and matrix has no solver.

## Proposal

A grid solver: one row and one column for each thing, in model order, each as wide as the longest name of its axis, and a mark in each cell that a link fills. The scene needs a role for a cell mark and for a header label; decide them when this item starts.

## Acceptance criteria

- [x] `examples/checkout.horse` drawn through the solver gives one mark for each link and `overlap::overlaps(&scene) == []`. A test in `crates/horsegirl-core/tests/lens.rs` holds this.
- [x] Two runs give the same positions, natively and under `scripts/task test:core`.

## Proposed milestone: later -> v0.3 (Oddur Sigurdsson, 2026-11-29)

LENS-82 matrix is in v0.3 and depends on this solver

## Accepted milestone: v0.3 (Oddur Sigurdsson, 2026-11-29)

Proposed by Oddur Sigurdsson on 2026-11-29.

## 2026-12-01

Decisions. (1) Roles: a cell mark is the new role `mark` (of: the two ends, rect: a 12 px square in the cell). A header is the existing role `label` with one name and the facts of its thing, because `label` already means the text of a thing; a backend draws it with no change. Placement gains `headers` (thing and centre, columns first, then rows) and `marks` (one rect for each link, at the index of the link). (2) Every thing of the model is a row and a column, in model order, groups too, and no group box is drawn: lens 82 binds no `inside`. (3) Each column is the widest name plus NAME_PAD on each side; each row is BOX_HEIGHT. Row names stand right-aligned left of the grid, column names in a band above it. (4) The overlap detector holds a mark to the rules of a thing box (Boxes, LinkOnThing, LabelOnThing), so overlaps == [] is a real check on marks and not a role the detector skips. (5) The solver places in px only, as sequence does; no Solver::Grid variant is added, because no lens calls it until LENS-82. (6) Link labels, -x rules and guesses are not drawn: filed as 0263; guide lines filed as 0264.

## 2026-12-01

Evidence: scripts/task test:core exited 0 on 2026-12-01. Natively and in wasm32-wasip1, tests/lens.rs ran 69 passed, 0 failed, including the_checkout_example_draws_as_a_grid_with_one_mark_for_each_link_and_no_overlap (9 marks for 9 links, overlaps == []) and the_grid_solver_gives_the_same_positions_on_each_run (bytes held in tests/checkout.grid.json). tests/grid.rs ran 8 passed on both targets: 300 generated models each for no overlap, mark in the cell of its ends, model order, and two equal runs.
