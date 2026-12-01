---
id: 264
uid: 27de3faf-bf54-481a-85c5-5f52d412bf84
title: The matrix draws a guide along each row and each column
type: feature
status: backlog
milestone: v0.3
created: 2026-12-01
updated: 2026-12-01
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

- [ ] The checkout matrix shows a guide for each row and column, and `overlap::overlaps` reports nothing.
- [ ] Two runs give the same bytes natively and under `scripts/task test:core`.
