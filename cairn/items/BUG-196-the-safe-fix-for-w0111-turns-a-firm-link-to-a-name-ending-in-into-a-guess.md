---
id: 196
uid: ec75f682-4c14-40aa-af6f-d0060bb0aadf
title: The safe fix for W0111 turns a firm link to a name ending in ? into a guess
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-28
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: low
surface: diagnostics
effort: s
area: check
related:
- 193
---

## Problem

`A -> Archive?` states a firm link to a thing named `Archive?`. W0111 gives it a safe fix that writes `A -> Archive ?`. That line states a guess to a thing named `Archive`. The fix changes what the line means, and `horsegirl fix` applies it with no question. The fix is `glued_guess` in `crates/horsegirl-core/src/syntax/parser.rs`. Found while checking every safe fix for the fault in BUG-193.

## Proposal

Give the W0111 fix the confidence `Suggested`, so `fix` leaves the line alone and an agent chooses between the guess and the quoted name `\"Archive?\"`. Keep the warning and its message.

## Acceptance criteria

- [x] `fix` on `A -> Archive?` leaves the line as it is, and `check` still gives W0111 with a suggested fix. A test in `crates/horsegirl-core/tests/check.rs` holds this.
- [x] A test applies every safe fix to each file of `corpus/horse`, to `examples/checkout.horse` and to the lines that hold a `?`, and the model before and after is the same. A Mermaid label in pipes or after `--` is left out: BUG-228 covers it.

## 2026-11-29

Owner triage 2026-11-29: moved to v0.2 at p1. A safe fix must never change what a line means; fix applies safe fixes with no question, so this breaks the core promise of fix.

## 2026-11-29

scripts/task check exit 0. cargo test -p horsegirl-core --test check: 77 passed, including a_question_mark_against_the_last_name_gets_a_fix_that_makes_a_guess (fix_all(A -> Archive?) leaves the text; W0111 fix confidence is Suggested) and the_safe_fixes_leave_the_model_of_every_corpus_file_and_fixture_as_it_was (239 files of corpus/horse plus 8 fixtures; same model before and after fix_all). Hand bench report blessed: every-fact count 10 to 9, task 054.

## 2026-11-29

Round 1: added examples/checkout.horse to the model test; it passed (cargo test -p horsegirl-core --test check the_safe_fixes: 1 passed). The N0101 fix for a pipe or dashed label changes the model; filed BUG-228 and narrowed criterion 2 to name it.
