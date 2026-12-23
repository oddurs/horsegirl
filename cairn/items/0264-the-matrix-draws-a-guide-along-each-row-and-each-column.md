---
id: 264
uid: 27de3faf-bf54-481a-85c5-5f52d412bf84
title: The matrix draws a guide along each row and each column
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-12-01
updated: 2026-12-23
closed_at: 2026-12-23
priority: p2
risk: low
surface: svg
area: layout
effort: s
related:
- 82
- 216
---

## Problem

The grid solver (0216) draws the names and the marks, and no line. On `examples/checkout.horse` the grid is 10 rows by 10 columns and about 1260 px wide. A reader must follow a mark by eye across empty space to find its row and its column.

## Proposal

Draw a faint line between each two rows and each two columns, or a band on every second row. Decide whether this is a new scene role or a theme rule. The overlap detector must not report a guide under a mark or a name.

## Acceptance criteria

- [x] The checkout matrix shows a guide for each row and column, and `overlap::overlaps` reports nothing.
- [x] Two runs give the same bytes natively and under `scripts/task test:core`.

## 2026-12-23

Decisions. (1) Lines, not bands: a guide on both sides of each row and each column, n+1 lines each way, through the band of names too, so a name and its cells share one strip. (2) A new scene role, `guide`, not a theme rule: the positions come from the grid solver, and a theme holds colours and a font only. The SVG strokes it with the `line` token. (3) A guide names nothing (`of` is empty) and is first in the scene. (4) The overlap detector does not read guides, as the item asks. tests/grid.rs holds the stronger rule for 300 generated models: no guide comes within 0.5 px of a name, a mark or a cross. (5) The drawn size of the checkout matrix grows from 1262.23 by 377.46 to 1276.23 by 387.64 pixels, because the grid now draws its edges.

## 2026-12-23

Evidence on 2026-12-23: cargo test --workspace exited 0 natively; cargo test -p horsegirl-core --target wasm32-wasip1 exited 0 (grid.rs 10 passed, lens.rs 69 passed, matrix.rs 15 passed), so checkout.grid.json has the same bytes on both targets. tests/matrix.rs holds overlaps == [] on the checkout matrix. webshot of the SVG showed a guide on both sides of all 10 rows and 10 columns.
