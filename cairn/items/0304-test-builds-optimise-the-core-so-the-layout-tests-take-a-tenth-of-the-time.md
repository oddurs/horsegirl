---
id: 304
uid: bd311c3f-de4a-4cf4-b969-16a973f348fa
title: Test builds optimise the core, so the layout tests take a tenth of the time
type: chore
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-12-23
updated: 2026-12-23
closed_at: 2026-12-23
priority: p2
risk: low
surface: none
area: workflow
effort: s
---

additions_move_few_things took over 13 minutes in a full check, and a_long_line_of_quoted_names_parses_in_linear_time failed under load (BUG-303).

## Acceptance criteria

- [x] The two tests pass with the core at opt-level 2, and their times before and after are recorded.

## 2026-12-23

Same machine, debug build: additions_move_few_things 680 s before, 59 s after; a_long_line_of_quoted_names_parses_in_linear_time 47.6 s before, 5.2 s after. Load average fell from 33 to 16 across the runs, so part of the difference is load. opt-level keeps debug assertions and overflow checks. The wasm profile inherits release and does not change.
