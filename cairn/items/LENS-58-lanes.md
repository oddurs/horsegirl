---
id: 58
uid: 6cea6647-3a30-439a-b72d-913888f47abe
title: lanes
type: lens
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 55
- 59
- 186
- 214
- 215
created: 2026-11-25
updated: 2026-11-30
closed_at: 2026-11-29
priority: p0
risk: medium
surface: language
effort: m
area: lens
track:
- pictures
---

## The question this picture answers

Where the handoffs between owners are.

## Dials

`x: step` · `y: owner`

## Facts it needs

A story, and an owner on every thing in it. A thing with no owner goes in the lane `no owner`, and warning W0221 lists the things with no owner.

## Solver

The layered solver with pinned ranks and lanes (0215). SPIKE-186 decided it. A lane for each owner, in the order the story first meets it. Rank 0 holds the source of the first step, and step `k` runs from the latest box of its source to a new box of its target in rank `k`; a source with no box yet gets one in rank `k - 1`. So a thing that a story reaches three times has three boxes, and every step runs to the right.

## Example

```
show lanes of checkout
```

## Acceptance criteria

- [x] `show lanes of checkout` draws 5 lanes from top to bottom in the order Apps, Platform, Commerce, Growth, External, 8 thing boxes and 7 links, and `overlap::overlaps(&scene) == []`. A test in `crates/horsegirl-core/tests/lens.rs` holds this.
- [x] Each step label starts with its number, such as `1. POST /checkout`, and each box that a step reaches has that step. A test holds this.
- [x] `spikes/scene-for-stories/stories/sign-in.horse`, copied to a test fixture, draws 12 boxes, 6 of them Auth, and every link ends to the right of where it starts. A test holds this.
- [x] `spikes/scene-for-stories/stories/fan.horse` (`A -> B` three times, then `B -> A` three times, A and B in two lanes), copied to a test fixture, gives `overlap::overlaps(&scene) == []`, and no step label lies on the line of another step. The prototype gives 6 `Links` overlaps, because the steps that leave one box share one line. A test holds this.
- [x] `describe` of the checkout picture says `7 steps across 5 owners. 6 handoffs.` A test in `crates/horsegirl-core/tests/describe.rs` holds this.
- [x] `show lanes` in a file with no story gives E0301, and the message says to write `story <name> { ... }`.
- [x] A file with a thing in the story that has no owner gives W0221, and the message names the thing.
- [x] `docs/lenses.md`, from `lens::reference_markdown`, lists `lanes` with the dials `x: step` and `y: owner`, the need `story` and the solver `layered`.
- [x] `CHANGELOG.md` has an entry under Unreleased.

## 2026-11-29

Criterion 4 added from SPIKE-186 review round 3: under 'step k runs from the latest box of its source', steps that leave one box share one line (prototype fan-lanes: Links 6). Choose a lane for each step that leaves a box, as #130 does for two links between two things, or a detector rule that allows a fan from one box.

## 2026-11-29

Evidence at 344f22e. cargo test -p horsegirl-core --test lens: 54 passed. Criterion 1: show_lanes_of_checkout_draws_five_lanes_in_story_order_with_no_overlap (lanes Apps, Platform, Commerce, Growth, External top to bottom, 8 Thing, 7 Link, overlaps == []). 2: each_step_label_starts_with_its_number_and_each_box_has_the_step_that_reaches_it. 3: sign_in_draws_a_box_for_each_step_and_every_step_runs_to_the_right (12 boxes, 6 Auth, tests/stories/sign-in.horse). 4: steps_that_leave_one_box_do_not_share_a_line on tests/stories/fan.horse; with the route change switched off the same test printed 6 'link A -> B lies on link A -> B' / 'B -> A' overlaps, with it 0. 6: lanes_in_a_file_with_no_story_says_to_write_one (E0301, message has story <name> { ... }). 7: a_thing_of_the_story_with_no_owner_gives_w0221_and_the_lane_no_owner. 8: the_lanes_lens_is_declared_as_dials and the_reference_lists_each_lens_with_its_dials (docs/lenses.md row lanes, x: step, y: owner, story, layered). cargo test --test describe: lanes_read_back_as_steps_owners_and_handoffs passed (criterion 5). CHANGELOG.md has the entry under Unreleased (9). scripts/task check exit 0. webshot of checkout, sign-in, fan, a no-owner story and a nine-step fan: no line shared; checkout 1288.7 x 496, sign-in 1857.35 x 288, fan 721.78 x 232.

## 2026-11-29

Approach for criterion 4: a lane for each step that leaves a box (route.rs fans), not a detector rule. Only a pinned graph uses it, so layout.positions did not move. Heights follow the next item of each step, so lines that turn the same way do not cross; a step level with its box keeps the middle. Nine or more steps from one box go under Spacing::close apart: BUG-241.

## 2026-11-29

Fix round 1: a where clause kept step numbers (Step::number); lanes boxes grow to hold a fan. Old build: describe of the selection repro printed 'Handoffs: 1. C -> D'; new prints 'Handoffs: 2. C -> D (Z to W).' Old fan repro: 2 overlaps (LinkOnLabel); new: 0. 1,500 random lanes stories (seed 58): old 2 with overlaps, new 0. scripts/task check exit 0. Criterion 2 holds under a where clause too.

## 2026-11-29

Fix round 2: fan_room in crates/horsegirl-core/src/layout.rs now sizes a lanes box for a level step at the middle with every other step on one side (2 * (close + (count - 1) * step)). Test no_step_goes_on_from_the_end_of_the_label_of_another_step_in_a_fan in tests/lens.rs: without the fix it printed 'step 3 goes on from the end of label `1. a long label for the fan one`: (247.47, 48) to (627.75, 48)', and for the second input 'step 5 goes on from the end of label `2. a long label for the fan two`: (347.23, 52) to (818.71, 52)'; with the fix it passes. The first box of A and the B box with three steps in tests/stories/fan.horse grow from 36 px to 56 px; the checkout lanes SVG is byte for byte the same. Filed BUG-242 for two corridor labels that stand end to end at one height (route.rs label places, shared with flow).

## 2026-11-30

Fix round 3: the label places in crates/horsegirl-core/src/layout/route.rs rank a place lower when a level line of another step goes on from an end of the label at its height, within Spacing::close (Obstacles::goes_on). Test no_step_goes_on_from_the_end_of_the_label_of_another_step_in_a_fan now holds the review input (A -> B: x; A -> C: handoff; A -> C: ok; A -> B: fetch the thing); without the change it printed 'step 4 goes on from the end of label `2. handoff`: (127.36, 78) to (279.48, 78)'. New test no_step_goes_on_from_the_label_of_another_in_a_generated_hub_story runs the same check over 300 generated hub stories, seed 1: without the change 34 flagged, with it 0. Seeds 2, 3, 58 (not in the suite): 36 to 3, 32 to 2, 29 to 1; BUG-242 now holds the rest and is proposed for v0.2. Counting the line in Obstacles::cost as well raised no_generated_graph_has_a_fault's trunk-label count from 21 to 22 (graph 225), so the change ranks only. layout.positions unchanged. webshot of the review input reads '2. handoff' going down to C and '4. fetch the thing' to B.
