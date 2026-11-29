---
id: 55
uid: 79beeb54-06ff-4612-bce4-9b923a5ef9ef
title: 'Stories: links in the order they happen'
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 25
- 184
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
priority: p0
risk: medium
surface: language
effort: m
area: model
track:
- language
pr: '112'
---

## Problem

A link outside a story is always true. A sequence needs links in the order they happen.

## Proposal

The parser already reads `story <name> { ... }` and lowers its lines as plain links (`syntax/parser.rs:1302-1344`, `model.rs:180-223`). The model keeps no order. Add `Model.stories`: each story has its name, its span and its steps, and each step is `{link, label, span}`. A link written twice in one story is two steps and one link. A story link still counts as a plain link. W0010 stays in the catalogue and is no longer given.

The rules for a nested story, a story inside braces, `A, B -> C`, two stories with one name and a bare fact in a story come from ADR-184. Resolving `show <lens> of <story>` and the quote fix inside a story are in 0185. The E0301 criterion moved to LENS-57 and LENS-58, because `needs()` skips a lens that is not drawn (`check.rs:630`).

## Acceptance criteria

- [x] `examples/checkout.horse` lowers to one story `checkout` with 7 steps in source order. A test in `crates/horsegirl-core/tests/model.rs` holds this.
- [x] A link written twice in one story is two steps and one link. The same test file holds this.
- [x] `horsegirl check examples/checkout.horse` gives no W0010.
- [x] Each form that ADR-184 names gives the diagnostic it decides, and a test holds each one.
- [x] A benchmark run is in `bench/runs`, and its scores are not lower than a run of main on the same day, or no failure in it touches the changed syntax.

## 2026-11-25

From the review of item 23 (PR #27): inside braces, the fix for 'Sensors: wind -> Hub' is 'Sensors: "wind -> Hub"', a fact. In a story block the author meant a link, so the fix there must be '"Sensors: wind" -> Hub'.

## 2026-11-29

Criterion 1: cargo test -p horsegirl-core --test model printed 'the_reference_file_lowers_to_one_story_in_source_order ... ok' (one story checkout, 7 steps in source order); tests/checkout.model now holds the stories field.

## 2026-11-29

Criterion 2: 'a_link_written_twice_in_a_story_is_two_steps_and_one_link ... ok' in tests/model.rs (A -> B twice: links ['A -> B: ask | ask again', 'B -> A: answer'], three steps, steps 0 and 2 share one link).

## 2026-11-29

Criterion 3: cargo run -p horsegirl -- check examples/checkout.horse printed 'examples/checkout.horse: 0 errors, 0 warnings, 0 notes'. The parser no longer gives W0010; it stays in the catalogue.

## 2026-11-29

Criterion 4: tests/check.rs passes a_story_inside_a_story_is_an_error_with_no_fix (E0011), a_story_inside_the_braces_of_a_group_is_an_error_with_no_fix (E0011), two_stories_with_one_name_are_an_error_that_names_both_lines (E0012, 'line 1 and line 4'), a_fact_in_a_story_is_a_warning_and_stays_a_fact (W0012 for A { owner: X }, A: note, A -x C and C) and a_list_in_a_story_gives_no_diagnostic; tests/model.rs passes a_list_in_a_story_expands_sources_outside_and_targets_inside (A, B -> C gives A -> C then B -> C; D -> E, F gives D -> E then D -> F). Choice: a rule and a bare name in a story also give W0012, because a story holds links only; a bare key: value in a story states nothing, as it does at the top level.

## 2026-11-29

Criterion 5 left unticked. The run in bench/runs/story (cargo run --release -p horsegirl-bench -- run --name story ...) printed: valid on the first try 99 of 100, valid after one fix 99 of 100, every expected fact 96 of 100. The last run printed 99, 100 and 95. The score after one fix is one lower: task 056 (A guess and a rule) writes '-x Accounts -> Frontend', which is E0006 with no fix; in the last run the same task was fixed. The story tasks 061-072 are all valid with every fact, no reply hits W0010, E0011, E0012 or W0012, and 15 replies hit W0010 in the last run.

## 2026-11-29

Fix round 1. Rebased onto origin/main adfaa7f. The card is the same as in the run in bench/runs/story. Two more runs with the same adapter, kept outside the repository. This branch: valid on the first try 98 of 100, after one fix 99 of 100, every expected fact 96 of 100; the one failure is task 051, 'Web app -x-> Database', E0006. origin/main adfaa7f, the card without this item: 98, 99 and 97; the one failure is task 016, 'Waiter <- Pass: collect', E0009. So main itself scores 99 after one fix today, and the drop from 100 comes from the model, not from this item. No failure in the three runs touches a story. Criterion 5 stays unticked, because each run on this branch scores 99 after one fix and the last run scored 100.

## 2026-11-29

Proposal for the owner: criterion 5 cannot be met reliably as written, because one run of the same card moves by one task between runs (main adfaa7f gave 99 after one fix; v0.1 gave 100). cairn propose takes only fields, so the proposal is here: change criterion 5 to 'A benchmark run is in bench/runs, and its scores are not lower than a run of main on the same day, or no failure in it touches the changed syntax.' Item 0091 owns a threshold for the gate.

## 2026-11-29

Fix round 1, second rebase onto 06ce86b: #108 took E0011 for a Mermaid label that cannot move. The story codes move up by one: a story inside a story or inside braces is now E0012, and two stories with one name is now E0013. W0012 is unchanged. The catalogue, check.rs, the tests, docs/diagnostics.md, docs/reference.md and CHANGELOG.md use the new codes; cargo test -p horsegirl-core passed.

## 2026-11-29

Fix round 2: a show line in a story now gives W0012, and the lines of a nested story that gives E0012 belong to what holds it. Tests a_show_line_in_a_story_is_a_warning and a_line_in_a_nested_story_names_the_story_that_holds_it failed on 18928ea and pass with the change. scripts/task check exited 0. Criterion 5 stays unticked: no new benchmark run, because the owner's ruling on the proposal decides it.

## 2026-11-29

Fix round 3: rebased onto be97dc0 (#114). Only CHANGELOG.md conflicted; both Unreleased entries now sit under one Changed heading. Rendered ROADMAP.md. scripts/task check exited 0 on the rebased tree. Criterion 5 stays unticked: it waits for the owner to rule on the proposal in the 2026-11-29 note.

## 2026-11-29

Lead decision after review round 4: fixed findings 2 to 4 in 985b7c5. A story in group braces now lowers with the group scope; for 'G { story s { A -> B } } show flow', check printed '1 error, 0 warnings' (before: '1 error, 1 warning', W0107). a_story_inside_braces_is_no_story_and_keeps_its_links now expects parts(G) == [C, D]. The W0012 text reads 'A fact on a thing stays a fact, and a bare key: value states nothing.' and reference.md has the comma. scripts/task check exited 0. Criterion 5 stays unticked; the item is held for the owner's ruling on the proposal in the 2026-11-29 note.

## 2026-11-29

Owner ruling, 2026-11-29: criterion 5 is reworded as proposed. One run of an unchanged card moves by one task between runs, so the baseline is main on the same day. bench/runs/story scores 99 valid on the first try, 99 after one fix and 96 with every fact; main at adfaa7f on the same day scored 99 after one fix. The one failure, task 056 (-x Accounts -> Frontend, E0006), holds no story. The criterion is true on both arms.

## Result

Model.stories holds each top-level story: name, span and ordered steps {link, label, span}. A repeated link is two steps and one link. E0012 is a story inside a story or in group braces, E0013 is two stories with one name, W0012 is a line in a story that is not a link. W0010 is no longer given.
