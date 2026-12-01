---
id: 82
uid: 630e84c0-26bb-431c-9429-1008553aeeed
title: matrix
type: lens
status: backlog
milestone: v0.3
depends_on:
- 59
- 216
created: 2026-11-25
updated: 2026-12-01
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

- [ ] The lens draws the example with no overlap.
- [ ] `describe` reads the picture back as text.
- [ ] Missing facts produce a diagnostic that names them.
- [ ] The lens is in the language reference with its dials.

## 2026-12-01

The text backend draws a mark in px geometry today: the grid solver (0216) places in px only, and terminal.rs draws a mark as a filled frame from that px rect. The matrix lens needs a cell-unit mark, sized in Unit::Cells as BOX_HEIGHT_CELLS is for a box, before the terminal draws a matrix.
