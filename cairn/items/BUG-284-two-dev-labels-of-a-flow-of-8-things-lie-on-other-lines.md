---
id: 284
uid: 3b998106-e0ca-42c9-9aa2-4192de5cc6d3
title: Two dev labels of a flow of 8 things lie on other lines
type: bug
status: backlog
milestone: later
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: low
surface: svg
effort: m
area: layout
related:
- 176
- 89
---

## Problem

SPIKE-89 imported a real Cargo workspace of 8 crates and 17 links. `horsegirl describe` gives "2 overlaps and 3 crossings" for its flow. In the picture, the label `dev` of `cli -> wasm` stands on the trunk that leaves `cli`, where other lines cross it, and the label `dev` of `bury -> syntax` stands where an upright line passes. With the two `dev` links left out, the flow has 0 overlaps.

The file, with the crate names shortened:

```
bury -> core
bury -> ledger
bury -> syntax: dev
cli -> bury
cli -> core
cli -> ledger
cli -> syntax
cli -> world
cli -> wasm: dev
syntax -> core
wasm -> bury
wasm -> core
wasm -> ledger
wasm -> syntax
world -> core
world -> foreign
world -> ledger
```

## Proposal

Find which overlap kinds `overlap::overlaps` reports for this file, then give each label a place that no other line crosses, as item 0176 proposes for a corridor.

## Acceptance criteria

- [ ] A test draws the file above as a flow and finds 0 overlaps.
- [ ] Every flow test that passes today still passes.

## 2026-12-01

The crate names in the file are the real crates of the public repository nether-c (github.com/oddurs/nether-c, commit 9b365ac), with the prefix nether- removed. With the two dev links left out, overlaps fall from 2 to 0 but crossings rise from 3 to 17: removing two links should not add 14 crossings, so this may be a second layout fault, in the order of the layers.
