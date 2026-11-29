---
id: 216
uid: de0bc68f-c8ae-4e81-a090-42cf7990d825
title: 'The grid solver: a cell for each pair of things'
type: feature
status: backlog
milestone: v0.3
depends_on:
- 31
- 186
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: svg
effort: m
area: layout
---

## Problem

The matrix lens (LENS-82) places a mark in a cell for each link, with a row for each source and a column for each target. Item 0056 was the grid solver for sequence, lanes and matrix. SPIKE-186 found that sequence needs a solver of its own and lanes needs the layered layout with pins, so 0056 became the sequence solver, and matrix has no solver.

## Proposal

A grid solver: one row and one column for each thing, in model order, each as wide as the longest name of its axis, and a mark in each cell that a link fills. The scene needs a role for a cell mark and for a header label; decide them when this item starts.

## Acceptance criteria

- [ ] `examples/checkout.horse` drawn through the solver gives one mark for each link and `overlap::overlaps(&scene) == []`. A test in `crates/horsegirl-core/tests/lens.rs` holds this.
- [ ] Two runs give the same positions, natively and under `scripts/task test:core`.

## Proposed milestone: later -> v0.3 (Oddur Sigurdsson, 2026-11-29)

LENS-82 matrix is in v0.3 and depends on this solver

## Accepted milestone: v0.3 (Oddur Sigurdsson, 2026-11-29)

Proposed by Oddur Sigurdsson on 2026-11-29.
