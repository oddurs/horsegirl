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

When `Seed::complete` is true and every entry of the graph has a seed, the graph has exactly the entries of the earlier one. Then the kept picture and the unseeded picture are drawn, and the kept picture stays unless its area is more than 1.3 times the unseeded area. A label-only edit is complete, and a wider label can grow the picture, so the guard still applies. A picture that this method drew, seeded with itself, never trips it: it passed the same guard against the same unseeded picture. A seed from elsewhere can trip it, and then the picture starts again. SPIKE-75 reran sets B and LT and the 20 recorded edits with this guard, and no number changed. Every other edit, a removed link included, draws three candidates. (A looser rule, kept alone whenever every entry is seeded, lets a removed link skip the area guard. SPIKE-75's second review measured the worst area at 1.38 and 1.44 times fresh under it.)

1. the kept picture of 0269;
2. the sweeps, exchange and pass search of `order::order`, started from the kept order, where a round stays only with fewer crossings than the best so far;
3. the unseeded picture.

A candidate whose box area is more than 1.3 times the area of the unseeded picture is out. Box area is the right edge of the furthest box times the bottom edge of the lowest box. The unseeded picture is always in, so this guard is also the reset rule. Of the candidates left, the one with the lowest `crossings + 0.5 × moved` stays; a tie goes to the earlier candidate in the list above. `crossings` counts the crossings of the paths, as `layout::crossings` does.

`moved` is `layout::moved` of 0267.

`Seed::keep: bool`, when true, skips the choice and returns the kept picture. `diff` (0078) sets it.

## Acceptance criteria

- [ ] A complete seed that covers the graph draws two candidates, the kept and the unseeded picture, and no sweep. A test counts the calls.
- [ ] A label-only edit whose kept picture is more than 1.3 times the unseeded area gives the unseeded picture.
- [ ] An edit that only removes a link draws all three candidates, and a kept picture more than 1.3 times the unseeded area is not chosen.
- [ ] Over the long chains of SPIKE-75 (generator `chain` in `spikes/stable-layout/prototype.patch`, `LEN=31`, specs `0003@51 0128@52 0155@53 0183@54 0204@55 0232@56`), no picture's area is more than 1.3 times the unseeded picture's, in px and in cells.
- [ ] With `keep` set, the output equals the kept picture.
- [ ] On every edit of the SPIKE-75 sets where the sweep candidate is chosen, that picture, seeded with its own seed, gives an equal `Layout`. The claim that a picture this method drew never trips the area guard rests on this. SPIKE-75 saw the sweep fail self-seeding on one diagram of 11 things.

## Proposed priority: p2 -> p0 (Oddur Sigurdsson, 2026-12-01)

SPIKE-75 split 0076 (p0 in v0.3) into this item; 0076 cannot close without it.

## Proposed risk: low -> medium (Oddur Sigurdsson, 2026-12-01)

SPIKE-75: the weight and the area guard set the trade between moves and crossings for every edit.

## 2026-12-01

SPIKE-75, 2026-12-01: the area guard now also applies to a complete seed, since a label-only edit is complete and a wider label can grow the picture. Reran sets B and LT and the 20 recorded edits with it: no number changed.
