---
id: 266
uid: 6aea22c6-9f7a-49ac-8b3c-f1d7bb3a373d
title: A storyline keeps the order of its lines when a step is added
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 75
- 265
created: 2026-12-01
updated: 2026-12-23
closed_at: 2026-12-23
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

- [x] The pull request gives, for the 19 stories of SPIKE-84, the lines that change order in the earlier slots when one step is added at the end, before and after the change.
- [x] When one step is added at the end of checkout or sign-in, no line changes order in the earlier slots. A test holds this.
- [x] The crossings of the 19 stories stay at most 59 in all.

## 2026-12-23

Decision: a step that the earlier picture had keeps its order, always. The proposal (one more start of the beam, preferred on a tie) was measured and rejected: with it 245 of 686 one-step appends still moved a line, and checkout itself moved on 20 of 72, so criterion 2 could not hold. Cost of the chosen rule: over the 686 appends the crossings are 4076 against 3594 for a fresh draw (+13 %). No reset guard yet; a long series of edits can drift. A new step takes the cheapest move from the order before it, counting the crossings to the next kept order. Seed: NamedSeed::slots, keyed by (from, to, place) as links are. No command passes a seed yet.
Measurement, one step appended for every ordered pair of the lines of a story plus one new thing. Appends that move a line / lines moved, before -> after (after is 0 by construction for every story): checkout 20 of 72/67, login(sign-in) 8 of 20/32, fan 2 of 6/4, seq0001 10/46, 0002 2/4, 0003 12/36, 0004 48/272, 0005 1/4, 0006 10/38, 0007 25/95, 0008 16/67, 0009 34/175, 0010 15/53, 0011 1/4, 0012 5/21, 0013 29/176, 0014 2/4, 0015 10/32, 0016 18/75. Total 268 of 686 appends and 1205 lines -> 0 and 0.
Crossings of the 19 stories stay 59 fresh and 59 when drawn from their own orders.

## 2026-12-23

Review: a story grown one step at a time with the seed gets 58 to 97 % more crossings than a fresh draw (the review measured this; I did not rerun it). The reset rule is 0298. The seed key of a step is now (from, to, label as written, place), because (from, to, place) moved the lines of other steps when a step was inserted or removed mid-story. Identical steps can still move.
