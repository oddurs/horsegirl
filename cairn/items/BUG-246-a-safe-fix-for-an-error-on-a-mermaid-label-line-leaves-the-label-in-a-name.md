---
id: 246
uid: 103e94ce-405a-4aa6-a12c-3f06e4de8980
title: A safe fix for an error on a Mermaid label line leaves the label in a name
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-30
updated: 2026-11-30
closed_at: 2026-11-30
priority: p2
risk: low
surface: diagnostics
effort: s
area: language
---

### Problem

BUG-228 made the N0101 fix for a dashed or piped label a suggested fix. A line that also holds an error keeps the safe fix for that error, and the fix leaves the label in a name. Three lines of `corpus/flowcharts` do this:

```
L -- ok --> C{Classifier}   ->  L -- ok --> "C{Classifier}"
UI[Browser: public/ app] -->|session cookie| S[server.mjs]   ->  the first name in quotes
VF -- a b --> X[..] --> P4   ->  the chain splits and keeps the thing `VF -- a b`
```

The line had no model before the fix. After it, a thing is named after the label, which BUG-193 and BUG-198 forbade. The tests `no_safe_fix_makes_a_thing_named_after_a_pipe_label` and `the_safe_fixes_leave_the_model_of_every_corpus_file_and_fixture_as_it_was` skip a line or a file with an error until this is done.

### Proposal

Refuse the safe fix of an error on a line that holds a Mermaid label (E0011 with no fix, as BUG-198 does), or give the fix the label move too. Then remove the skip from both tests.

## Acceptance criteria

- [x] `L -- ok --> C{Classifier}` and the two other lines give no safe fix that names a thing after the label.
- [x] Both tests run every line and every file of `corpus/flowcharts`, with no skip for an error.

## 2026-11-30

2026-11-30, lead check on the rebased branch: scripts/task check exited 0 (775 tests run, 775 passed, 1 skipped). On a fresh release build, check --json on the three lines of the item gives E0004, E0004 and E0010, each with fix null, so no safe fix names a thing after the label. In tests/check.rs both error skips are gone: the corpus test now holds a file with an error to kept_model_after_fix and asserts that such files exist, and the pipe-label test no longer skips an error line.
