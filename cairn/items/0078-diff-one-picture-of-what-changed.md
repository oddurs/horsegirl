---
id: 78
uid: ecc67c30-03e2-4402-86de-1260b04cdf2a
title: 'diff: one picture of what changed'
type: feature
status: backlog
milestone: v0.3
depends_on:
- 59
- 268
- 269
created: 2026-11-25
updated: 2026-12-01
priority: p0
risk: medium
surface: cli
effort: m
area: render
track:
- pictures
- workflow
---

## Problem

A reviewer reads a pull request that changes a system and sees only text.

## Proposal

`horsegirl diff <a> <b>` draws one picture through any lens over two versions of a file: added things and links in the accent colour, removed ones dotted.

The picture is the union of the two versions, laid out with a seed (0269, 0268). First `a` is drawn with no seed, which gives its `NamedSeed`. Then the union of `a` and `b` is drawn with that seed, and only the kept picture is used (`Seed::keep` once 0270 exists). Rank, order and moved follow `layout::moved` of 0267. A thing of `a` keeps its rank and its order, and its place unless a new box pushes it. A removed thing stays where `a` had it. An added thing goes to the mean of its neighbours. A link has the same identity as in the seed: its two names and its place among the links with those two names.

SPIKE-75 measured this union picture. The union was the lines of `a` plus the lines of `b` that are not in `a`. On the 20 recorded edits, 2 of 545 earlier things changed rank or order, in px and in cells. On its test set B (60 random edits), 21 of 844 changed. Those random edits add links between two things of one rank and links against the earlier ranks, and both force a rank change.

## Acceptance criteria

- [ ] The diff of a file with itself is the plain picture.
- [ ] The read-back lists what was added and removed.
- [ ] On the 20 edits of `crates/horsegirl-core/tests/edits`, at most 4 of the 545 earlier things change rank or order in the diff picture, as `layout::moved` of 0267 judges rank and order.
- [ ] On the chains of SPIKE-75's set B (specs in 0076), at most 4 % of the earlier things change rank or order in the diff picture (SPIKE-75: 2.5 %).

## 2026-12-01

SPIKE-75 changed this body twice on 2026-12-01. The first change specified the diff as the union of a and b, seeded with a. The second, after a review, measured that union picture directly: 2 of 545 earlier things change rank or order on the 20 recorded edits, and 21 of 844 on held-out set B. The first version quoted 2 of 543, which was measured on version b, not on the union. Depends on 0268 and 0269 instead of 0076, because diff needs the kept picture and the named seed, not the choice.
