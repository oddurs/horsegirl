---
id: 303
uid: a1ec2ca8-4d8d-4d0e-8bf0-f7b8898ec2c6
title: The long quoted names parse test does not fail on a loaded machine
type: bug
status: backlog
milestone: later
created: 2026-12-23
updated: 2026-12-23
priority: p2
risk: low
surface: none
area: language
effort: s
---

a_long_line_of_quoted_names_parses_in_linear_time measures time. It failed once on main and once on a branch while other builds ran, and passed in later runs.

## 2026-12-23

A try at opt-level 2 for the core in test builds (pull request 226, closed) took additions_move_few_things from 680 s to 59 s, but made this test fail on the CI runner: a parse of four times the input takes about 10 times as long, at 15/60 KB and at 60/240 KB. A release build of the command line is linear on a development machine. A fix should find where the extra cost per byte comes from (cache, or page faults on each large allocation) before it changes sizes or bounds. Then the speed-up can return.
