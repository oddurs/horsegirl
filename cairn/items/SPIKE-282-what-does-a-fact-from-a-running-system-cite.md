---
id: 282
uid: 4f402a7c-58cb-4a3c-91b0-bf3d7918e700
title: What does a fact from a running system cite?
type: spike
status: backlog
milestone: later
depends_on:
- 90
created: 2026-12-01
updated: 2026-12-01
priority: p3
risk: medium
surface: none
effort: m
area: interop
related:
- 86
- 89
- 258
---

## Question

An OpenTelemetry service graph and a trace give links, call counts and the order of calls, but no committed file holds them. What can such a fact cite, so that `verify` or a new import finds it stale: a committed export, the query that made it, or nothing, with the `?` of a guess?

## Why it matters

Only a running system knows the order of its calls, which is a story. SPIKE-89 converted a sample by hand: 9 links and a story of 7 steps, 10 of the 22 facts of the reference system. Its 16 citations passed `verify` only because the sample is a flattened file with one span on each line. A real export is not committed, and each export rewrites it.

## Time box

Two days.

## Answer

Not answered yet.

## Acceptance criteria

- [ ] The Answer section states a conclusion and the evidence for it.
- [ ] The answer converts one real trace of a public demo into a story that passes `check`, and says what each link cites.
- [ ] The answer says whether the call counts go into a table that a `load` line reads (item 0086), and follow-up items exist for the work it implies.
