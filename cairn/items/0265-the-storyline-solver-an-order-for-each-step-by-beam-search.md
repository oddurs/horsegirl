---
id: 265
uid: eb1a63a6-26a8-4786-a8dc-248c6ad1bede
title: 'The storyline solver: an order for each step by beam search'
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 84
created: 2026-12-01
updated: 2026-12-05
closed_at: 2026-12-05
priority: p2
risk: low
surface: svg
effort: m
area: layout
track:
- pictures
related:
- 85
---

## Problem

The storyline lens (LENS-85) draws each thing of a story as a line from left to right, and pulls two lines together at each step where the two things talk. No solver in the crate places such lines. SPIKE-84 chose the method and measured it. This item builds it.

## Proposal

A solver of its own, in `crates/horsegirl-core/src/layout/storyline.rs`, that places one story. It has three phases. The SPIKE-84 Answer gives the evidence for each choice, and `spikes/storyline/` is the reference: its `chosen` function and `y_home` with a slack of 30 are the method below. Where this text and the prototype disagree, the prototype's numbers are the reference.

Words: a *line* is a thing of the story. The lines are numbered in the order in which the steps first name them, `from` before `to`. A *slot* is one step; there are `T`. The *pair* of a slot is the `from` and `to` of its step. A step from a thing to itself has no pair. An *order* is a list of the lines from top to bottom. Two orders compare as lists, element by element.

1. **Order.** Give each slot an order with the pair next to each other.
   - A *move* takes an order and puts the pair, as one block, at any place among the other lines and in either orientation. Every other line keeps its place relative to the others. With `n` lines there are `2(n - 1)` moves. For a step with no pair, the only move keeps the order. The cost of a move is the crossings it makes: `|ra - at| + |rb - at| + (1 if a and b swap)`, where `ra` and `rb` count the other lines above `a` and `b` before the move, and `at` counts the other lines above the block after it. The crossings of a whole layout are the inversions between each two neighbouring slots.
   - **Greedy.** Start from the order `0, 1, ..., n - 1`. For each slot: if `a == b` or the pair are neighbours, keep the order. Otherwise there are two candidates: move `a` next to `b` or move `b` next to `a`, each on the side of the other that it comes from, so that it crosses only the lines between them. Both cross the same lines. Score each candidate by the next three steps: for each of them whose `from` and `to` are not neighbours, add the lines between them and move its `to` next to its `from` in the same way. The lower score wins. On a tie, `b` moves.
   - **Beam from a start order.** Slot 0 is free: the first order costs nothing, because the lines come into the picture in the order of slot 0. So layer 0 holds every move of the start order at cost 0, without duplicates, sorted as lists, and is never cut. For each later slot, extend every order of the layer before, in its order, by every move. For each new order keep the cost and the parent with the lowest cost; on a tie the parent met first stays. Sort the new orders by cost with a stable sort, starting from the orders sorted as lists, so ties of cost keep list order. Keep the first 16. At the end, take the first order with the lowest cost, and follow the parents back.
   - **Starts.** Greedy is the first candidate. Then run the beam from the order `0, 1, ..., n - 1` and from the last order of greedy. Then run it once more from the last order and from the middle order (slot `T / 2`, counted from 0, integer division) of the best candidate so far. A start that was tried is skipped. A candidate replaces the best only when it has fewer crossings, so on a tie the earlier start, and before all greedy, wins.
   - Each of these rules changes the result. With slot 0 charged and cut like the other slots, the method gives 68 crossings on the real stories of SPIKE-84, not 59.
2. **Height.** Work in integers with `i32`, in units of 10 (one unit is 10 in the picture). A rest column before slot 0 holds the order of slot 0 packed: gap 3 units (30) between each two neighbours. Then for each slot in turn:
   - The *packed* height of each line in this slot: from 0, gap 1 unit (10) inside the pair and 3 units (30) between any other two neighbours.
   - The *target* of each line: its height in the slot before, clamped to at most 3 units (30) from its packed height.
   - The heights: the pair exactly 1 unit (10) apart, any other two neighbours at least 3 units (30) apart, and the least sum of absolute distances to the targets. Solve it as isotonic median regression by pool-adjacent-violators on `target - packed`, where the pair is one item with two values and a block takes the lower median of its values. Pool-adjacent-violators runs from top to bottom: push each item as a block, then merge the last two blocks while the block above has the greater median.
   - Every block median lies in [-3, 3] units, so every line stays within 3 units (30) of its packed height, and the picture is at most the packed height plus 6 units (60). The minimum is per slot, given the slot before, not over the whole story.
   Shift every height so that the least is 0.
3. **Geometry.** Each slot is a flat run as wide as its label plus 8 (at least 24), and a slope 36 wide lies between two runs. A line changes height only on a slope. The label of a step, `k. label` as lanes writes it, sits 3 above the upper line of the pair (`LABEL_CUT`), centred on the run. The prototype used 4; the overlap detector holds a step label to its link only within `LABEL_CUT`, so at 4 the label of every step reads as off its link. The name of each line sits left of the rest column.

The scene gains a role for a line, because a lifeline is vertical and the detector reads it so (`overlap::across_lifeline`): `Role::Track`, one shape for each thing of the story, with the points of its line, drawn as a path with no arrow head. The step itself is a `Routed` step whose points go from the line of `from` to the line of `to` at the middle of the run, so the scene keeps one link for each step and direction stays visible. A step from a thing to itself has no points, and its label sits over its line. The new role changes the SVG contract, so the surface is `svg`.

