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
updated: 2026-12-23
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

- [x] A note records, for each of the 200 additions above, the candidate that the choice took and the crossings of all three candidates, and it confirms or rejects the hypothesis.
- [ ] On 100 additions with new seeds for each of the two files, the mean moved is at most 0.7 times the unseeded mean in px and in cells.
- [x] The criteria of 0076 still pass on its final seeds.

## 2026-12-23

Seeds for criterion 2, chosen and recorded before the run: 0235@7735 and 0137@7737, generator adds, 100 additions each, px and cells. No earlier measurement used them.

## 2026-12-23

The 200 additions of this item, in px and on cells, before the change of this branch (main at a6cbe4d6). Each entry is one addition, in the order of the generator: the candidate that the choice took (K kept, S swept, F fresh), then the crossings of the kept, swept and fresh pictures.

px 0235@107: K 28, S 10, F 62. Mean crossings: kept 150.9, swept 148.5, fresh 128.2.
F157/157/108 F149/149/119 K149/149/149 F149/149/104 F144/140/121 K149/149/149 F144/141/121 S157/139/149 F159/159/106 F151/151/123 F144/141/121 S158/124/176 F152/150/108 K149/149/149 F149/149/86 K150/150/178 F147/147/94 F161/161/138 F149/149/86 F150/149/86 K149/149/149 F162/155/112 F144/144/139 F144/140/121 K149/149/149 F147/147/94 F149/149/104 F152/150/108 S135/132/158 F149/149/86 K149/149/149 F144/144/139 K149/149/149 S158/141/151 K150/150/178 F151/149/100 K162/162/162 K150/150/178 F150/149/86 F161/161/138 K149/149/149 F149/149/104 F152/150/108 K150/150/150 F147/147/94 F149/149/119 F135/132/104 F152/160/98 F162/155/112 K149/149/149 K149/149/149 S158/141/151 K149/149/149 F149/149/104 K139/139/149 F155/155/106 F147/147/94 F149/149/86 K149/149/149 F144/140/121 F149/149/119 F149/149/86 F155/155/106 F161/161/138 K149/149/149 F149/149/104 K149/149/149 K150/150/178 F149/149/119 K149/149/149 F151/151/124 F149/149/104 F149/149/119 F151/151/123 F151/149/100 K150/150/178 F158/155/98 F144/141/121 S157/139/149 S158/124/176 K149/149/149 F162/155/112 F151/151/103 F151/151/123 S135/132/158 F154/154/108 F147/147/94 F161/161/138 F144/141/121 S150/135/149 K149/149/149 F151/151/123 F159/165/136 F161/161/138 K157/157/176 K149/149/149 F162/155/112 K150/150/178 S157/139/149 F158/155/98

cells 0235@107: K 33, S 9, F 58. Mean crossings: kept 145.0, swept 143.8, fresh 130.6.
F155/155/108 F137/137/122 K147/147/147 F147/147/104 K133/136/141 K147/147/147 F146/149/141 K134/134/147 F157/157/116 F149/149/123 F138/149/133 S156/122/177 F150/140/108 K147/147/147 F147/147/110 K148/148/158 F143/143/118 F136/136/134 F147/147/110 F145/147/110 K147/147/147 F155/141/105 F134/134/137 K133/136/133 K147/147/147 F143/143/118 F147/147/104 F150/140/108 S132/131/154 F147/147/110 K147/147/147 F134/134/137 K147/147/147 S147/139/149 K148/148/158 F149/150/107 K158/158/158 K148/148/158 F145/147/110 F136/136/134 K147/147/147 F147/147/104 F150/140/108 K148/148/148 F143/143/118 F137/137/122 F132/131/104 F150/151/104 F155/141/105 K147/147/147 K147/147/147 S147/139/149 S148/147/147 F147/147/104 K134/134/147 F149/149/108 F143/143/118 F147/147/110 K147/147/147 K133/136/133 F137/137/122 F147/147/110 F149/149/108 F136/136/134 K147/147/147 F147/147/104 K147/147/147 K148/148/158 F137/137/122 K147/147/147 F149/149/124 F147/147/104 F137/137/122 F149/149/123 F149/150/107 K148/148/158 F148/151/104 F138/149/133 K134/134/147 S156/122/177 S148/147/147 F155/141/105 F147/147/107 F149/149/123 S132/131/154 F152/152/108 F143/143/118 F136/136/134 F138/149/133 K133/133/147 S148/147/147 F149/149/123 K147/148/160 F136/136/134 K155/155/177 K147/147/147 F155/141/105 K148/148/158 K134/134/147 F148/151/104

