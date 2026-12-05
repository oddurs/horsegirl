---
id: 263
uid: 5de2096a-30d5-49a9-8cb2-7fe88f2d3476
title: The matrix shows a rule and a guess in the cell of its pair
type: feature
status: backlog
milestone: v0.3
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: low
surface: svg
area: layout
effort: s
related:
- 82
- 216
---

## Problem

The grid solver (0216) places one mark for each link in `model.links`. A rule `A -x B` is not a link, so the matrix shows nothing in its cell. A guess `A -> B?` draws as a firm mark. A link label is not drawn. A matrix is the picture where a reader looks for a pair, so a cell that must stay empty is useful to see.

## Proposal

Decide how a cell shows a rule (for example, a cross) and a guess (for example, an open square). The scene needs a way to tell the three apart: a fact on the mark, or a new role. Decide how a label is read: `describe`, or a title on the mark in SVG.

## Acceptance criteria

- [ ] `examples/checkout.horse` drawn as a matrix shows the cell of each `-x` rule, and the overlap detector reports no collision.
- [ ] A guess and a firm link look different in the SVG, and a test holds the difference.
