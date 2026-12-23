---
id: 299
uid: 0c190492-1030-46d6-b8bb-fdff9e5a5a85
title: A part takes the owner of its group in every lens
type: feature
status: backlog
milestone: v0.3
depends_on:
- 288
created: 2026-12-23
updated: 2026-12-23
priority: p2
risk: low
surface: language
effort: m
area: lens
---

## Problem

ADR-288 decides that a part with no `owner` of its own takes the `owner` of the nearest group around it that states one. The program does not do this. A thing has only the facts that are written on it.

## Proposal

Give each part its owner once, in the model, after the tables of the `load` lines are joined. Then every lens, `where`, `query` and `describe` read the same value.

Sites to treat:

- `model::lower` callers that join tables: `check`, `picture` and `data`. A table that states the owner of a part must win over the group, so the step runs after `data::join`.
- `add`: compare what the file states, not what a part inherits. A writer can then write the owner of a part that equals the owner of its group.
- The text of `E0309`, which says that a group gives its facts to no part.
- `docs/lenses.md` and the `where` section of `docs/reference.md`.
- A prototype in `model::lower` failed six tests that state the old rule: one in `lens.rs`, four in `seams.rs`, and the report test of the benchmark, so `bench/runs/*/report.txt` must be written again.
- `bench/gate.tsv` gets one new row for each of m1, m2, m3, show-clauses and story.

The language card does not change.

## Acceptance criteria

- [ ] A test for each lens that the program draws holds that a part takes the owner of the nearest group that states one, and that its own `owner` wins.
- [ ] `where owner is X` and `query "owners of S"` give the same owners as the pictures.
- [ ] A table row that states the owner of a part wins over the group, and a test holds it.
- [ ] No key other than `owner` passes from a group to a part, and a test holds it.
- [ ] `bench/gate.tsv` records the new scores, and `scripts/task check` passes.
