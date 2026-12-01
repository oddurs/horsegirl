---
id: 265
uid: eb1a63a6-26a8-4786-a8dc-248c6ad1bede
title: 'The storyline solver: an order for each step by beam search'
type: feature
status: backlog
milestone: v0.3
depends_on:
- 84
created: 2026-12-01
updated: 2026-12-01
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

A solver of its own, in `crates/horsegirl-core/src/layout/storyline.rs`, that places one story. It has three phases. The SPIKE-84 Answer gives the evidence for each choice and the numbers that the criteria quote.

Words: a *line* is a thing of the story. A *slot* is one step. The *pair* of a slot is the two things of its step. A step from a thing to itself has no pair.

1. **Order.** Give each slot an order of the lines, top to bottom, with the pair next to each other. A *move* takes the order of the slot before and puts the pair, as one block, at any place and in either orientation; every other line keeps its place relative to the others. The cost of a move is the number of crossings it makes: `|ra - at| + |rb - at| + (1 if the two swap)`, where `ra` and `rb` count the other lines above `a` and `b` before the move, and `at` counts them above the block after it.
   - Greedy: from the order of first mention, move the pair together with the cheaper of two moves (`a` next to `b`, or `b` next to `a`); on a tie, the move wins that makes fewer crossings over the next three steps when each of them moves its `b` next to its `a`, and on a second tie `b` moves.
   - Beam: from a start order, keep the 16 cheapest orders of each slot (ties by the order itself, compared as a list), extend each by every move, and keep for each order the cheapest parent. Start from the order of first mention and from the last order of greedy; then start once more from the last order and the middle order (slot `T / 2`, counted from 0) of the best result so far. A start that was tried is skipped.
   - Take the cheapest of greedy and the beams. Greedy wins a tie.
2. **Height.** A rest column before slot 1 holds the order of slot 1 with each gap 30. Then each slot in turn: the pair is exactly 10 apart, any other two neighbours at least 30 apart, and the lines move as little as these gaps allow from the slot before (least sum of absolute moves). Solve it as isotonic median regression by pool-adjacent-violators on `y - offset`, where the pair is one item with two targets and a block takes the lower median of its targets. Shift every height so that the least is 0.
3. **Geometry.** Each slot is a flat run as wide as its label plus 8 (at least 24), and a slope 36 wide lies between two runs. A line changes height only on a slope. The label of a step, `k. label` as lanes writes it, sits 4 above the upper line of the pair, centred on the run. The name of each line sits left of the rest column.

The scene gains a role for a line, because a lifeline is vertical and the detector reads it so (`overlap::across_lifeline`): `Role::Track`, one shape for each thing of the story, with the points of its line, drawn as a path with no arrow head. The step itself is a `Routed` step whose points go from the line of `from` to the line of `to` at the middle of the run, so the scene keeps one link for each step and direction stays visible. A step from a thing to itself has no points, and its label sits over its line. The new role changes the SVG contract, so the surface is `svg`.

Only `+`, `-`, comparisons and halving touch a float, so the bytes are the same natively and in WebAssembly. No phase iterates a hash map.

The prototype is not committed. SPIKE-84 describes it, and its numbers are the reference.

## Acceptance criteria

- [ ] On the 19 stories of SPIKE-84 (examples/checkout, tests/stories/sign-in and fan, and the 16 diagrams of corpus/sequence through `mermaid::convert`) the orders give 59 crossings in all, and each story gives at most the crossings of greedy. A test holds the total.
- [ ] The checkout story gives 1 crossing and the sign-in story gives 1 crossing. A test holds this.
- [ ] Each slot has the two lines of its pair exactly 10 apart, and every other two neighbours at least 30 apart. A property test over seeded stories of up to 12 things and 40 steps holds this.
- [ ] `overlap::overlaps` gives no overlap for checkout and sign-in drawn through the solver, with a rule for `Role::Track` that a label must not touch a track and a track may cross a track.
- [ ] A story of 12 things and 40 steps places in less than 5 ms, median of 31 runs, in a release build. The pull request states the number and the machine.
- [ ] Two runs give the same positions, natively and under `scripts/task test:core`.
- [ ] A story with no steps places nothing and does not panic.
- [ ] `CHANGELOG.md` has an entry under Unreleased for the new role.

## Proposed risk: low -> high (Oddur Sigurdsson, 2026-12-01)

A new solver and a new scene role change the SVG contract; 0056, the sequence solver, was high for the same reason.
