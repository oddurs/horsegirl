---
id: 147
uid: 61cd95bd-0d87-417c-9478-789f15a1a3d3
title: Two links between the same two things in opposite directions are drawn apart
type: bug
status: planned
milestone: v0.2
created: 2026-11-25
updated: 2026-11-29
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

- [ ] The overlap detector reports two links between the same two things that lie on each other, with a test in `crates/horsegirl-core/tests/overlap.rs`.
- [ ] The layout draws `a -> b` and `b -> a` on two lines, and each label is on its own link.
- [ ] The corpus tests in `crates/horsegirl-core/tests/layout.rs` pass with the new rule.

## 2026-11-26

Triage: v0.2 at p1. A request and its reply between two things is common in real flowcharts, and the flow lens is the lens users have.

## 2026-11-29

Item 0180 adds Kind::LabelOnSharedLine to the overlap detector. Two links between the same two things the other way round lie on one line, so the label of each sits on a line that the other uses: no_generated_graph_has_a_fault holds 36 such labels (seed 7) and no_generated_graph_with_links_to_groups_has_a_fault 12 (seed 3). When this item draws the pair on two lines, lower both counts in crates/horsegirl-core/tests/layout.rs.
