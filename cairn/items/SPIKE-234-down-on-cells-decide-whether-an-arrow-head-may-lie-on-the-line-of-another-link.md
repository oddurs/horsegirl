---
id: 234
uid: 26ca5e5b-67d5-49a2-9655-3aa7f6948c64
title: Down on cells, decide whether an arrow head may lie on the line of another link
type: spike
status: backlog
milestone: v0.3
created: 2026-11-29
updated: 2026-11-30
priority: p2
risk: low
surface: none
effort: s
area: layout
related:
- 203
---

## Problem

Down on cells (`Options::CELLS`), the drawer of `crates/horsegirl-core/tests/cells.rs` finds arrow heads on the line of another link in `05-sign-in`, `07-compiler` and `09-incident` of `spikes/layered-layout/corpus`. Example: `07-compiler: the arrow head of link 10 lies on the line of another link at (34, 3)`. In most places, several links arrive at one point of a box. It is not known if a reader takes this as one merged arrow or as a fault.

## Proposal

Draw the three files on cells and look at each place. Decide whether links that arrive at one box share one head or each keep a column of their own. If they keep their own, file the change to the place or route phase.

## Acceptance criteria

- [ ] A note lists each head on another line in the three files, and says for each whether it is a merge or a fault.
- [ ] Each fault is in a new item, or the note says why there is none.

## 2026-11-30

Owner triage 2026-11-30: moved to v0.3. Whether merged arrow heads read well is a judgment about a terminal picture that already works; it is not needed to ship v0.2.
