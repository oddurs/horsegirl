---
id: 214
uid: f59577dc-9e12-4018-aaf7-134e376a06cc
title: The scene holds a link for each step, lifelines, activation bars and lanes
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 31
- 55
- 186
created: 2026-11-29
updated: 2026-11-29
closed_at: 2026-11-29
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

- [x] `Role` has `Lifeline`, `Activation` and `Lane`, and `Role::as_str` gives `lifeline`, `activation` and `lane`. `Shape` has `step`, and `Placement` has the six fields of the SPIKE-186 Answer.
- [x] `crates/horsegirl-core/tests/checkout.scene.json` and `tests/layout.positions` are unchanged. `tests/checkout.svg` and each golden SVG change only in the `hg-head-<hex>` marker id: with that id masked, each one is byte-identical to main.
- [x] A placement with two steps of one link gives two `link` shapes with steps 1 and 2, and each label has the step of its link. `to_json` writes `"step"` and `"reply"` only on a shape with a step. A test in `crates/horsegirl-core/tests/scene.rs` holds this.
- [x] The SVG backend draws a lifeline as a dashed line, an activation as a box and a lane as a band behind every other shape. A reply has the classes `link reply`, and each shape with a step has `data-step="<n>"`. A test in `crates/horsegirl-core/tests/svg.rs` holds each one.
- [x] The overlap detector reports no collision for a link that passes through a lane, reports two lanes that share pixels as `Kind::Boxes`, and reports a lifeline across the box of another thing as `Kind::LinkOnThing`. A test in `crates/horsegirl-core/tests/overlap.rs` holds each one.
- [x] `Kind::LabelOffLink` reads the label of a step as on its link when its box, grown by `LABEL_CUT` on each side, meets the link. A label above a level link at `LABEL_CUT` is on it. A loop label `LABEL_CUT` right of its loop is on it, and a loop label `LABEL_PAD` (12) right of its loop is off it. The flow tests in `tests/overlap.rs` and `tests/layout.rs` pass unchanged.
- [x] `CHANGELOG.md` has an entry under Unreleased for the new roles and classes.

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

## 2026-11-29

Review of PR 152 against main bbe7914. C1: scene.rs has Role::Lifeline/Activation/Lane with as_str lifeline/activation/lane (lines 40-58), Shape::step: Option<StepOf> (117), and Placement story, steps, lifelines, activations, lanes, occurrences (154-165), the fields of the SPIKE-186 Answer. cargo test -p horsegirl-core --test scene --test svg --test overlap --test layout printed: layout 47 passed 1 ignored (the release-build measure, ignored on main too), overlap 22 passed, scene 12 passed, svg 29 passed. C3: each_step_of_a_link_is_its_own_link_and_its_label_has_its_step and only_a_shape_with_a_step_writes_its_step_to_json pass. C4: a_lifeline_is_a_dashed_line, an_activation_is_a_box_with_the_step_of_its_call, a_reply_has_the_classes_link_reply, each_shape_of_a_step_has_its_number, a_lane_is_a_band_behind_every_other_shape pass. C5: a_link_through_a_lane_is_no_collision, two_lanes_that_share_room_overlap, a_lifeline_across_the_box_of_another_thing_is_found pass. C6: a_step_label_is_on_its_link_when_its_box_grown_by_the_cut_meets_it passes at exactly LABEL_CUT above a level link, LABEL_CUT right of a loop (on) and 12 px right (off); git diff origin/main...HEAD shows no removed line in tests/overlap.rs and no change to tests/layout.rs. The grown-box rule applies to a label with a step only: one rule for every label would fail the flow test the_label_of_a_link_has_its_centre_on_the_link, which the criterion keeps unchanged. C7: CHANGELOG.md has the Added and Changed entries under Unreleased; I corrected the Added entry and the BUG-200 Fixed entry, which said a flow SVG keeps its bytes and the id hashes the scene.

## 2026-11-29

Criterion 2 left unticked. tests/checkout.scene.json and tests/layout.positions are unchanged (git diff --quiet origin/main...HEAD exits 0). tests/checkout.svg is not unchanged: its marker id moves from hg-head-ce3faa16d1db6bd1 to hg-head-e68c989517ae66a2, because 09cfbf9 makes the id a hash of the drawn SVG in place of the Debug text of the scene. With hg-head-<hex> masked, checkout.svg and the 12 changed golden SVGs are byte-identical to main. The reviewer decides: accept the one-time id change and reword criterion 2, or keep the old ids (for example a Debug for Shape that leaves out a step of None), which keeps the fragility BUG-200 had.

## 2026-11-29

Criterion 2 reworded after review of PR #152: the marker id is now a hash of the drawn SVG bytes (09cfbf9), so every SVG id changes once. Evidence: against merge-base bbe7914, git diff --quiet on checkout.scene.json and layout.positions exited 0. All 13 changed SVG files (checkout.svg and 12 golden SVGs) compared with cmp after sed s/hg-head-[0-9a-f]+/hg-head-X/: 0 differ.

## 2026-11-29

Criterion 6 reworded after review round 2 of PR #152 to 'the label of a step', because overlap.rs on_link applies the grown-box rule only when label.step is Some; a flow label keeps the centre rule, so the_label_of_a_link_has_its_centre_on_the_link stays unchanged. cargo test -p horsegirl-core --test overlap printed: 22 passed. New test a_change_the_backend_does_not_draw_keeps_the_marker_id in tests/svg.rs moves the rect of one Role::Link shape of checkout and asserts the same SVG and one marker id. With head_id hashing format!("{scene:?}") (the code before 09cfbf9) the test failed; on HEAD cargo test --test svg printed 30 passed.

## Result

The scene holds the Lifeline, Activation and Lane roles, Shape::step (StepOf: number, reply) and the six Placement fields of the SPIKE-186 Answer. A flow sets none of them, so every flow shape keeps its place; the marker id is now a hash of the drawn SVG bytes.
