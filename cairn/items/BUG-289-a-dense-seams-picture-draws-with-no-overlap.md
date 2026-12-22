---
id: 289
uid: a605b724-8a44-456d-b29d-43bb570d9cee
title: A dense seams picture draws with no overlap
type: bug
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-12-05
updated: 2026-12-22
closed_at: 2026-12-21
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

- [x] The file above draws with `show seams by owner` and 0 overlaps, and a test holds this.
- [x] A property test over seeded random seams files of up to 14 things, 9 owners and 30 links finds no overlap.
- [x] Every other seams and rings picture in the tests keeps its bytes, or each change is named in the pull request.

## 2026-12-21

The overlap on dense.horse was LinkOnLabel (link O1 -> O5 crossing label O7 -> no owner) because all 7 coarse label positions on the dense single-ring chords collided with crossing chords or adjacent labels. Added a finer label-position fallback (1/64 fractions from the middle outward, then reduced padding) and a bounded ring-radius scaling fallback (1.3, 1.7, 2.2, 3.0) in layout::radial when any label remains crowded. Clean pictures return immediately on pass 1, so every existing seams, rings, and radial golden snapshot keeps its exact bytes.

## 2026-12-22

Review found that the first version moved labels of pictures with no overlap: 270 of 2962 random seams files. The solver now draws the picture of the fixed list first and looks further only when a label lies on something. Over 6000 random files (3000 seams, 3000 rings), all 5959 with no overlap on main keep their bytes and all 41 with an overlap have none. The padding step of 0.05 px is gone: it let a label sit under a thick line and no test needed it. Rings widen only up to 200 links, because wider rings cost 0.5 s at 600 links and left overlaps.
