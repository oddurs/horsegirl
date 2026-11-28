---
id: 150
uid: 9395b669-8c09-4249-ab28-b92a0c70c8a0
title: The route phase orders the upright lines of a corridor in less than cubic time
type: chore
status: planned
milestone: v0.2
created: 2026-11-25
updated: 2026-11-28
priority: p2
risk: low
surface: none
area: layout
effort: s
related:
- 33
---

## Problem

`tracks` in `crates/horsegirl-core/src/layout/route.rs` builds the key of every waiting trunk again for each trunk that it places. The cost is cubic in the trunks of one corridor. Two ranks of `n` boxes with two links from each box take 0.22 s at `n = 400`, 1.6 s at `n = 800` and 12.9 s at `n = 1600`. The layout before item 0033 took 0.35 s at `n = 1600`. At 200 boxes in one rank the cost is 32 ms. Measured in the review of item 0033.

## Acceptance criteria

- [ ] `tracks` gives the same tracks as today on the eleven diagrams of `crates/horsegirl-core/tests/layout.rs`: `layout.positions` does not change.
- [ ] Two ranks of 1600 boxes with two links from each box take less than 1 s in a release build.

## 2026-11-25

From item 0122: tracks in route.rs now has a second loop after the row is built. Two neighbouring trunks of the row exchange their places where that removes a crossing and no step ties them. One round reads each pair of neighbours once, and each round that changes the row removes one crossing or more, so the rounds are at most the crossings of the corridor. A faster tracks must keep that exchange: without it 03-order-states draws with 3 crossings and not 1.

## 2026-11-26

Triage: v0.2 at p2, with 0155: the playground needs the layout fast on large files.

## 2026-11-28

Measured 2026-11-28 with links Ai -> Bi and Ai -> B(i+1 mod n): draw took 0.17 s at n=400 and 8.8 s at n=1600. Commit the generator as an example or a test, and time layout() alone.
