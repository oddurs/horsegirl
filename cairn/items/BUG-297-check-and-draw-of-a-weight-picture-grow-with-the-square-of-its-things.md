---
id: 297
uid: 8900e63a-f718-4493-a04b-a98c4c60602f
title: check and draw of a weight picture grow with the square of its things
type: bug
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-12-23
updated: 2026-12-23
closed_at: 2026-12-23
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

- [x] `check` of a `show weight` file with 20000 things finishes in under 2 s in a release build.

## 2026-12-23

Release build, 20000 things, horsegirl check: flat 0.6 s, in 1000 groups 0.3 s, with a where clause 0.9 s (load average 6 to 14). The steps that grew with the square: Model::groups and W0107 read every thing for each thing; lens::folds looked at every pair of open groups for each fold; the typo check built an edit table for each pair of names; weight::prune and the label search of the weight picture searched the whole list for each name. Still not linear: the typo check compares each name written once with each name written more often, and a fold looks at every group.
