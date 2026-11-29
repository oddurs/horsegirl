---
id: 238
uid: 3fd4a5fc-4474-4ca6-bb87-1770a627d879
title: Down on cells, a group name lies across a line that arrives off the middle of its box
type: bug
status: backlog
milestone: v0.2
created: 2026-11-29
updated: 2026-11-29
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

- [ ] The input above is in `SMALL` of `crates/horsegirl-core/tests/terminal.rs`, and `every_name_is_in_its_box_and_no_label_covers_a_shape_a_head_or_another_line` passes.
- [ ] `horsegirl draw --to text examples/checkout.horse -o -` is at most 45 columns wide.
- [ ] `crates/horsegirl-core/tests/layout.positions` does not change.
