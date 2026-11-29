---
id: 233
uid: 6d1614a9-6605-46df-b332-c20d1a885439
title: The linear-time parse tests hold under a loaded machine
type: bug
status: backlog
milestone: v0.2
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: none
effort: s
area: language
related:
- 203
---

## Problem

`linear` in `crates/horsegirl-core/tests/syntax.rs` measures the parse with `std::time::Instant` and fails when it takes 5 seconds or more. The tests run as a debug build. On a machine with 10 cores and a load average of 90, `a_long_line_of_quoted_names_parses_in_linear_time` failed in the pre-push check of 0203 with `"A @b {x} A @b {x} A " took 5.662662825s`. It failed again alone (7.00 s). With a lower load, the same commit passed. 0203 does not change the parser. So a push can fail for a reason that the change did not cause.

## Proposal

Hold the growth, not the wall-clock time: parse the input at two sizes, for example n and 4n, and fail when the time grows much faster than the size. Or count a step of the parser in place of the clock. Keep the 5-second limit only as a far bound that a quadratic parse still crosses.

## Acceptance criteria

- [ ] The linear-time tests of `tests/syntax.rs` pass while 10 other test processes run on the machine at the same time.
- [ ] A parser made quadratic on purpose for the check fails the test.
