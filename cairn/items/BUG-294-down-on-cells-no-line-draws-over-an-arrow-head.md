---
id: 294
uid: df7f061f-9e95-4974-a353-1d5d590a64b0
title: Down on cells, no line draws over an arrow head
type: bug
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-12-23
updated: 2026-12-23
closed_at: 2026-12-23
priority: p2
risk: low
surface: none
area: layout
effort: m
related:
- 234
- 248
---

## Problem

Down on cells, the text backend can draw a later line over the cell of an arrow head. The head is then gone, and a reader cannot tell which way the link goes. `Grid::line` in `crates/horsegirl-core/src/terminal.rs` writes a line over the `Cell::Char` of an earlier head.

SPIKE-234 found these places in `spikes/layered-layout/corpus`, as (column, row) of `horsegirl draw --to text`:

- `05-sign-in`: (28, 46) `Wrong password -> Too many tries`; (29, 66) `Enter code -> Code expired`; (46, 66) `Lock account` and `Reset password -> Email owner`.
- `07-compiler`: (59, 25) `Tree -> Formatter`; (15, 54) the two links to `Fixes`.
- `09-incident`: (60, 74) `Unknown -> Pull in experts`; (20, 87) the three links to `Verify recovery`.

## Proposal

The route phase keeps the cell of each head free of the lines that do not end there. A head drawn on top of a passing line is not enough: the passing line then reads as if it ends at that box.

## Acceptance criteria

- [x] Each place in the list above shows an arrow head in the terminal picture.
- [x] A test in `crates/horsegirl-core/tests/cells.rs` finds no head, of any link, on the line of a link that does not end in that cell, in the diagrams of the spike.
- [x] `crates/horsegirl-core/tests/layout.positions` does not change.

## 2026-12-23

The cause at each listed place is one: a link that the layout turns round starts on the side of a box where another link has its head, and both used the middle of the box. The route phase now moves those heads to a column of their own, on cells only. Watched: the new test in cells.rs failed with 21 faults before and passes after; `draw --to text` of 05, 07 and 09 shows a head at each listed place; layout.positions is unchanged. Over 3000 generated flows, heads on another line fall from 1420 (641 flows) to 1; one flow loses the free row for a group name.
