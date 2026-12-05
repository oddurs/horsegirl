---
id: 289
uid: a605b724-8a44-456d-b29d-43bb570d9cee
title: A dense seams picture draws with no overlap
type: bug
status: backlog
milestone: v0.3
created: 2026-12-05
updated: 2026-12-05
priority: p2
risk: low
surface: none
effort: m
area: layout
related:
- 83
---

## Problem

The review of LENS-83 drew 300 random seams files: 2 to 14 things, up to 9 owners, up to 30 links. Three of them draw with 1 overlap. The same three files drawn with `show rings` have 0 overlaps. The criterion of LENS-83 covers only the checkout example.

This file, saved as `dense.horse`, gives "7 boxes, 14 seams" and "1 overlap and 11 crossings" from `horsegirl describe dense.horse`:

    T0 { owner: O3 }
    T1 { owner: O5 }
    T4 { owner: O2 }
    T5 { owner: O1 }
    T7 { owner: O4 }
    T8 { owner: O5 }
    T9 { owner: O1 }
    T11 { owner: O7 }
    T9 -> T11
    T0 -> T11
    T6 -> T11
    T2 -> T4
    T8 -> T10
    T11 -> T8
    T10 -> T11
    T9 -> T10
    T9 -> T5
    T7 -> T10
    T9 -> T8
    T6 -> T5
    T5 -> T0 ?
    T11 -> T6
    T2 -> T11
    T0 -> T11
    G -> T0
    T9 -> T7
    show seams by owner

## Proposal

Find which shapes overlap (`horsegirl draw --json` lists them), and why the radial placement of seams boxes lets them touch when rings does not. Fix the placement or the routing. Add the file above as a test.

## Acceptance criteria

- [ ] The file above draws with `show seams by owner` and 0 overlaps, and a test holds this.
- [ ] A property test over seeded random seams files of up to 14 things, 9 owners and 30 links finds no overlap.
- [ ] Every other seams and rings picture in the tests keeps its bytes, or each change is named in the pull request.
