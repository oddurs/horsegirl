---
id: 78
uid: ecc67c30-03e2-4402-86de-1260b04cdf2a
title: 'diff: one picture of what changed'
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 59
- 268
- 269
created: 2026-11-25
updated: 2026-12-23
closed_at: 2026-12-23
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

- [x] The diff of a file with itself is the plain picture.
- [x] The read-back lists what was added and removed.
- [x] On the 20 edits of `crates/horsegirl-core/tests/edits`, at most 4 of the 545 earlier things change rank or order in the diff picture, as `layout::moved` of 0267 judges rank and order.
- [x] On the chains of SPIKE-75's set B (specs in 0076), at most 4 % of the earlier things change rank or order in the diff picture (SPIKE-75: 2.5 %).

## 2026-12-01

SPIKE-75 changed this body twice on 2026-12-01. The first change specified the diff as the union of a and b, seeded with a. The second, after a review, measured that union picture directly: 2 of 545 earlier things change rank or order on the 20 recorded edits, and 21 of 844 on held-out set B. The first version quoted 2 of 543, which was measured on version b, not on the union. Depends on 0268 and 0269 instead of 0076, because diff needs the kept picture and the named seed, not the choice.

## 2026-12-23

The union has the things of the earlier version first, then the new ones, and a thing or link of both as the later version states it. `layout::Seed::keep` gives the kept picture, so the diff does not use the choice of 0270. When nothing changed the plain picture is drawn with no seed, because a kept picture can differ from it in the last bit of a path. A lens that draws one box for several things, such as seams or a folded group, marks a shape only when every link or thing it stands for changed in the same way; the read-back comes from the files, so it names the rest.

## 2026-12-23

Measured: on the 20 recorded edits 2 of 545 earlier things change rank or order, in px and on cells. On set B of SPIKE-75 21 of 844 do (2.5 %). Both are the numbers of the spike. The diff of three files with themselves, each through flow, flow at depth 1, matrix and seams, gives the bytes of draw. The tests are in tests/diff.rs, tests/edits.rs and the diff module of tests/cli.rs.

## 2026-12-23

An independent review found 12 defects, all fixed. The ones that a reader would see: a removed guess kept its dash, the budget could fold away the only change, an added link lost its width, and another order of facts counted as a change. After the fixes, 11,216 random pairs (39,660 pictures) gave no panic, no wrong mark and no wrong list. 10 of 10 faults put into the code were caught by the tests.
