---
id: 239
uid: b5835be5-f6b8-44db-83ec-e4d422d9c7c6
title: The sequence diagnostics name the wrong story, drop quotes and switch off W0110 too widely
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-11-30
closed_at: 2026-11-30
priority: p1
risk: low
surface: diagnostics
effort: s
area: check
related:
- 57
---

## Problem

Review of #159 (item 57) found four defects in the diagnostics for `show sequence`. Each one gives an agent text that is wrong or that does not parse.

1. W0110 is off for every link in a file where every `show` line picks `sequence` (`check.rs`, `inward()`). `docs/lenses.md` limits the rule to steps. Reproduction: `G { X }` / `G -> X` / `story s { A -> X }` / `show sequence of s` checks clean. The link `G -> X` is not a step.
2. The E0304 message writes a quoted value without its quotes (`check.rs`, `empty_stories()` and `selects()`). Reproduction: a `show sequence of s where team is "x y"` that selects no step prints `where team is x y`, and that text does not parse.
3. The E0303 fix for `show sequence` with no `of` names the first story, even when that story has no step (`check.rs`, `unnamed_story()`). Reproduction: `story a {}` / `story b { A -> B }` / `show sequence`. The fix writes `show sequence of a`, and the result gives E0301.
4. The E0303 message for an unknown story name lists the names without quotes (`check.rs`, `stories`). Reproduction: `story "pay where ok" { A -> B }` / `show sequence of pay`. The message tells the agent to write `pay where ok` after `of`, and that line gives E0008.

## Proposal

1. Skip W0110 only for a link that is a step of a story that a `show sequence of` line names.
2. Write the value with `describe::written`.
3. Suggest the first story that has a step.
4. Quote the listed names with the same `after_of` rule that `unnamed_story` uses.

## Acceptance criteria

- [x] The W0110 reproduction gives W0110 for `G -> X`, and a test holds it.
- [x] The E0304 message for a quoted value writes the quotes, and the text after `where` parses; a test holds it.
- [x] The E0303 fix for the empty-first-story reproduction names `b`, and the fixed file checks clean; a test holds it.
- [x] The E0303 unknown-name message writes `"pay where ok"` in quotes, and a test holds it.

## 2026-11-30

Ran scripts/task check: 747 tests run, 747 passed, 1 skipped, exit 0. New tests in crates/horsegirl-core/tests/check.rs: a_link_that_is_no_step_still_gives_w0110_in_a_sequence, e0304_writes_a_quoted_value_with_its_quotes, the_e0303_fix_skips_a_story_with_no_step, the_e0303_unknown_name_message_quotes_the_stories. All pass. Note: a value such as 'x y' is bare and parses unquoted, so the quote test uses 'x, y'.
