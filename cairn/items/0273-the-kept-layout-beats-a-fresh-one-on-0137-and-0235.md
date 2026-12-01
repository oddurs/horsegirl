---
id: 273
uid: 40f90e0f-44df-4329-9e34-fd996a876702
title: The kept layout beats a fresh one on 0137 and 0235
type: feature
status: backlog
milestone: v0.3
depends_on:
- 270
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: low
surface: none
area: layout
effort: m
related:
- 76
---

## Problem

The seeded layout of 0270 keeps most pictures much steadier than the unseeded one. On two corpus files it barely helps. SPIKE-75's second review ran 100 single additions on each (a new thing with one link to or from a random thing). Mean other things moved, method against unseeded:

| file | things | px | cells | px: additions that move fewer than three |
| --- | --- | --- | --- | --- |
| `corpus/horse/0235.horse` | 23 | 6.60 against 6.67 (0.99) | 7.93 against 8.32 (0.95) | 27 of 100 (unseeded 25) |
| `corpus/horse/0137.horse` | 22 | 9.04 against 10.44 (0.87) | 1.43 against 16.23 (0.09) | 28 of 100 (unseeded 11) |

The run used generator seeds `0235@107` and `0137@105` of the `adds` mode in `spikes/stable-layout/prototype.patch`, with the method of that patch (weight 0.5, area guard 1.3).

## Proposal

Find why the kept picture loses on these files, then change the method so that it wins, without losing on SPIKE-75's other sets.

Hypothesis, not verified: the unseeded picture wins the choice on crossings. At weight 0.5, one crossing outweighs two moved things. If a new link through a dense rank adds a few crossings to the kept picture, the unseeded picture wins and everything moves. Check first: count, per addition, which candidate the choice took and the crossings of each. Other causes to rule out: the area guard rejects the kept picture, or the kept picture itself moves many things (a new box pushing a full rank).

Any change to the weight, the guard or the place phase must be tuned on SPIKE-75's tuning sets A and LT and checked on new seeds, as 0076 does. It must not be tuned on these two files alone.

## Acceptance criteria

- [ ] A note records, for each of the 200 additions above, the candidate that the choice took and the crossings of all three candidates, and it confirms or rejects the hypothesis.
- [ ] On 100 additions with new seeds for each of the two files, the mean moved is at most 0.7 times the unseeded mean in px and in cells.
- [ ] The criteria of 0076 still pass on its final seeds.
