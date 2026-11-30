---
id: 249
uid: 141631c3-7be1-46a2-90b5-a485063cf7c0
title: The E0412 typo fix merges numbered names such as BB0_state and BB2_state
type: bug
status: backlog
milestone: v0.2
created: 2026-11-30
updated: 2026-11-30
priority: p1
risk: low
surface: diagnostics
effort: s
area: check
---

## Problem

The E0412 fix is safe, and `fix` applies it with no question. It takes a name written once as a typo of a name one edit away that is written more often. Names that differ in one digit are often different things. `fix` on `corpus/flowcharts/0012.mmd` writes `BB2_state -> Gate1_state` for `BB0_state --> Gate1_state`, and `BB2_state -> BB2_state` for `BB1_state --> BB2_state`. The picture loses three blocks and gains two loops. Found while working on BUG-246: the model test of `crates/horsegirl-core/tests/check.rs` leaves the typo fix out for this reason.

## Reproduction

```
Block0 -> Gate
Block1 -> Block2
Block2 -> Block3
Gate -> Block2
```

`horsegirl fix` writes `Block2 -> Gate`, `Block2 -> Block2` twice and `Gate -> Block2`.

## Proposal

Give no typo fix, or only a suggested one, when the two names differ only in a digit. A digit that changes is more often a sequence than a typo.

## Acceptance criteria

- [ ] `fix` on the reproduction leaves the file as it is. A test in `crates/horsegirl-core/tests/check.rs` holds this.
- [ ] `fix` on `corpus/flowcharts/0012.mmd` keeps `BB0_state`, `BB1_state` and `BB3_state`.
- [ ] The model test of `crates/horsegirl-core/tests/check.rs` runs with the typo fix too, or says in a comment why it cannot.

## 2026-11-30

Owner triage 2026-11-30: p1. A safe fix that merges two distinct names changes what the file means, the same promise as BUG-246.
