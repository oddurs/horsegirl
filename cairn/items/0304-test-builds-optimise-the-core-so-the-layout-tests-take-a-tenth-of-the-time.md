---
id: 304
uid: bd311c3f-de4a-4cf4-b969-16a973f348fa
title: Test builds optimise the core, so the layout tests take a tenth of the time
type: chore
status: backlog
milestone: v0.3
created: 2026-12-23
updated: 2026-12-23
priority: p2
risk: low
surface: none
area: workflow
effort: s
---

additions_move_few_things took over 13 minutes in a full check, and a_long_line_of_quoted_names_parses_in_linear_time failed under load (BUG-303).

## Acceptance criteria

- [ ] The two tests pass with the core at opt-level 2, and their times before and after are recorded.
