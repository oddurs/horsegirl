---
id: 295
uid: e511f5ba-56c5-4705-9c41-e94c27fda0d3
title: Down on cells, a link does not arrive at the port that another link leaves
type: bug
status: backlog
milestone: v0.3
created: 2026-12-23
updated: 2026-12-23
priority: p2
risk: low
surface: none
area: layout
effort: m
related:
- 234
- 248
---

## Problem

Down on cells, a link that arrives at a box can use the port that another link leaves from. The two share a column. The arrow head then sits on a line that also goes away from the box, and the line reads as a link with two heads. In `07-compiler`, `Fixes -> Source` and `Formatter -> Source` arrive where `Source -> Parse` leaves, so the picture reads as `Source <-> Parse`.

SPIKE-234 found these places in `spikes/layered-layout/corpus`, as (column, row) of `horsegirl draw --to text`: `05-sign-in` (28, 17) under `Sign in form` and (10, 50) under `Send code`; `07-compiler` (34, 3) under `Source`; `09-incident` (23, 56) under `Find cause`.

## Proposal

The place or route phase gives the arriving links of such a box a column of their own, apart from the column of the leaving links. Arriving links can still share one head with each other.

## Acceptance criteria

- [ ] In each place in the list above, the arriving links and the leaving links have different columns at the box.
- [ ] A test in `crates/horsegirl-core/tests/cells.rs` finds no head on a cell where a link from that box starts, in the diagrams of the spike.
- [ ] `crates/horsegirl-core/tests/layout.positions` does not change.
