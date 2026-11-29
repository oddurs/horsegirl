---
id: 150
uid: 9395b669-8c09-4249-ab28-b92a0c70c8a0
title: The route phase orders the upright lines of a corridor in less than cubic time
type: chore
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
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

- [x] `tracks` gives the same tracks as today on the eleven diagrams of `crates/horsegirl-core/tests/layout.rs`: `layout.positions` does not change.
- [x] Two ranks of 1600 boxes with two links from each box take less than 1 s in a release build.

## 2026-11-25

From item 0122: tracks in route.rs now has a second loop after the row is built. Two neighbouring trunks of the row exchange their places where that removes a crossing and no step ties them. One round reads each pair of neighbours once, and each round that changes the row removes one crossing or more, so the rounds are at most the crossings of the corridor. A faster tracks must keep that exchange: without it 03-order-states draws with 3 crossings and not 1.

## 2026-11-26

Triage: v0.2 at p2, with 0155: the playground needs the layout fast on large files.

## 2026-11-28

Measured 2026-11-28 with links Ai -> Bi and Ai -> B(i+1 mod n): draw took 0.17 s at n=400 and 8.8 s at n=1600. Commit the generator as an example or a test, and time layout() alone.

## 2026-11-29

Criterion 1: cargo test -p horsegirl-core --test layout printed 'test result: ok. 41 passed' with layout.positions unchanged. A horsegirl binary from main and one from this branch drew byte-identical SVG for all 241 drawable files of examples/, spikes/layered-layout/corpus, corpus/horse and corridors of 50, 400 and 1600. scripts/task check exited 0.

## 2026-11-29

Criterion 2: cargo run --release -p horsegirl-core --example corridor -- 1600 printed 'layout of 3200 nodes took 0.530 s' (then 0.530, 0.522, 0.499 s). Main on the same machine: 9.062 s. n=200/400/800: 0.025/0.157/1.123 s before, 0.012/0.035/0.128 s after. A unit test counts calls of before() for a corridor of 200: 3,202,461 before, 595,561 after; it asserts under 800,000.

## 2026-11-29

Review round 1: untie restarted its search for loops after it freed each loop, so links from i -> to i, to (i xor 1) still took cubic work (2.38 s at n=1600). untie is now one depth-first search that goes on from the freed step: a moved step lands clear of every trunk, so freeing it only removes an order, and a finished trunk reaches no loop later. Criterion 2 rechecked for both shapes: target/release/examples/corridor 1600 ring printed 0.940, 0.641, 0.704 s and 1600 pairs printed 0.549, 0.399, 0.520 s (load average 11 on 10 cores). Comparisons at n=200: ring 595,561 before, 99,725 after; pairs 2,089,799 before, 99,799 after. The new test a_corridor_of_tied_pairs_unties_them_in_little_work fails on the old untie ('a corridor of 200 took 2089799 comparisons') and passes now. Criterion 1: the binary before this change and the one after drew byte-identical SVG for all 244 drawable files of examples/, spikes/layered-layout/corpus, corpus/horse and ring and pairs corridors of 50, 400 and 1600; layout.positions is unchanged. scripts/task check exited 0 with 372 tests passed.
