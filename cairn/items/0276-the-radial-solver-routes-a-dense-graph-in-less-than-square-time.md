---
id: 276
uid: 31928851-a6dc-4c28-98f9-b755bbe4a979
title: The radial solver routes a dense graph in less than square time
type: feature
status: backlog
milestone: later
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: low
surface: none
effort: m
area: layout
related:
- 257
---

## Problem

The radial solver of 0257 holds each path that it tries against every line
drawn so far. On a dense graph whose links skip rings, the time grows faster
than the square of the number of links. Best of three, release build, on a
loaded machine: graphs ringed by hops of 200 and 500 nodes take 0.01 s and
0.09 s. Random rings with 1.5 links a node take 0.11 s at 441 nodes and 0.52 s
at 841. With 3 links a node they take 0.42 s at 441 and 2.27 s at 841.

## Proposal

Keep the parts of the drawn lines and the boxes in a grid of cells, in a
fixed order, so that a path is held only against the parts in the cells it
passes. The output must stay the same bytes: the tests and
`tests/radial.positions` must pass unchanged.

## Acceptance criteria

- [ ] A random graph of 841 nodes on 29 rings with 3 links a node lays out in under 0.5 s in a release build.
- [ ] `tests/radial.positions` and every radial test pass with no change.
