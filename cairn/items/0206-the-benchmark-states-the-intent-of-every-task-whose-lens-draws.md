---
id: 206
uid: 3f5af3fe-1aa9-45b1-90c4-dcc89bf58ee7
title: The benchmark states the intent of every task whose lens draws
type: chore
status: backlog
milestone: later
depends_on:
- 57
- 58
- 70
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: none
effort: s
area: bench
---

## Problem

SPIKE-188 gives an intent to each task whose checker reads back with `describe`. The checkers of 14 tasks do not read back yet, because they use a lens that does not draw or a story under a lens that is not flow: 041, 061, 062, 063, 064, 065, 068, 069, 071, 091, 092, 093, 096 and 099. `describe` exits 1 on each. These tasks get no "Read-back matches the intent" score.

## Proposal

When a lens draws, write the intent of each task that uses it, in the format of SPIKE-188. Task 093 shows two lenses. Its intent is compared with the first picture only, so state that in the task or split the task.

## Acceptance criteria

- [ ] Each task whose checker reads back with `describe` has an intent, and the test that holds each checker to its intent passes.
- [ ] The test counts the tasks without an intent, and the count equals the number of tasks whose lens does not draw.
