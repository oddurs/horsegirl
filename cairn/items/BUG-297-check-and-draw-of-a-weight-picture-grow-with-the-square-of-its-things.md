---
id: 297
uid: 8900e63a-f718-4493-a04b-a98c4c60602f
title: check and draw of a weight picture grow with the square of its things
type: bug
status: backlog
milestone: v0.3
created: 2026-12-23
updated: 2026-12-23
priority: p2
risk: low
surface: none
area: lens
related:
- 88
---

## Problem

The review of LENS-88 measured 42 s for `check` on a `show weight` file with 20000 things. `Model::parts` reads every thing, so `Model::groups`, the scene builder and several checks take the square of the count. The weight picture also searches all boxes for each label.

`weight::prune`, which runs for a `where` clause, also calls `Model::find` for each selected thing.

## Acceptance criteria

- [ ] `check` of a `show weight` file with 20000 things finishes in under 2 s in a release build.
