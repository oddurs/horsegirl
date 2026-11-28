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

Validity is half the claim. The other half is that the picture says what the agent meant.

## Proposal

Extend the benchmark: each task has a statement of intent, and the score includes whether the read-back matches it. Add seeded wrong diagrams and measure how often a model catches them from the read-back alone. Run three model families.

SPIKE-188 decides the intent format and the scoring rule. A run is labelled `m1`, `m2` or `m3` with `--name`. The command that calls each model stays outside the repository, for example in an environment variable, so no file, report or commit names a model or its vendor. The report prints the name of a run and never its command, and a test holds that. Milestone 0008 asks for 9 catches in 10 seeded cases.

## Acceptance criteria

- [ ] The report has a fourth score, "Read-back matches the intent".
- [ ] `bench/tasks` holds 10 seeded wrong diagrams, and a test counts them.
- [ ] Three runs `m1`, `m2` and `m3` are committed with their reports, and each catches at least 9 of the 10 seeded wrong diagrams.
- [ ] No report holds the command of its run. A test holds this.

## Proposed priority: p1 -> p0 (Oddur Sigurdsson, 2026-11-28)

Milestone 0008 has a criterion that this item delivers. Criterion 2 is the 9 in 10 seeded catch rate, and only this item measures it.

## Accepted priority: p0 (Oddur Sigurdsson, 2026-11-28)

Proposed by Oddur Sigurdsson on 2026-11-28.
