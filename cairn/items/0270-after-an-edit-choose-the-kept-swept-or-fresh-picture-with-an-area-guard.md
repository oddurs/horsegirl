---
id: 270
uid: 8bd7ca48-7053-4e7e-98ff-bb785a2f098f
title: After an edit, choose the kept, swept or fresh picture, with an area guard
type: feature
status: backlog
milestone: v0.3
depends_on:
- 269
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: low
surface: none
area: layout
effort: m
related:
- 75
---

## Problem

The kept picture of 0269 never reorders. Its crossings add up over an edit, and over a long chain its area grows. SPIKE-75 measured this on 6 chains of 30 edits: with no guard, the mean area was 1.38 times the fresh picture, and the worst was 3.05.

## Proposal

SPIKE-75 chose this rule on tuning data and tested it on held-out data (Answer).

When the seed covers the graph, only the kept picture is drawn. Otherwise three candidates are drawn:

1. the kept picture of 0269;
2. the sweeps, exchange and pass search of `order::order`, started from the kept order, where a round stays only with fewer crossings than the best so far;
3. the unseeded picture.

A candidate whose box area is more than 1.3 times the area of the unseeded picture is out. Box area is the right edge of the furthest box times the bottom edge of the lowest box. The unseeded picture is always in, so this guard is also the reset rule. Of the candidates left, the one with the lowest `crossings + 0.5 × moved` stays; a tie goes to the earlier candidate in the list above. `crossings` counts the crossings of the paths, as `layout::crossings` does.

`moved` counts the things in both pictures that meet any of these conditions:

- Their rank shift differs from the most common rank shift.
- Their shift along the rank, rounded to the nearest half unit, differs from the most common rounded shift. A tie between shifts goes to the smaller size, then to the larger value.
- Another shared thing that had the same rank before and has the same rank now has changed sides with them.

`Seed::keep: bool`, when true, skips the choice and returns the kept picture. `diff` (0078) sets it.

## Acceptance criteria

- [ ] A seed that covers the graph draws one candidate only. A test counts the calls.
- [ ] Over the long chains of SPIKE-75 (generator `chain` in `spikes/stable-layout/prototype.patch`, `LEN=31`, specs `0003@51 0128@52 0155@53 0183@54 0204@55 0232@56`), no picture's area is more than 1.3 times the unseeded picture's, in px and in cells.
- [ ] Unit tests of `moved` cover a uniform rank shift (0 moved), a uniform shift along the rank (0 moved), two things that change sides (2 moved), and a shift of 0.2 units (0 moved).
- [ ] With `keep` set, the output equals the kept picture.

## Proposed priority: p2 -> p0 (Oddur Sigurdsson, 2026-12-01)

SPIKE-75 split 0076 (p0 in v0.3) into this item; 0076 cannot close without it.

## Proposed risk: low -> medium (Oddur Sigurdsson, 2026-12-01)

SPIKE-75: the weight and the area guard set the trade between moves and crossings for every edit.
