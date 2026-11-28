---
id: 186
uid: 05f54834-7c05-41de-8acf-b2838d047184
title: What does the scene hold for steps, lifelines and lanes, and is it one solver or two?
type: spike
status: planned
milestone: v0.2
created: 2026-11-28
updated: 2026-11-28
priority: p0
risk: medium
surface: none
effort: m
area: layout
---

## Question

The scene holds one box per thing and one path per model link (`Placement`, `scene.rs:113-121`). A sequence needs one arrow per step, and a link can repeat. It also needs lifelines and step rows. Lanes need lane bands, and perhaps one box each time a thing appears. What must `Placement` and `Role` gain? Is lanes the layered layout with ranks pinned to the step and the order pinned to the owner, so it reuses `place` and `route`? Is sequence a small solver of its own?

## Why it matters

0056 (the grid solver), LENS-57 (sequence) and LENS-58 (lanes) cannot have exact criteria until this is answered. A change to the scene is a change to the SVG contract.

## Time box

Two days. Hypothesis: two solvers. Lanes reuses the layered phases with pinned ranks and order. Sequence is a column solver with rows, about 300 lines.

## Answer

Write the answer here before closing. A spike that closes without one was wasted.

## Acceptance criteria

- [ ] The Answer section states a conclusion and the evidence for it.
- [ ] The Answer gives the `Placement` and `Role` changes as Rust type sketches.
- [ ] A prototype draws the checkout story in both pictures, and the Answer links the SVGs it made.
- [ ] Follow-up items exist for the work the answer implies, and 0056 is rewritten or split to match.