The prototype keys an order by `[u8; 16]` and falls back to greedy above 16 lines. The solver keys an order by a `Vec` of line numbers, so it has no limit on the number of lines. No phase iterates a hash map; a `BTreeMap` keyed by the order is enough.

**Work budget.** The work of a beam grows as `n^2 T`: a review measured 0.4 s in WebAssembly for 60 things and 200 steps, and 2 to 5 s for 100 x 300, and the playground draws on every keystroke. So `BUDGET = 10_000_000` counts lines placed by moves: one beam costs at most `s (s + 16 (T - 1)) n` with `s = 2(n - 1)`. Only as many beams run as the budget holds, and a story over the budget for one beam gets the orders of greedy, the prototype's fallback. The budget is a count, not a time, so the result is the same on every machine. A story of 12 x 40 needs 682,176 for four beams, so the stories of SPIKE-84 are not affected.

Time is information, not a criterion: SPIKE-84 measured medians of 3.1 to 12.1 ms for 12 x 40 on a loaded machine. The work bound below is what a test holds.

## Acceptance criteria

- [x] On the 19 real stories of SPIKE-84 (examples/checkout, tests/stories/sign-in and fan, and the 16 diagrams of corpus/sequence through `mermaid::convert`) the orders give at most 59 crossings in all, and each story gives at most the crossings of greedy. A test holds this.
- [x] On the 20 synthetic stories of SPIKE-84 (`synthetic(seed, 12, 40, calls)` for the seeds 1 to 10, both kinds, copied from the prototype into the test) the orders give at most 1023 crossings in all. A test holds this.
- [x] The checkout story gives 1 crossing and the sign-in story gives 1 crossing. A test holds this.
- [x] Each slot has the two lines of its pair exactly 10 apart, and every other two neighbours at least 30 apart. A property test over seeded stories of up to 12 things and 40 steps holds this.
- [x] Every line is within 30 of its packed height in each slot, and the picture of each of the 20 synthetic stories is at most 1.5 times its packed height, (things - 1) x 30. A test holds this.
- [x] The solver counts the moves it evaluates. For each of the 20 synthetic stories the count is at most `4 x 2(n - 1) x (2(n - 1) + 16 (T - 1))`, which is 56,848 for 12 things and 40 steps. A test holds this. With `side = 2(n - 1)`, the exact worst case is `side + side^2 + 16 (T - 2) side` moves for each beam, for four beams; the bound is that worst case plus `4 x 15 x side`. A story reaches the worst case, 55,528 at 12 x 40, when all four beams run, so the margin is not a tuned one.
- [x] A story of 17 things places without a panic, and gives at most the crossings of greedy. A test holds this.
- [x] `overlap::overlaps` gives no overlap for checkout and sign-in drawn through the solver, with a rule for `Role::Track` that a label must not touch a track and a track may cross a track.
- [x] Two runs give the same positions, natively and under `scripts/task test:core`.
- [x] A story with no steps places nothing and does not panic.
- [x] `docs/design.md` names six solvers, the storyline solver among them, where it now says "Five solvers serve every lens".
- [x] `CHANGELOG.md` has an entry under Unreleased for the new role.

## Proposed risk: low -> high (Oddur Sigurdsson, 2026-12-01)

A new solver and a new scene role change the SVG contract; 0056, the sequence solver, was high for the same reason.

## 2026-12-01

Built in crates/horsegirl-core/src/layout/storyline.rs, tests in crates/horsegirl-core/tests/storyline.rs (14 tests). Evidence: real 59 crossings in total, each story at most greedy, checkout 1, sign-in 1; synthetic 1023; most moves 55,528 against the bound 56,848; every slot of the 20 synthetic stories within 3 units of packed and at most 1.5 x packed height. A scratch comparison with the prototype (spikes/storyline with an --orders mode added, not committed) matched orders, heights, crossings, greedy crossings and moves on all 279 stories: the 39 of SPIKE-84 and 240 held-out at 5x15, 7x30, 12x40 and 16x60. The test pins a digest of the orders and heights of the 39 stories; it passes natively and in wasm32-wasip1 under scripts/task test:core. Flipping any one of four tie rules (greedy tie, parent tie, best-candidate tie, stable sort) fails the suite. Deviations: no greedy fallback above 16 things, as the item text says (the prototype key limit is gone). A step label sits LABEL_CUT (3) above its track, not 4, so the existing LabelOffLink rule of the detector holds it. A step from a thing to itself keeps its label in the scene with no link; the detector reads it as on the track of its thing. Step labels are measured as the model states them; the lens numbers them first, as lanes does.

## 2026-12-01

Review fixes: added BUDGET = 10,000,000 (lines placed by moves; one beam costs at most s(s + 16(T - 1))n). Above it fewer beams run, and greedy alone when no beam fits, because a review measured 0.4 s in wasm at 60 x 200 and 2 to 5 s at 100 x 300 while the playground draws on every keystroke. The 39 SPIKE-84 stories and 12 x 40 need at most 682,176 and are not affected. Corrected the Geometry text: the label sits LABEL_CUT (3) above the line, because the detector holds a step label to its link only within LABEL_CUT.
