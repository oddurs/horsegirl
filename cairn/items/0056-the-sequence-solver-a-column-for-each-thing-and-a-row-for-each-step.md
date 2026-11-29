---
id: 56
uid: 9bb84588-529d-44c7-a674-0e027f86ec5e
title: 'The sequence solver: a column for each thing and a row for each step'
type: feature
status: planned
milestone: v0.2
depends_on:
- 31
- 55
- 186
- 214
created: 2026-11-25
updated: 2026-11-29
priority: p0
risk: high
surface: svg
effort: m
area: layout
track:
- pictures
---

## Problem

A sequence places each thing in a column and each step in a row. The layered solver ranks by links, and cannot do that. SPIKE-186 showed that this needs no search: the columns, the rows and the bars follow from the story.

## Proposal

A solver of its own, in a module under `crates/horsegirl-core/src/layout/`, that fills the `Placement` fields of 0214 for one story. The prototype is `spikes/scene-for-stories/src/sequence.rs`.

- A column for each thing of the story, in the order of `Model::things` (SPIKE-194). Each column is the leftmost place that its constraints allow: room for the two head boxes, room for the label of each step to a column on its left, and room for the loop and label of a step from a thing to itself. All constraints point right, so one pass is exact.
- A row for each step, in story order, with the label above its arrow. A step from a thing to itself is a loop to the right of its lifeline, and its row is taller.
- A step `B -> A` is a reply when the open call on top of the stack is `A -> B`. The call and its reply give an activation bar on `B`, one half bar width further right for each bar of `B` that holds it. An arrow starts and ends on the side of a bar that faces the other end, or on the lifeline where no bar holds the step.
- A label takes the gap between two lifelines nearest the middle of its arrow that holds it. When no gap holds it, the column pass moves the far column right until the gap next to that column holds the label, so no label lies across a lifeline or an activation bar.

The scene gains roles in 0214, so the surface is `svg`.

## Acceptance criteria

- [ ] The checkout story, drawn through the solver, gives `overlap::overlaps(&scene) == []` with the rules of 0214. A test in `crates/horsegirl-core/tests/lens.rs` holds this.
- [ ] The checkout story has its columns in the order Web app, API gateway, Payments, Postgres, Orders, Notify, Events, Email provider, and no step label lies across a lifeline. The same test file holds this.
- [ ] `spikes/scene-for-stories/stories/sign-in.horse`, copied to a test fixture, gives 5 replies and the bars Auth 1-7, Users db 2-3, Sessions 5-6, Auth 8-11 and Sessions 9-10, as steps from 1. A test holds this.
- [ ] A step from a thing to itself gives a loop of four points to the right of the lifeline, its label starts `LABEL_CUT` right of the loop, and the next column leaves room for the label, also for a loop at a bar depth of 6 or more. A test holds this.
- [ ] The sign-in fixture of criterion 3, drawn through the solver, gives `overlap::overlaps(&scene) == []` with the rules of 0214. The same test file holds this.
- [ ] `A, B, C` with `story bar { A -> B: open; A -> C: mmmmmmmmmm; C -> A: done; B -> A: closed }`, and `A, B, C` with `story long { A -> B: x; A -> C: a rather long label for one call }`, give no step label across a lifeline or an activation bar. The prototype puts the label of step 2 across B in each. A test holds this.
- [ ] A story with no steps (`story empty {}`) gives a placement with no shapes, and does not panic. The prototype panics with an index out of bounds. A test holds this.
- [ ] Two runs give the same positions, natively and under `scripts/task test:core`.
