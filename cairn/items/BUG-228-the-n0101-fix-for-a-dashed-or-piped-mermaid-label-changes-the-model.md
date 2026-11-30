---
id: 228
uid: ebdbc357-81a5-4a4a-a450-29e0ca9b9404
title: The N0101 fix for a dashed or piped Mermaid label changes the model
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
effort: m
area: check
---

### Problem

`A -- p --> B` gives the model two things, `A -- p` and `B`, and one link with no label. `A -->|q| C` gives the thing `|q| C`. The N0101 message says "horsegirl reads it" and its safe fix writes `A -> B: p`. That line has the thing `A` and a link with the label `p`. The safe fix changes the model, which is the defect of BUG-196. BUG-193 chose this fix, and BUG-198 covers a label that holds a colon, `@`, a brace or a quote. Neither covers a plain label. `corpus/flowcharts/0001.mmd` shows it: the model-preservation test fails on it with "a safe fix changed the model of flowchart TB".

### Proposal

Make the parser and the lowering read the dashed label and the pipe label as the N0101 message says, so the model before and after the fix is the same. Or make the message say what horsegirl reads, and make the fix suggested. Then add every file of `corpus/flowcharts` to the model-preservation test of `crates/horsegirl-core/tests/check.rs`.

## Acceptance criteria

- [x] `A -- p --> B` and `A -->|q| C` give the same model before and after the safe fix. A test in `crates/horsegirl-core/tests/check.rs` holds this.
- [x] The test `the_safe_fixes_leave_the_model_of_every_corpus_file_and_fixture_as_it_was` also runs each file of `corpus/flowcharts`.

## 2026-11-30

scripts/task check exited 0 with the change. cargo test -p horsegirl-core --test check: 98 passed, including a_dashed_or_piped_label_is_a_suggested_fix_and_the_safe_fixes_keep_the_model (A -- p --> B and A -->|q| C: N0101 fix is suggested, fix_all leaves the line, model equal) and the_safe_fixes_leave_the_model_of_every_corpus_file_and_fixture_as_it_was over all 239 files of corpus/flowcharts. Files with an E error are skipped; see BUG-246.
