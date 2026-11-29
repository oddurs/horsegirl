---
id: 214
uid: f59577dc-9e12-4018-aaf7-134e376a06cc
title: The scene holds a link for each step, lifelines, activation bars and lanes
type: feature
status: doing
milestone: v0.2
assignee: Oddur Sigurdsson
claimed: 2026-11-29
depends_on:
- 31
- 55
- 186
created: 2026-11-29
updated: 2026-11-29
priority: p0
risk: high
surface: svg
effort: m
area: render
---

## Problem

The scene holds one box for each thing and one path for each link of the model (`Placement`, `crates/horsegirl-core/src/scene.rs:114` at 253a5e5). A sequence needs one arrow for each step, and a link can repeat in a story. It also needs lifelines and activation bars. Lanes need lane bands and one box for each step that reaches a thing. The SPIKE-186 Answer gives the types.

## Proposal

Add to the scene what the SPIKE-186 Answer sketches: the roles `Lifeline`, `Activation` and `Lane`, `Shape::step: Option<StepOf>`, and the `Placement` fields `story`, `steps`, `lifelines`, `activations`, `lanes` and `occurrences`. `build` turns each into shapes. The JSON, the SVG backend and the overlap detector learn the new roles. A flow sets none of the new fields, so its bytes stay the same. No lens uses the new fields yet: 0056 and LENS-58 fill them.

## Acceptance criteria

- [ ] `Role` has `Lifeline`, `Activation` and `Lane`, and `Role::as_str` gives `lifeline`, `activation` and `lane`. `Shape` has `step`, and `Placement` has the six fields of the SPIKE-186 Answer.
- [ ] `crates/horsegirl-core/tests/checkout.scene.json`, `tests/checkout.svg` and `tests/layout.positions` are unchanged.
- [ ] A placement with two steps of one link gives two `link` shapes with steps 1 and 2, and each label has the step of its link. `to_json` writes `"step"` and `"reply"` only on a shape with a step. A test in `crates/horsegirl-core/tests/scene.rs` holds this.
- [ ] The SVG backend draws a lifeline as a dashed line, an activation as a box and a lane as a band behind every other shape. A reply has the classes `link reply`, and each shape with a step has `data-step="<n>"`. A test in `crates/horsegirl-core/tests/svg.rs` holds each one.
- [ ] The overlap detector reports no collision for a link that passes through a lane, reports two lanes that share pixels as `Kind::Boxes`, and reports a lifeline across the box of another thing as `Kind::LinkOnThing`. A test in `crates/horsegirl-core/tests/overlap.rs` holds each one.
- [ ] `Kind::LabelOffLink` reads a label as on its link when its box, grown by `LABEL_CUT` on each side, meets the link. A label above a level link at `LABEL_CUT` is on it. A loop label `LABEL_CUT` right of its loop is on it, and a loop label `LABEL_PAD` (12) right of its loop is off it. The flow tests in `tests/overlap.rs` and `tests/layout.rs` pass unchanged.
- [ ] `CHANGELOG.md` has an entry under Unreleased for the new roles and classes.

## Proposed priority: p2 -> p0 (Oddur Sigurdsson, 2026-11-29)

LENS-57 and LENS-58 are p0 and depend on it

## Proposed risk: low -> high (Oddur Sigurdsson, 2026-11-29)

It changes the SVG contract and the overlap rules that every lens is held to

## 2026-11-29

From SPIKE-186 review round 4: in the prototype a loop label sits exactly LABEL_CUT right of its loop, so its box grown by LABEL_CUT touches the loop and meets it only within the 0.01 SLACK. Criterion 6 holds only when the detector compares inclusively (a touch is a meet). Write the test of criterion 6 at exactly LABEL_CUT.

## Accepted risk: high (Oddur Sigurdsson, 2026-11-29)

Proposed by Oddur Sigurdsson on 2026-11-29.

## Accepted priority: p0 (Oddur Sigurdsson, 2026-11-29)

Proposed by Oddur Sigurdsson on 2026-11-29.

## 2026-11-29

Implementation is in the worktree, not yet committed. Tests pass (cargo test --workspace), clippy -D warnings is clean, and the golden files are unchanged. The spike placements drawn through the crate give no overlaps except fan-lanes Links 6. Next steps: wait for scripts/task check to pass, commit, tick the criteria, then open a PR with the body in .scratch/214/pr.md. Criterion 6 conflicts with the flow test the_label_of_a_link_has_its_centre_on_the_link, so the grown-box rule applies to step labels only.
