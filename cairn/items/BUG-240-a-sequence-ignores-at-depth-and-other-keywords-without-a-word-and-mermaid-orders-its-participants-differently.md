---
id: 240
uid: 812a06d3-b53f-4644-a161-81809889af8d
title: A sequence ignores at depth and other keywords without a word, and Mermaid orders its participants differently
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-11-30
closed_at: 2026-11-30
priority: p1
risk: low
surface: diagnostics
effort: s
area: lens
related:
- 57
---

## Problem

Review of #159 (item 57) found three places where `show sequence` does something that no message and no document states.

1. `show sequence of s at depth 1` checks clean. The sequence solver (`lens.rs`, `sequence()`) ignores the depth and says nothing.
2. `show sequence from s` and `show sequence by s` check clean and draw story `s`. The card writes `sequence of S`. The existing E0008 text says that `from` and `by` take a name as `of` does, so the code follows the existing rule, but `docs/lenses.md` does not say so.
3. `horsegirl draw --to mermaid` orders the participants of a sequence differently from the columns of the SVG. Reproduction: draw `crates/horsegirl-core/tests` checkout sequence fixture to SVG and to Mermaid, and compare the column order with the `participant` order.

## Proposal

1. Give a warning for `at depth` on a sequence, or state in `docs/lenses.md` that the depth has no effect on a sequence.
2. State in `docs/lenses.md` that `from` and `by` name a story as `of` does, or warn for a keyword that the lens does not use.
3. Write the Mermaid participants in the order of the SVG columns.

## Acceptance criteria

- [x] `show sequence of s at depth 1` gives a warning, or `docs/lenses.md` states that the depth has no effect.
- [x] `docs/lenses.md` states how `from` and `by` act on `show sequence`, or a warning names the keyword.
- [x] The Mermaid participant order equals the SVG column order for the checkout and sign-in fixtures, and a test holds it.

## 2026-11-30

scripts/task check exit 0. New test the_participants_of_a_sequence_stand_in_the_order_of_its_columns fails before the fix (checkout: Orders before Payments) and passes after. docs/lenses.md states the at depth, from and by behaviour.
