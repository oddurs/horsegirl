---
id: 233
uid: 6d1614a9-6605-46df-b332-c20d1a885439
title: The linear-time parse tests hold under a loaded machine
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-11-30
closed_at: 2026-11-30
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

- [x] The linear-time tests of `tests/syntax.rs` pass while 10 other test processes run on the machine at the same time.
- [x] A parser made quadratic on purpose for the check fails the test.

## 2026-11-30

Criterion 1: ran a_long_line_of_quoted_names_parses_in_linear_time 20 times while 10 horsegirl-core test binaries (fuzz, layout, golden, model, mermaid, svg, check, format, scene, describe) ran in loops; load average 13 to 33 on 10 cores; it printed 'passed 20 failed 0'. A first version (one small parse against one large) failed 2 of 10 under the same load, so the final bound compares 4 parses of the 15 KB source with 1 parse of the 60 KB source.

## 2026-11-30

Criterion 2: a lexer that reads the line for each quote failed with '"\" \"..." took 8.341475843s for 4 parses of 15000 bytes and 47.781206584s for 1 parse of 60000 bytes'. parser.rs from main failed with '"{a: b {y} } {a: b {y" took 170.470066ms for 4 parses of 15000 bytes and 637.05194ms for 1 parse of 60000 bytes': main was quadratic in after_link_colon and in_link, and this branch fixes both. scripts/task check exited 0.

## 2026-11-30

Round 2, criterion 1: the test now makes one comparison per round, of 4n parses of the 15 KB source and n parses of the 60 KB source, each about 150 ms, in alternating order, for up to 30 rounds. Ran a_long_line_of_quoted_names_parses_in_linear_time 20 times while 10 core test binaries (fuzz, layout, golden, model, mermaid, svg, check, format, scene, describe) ran in loops: load average 25.7 to 36.7 on 10 cores, it printed 'passed 20 failed 0'. Ran it 20 more times with 20 binaries in loops: load average 41.8 to 63.1, it printed 'passed 20 failed 0'.

## 2026-11-30

Round 2, criterion 2: a lexer that scans the line for each quote failed at the far bound with '"\"\" \"\" ..." took 51.654661893s'. parser.rs from b70dad4 (main before this branch) failed the ratio bound: 'took longer than twice the time of 4 parses of 14994 bytes for 1 parses of 59994 bytes in each of 30 rounds', with rounds such as (213.6 ms, 1.0008 s) and (565.3 ms, 2.496 s).
