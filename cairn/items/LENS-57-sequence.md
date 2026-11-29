---
id: 57
uid: a490f22b-3f49-42cd-947c-40b86f8f7d28
title: sequence
type: lens
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 55
- 56
- 59
- 186
- 214
created: 2026-11-25
updated: 2026-11-29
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

What happens next.

## Dials

`x: thing` · `y: step`

## Facts it needs

A story. A reply is inferred when a step returns to the thing that called: a step `B -> A` answers the open call `A -> B` on top of the stack, and the call and its reply give an activation bar on `B`.

## Solver

The sequence solver (0056): a column for each thing of the story, in model order, and a row for each step. SPIKE-186 decided it.

## Example

```
show sequence of checkout
```

## Acceptance criteria

- [x] `show sequence of checkout` draws 8 head boxes, 8 lifelines and 7 links, and `overlap::overlaps(&scene) == []`. A test in `crates/horsegirl-core/tests/lens.rs` holds this.
- [x] `describe` of that picture names the story, says 7 steps between 8 things, and lists the things in column order. A test in `crates/horsegirl-core/tests/describe.rs` holds the text.
- [x] `show sequence` in a file with no story gives E0301, and the message says to write `story <name> { ... }`.
- [x] A step `B -> A` that follows an open step `A -> B` is drawn as a link with `reply: true` and the classes `link reply`, and the pair gives an activation bar on `B`. A test holds this.
- [x] `docs/lenses.md`, from `lens::reference_markdown`, lists `sequence` with the dials `x: thing` and `y: step`, the need `story` and the solver `sequence`.
- [x] `CHANGELOG.md` has an entry under Unreleased.

## 2026-11-29

Criterion 1: tests/lens.rs show_sequence_of_checkout_draws_a_head_and_a_lifeline_for_each_thing draws examples/checkout.horse with 'show sequence of checkout' through picture::pictures: [Thing, Lifeline, Link] = [8, 8, 7], overlaps == [], no label across a lifeline. Passes in scripts/task check (710 tests run: 710 passed, 1 skipped; exit 0).

## 2026-11-29

Criterion 2: tests/describe.rs a_sequence_reads_back_as_its_story_and_its_columns holds 'Sequence of checkout: 7 steps between 8 things.' and 'Columns: Web app, API gateway, Payments, Postgres, Orders, Notify, Events, Email provider.' horsegirl describe on the scratch copy printed the same lines, 0 overlaps and 0 crossings.

## 2026-11-29

Criterion 3: tests/lens.rs a_sequence_in_a_file_with_no_story_says_to_write_one: check('A -> B\nshow sequence\n') gives exactly [E0301], message contains 'story <name> { ... }'. A line with of in a file with no story gives E0303 alone (no double error). New: show sequence with no of in a file with a story gives E0303 with a fix (safe for one story).

## 2026-11-29

Criterion 4: tests/lens.rs a_reply_draws_as_a_reply_link_and_the_pair_gives_a_bar: 'A -> B: ask / B -> A: answer' gives links [(A -> B, false), (B -> A, true)], one Activation on B, and the SVG has one class="link reply". webshot of sign-in and the docs example shows dashed replies and bars on the callee.

## 2026-11-29

Criterion 5: docs/lenses.md row '| `sequence` | Who calls whom, in what order. | `x: thing`, `y: step` | story | sequence |' equals lens::reference_markdown(); the_reference_lists_each_lens_with_its_dials passes. Question kept as the published suggest text, not 'What happens next.' from the item body.

## 2026-11-29

Criterion 6: CHANGELOG.md has a new Added entry under Unreleased for show sequence; the old convert entry that said SVG gives E0302 is corrected. Benchmark: horsegirl-bench score on bench/runs/show-clauses and bench/runs/story gives identical reports before and after (97/97/96 and 99/99/94).

## Result

lens::SEQUENCE (x: thing, y: step, needs story, Solver::Sequence) draws the story that 'of' names through layout::sequence::place; groups are flattened to columns. Scene::story names it, and describe reads it back as 'Sequence of S: N steps between M things.', the columns and the replies. A story lens line with no 'of' gives E0303 with a fix; --to text gives E0302 for a sequence.

## 2026-11-29

Round 2: committed review fixes as 7c9dbfd and pushed (ls-remote shows 7c9dbfd). scripts/task check exit 0: 717 tests run, 717 passed, 1 skipped. check of empty story gives E0301; where clause keeping no step gives E0304; group-to-part link under show sequence gives 0 warnings and draws 3 steps.

## 2026-11-29

Round 3: E0303 fix for a show line with no of now quotes a story name that holds a show clause word. horsegirl fix on story "pay where ok" and story "a at depth 1" wrote show sequence of "pay where ok" / "a at depth 1", and check printed 0 errors, 0 warnings, 0 notes. Test the_fix_for_show_sequence_quotes_a_story_name_that_starts_a_clause fails on fd25b6f and passes on c7c35dd. scripts/task check exit 0.
