---
id: 56
uid: 9bb84588-529d-44c7-a674-0e027f86ec5e
title: The grid solver
type: feature
status: planned
milestone: v0.2
depends_on:
- 31
- 33
- 55
- 186
created: 2026-11-25
updated: 2026-11-28
priority: p0
risk: high
surface: svg
effort: l
area: layout
track:
- pictures
---

## Problem

Sequence and lanes place things on two named axes, not by dependency. The layered solver cannot do that.

## Proposal

Build the grid solver: each axis is bound to a field, cells hold things, and links route between cells at right angles.

SPIKE-186 decides what the scene holds for steps, lifelines and lanes, and whether this is one solver or two. Rewrite or split this item from its Answer before work starts. The scene gains roles, so the surface is `svg`.

## Acceptance criteria

- [ ] The checkout story, drawn through the solver, gives `overlap::overlaps(&scene) == []`. A test in `crates/horsegirl-core/tests/lens.rs` holds this.
- [ ] Two runs give the same positions, natively and under `scripts/task test:core`.
