---
id: 213
uid: 7eb0e985-d0cd-472b-b1f3-2a8ad6d9ff55
title: Links between the same two things keep apart at a node with loops
type: bug
status: backlog
milestone: later
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: none
effort: s
area: layout
---

## Problem

Item 0147 gives each of two links between the same two things a lane of its own: a height off the middle of each box where the link leaves and arrives. The loops of a node stand at the right side of its box, the first above the middle and the second under it. So a lane cannot leave a node with two loops or more, and those links leave on one line and part only where they arrive. The overlap detector reports the pair as `Links`. Beside a node with one loop, the lanes are all under the middle, and three lanes in a 36 px box are 7 px apart, so a line runs through the label of the next lane.

A file cannot state two links from one thing to itself, or the same link twice, so only a graph built by a generator or another lens reaches this. In `no_generated_graph_has_a_fault` (seed 7), graph 226 has a pair at a node with two loops, and graphs 53 and 233 have three links beside a node with one loop.

## Proposal

Give the loops of a node room for the lanes that leave it: move each loop column past the outermost lane, or put the lanes of such a node in the gap between the loop columns. Then remove the allowance for `pairs_at_loops` and lower the count of crossed labels in `crates/horsegirl-core/tests/layout.rs`.

## Acceptance criteria

- [ ] Two links between the same two things that leave a node with two loops lie on no part of each other.
- [ ] Three links between the same two things beside a node with one loop draw no line through the label of another of them.
- [ ] `no_generated_graph_has_a_fault` counts no pair at loops, and its count of crossed labels falls by four.
