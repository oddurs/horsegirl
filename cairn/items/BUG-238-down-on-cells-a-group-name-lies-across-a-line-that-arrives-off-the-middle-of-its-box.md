---
id: 238
uid: 3fd4a5fc-4474-4ca6-bb87-1770a627d879
title: Down on cells, a group name lies across a line that arrives off the middle of its box
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-11-30
closed_at: 2026-11-30
priority: p1
risk: low
surface: none
area: layout
effort: s
related:
- 63
- 231
---

## Problem

Down on cells, the name of a group can lie across the line of a link. `docs/reference.md` says that the name of a group is in a stretch of its row that no line crosses.

Input:

```
C -> Gateway: abcdefghijabcdefghij
A -> F
C -> Dee
A -> Gateway: x
F -> H
C -> H
A very long group name { Gateway }
```

`horsegirl draw --to text --width 300` prints `: A very long group name |` in the row under the top border of the group. The line of `C -> Gateway` runs down through that row.

Cause: `name_rooms` in `crates/horsegirl-core/src/layout/place.rs` gives a port of 0 to a node that has no lanes, so it assumes that a line enters at the middle of the box. When a label sits on a join, `route.rs` moves the arrival of the step off the middle ("arrive apart"). Here the line enters 3 cells left of the middle.

## Proposal

Bound the port of every node by `item.height / 2 - close`, the bound that lanes use, and not only for nodes with lanes. Measure what that costs in width on `examples/checkout.horse`, the corpus and `SMALL`.

## Acceptance criteria

- [x] The input above is in `SMALL` of `crates/horsegirl-core/tests/terminal.rs`, and `every_name_is_in_its_box_and_no_label_covers_a_shape_a_head_or_another_line` passes.
- [x] `horsegirl draw --to text examples/checkout.horse -o -` is at most 45 columns wide.
- [x] `crates/horsegirl-core/tests/layout.positions` does not change.

## 2026-11-30

Measured the proposal as written (bound the port of every node): checkout.horse grows from 42 to 46 columns and fails the 45-column test, and 22 of 240 corpus files change. So the bound applies only where route::shift can move an arrival: a node with two steps in and a labelled link that ends at it. With that rule checkout stays 42 columns, 10 of 240 corpus files draw differently in text (19 columns more in total, the most +7 on 0223), and no SVG of the corpus changes (sha1 of draw output, before and after binaries).

## 2026-11-30

Criterion 2: horsegirl draw --to text examples/checkout.horse -o - printed a picture 42 columns wide; the_reference_file_draws_down_in_at_most_45_columns passed. Criterion 3: git diff --quiet origin/main -- crates/horsegirl-core/tests/layout.positions printed 'layout.positions unchanged'; cargo test --test layout: 53 passed.

## 2026-11-30

2026-11-30, after the rebase on 758e79d: scripts/task check exited 0 (774 tests run, 774 passed, 1 skipped), and every_name_is_in_its_box_and_no_label_covers_a_shape_a_head_or_another_line passed with the bug input in SMALL. horsegirl draw --to text examples/checkout.horse -o - is 42 columns wide. git diff origin/main -- crates/horsegirl-core/tests/layout.positions prints nothing.
