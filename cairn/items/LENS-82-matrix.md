---
id: 82
uid: 630e84c0-26bb-431c-9429-1008553aeeed
title: matrix
type: lens
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 59
- 216
created: 2026-11-25
updated: 2026-12-21
closed_at: 2026-12-21
priority: p1
risk: low
surface: language
effort: s
area: lens
track:
- pictures
---

## The question this picture answers

Every link, with no line to cross.

## Dials

`x: to` · `y: from` · `mark: link`

## Facts it needs

Links.

## Solver

Grid.

## Example

```
show matrix
```

## Acceptance criteria

- [x] The lens draws the example with no overlap.
- [x] `describe` reads the picture back as text.
- [x] Missing facts produce a diagnostic that names them.
- [x] The lens is in the language reference with its dials.

## 2026-12-01

The text backend draws a mark in px geometry today: the grid solver (0216) places in px only, and terminal.rs draws a mark as a filled frame from that px rect. The matrix lens needs a cell-unit mark, sized in Unit::Cells as BOX_HEIGHT_CELLS is for a box, before the terminal draws a matrix.

## 2026-12-21

Evidence: scripts/agent check exited 0 natively and on wasm32-wasip1 (wasm package 324185 B against 327680 B budget, check-playground drew Matrix tab, check-a11y 60 page loads 0 findings, lighthouse 100/100). Criterion 1: tests/matrix.rs the_example_draws_with_no_overlap_and_matches_the_grid_golden (checkout with show matrix: overlaps() empty, 9 marks, matches checkout.grid.json). Criterion 2: describe_reads_the_matrix_back_as_text_and_json and describe_quotes_special_names_in_matrix_text. Criterion 3: a_file_with_no_link_gives_e0301_that_names_the_missing_link and suggest_reports_matrix_as_missing_links_or_drawn. Criterion 4: the_matrix_lens_is_declared_as_dials_and_listed_in_the_reference and site/tests/docs.test.ts draws the docs/lenses.md matrix section.
