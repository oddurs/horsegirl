---
id: 237
uid: d0b5bbc5-ccab-4ef7-92df-0908ea6b13ca
title: The overlap detector finds a label across a lifeline or an activation bar
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 56
created: 2026-11-29
updated: 2026-11-30
closed_at: 2026-11-30
priority: p2
risk: low
surface: diagnostics
effort: s
area: check
---

## Problem

`overlap::overlaps` does not read lifelines for labels, and it does not read activation bars at all (`crates/horsegirl-core/src/overlap.rs`, module doc). A sequence label that lies across a lifeline or a bar is a collision that a reader sees, but `describe` and the corpus gate count 0 for it. 0056 holds the sequence solver to this rule with a helper in `crates/horsegirl-core/tests/lens.rs` (`across`), not with the detector.

## Proposal

Add a `Kind` for a label of a step that lies across a lifeline or shares room with an activation bar. A label whose box only touches a lifeline is no collision, as a border is not. Move the test helper `across` of `tests/lens.rs` to the detector, and let the 0056 tests call `overlaps`.

## Acceptance criteria

- [x] A scene with a step label across the lifeline of another thing gives one overlap of the new kind. A test in `crates/horsegirl-core/tests/overlap.rs` holds this.
- [x] A scene with a step label that shares room with an activation bar gives one overlap of the new kind. The same test file holds this.
- [x] The checkout and sign-in stories through `layout::sequence::place` give `overlap::overlaps(&scene) == []`, and `tests/lens.rs` has no `across` helper.
- [x] Every flow test in `tests/overlap.rs` and `tests/layout.rs` passes unchanged.
- [x] `CHANGELOG.md` has an entry under Unreleased.

## 2026-11-30

Ran cargo test -p horsegirl-core --test overlap: 24 passed, including a_step_label_across_a_lifeline_overlaps_it and a_step_label_that_shares_room_with_a_bar_overlaps_it (one overlap of Kind::LabelOnLifeline each; a lifeline on the box border gives none). Ran scripts/task check: exit 0. The checkout and sign-in tests in tests/lens.rs call overlaps through collisions() and pass; the across helper is gone (grep finds none). tests/layout.rs flow tests pass unchanged. CHANGELOG.md has an entry under Unreleased > Changed.
