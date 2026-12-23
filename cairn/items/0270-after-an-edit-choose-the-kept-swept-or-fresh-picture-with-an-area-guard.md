---
id: 270
uid: 8bd7ca48-7053-4e7e-98ff-bb785a2f098f
title: After an edit, choose the kept, swept or fresh picture, with an area guard
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 269
created: 2026-12-01
updated: 2026-12-23
closed_at: 2026-12-23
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

When `Seed::complete` is true and every entry of the graph has a seed, the graph has exactly the entries of the earlier one. Then the kept picture and the unseeded picture are drawn, and the kept picture stays unless its area is more than 1.3 times the unseeded area. A label-only edit is complete, and a wider label can grow the picture, so the guard still applies. A picture that this method drew, seeded with itself, never trips it: it passed the same guard against the same unseeded picture. A seed from elsewhere can trip it, and then the picture starts again. SPIKE-75 reran sets B and LT and the 20 recorded edits with this guard, and no number changed. Every other edit, a removed link included, draws three candidates. (A looser rule, kept alone whenever every entry is seeded, lets a removed link skip the area guard. SPIKE-75's second review measured the worst area at 1.38 and 1.44 times fresh under it.)

1. the kept picture of 0269;
2. the sweeps, exchange and pass search of `order::order`, started from the kept order, where a round stays only with fewer crossings than the best so far;
3. the unseeded picture.

A candidate whose box area is more than 1.3 times the area of the unseeded picture is out. Box area is the right edge of the furthest box times the bottom edge of the lowest box. The unseeded picture is always in, so this guard is also the reset rule. Of the candidates left, the one with the lowest `crossings + 0.5 × moved` stays; a tie goes to the earlier candidate in the list above. `crossings` counts the crossings of the paths, as `layout::crossings` does.

`moved` is `layout::moved` of 0267.

`Seed::keep: bool`, when true, skips the choice and returns the kept picture. `diff` (0078) sets it.

## Acceptance criteria

- [x] A complete seed that covers the graph draws two candidates, the kept and the unseeded picture, and no sweep. A test counts the calls.
- [x] A label-only edit whose kept picture is more than 1.3 times the unseeded area gives the unseeded picture.
- [x] An edit that only removes a link draws all three candidates, and a kept picture more than 1.3 times the unseeded area is not chosen.
- [x] Over the long chains of SPIKE-75 (generator `chain` in `spikes/stable-layout/prototype.patch`, `LEN=31`, specs `0003@51 0128@52 0155@53 0183@54 0204@55 0232@56`), no picture's area is more than 1.3 times the unseeded picture's, in px and in cells.
- [x] With `keep` set, the output equals the kept picture.
- [x] On every edit of the SPIKE-75 sets where the sweep candidate is chosen, that picture, seeded with its own seed, gives an equal `Layout`. The claim that a picture this method drew never trips the area guard rests on this. SPIKE-75 saw the sweep fail self-seeding on one diagram of 11 things.

## Proposed priority: p2 -> p0 (Oddur Sigurdsson, 2026-12-01)

SPIKE-75 split 0076 (p0 in v0.3) into this item; 0076 cannot close without it.

## Proposed risk: low -> medium (Oddur Sigurdsson, 2026-12-01)

SPIKE-75: the weight and the area guard set the trade between moves and crossings for every edit.

## 2026-12-01

SPIKE-75, 2026-12-01: the area guard now also applies to a complete seed, since a label-only edit is complete and a wider label can grow the picture. Reran sets B and LT and the 20 recorded edits with it: no number changed.

## 2026-12-23

Built as proposed. candidates() draws the kept picture, the swept one unless the seed is complete and covers the graph, and the fresh one; choose() applies the guard and the cost. An entry of a seed that the kept picture could not read, such as a centre too far away, counts as absent in the choice too. The count of moved things reads the seed, because the layout has no earlier picture: on cells it rounds the centres of the seed as the picture rounds them.

## 2026-12-23

Measured on the sets A, B, LT, LX, G and GL of SPIKE-75, 720 edits in px and 720 on cells, each picture seeded with the one before it. No picture moves when seeded with its own seed, 207 swept ones included. The worst area is 1.30 times the fresh one. Moved things in px, against the fresh layout: A 211 to 567, B 133 to 257, LT 811 to 1918, LX 497 to 1462, G 128 to 270, GL 679 to 1597.

## 2026-12-23

An independent review found that the pass search read group keys that had not given the order. It changed 752 of 243,318 random pictures with no seed, and 2 valid files panicked. The keys now go along with the order, and a test holds both files. The review also found that no test held the choice rule: unit tests now hold the cost, the tie, the guard, the complete seed, the start of the sweeps and what counts as covered. Twelve changes to the code that break one of these each fail a test.

## 2026-12-23

The measurement above came from the code with that defect. Measured again on the same 1,440 edits: no picture moves when seeded with its own seed, 221 swept ones included, and the worst area is 1.30 times the fresh one. Moved things in px, against the fresh layout: A 209 to 567, B 153 to 257, LT 811 to 1918, LX 519 to 1437, G 144 to 270, GL 677 to 1605. On cells: A 214 to 589, B 152 to 323, LT 824 to 2053, LX 699 to 1517, G 174 to 305, GL 616 to 1717. 70,470 random pictures with no seed equal those of main.

## 2026-12-23

Two limits stay. On cells the choice can count a box that changed its size as moved or not moved by half a cell, because a seed has no earlier sizes: it changed the choice in 2 of 9,292 edits. The area guard reads the boxes of things, not of groups, as SPIKE-75 did: with groups counted, the worst picture was 1.84 times the fresh one in 27,876 edits.

## 2026-12-23

A second review of the fix found no defect in the code. It found that the cells half of the new test read the wrong axis, that no test held the rounding down, and that the rank of an entry with no finite centre still counted when ranks close up. All three are fixed, each with a test that fails without it. The doc of layout now says that a label can move in rare cases (1 of 47,064 pictures).

## 2026-12-23

The moved counts of the second measurement do not reproduce: for example, G in px gives 128 against 270, not 144. The harness of that measurement was not kept, and the cause is not known. Use the numbers that 0076 records.
