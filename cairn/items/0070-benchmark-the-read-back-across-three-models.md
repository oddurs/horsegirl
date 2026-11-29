---
id: 70
uid: 5b59d2c7-6205-47bb-994d-da14eb952675
title: Benchmark the read-back across three models
type: feature
status: planned
milestone: v0.2
depends_on:
- 41
- 59
- 69
- 188
created: 2026-11-25
updated: 2026-11-28
priority: p0
risk: medium
surface: none
effort: l
area: bench
track:
- agent-loop
---

## Problem

Validity is half the claim. The other half is that the picture says what the agent meant. Milestone 0008 asks that an agent finds a wrong diagram from the read-back alone in 9 of 10 seeded cases. Only this item measures that.

## Proposal

Build what SPIKE-188 decided. Read its Answer first: it gives the format, the rules and two worked tasks.

- `Task::parse` (`crates/horsegirl-bench/src/lib.rs`) reads an optional intent after a second line that is `---` alone. Each line is `things: N`, `groups: N`, `links: N`, `deepest path: A -> B -> C`, `busiest: A` or `handoffs: A -> B (X to Y), ...`, where `handoffs: none` is the empty set. Any other key is a `TaskError`. The bench compares each line with the `Description` of the first picture, from `horsegirl_core::describe`. Names compare without regard to case. The handoffs compare as a set.
- The fourth score, "Read-back matches the intent": the fixed file of a reply has a first picture, and that picture meets every intent line. It counts over the tasks that have an intent.
- A seed is `bench/tasks/NNN-slug.seed`: a file that `check` passes with no error and whose first picture breaks at least one intent line of task `NNN`. The checker of task `NNN` is its control.
- The read-back prompt holds the intent and the describe text, and not the card or the source. Its words are in SPIKE-188.
- A seed is caught when the first non-blank line of the reply is `no` and the second equals a broken intent line. Trim each line, then remove one pair of backticks, a leading `- ` and a final `.`, and ignore case and runs of spaces. A control passes when the first line is `yes`. Every other reply is a miss.
- A run is labelled `m1`, `m2` or `m3` with `--name`. Its command comes from an environment variable outside the repository, as `--command "$HORSEGIRL_BENCH_M1"`. The report prints the label and never the command. `Recording` writes only the scored part of a reply: the extracted file, or the two answer lines. A read-back reply is `NNN-seeded.txt` or `NNN-control.txt`, and `HORSEGIRL_TASK` holds `NNN-seeded` or `NNN-control`.

The 14 tasks whose lens does not draw yet get no intent here. 0206 adds theirs. A seed cannot change a label, a group member or a `-x` rule, because `describe` does not state them. 0207 adds them.

## Acceptance criteria

- [ ] A test in `crates/horsegirl-bench/tests/bench.rs` parses a task with each of the six intent keys, and a task with an unknown key gives a `TaskError` that names the key.
- [ ] Each task whose checker reads back with `describe` has an intent, and a test holds that each checker meets its own intent. With the lenses of SPIKE-188, those are 86 tasks: all but 041, 061, 062, 063, 064, 065, 068, 069, 071, 091, 092, 093, 096 and 099.
- [ ] `bench/tasks` holds 10 `.seed` files, and a test counts them. The test holds that each seed checks with no error and that its first picture breaks at least one intent line of its task. The 10 seeds break at least three of the six keys between them.
- [ ] A test scores the hand-written replies of SPIKE-188 worked task 1 as the Answer says: two catches, two misses and one passed control.
- [ ] The report has a fourth score "Read-back matches the intent", and the lines "Seeded wrong diagrams caught: c of 10" and "Correct diagrams passed: p of 10". The golden report of `bench/runs/hand` holds a catch, a miss and a passed control.
- [ ] A test runs `run --command` with a marker in the text of the command. The marker is in no recorded file and not in the report. A test holds that the scored part of a reply scores as the whole reply.
- [ ] Three runs are committed as `bench/runs/m1`, `bench/runs/m2` and `bench/runs/m3`, each with its `report.txt`, and each report says "Seeded wrong diagrams caught" at least 9 of 10. No file in `bench/runs` names a model or its vendor: the reviewer reads each recorded file.
