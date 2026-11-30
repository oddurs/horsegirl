---
id: 243
uid: ba7be15a-f081-4815-a007-c22e3d4cf5f0
title: W0221 wording, the no-owner lane and the describe things count are wrong for lanes
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-30
updated: 2026-11-30
closed_at: 2026-11-30
priority: p1
risk: low
surface: diagnostics
area: lens
effort: s
related:
- 58
---

## Problem

The review of PR #163 (LENS-58) found four small faults in the lanes lens. None of them gives a wrong picture of a story with owners.

1. `W0221` for one thing reads "these thing of the story states no `owner`: `A`. They go in the lane `no owner`." The message is in `crates/horsegirl-core/src/check.rs` (the `W0221` check): only the noun and the verb change with the count.
2. The example in `W0221` always says `owner: Commerce`, whatever owners the file states. An agent can copy a wrong owner.
3. A thing with `owner: "no owner"` goes in the same lane as the things that state no owner (`lens::no_value`). The picture then cannot tell the two apart.
4. The `things` field of `describe --json` counts boxes (`Role::Thing` in `crates/horsegirl-core/src/describe.rs`), and a lanes picture has one box for each step. For a story of 7 steps over 5 things, `things` counts the boxes, not the 5 things.

## Proposal

1. Make the whole sentence agree with the count: "this thing ... states" and "it goes" for one.
2. Take the example value from an owner that the file states, and use a neutral word only when the file states none.
3. Give the lane of the things with no owner a name that no stated value can take, or keep the two lanes apart when a value equals it.
4. Count each thing once in a lanes picture, or name the field so that it says it counts boxes.

## Acceptance criteria

- [x] `W0221` for one thing has the singular noun, verb and pronoun. A test in `crates/horsegirl-core/tests/` holds the message.
- [x] `W0221` in a file with `Orders { owner: Sales }` gives an example with an owner that the file states.
- [x] A story with one thing of `owner: "no owner"` and one thing with no owner draws two lanes, or gives a diagnostic. A test holds this.
- [x] `describe --json` of a lanes picture of 7 steps over 5 things gives the count of things that the field documents. A test holds this.

## 2026-11-30

scripts/task check exit 0. Tests in crates/horsegirl-core/tests/lens.rs: w0221_for_one_thing_agrees_in_number_and_copies_a_stated_owner, a_stated_owner_no_owner_keeps_its_own_lane, describe_counts_each_thing_of_a_lanes_picture_once all pass. Fix for 3: the lane of unstated things becomes 'no owner stated' when a thing states 'no owner'.
