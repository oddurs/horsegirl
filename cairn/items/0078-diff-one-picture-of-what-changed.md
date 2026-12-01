---
id: 78
uid: ecc67c30-03e2-4402-86de-1260b04cdf2a
title: 'diff: one picture of what changed'
type: feature
status: backlog
milestone: v0.3
depends_on:
- 59
- 76
created: 2026-11-25
updated: 2026-11-25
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

The picture is the union of the two versions, laid out with a seed (0076). First `a` is drawn with no seed, which gives its `NamedSeed`. Then the union of `a` and `b` is drawn with that seed and `keep` set. A thing of `a` keeps its rank and its order, and its place unless a new box pushes it; a removed thing stays where `a` had it; an added thing goes to the mean of its neighbours. A link has the same identity as in the seed: its two names and its place among the links with those two names. SPIKE-75 measured the kept picture on 20 recorded edits: 2 of 543 things changed rank or order, both where a new link joined two things of one rank.

## Acceptance criteria

- [ ] The diff of a file with itself is the plain picture.
- [ ] The read-back lists what was added and removed.
- [ ] On each edit of `crates/horsegirl-core/tests/edits`, every thing of the earlier version keeps its rank, and its order among the things of the earlier version in its rank, in the diff picture, except at most 5 things over the 20 edits that change rank or order because a new link joins two things of one rank.
