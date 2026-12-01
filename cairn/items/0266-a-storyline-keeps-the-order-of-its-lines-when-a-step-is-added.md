---
id: 266
uid: 6aea22c6-9f7a-49ac-8b3c-f1d7bb3a373d
title: A storyline keeps the order of its lines when a step is added
type: feature
status: backlog
milestone: v0.3
depends_on:
- 75
- 265
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: low
surface: none
effort: s
area: layout
track:
- pictures
---

## Problem

v0.3 promises that a layout keeps its shape when the source changes. The storyline solver chooses the order of the lines by a search with a cut (SPIKE-84). One new step at the end of a story can change which orders survive the cut, so every line can move. The answer of SPIKE-84 does not measure this.

## Proposal

Use the earlier orders as an input, in the way that SPIKE-75 decides for the layered solver. A simple start: add the earlier order of each slot that still exists as one more start of the beam, and prefer it on a tie of crossings. Measure first: add one step at the end of each of the 19 stories of SPIKE-84 and count the lines whose order changes in the slots that were there before.

## Acceptance criteria

- [ ] The pull request gives, for the 19 stories of SPIKE-84, the lines that change order in the earlier slots when one step is added at the end, before and after the change.
- [ ] When one step is added at the end of checkout or sign-in, no line changes order in the earlier slots. A test holds this.
- [ ] The crossings of the 19 stories stay at most 59 in all.
