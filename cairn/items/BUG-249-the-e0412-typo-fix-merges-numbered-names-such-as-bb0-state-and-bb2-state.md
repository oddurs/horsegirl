---
id: 249
uid: 141631c3-7be1-46a2-90b5-a485063cf7c0
title: The E0412 typo fix merges numbered names such as BB0_state and BB2_state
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
effort: s
area: check
---

## Problem

The E0412 fix is safe, and `fix` applies it with no question. It takes a name written once as a typo of a name one edit away that is written more often. Names that differ in one digit are often different things. `fix` on `corpus/flowcharts/0012.mmd` writes `BB2_state -> Gate1_state` for `BB0_state --> Gate1_state`, and `BB2_state -> BB2_state` for `BB1_state --> BB2_state`. The picture loses three blocks and gains two loops. Found while working on BUG-246: the model test of `crates/horsegirl-core/tests/check.rs` leaves the typo fix out for this reason.

## Reproduction

```
Block0 -> Gate
Block1 -> Block2
Block2 -> Block3
Gate -> Block2
```

`horsegirl fix` writes `Block2 -> Gate`, `Block2 -> Block2` twice and `Gate -> Block2`.

## Proposal

Give no typo fix, or only a suggested one, when the two names differ only in a digit. A digit that changes is more often a sequence than a typo.

## Acceptance criteria

- [x] `fix` on the reproduction leaves the file as it is. A test in `crates/horsegirl-core/tests/check.rs` holds this.
- [x] `fix` on `corpus/flowcharts/0012.mmd` keeps `BB0_state`, `BB1_state` and `BB3_state`.
- [x] The model test of `crates/horsegirl-core/tests/check.rs` runs with the typo fix too, or says in a comment why it cannot.

## 2026-11-30

Owner triage 2026-11-30: p1. A safe fix that merges two distinct names changes what the file means, the same promise as BUG-246.

## 2026-11-30

Decision: names whose one E0412 edit changes, adds or removes a digit are siblings, so no E0412 and no fix, rather than a suggested fix: E0412 is an error, and a correct file of numbered blocks would fail check. New test names_that_differ_only_in_a_digit_are_not_typos failed before the change (left: [E0412, E0412, E0412], right: []) and passes after; a_misspelt_letter_beside_a_digit_is_still_a_typo holds Blok2/Block2. cargo test -p horsegirl-core --test check: 101 passed. cargo clippy -p horsegirl-core --all-targets -D warnings: clean. horsegirl fix on the reproduction: 0 safe fixes applied, file unchanged. horsegirl fix on a copy of corpus/flowcharts/0012.mmd: before 19 safe fixes, writing BB2_state -> Gate1_state and BB2_state -> BB2_state twice; after 10 safe fixes, keeping BB0_state -> Gate1_state, BB1_state -> BB2_state, BB2_state -> BB3_state. convert of 0012.mmd then fix: 0 safe fixes, file unchanged (convert names things by label, so BB0_state is not in that file). Criterion 3: with fix_all in place of fix_all_but_typos the model test still fails on 10 flowcharts; some merges are right (a name with a trailing @ into the same name without it, 0044), some wrong (APP into API, 0095; EXS into ES, 0174). A comment in tests/check.rs says so. The short-abbreviation merges are a separate false positive worth an item.

## 2026-11-30

Review of #179, round 1: digits of other scripts (Block٢ and Block٣) still merged, and no test held the all-digits rule against a mixed edit. Now differ_in_a_digit uses char::is_numeric. New tests names_that_differ_only_in_a_digit_of_any_script_are_not_typos (fails with is_ascii_digit) and a_digit_typed_for_a_letter_is_still_a_typo (fails with any in place of all). The vendor name in a test comment and an earlier note is removed. cargo test -p horsegirl-core --test check: 103 passed.
