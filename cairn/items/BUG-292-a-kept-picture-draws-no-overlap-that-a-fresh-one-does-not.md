---
id: 292
uid: e916350e-f0da-4bc0-bca1-ca57569f1c3f
title: A kept picture draws no overlap that a fresh one does not
type: bug
status: backlog
milestone: later
depends_on:
- 269
created: 2026-12-22
updated: 2026-12-22
priority: p2
risk: low
surface: none
area: layout
effort: m
---

## Problem

A picture seeded with an earlier one can draw an overlap that the fresh picture of the same file does not. The review of 0268 found 26 such pairs in 12,000 random edits, on the solver before 0269. The smallest gave one `LabelOnSharedLine`. No command passes a seed yet, so no user sees it.

## Proposal

Measure the count again on the solver of 0269 with the same kind of edits. Find which phase leaves the overlap. Item 0270 chooses between the kept, swept and fresh pictures: decide there or here whether an overlap counts against the kept picture.

## Acceptance criteria

- [ ] The number of kept pictures with an overlap that the fresh picture does not have is measured over at least 10,000 random edits in px, and recorded here.
- [ ] A test over seeded random edits finds none, or the reason that some stay is recorded here.
