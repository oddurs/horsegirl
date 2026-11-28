---
id: 72
uid: 058f364e-5029-460a-9420-ca3259c6425b
title: A picture budget that folds groups
type: feature
status: planned
milestone: v0.2
depends_on:
- 36
- 190
created: 2026-11-25
updated: 2026-11-28
priority: p1
risk: medium
surface: language
effort: m
area: lens
track:
- pictures
---

## Problem

Agents write too much, and a picture with sixty boxes helps nobody.

## Proposal

Give each lens a budget of things. Over the budget, fold groups into single boxes, largest first, and emit note N0300 that lists what was folded and how to draw one group alone. `show flow at depth 1` folds on request.

`show flow at depth 1` gives E0008 today. ADR-190 decides the grammar. No project setting exists, so the budget is a constant that this item states, 60 boxes unless the pull request argues for another.

## Acceptance criteria

- [ ] A file of 61 things in four groups draws at most 60 boxes, and N0300 names the four groups.
- [ ] `show flow at depth 1` draws each top-level group as one box.
- [ ] The budget constant and the depth clause are in `docs/reference.md`.

- [ ] `crates/horsegirl-core/src/spec.txt` holds the show line that ADR-190 gives, unless 0073 added it first.
