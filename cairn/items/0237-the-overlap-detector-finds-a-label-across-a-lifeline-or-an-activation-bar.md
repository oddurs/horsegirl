---
id: 237
uid: d0b5bbc5-ccab-4ef7-92df-0908ea6b13ca
title: The overlap detector finds a label across a lifeline or an activation bar
type: feature
status: backlog
milestone: v0.2
depends_on:
- 56
created: 2026-11-29
updated: 2026-11-29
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

- [ ] A scene with a step label across the lifeline of another thing gives one overlap of the new kind. A test in `crates/horsegirl-core/tests/overlap.rs` holds this.
- [ ] A scene with a step label that shares room with an activation bar gives one overlap of the new kind. The same test file holds this.
- [ ] The checkout and sign-in stories through `layout::sequence::place` give `overlap::overlaps(&scene) == []`, and `tests/lens.rs` has no `across` helper.
- [ ] Every flow test in `tests/overlap.rs` and `tests/layout.rs` passes unchanged.
- [ ] `CHANGELOG.md` has an entry under Unreleased.
