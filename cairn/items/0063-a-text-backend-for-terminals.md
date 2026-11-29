---
id: 63
uid: 370ac248-bc2e-4803-8464-dae807e3f57a
title: A text backend for terminals
type: feature
status: doing
milestone: v0.2
assignee: Oddur Sigurdsson
claimed: 2026-11-29
depends_on:
- 31
- 37
- 187
- 203
created: 2026-11-25
updated: 2026-11-29
priority: p1
risk: high
surface: cli
effort: l
area: render
track:
- pictures
- agent-loop
---

## Problem

An agent answers in text, and a commit message or a code comment cannot hold an SVG.

## Proposal

Draw a flow as text, top to bottom, on a grid of character cells. SPIKE-187 measured `examples/checkout.horse`: left to right it needs at least 142 columns, and a scaled pixel scene overflows every label at 100 columns. Top to bottom it is 35 columns wide and 55 rows high. Nine of the ten files of `spikes/layered-layout/corpus` are 35 to 94 columns wide top to bottom; `10-platform.horse` is 224.

`lens::draw` builds a second scene for the terminal: each name and label is measured as one cell per character, a box is its name plus four cells wide and three cells high, and the layout ranks top to bottom with whole-cell spacings (0203). The text backend reads that scene and nothing else. The SVG keeps its own scene, so the two backends draw the same facts through the same layout, not the same picture. The module comment of `crates/horsegirl-core/src/scene.rs` says so.

The picture is ASCII by default, with an option for box-drawing characters, and a width limit of 100 columns. `spikes/terminal/src/main.rs` holds a prototype of the drawing of boxes, lines, arrow heads and labels on the grid, and the counts of conflicts that the criteria below use.

## Acceptance criteria

- [ ] `horsegirl draw --to text examples/checkout.horse -o -` prints the flow top to bottom, at most 40 columns wide, and a snapshot test holds it.
- [ ] In `examples/checkout.horse` and the ten files of `spikes/layered-layout/corpus`, drawn with a width limit of 300 columns, every name is inside its box with a space at each side, and no label covers a box, a border, an arrow head or the line of another link. A test checks each cell.
- [ ] The text backend reads only the scene: its module uses nothing from `layout`, `lens` or `model`.
- [ ] An option draws with box-drawing characters, and a snapshot holds the reference file in ASCII and in box-drawing characters.
- [ ] A picture wider than its width limit (100 columns, or the number that an option gives) gives no picture and an error that names its width and the limit.
- [ ] Two runs give the same bytes, natively and under `scripts/task test:core`.

## Proposed risk: medium -> high (Oddur Sigurdsson, 2026-11-28)

A terminal grid may need its own layout, which breaks the rule that a backend reads only the scene (SPIKE-187).

## Accepted risk: high (Oddur Sigurdsson, 2026-11-28)

Proposed by Oddur Sigurdsson on 2026-11-28.
