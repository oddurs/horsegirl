---
id: 300
uid: d41bc349-ee1b-4634-884d-11d09b375f97
title: Down on cells, two unrelated links share one column
type: bug
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-12-23
updated: 2026-12-23
closed_at: 2026-12-23
priority: p2
risk: low
surface: none
area: layout
effort: s
---

## Problem

Down on cells (`Options::CELLS`), two links with no end in common can share a column for some rows. The reader cannot tell which box each line goes to. In `N4 -> N3`, `N8 -> N5`, `N7 -> N8: retry`, `N4 -> N10`, `N10 -> N1`, `N2 -> N5: ok`, `N8 -> N4: validate the request`, `N5 -> N0`, `N1 -> N9`, `N1 -> N0: wide 漢字 label`, `N4 -> N5`, `N5 -> N6`, `N8 -> N7`, `N0 -> N8`, `N0 -> N2`, `N7 -> N4`, `N0 -> N9`, the links `N8 -> N5` and `N7 -> N4` share column 36 from row 18 to row 22 at abbefb13. The picture at d4ada6ab, before the ports of BUG-248, does not.

The cause is older than BUG-248. Two steps of one corridor can swap heights, so each trunk must stand before the other. The route phase then moves one arrival (`untie`). `shift` moves a bend by `bend_gap / 2 - 1`, which is zero cells, so nothing moves and the two lines lie on each other. Over 3000 generated flows, 4 flows had this fault before BUG-248.

## Acceptance criteria

- [x] The flow above has no column or row that two links with no end in common share.
- [x] A test in `crates/horsegirl-core/tests/cells.rs` finds no such shared cells in the flow above and in the generated flows.
- [x] `crates/horsegirl-core/tests/layout.positions` does not change.

## 2026-12-23

shift() moved a bend by zero cells, so the release in untie did nothing. A bend now moves one cell on cells. Watched: the new test fails without the change and at abbefb13, and passes with it; the pictures of the two failing flows show separate columns; layout.positions is unchanged. Over 3000 generated flows the count of shared pairs falls from 7 to 0, and the counts of arrow heads on lines, of wide pictures and of label faults do not change. The head change of BUG-294 already moves the flow of this item apart, so the generated flow 69 is the one that fails without this change.
