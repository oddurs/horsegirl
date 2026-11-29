---
id: 227
uid: ebde5794-2f7f-4fdf-bac2-37e6a845f80b
title: A report of many diagnostics on one long line stays small
type: bug
status: backlog
milestone: later
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: diagnostics
effort: s
area: cli
related:
- 220
---

## Problem

The text report prints the whole source line under each diagnostic. A file with many diagnostics on one long line gives a report that grows with their product. `horsegirl convert` on a Mermaid line of 8,000 `N1--` arrows (54,900 bytes) gives 7,999 W0601 warnings, and the report on standard error is 656,852,645 bytes. The reader itself takes 0.87 s for that file in a release build; the report takes the rest. The measurements are from BUG-220.

## Proposal

In the text report, show at most a window of the source line around the span, for example 120 bytes, with an ellipsis at each cut end. Keep the line and column numbers exact. The JSON output does not change.

## Acceptance criteria

- [ ] A source line longer than the window is cut to the window around the span, and the caret marks the span inside it.
- [ ] `horsegirl convert` on a line of 8,000 `N1--` arrows writes a report of less than 5 MB.
- [ ] A unit test holds the cut of a long line, and the reports of the existing golden tests do not change.
