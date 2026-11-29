---
id: 203
uid: 39c915ed-a36c-41cb-9303-6d913798f12a
title: The layered layout ranks top to bottom on a grid of whole cells
type: feature
status: planned
milestone: v0.2
created: 2026-11-29
updated: 2026-11-29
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

- [ ] `crates/horsegirl-core/tests/layout.positions` does not change: the SVG of every file is byte for byte the same.
- [ ] Top to bottom with whole-cell spacings, every box, bend, path point and label centre of `examples/checkout.horse` is a whole number.
- [ ] Top to bottom, no box covers the name of a group, and no label covers an arrow head or the line of another link in `examples/checkout.horse` and in the ten files of `spikes/layered-layout/corpus`.
- [ ] Top to bottom, `examples/checkout.horse` is at most 40 cells wide, and a test holds it.

## Proposed priority: p2 -> p1 (Oddur Sigurdsson, 2026-11-29)

The text backend 0063 is p1 in v0.2 and cannot fit 100 columns without this layout (SPIKE-187).

## Proposed risk: low -> medium (Oddur Sigurdsson, 2026-11-29)

It changes the signature of layout::layout and every px constant of the layout; the held positions catch a slip, but a review must read each phase.

## Accepted risk: medium (Oddur Sigurdsson, 2026-11-29)

Proposed by Oddur Sigurdsson on 2026-11-29.

## Accepted priority: p1 (Oddur Sigurdsson, 2026-11-29)

Proposed by Oddur Sigurdsson on 2026-11-29.
