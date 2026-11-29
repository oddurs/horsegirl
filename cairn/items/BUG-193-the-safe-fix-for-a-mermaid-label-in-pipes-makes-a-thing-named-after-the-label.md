---
id: 193
uid: f4f37191-cd59-4092-b590-3a1a82fc3d89
title: The safe fix for a Mermaid label in pipes makes a thing named after the label
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-28
updated: 2026-11-29
closed_at: 2026-11-29
priority: p0
risk: low
surface: diagnostics
effort: s
area: check
---

## Problem

`A -->|yes| B` gets N0101 with a safe fix that writes `A -> |yes| B`. That line states a link to a thing named `|yes| B`. `horsegirl fix` applies safe fixes with no question, so the file passes `check` and draws the wrong picture. `A -- yes --> B` gives the thing `A -- yes` the same way. The N0101 fix is in `syntax/parser.rs:1539-1588`. Found on 2026-11-28 while planning v0.2.

## Proposal

The N0101 fix for a pipe label writes `A -> B: yes`. For `A -- yes --> B` it writes the same. When the label cannot be a bare label, the fix quotes it.

## Acceptance criteria

- [x] `fix` on `A -->|yes| B` writes `A -> B: yes`, and the result checks clean. A test in `crates/horsegirl-core/tests/check.rs` holds this.
- [x] `fix` on `A -- yes --> B` writes `A -> B: yes`. The same test holds it.
- [x] No safe fix in the fix tests makes a thing whose name holds `|`. A property test over the Mermaid corpus holds this.

## 2026-11-29

scripts/task check passed (exit 0), including cargo tests in core natively and in WebAssembly. Tests in crates/horsegirl-core/tests/check.rs: a_mermaid_label_becomes_the_label_of_the_link (A -->|yes| B and A -- yes --> B both fix to 'A -> B: yes' and check clean), a_mermaid_label_that_cannot_be_written_is_left_alone, a_mermaid_label_with_a_brace_gets_a_suggestion_and_no_safe_fix, no_safe_fix_makes_a_thing_named_after_a_pipe_label (every pipe label of corpus/flowcharts, written both ways, 50+ tried; native only because the corpus is on disk).

## 2026-11-29

Audit of other safe fixes in the parser: N0101 (arrow, semicolon, quote removal, colon space) and E0004 (quotes) keep meaning in the fixture tests. W0111 does not: A -> Archive? (firm link to 'Archive?') becomes a guess to 'Archive'. Filed as BUG-196.

## 2026-11-29

Fix round 1: a chain with a pipe label gets no safe split (E0010 stays, no fix). Test now runs fix_all on each whole corpus file; it failed on 0147.mmd before the change and passes after. scripts/task check passed after rebase on origin/main.

## 2026-11-29

Round 2: test now fixes each corpus line alone; it failed on 27 lines before the change and passes after. scripts/task check passed.

## 2026-11-29

Lead round: rebased on origin/main. refused_pipe now ends its span at the last name: 'A --> |a| B, C' gives E0011 quoting '|a| B, C' and exits 1 (it panicked with exit 101). The refusals use the new code E0011. 'A -- yes, no --> B' and 'F(vanilla-drylus) -- CSS, JS --> E' are refused; the corpus test now reads ' -- ' lines and fails without the parser change. scripts/task check exit 0. Filed BUG-198 (colon or @ in a dashed label) and BUG-199 (one comma rule, one helper); noted the dotted arrow on 0142.
