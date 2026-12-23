---
id: 234
uid: 26ca5e5b-67d5-49a2-9655-3aa7f6948c64
title: Down on cells, decide whether an arrow head may lie on the line of another link
type: spike
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-12-23
closed_at: 2026-12-23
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

- [x] A note lists each head on another line in the three files, and says for each whether it is a merge or a fault.
- [x] Each fault is in a new item, or the note says why there is none.

## 2026-11-30

Owner triage 2026-11-30: moved to v0.3. Whether merged arrow heads read well is a judgment about a terminal picture that already works; it is not needed to ship v0.2.

## 2026-12-23

Decision: links that arrive at one box in the same direction share one head. That is a merge and it reads well. A head must not share its column with a link that leaves the box, and no line may draw over a head. So arriving links do not each get a column of their own.

Places found down on cells, as (column, row) of `horsegirl draw --to text`, at 96cd0a3. "Erased" means that the terminal picture shows a line where the head was.

`05-sign-in`:
- (28, 17) `Too many tries` and `Email owner -> Sign in form`, on the line to `Check password` and `Reset password`: fault, reads as two-way. BUG-295.
- (28, 46) `Wrong password -> Too many tries`: fault, erased. BUG-294.
- (10, 50) `Code expired -> Send code`, on the line to `Enter code`: fault, reads as two-way. BUG-295.
- (10, 66) `Check password` and `Enter code -> Issue session`: merge.
- (29, 66) `Enter code -> Code expired`: fault, erased. BUG-294.
- (46, 66) `Lock account` and `Reset password -> Email owner`: fault, erased. BUG-294.
- (10, 75) `Has session` and `Issue session -> Home`: merge.

`07-compiler`:
- (34, 3) `Fixes` and `Formatter -> Source`, on the line `Source -> Parse`: fault, reads as two-way. BUG-295.
- (59, 25) `Tree -> Formatter`: fault, erased. BUG-294.
- (44, 43) `Lens` and `Earlier positions -> Layout`: merge.
- (15, 54) `Parse diagnostics` and `Check diagnostics -> Fixes`: fault, erased. BUG-294.

`09-incident`:
- (10, 20) `On call paged` and `Escalate to lead -> Acknowledged`: merge.
- (23, 52) `Assign commander` and `Open channel -> Find cause`: merge.
- (23, 56) `Pull in experts` and `Verify recovery -> Find cause`, on the lines that leave `Find cause`: fault, reads as two-way. BUG-295.
- (60, 74) `Unknown -> Pull in experts`: fault, erased. BUG-294.
- (20, 87) the three links to `Verify recovery`: fault, erased. BUG-294.
- (31, 103) the two links to `Update status page`: merge.
- (22, 112) the two links to `Action items`: merge.
