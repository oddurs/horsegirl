---
id: 263
uid: 5de2096a-30d5-49a9-8cb2-7fe88f2d3476
title: The matrix shows a rule and a guess in the cell of its pair
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-12-01
updated: 2026-12-23
closed_at: 2026-12-23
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

- [x] `examples/checkout.horse` drawn as a matrix shows the cell of each `-x` rule, and the overlap detector reports no collision.
- [x] A guess and a firm link look different in the SVG, and a test holds the difference.

## 2026-12-23

A rule is a new scene role, `rule`: a cross in the muted colour. A new role, not a fact on the mark, because describe counts each mark as a link. A guess is open: a square with no fill, or a cross with no centre. A dashed cross was tried and read as noise at 12 px. A link that breaks a rule keeps the cell alone, but such a file has the error E0500 and is not drawn. The picture shows no link label; neither does the read-back of a flow, and the file holds it.

## 2026-12-23

A review found that two rules of one pair with different reasons drew two crosses in one cell, which is an overlap. The pair now has one cross, and it is a guess only when each of the rules is.
