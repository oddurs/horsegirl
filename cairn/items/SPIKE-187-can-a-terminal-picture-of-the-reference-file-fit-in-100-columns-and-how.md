---
id: 187
uid: 3b47e6f7-3bc8-44a5-b49a-2974dd5e7dd7
title: Can a terminal picture of the reference file fit in 100 columns, and how?
type: spike
status: planned
milestone: v0.2
created: 2026-11-28
updated: 2026-11-28
priority: p1
risk: medium
surface: none
effort: s
area: render
---

## Question

The scene is in pixels. The reference SVG is 1125 px wide with 7 ranks. Box widths alone come to about 89 columns, before gaps and labels such as `POST /checkout`. Item 0063 asks for 100 columns. Which of these works: scale the scene, run the layout again on a cell grid, or draw top to bottom?

## Why it matters

0063 (the text backend) cannot be written until this is answered. "A backend reads only the scene" (`scene.rs:3`) may not survive a cell grid.

## Time box

One day.

## Answer

Write the answer here before closing. A spike that closes without one was wasted.

## Acceptance criteria

- [ ] The Answer section states a conclusion and the evidence for it, with the column count each option gives for `examples/checkout.horse`.
- [ ] Follow-up items exist for the work the answer implies, and 0063 is rewritten to match.