px 0137@105: K 25, S 0, F 75. Mean crossings: kept 0.0, swept 0.0, fresh 0.0.
All three candidates cross nothing in all 100. Taken: FFFFFFFFFKKFFFFKKFFFKKFFFFKFFFKFFFFFFFFFKFKKFKFFKFKFFFKFFFFKFFFKFFKFFFFKFFFKFFFFFFFKKFFKFFFFFFFKFFKF. The area guard put the kept picture out in 75 (area up to 1.62 times the fresh one).

cells 0137@105: K 94, S 0, F 6. Mean crossings: kept 0.0, swept 0.0, fresh 0.0.
All three candidates cross nothing in all 100. Taken: KKKKKKKKKKKKKKKFKKKKKKKKKKKKKKFKKKKKKKKKFKKKKFKKKKFKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKFKKKKKKKKKKKKKKKK. The area guard put the kept picture out in 6 (area up to 1.54 times the fresh one).

The hypothesis holds for 0235 and is false for 0137.

0235: the choice takes the fresh picture on crossings. The kept picture alone moves 289 things in px and 298 on cells, 0.43 and 0.36 of the unseeded total. The fresh pictures have about 20 fewer crossings, at a cost of a few moved things, so at weight 0.5 the fresh one wins.

0137: no candidate crosses anything. The area guard rejects the kept picture. The kept picture moves almost nothing, but the new thing goes below the thing it ties with, on a new row, while the row above is free. The area then grows to 1.6 times in px.

## 2026-12-23

The change: when the kept picture is out by area and the edit added a node, one more candidate keeps the order with each new item before the items it ties with. Nothing changes when the kept picture passes the guard.

Criterion 2 on the new seeds, moved against unseeded, px then cells. 0137@7737: 140 against 1054 (0.133), 60 against 1559 (0.038): passes. 0235@7735: 725 against 651 (1.114), 872 against 866 (1.007): fails, so criterion 2 stays open.

Criterion 3: crates/horsegirl-core/tests/stability.rs, the final seeds of 0076, all bounds hold. 0137@7653 goes from 0.843 to 0.192 in px. Chains: unchanged. Long chains px: moved 697 to 673, crossings added 193 to 203 against a bound of 296. Tuning sets: LT px moved 811 to 792, raw 888 to 838, worst area 1.23 to 1.30; moved and crossings of A and of LT cells are unchanged.

What was tried for 0235 and rejected. The cause is the price of a move against a crossing, so no choice rule reaches 0.7 without more crossings. A weight of 4 for every picture fails 0076: chain crossings 50 against 14 plus 10, and additions over unseeded 666 in px against 180. A weight of the fresh crossings over D, at least 0.5: D 30 leaves 0235@7655 at 0.766 in px and gives 191 cells crossings over unseeded against 180. D 25 gives 0.609 and 0.287 on 0235, and 340 and 450 crossings over unseeded. So 0235 at 0.7 and criterion 6 of 0076 did not hold together with any rule tried. To go further needs one of two decisions: loosen criterion 6 of 0076, or give this item a fresh order phase that finds the same few crossings before and after an edit.

## Released by Oddur Sigurdsson

Criterion 2 holds for 0137 and fails for 0235. No rule tried reaches 0.7 on 0235 with criterion 6 of 0076: see the notes.
