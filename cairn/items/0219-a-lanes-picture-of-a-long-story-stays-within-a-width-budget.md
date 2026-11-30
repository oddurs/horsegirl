---
id: 219
uid: 80741ddc-c61c-40c6-b56e-e522ac324707
title: A lanes picture of a long story stays within a width budget
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 186
created: 2026-11-29
updated: 2026-11-30
closed_at: 2026-11-30
priority: p2
risk: low
surface: diagnostics
effort: s
area: lens
related:
- 58
---

## Problem

A lanes picture draws one box for each step, so its width grows with the number of steps. In the SPIKE-186 prototype, sign-in is 1857.35 px wide for 11 steps. No budget limits the width of a lanes picture, and no diagnostic tells the writer when a story is too long for one picture.

## Proposal

Set a width budget for a lanes picture, measured on the sign-in fixture of LENS-58. Over the budget, the lens gives a note that names the story and says to split it, as N0300 does for a folded flow.

## Acceptance criteria

- [x] The width budget for a lanes picture is written in `docs/lenses.md` or in the lens code, with the reason for the number.
- [x] A story whose lanes picture is wider than the budget gives a note that names the story and says to split it. A test holds this.
- [x] The sign-in fixture of LENS-58 stays within the budget, or the test states why not.

## 2026-11-30

Evidence at 7de7d5a. Criterion 1: lens::LANES_WIDTH = 2400.0 in crates/horsegirl-core/src/lens.rs, with the reason (a 1920 px screen shows 14 px labels at 11 px), and the same text in docs/lenses.md under lanes. Criterion 2: cargo test -p horsegirl-core --test lens a_lanes_picture: a_lanes_picture_wider_than_its_budget_says_to_split_the_story and a_lanes_picture_too_wide_at_its_first_step_says_to_shorten_it passed. horsegirl check on sign-in written twice (22 steps) printed: note[N0301]: The lanes picture of the story sign in twice is 3678 px wide, and a lanes picture stays within 2400 px ... Split the story: steps 1 to 14 fit in one picture. The test checks that 14 steps fit and 15 do not. Criterion 3: the_sign_in_story_stays_within_the_width_of_a_lanes_picture passed (1857.35 px, no N0301). scripts/task check exit 0. check of a 110-step story takes 66 ms in release.

## 2026-11-30

Fix round 2: committed the forward split search as 89a6ce1. cargo test -p horsegirl-core --lib split_point: 1 passed. scripts/task check: exit 0. Release check on sign-in repeated: 22 steps 4 ms, 110 steps 6 ms, 550 steps 21 ms, split 'steps 1 to 14'.
