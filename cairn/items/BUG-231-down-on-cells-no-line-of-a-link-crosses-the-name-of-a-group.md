---
id: 231
uid: 0eddde7f-094f-490e-acac-4d05dcda2946
title: Down on cells, no line of a link crosses the name of a group
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-11-29
closed_at: 2026-11-29
priority: p2
risk: low
surface: none
effort: m
area: layout
related:
- 203
---

## Problem

Top to bottom on cells (`Options::CELLS`, item 0203), a link that enters a group through its top border crosses the row that holds the name of the group. In `examples/checkout.horse`, the links `API gateway -> Orders` and `API gateway -> Payments` cross `Services` in two cells, so the row reads `|ervice|`. No box covers the name, but a line does. Left to right, a link enters a group through its side, so the SVG picture does not have this fault.

## Proposal

Down, a line that crosses the top border of a group keeps out of the cells of the name: the order phase or the place phase puts the line right of the name, or the group box grows so that the name fits left of every line that enters it. The text backend (0063) can also draw the name over the line, but then the line has a gap.

## Acceptance criteria

- [x] Top to bottom on cells, no line of a link crosses a cell of the name of a group in `examples/checkout.horse` and in the ten files of `spikes/layered-layout/corpus`, and a test checks each cell.
- [x] `crates/horsegirl-core/tests/layout.positions` does not change.

## 2026-11-29

PR #155 (0063) keeps the row of a group name free of lines down on cells (name_rooms in layout/place.rs, free_start in scene.rs), and tests/terminal.rs checks each cell of every group name in checkout, the ten corpus files and SMALL. BUG-238 holds the case that remains: a step that arrives off the middle of a box without lanes.

## 2026-11-29

Criterion 1: main at 40355fc carries the fix from #155 (name_rooms in layout/place.rs, free_start in scene.rs). cargo test -p horsegirl-core --test terminal printed 10 passed; every_name_is_in_its_box_and_no_label_covers_a_shape_a_head_or_another_line checks each cell of every group name against every line in checkout, the ten corpus files and SMALL. With both name_rooms and free_start disabled, the same test failed with 'checkout: the label "Services" covers the line of another link at (9, 24)' and (16, 24), and the same fault in 01-checkout and 10-platform, so the test catches this bug. horsegirl draw --to text examples/checkout.horse prints the row ': |      | Services :'.

## 2026-11-29

Criterion 2: git log 34eca40..HEAD -- crates/horsegirl-core/tests/layout.positions lists only #122 and #130, both from other items. This item changes no code. cargo test -p horsegirl-core --test layout printed 53 passed, 1 ignored.
