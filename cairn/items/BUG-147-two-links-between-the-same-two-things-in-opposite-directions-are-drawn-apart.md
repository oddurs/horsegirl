---
id: 147
uid: 61cd95bd-0d87-417c-9478-789f15a1a3d3
title: Two links between the same two things in opposite directions are drawn apart
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: low
surface: none
area: layout
effort: m
related:
- 33
---

## Problem

`a -> b` with `b -> a: back` draws both links on one line, from the right side of `a` to the left side of `b`, with the label `back` in the middle. The reader cannot tell which link has the label. `Kind::Links` in `crates/horsegirl-core/src/overlap.rs` skips two links that share an end, so the detector does not report the pair. Found in the review of item 0033.

## Acceptance criteria

- [x] The overlap detector reports two links between the same two things that lie on each other, with a test in `crates/horsegirl-core/tests/overlap.rs`.
- [x] The layout draws `a -> b` and `b -> a` on two lines, and each label is on its own link.
- [x] The corpus tests in `crates/horsegirl-core/tests/layout.rs` pass with the new rule.

## 2026-11-26

Triage: v0.2 at p1. A request and its reply between two things is common in real flowcharts, and the flow lens is the lens users have.

## 2026-11-29

Item 0180 adds Kind::LabelOnSharedLine to the overlap detector. Two links between the same two things the other way round lie on one line, so the label of each sits on a line that the other uses: no_generated_graph_has_a_fault holds 36 such labels (seed 7) and no_generated_graph_with_links_to_groups_has_a_fault 12 (seed 3). When this item draws the pair on two lines, lower both counts in crates/horsegirl-core/tests/layout.rs.

## 2026-11-29

Criterion 1: added two_links_between_the_same_two_things_do_not_lie_on_each_other to crates/horsegirl-core/tests/overlap.rs. Before the change to Kind::Links it failed (left: [], right: [(Links, 0, 1)]). After the change, cargo test -p horsegirl-core --test overlap printed: test result: ok. 17 passed; 0 failed.

## 2026-11-29

Criterion 2: two_links_between_the_same_two_things_draw_two_lines in tests/layout.rs covers a -> b / b -> a with labels, with one label, across ranks and beside a loop, and allows no collision kind. It fails on the old layout ('(35.79, 18) .. (156.84, 18) lies on ...') and passes now. horsegirl describe on 'a -> b / b -> a: back' prints '0 overlaps and 0 crossings'; the SVG draws the two links at y 18 and y 30, and the label back is centred at y 30 on its own link.

## 2026-11-29

Criterion 3: cargo test -p horsegirl-core --test layout printed: test result: ok. 44 passed; 0 failed; 1 ignored. Generated counts: labels on a line of a link back fell from 36 to 0 (seed 7) and from 12 to 0 (groups, seed 3). Trunk labels: 88 (was at most 109) and 10. The only position that moved is 03-order-states (the Payment pending / Payment failed pair, plus a 6 px track shift of Placed -> Cancelled). The corpus gate rose from 205 to 216 clean files, with 0 files with Links. Residual cases at nodes with loops are in BUG-213.

## 2026-11-29

After the rebase onto main with BUG-168, scripts/task check exited 0: 501 tests run, 501 passed, 1 skipped (the ignored release measure). two_links_between_the_same_two_things_do_not_lie_on_each_other (tests/overlap.rs) passed, and it fails on the detector of main. two_links_between_the_same_two_things_draw_two_lines passed. All corpus tests in tests/layout.rs passed, among them the_crossings_of_each_corpus_diagram_do_not_rise. The BUG-168 test the_exchange_of_neighbours_does_not_add_crossings_to_a_graph_with_no_group drew 10 crossings where main draws 8, because the lanes cross two lines that one shared line hid. Its bound rose from 8 to 10; the other lane side drew 12. I drew a -> b / b -> a: back and a request and reply beside a loop with horsegirl draw, looked at both with webshot, and each link had its own line with its label on it.
