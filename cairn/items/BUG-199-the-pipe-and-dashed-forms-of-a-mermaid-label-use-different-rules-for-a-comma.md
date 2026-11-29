---
id: 199
uid: 1b4f8454-4ff4-4eeb-8c02-60f809d2466d
title: The pipe and dashed forms of a Mermaid label use different rules for a comma
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: low
surface: none
effort: s
area: language
related:
- 193
---

### Problem

`A -- yes --> B, C` fixes to `A -> B, C: yes`. `A -->|a| B, C` gets E0011 and no fix. The two forms state the same thing, so one of the two rules is wrong. Three functions in `crates/horsegirl-core/src/syntax/parser.rs` compute the label and the end of the names separately: `piped_label`, `pipe_label_error` and `refused_pipe`. One of the copies had a panic in BUG-193.

### Proposal

Choose one rule for a comma after the target, and use it for both forms. Write one helper that returns the label span and the rest of the names, and call it from the three places.

## Acceptance criteria

- [x] `A -- yes --> B, C` and `A -->|yes| B, C` get the same result: the same fix, or the same E0011 error. A test covers both.
- [x] One function computes the label span and the end of the names for the pipe form.

## 2026-11-29

scripts/task check exit 0. New test the_pipe_and_dashed_forms_treat_a_comma_after_the_target_alike: A -- yes --> B, C, A -->|yes| B, C and A --> |yes| B, C all fix to 'A -> B, C: yes' and check clean. Chose the dashed rule (label on every target); pipe_label is the one function for the label span and end of names. refused_pipe only builds the error span and holds no label rule.

## 2026-11-29

Round 1: A -->|uses {x}| B, C now gets E0004 with no fix, as the dashed twin does. Test a_mermaid_label_with_a_brace_and_more_targets_gets_no_fix passes; scripts/task check exit 0.
