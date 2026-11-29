---
id: 197
uid: 10d9eb20-3b9f-479f-9884-8e81eeef0ad3
title: The benchmark checks the order of a story
type: feature
status: planned
milestone: v0.2
depends_on:
- 55
created: 2026-11-29
updated: 2026-11-29
priority: p2
surface: none
effort: s
area: bench
---

## Problem

The benchmark checker scores a story task by its links only (`bench/README.md`). Since 0055 the model keeps the steps of each story in order, but a reply that writes the steps of `checkout` in the wrong order still scores every fact.

## Proposal

For each story in a checker file, the scorer compares the steps of the story with the same name in the reply: the same links, in the same order. Each story is one expected fact. Update `bench/README.md` to say so.

## Acceptance criteria

- [ ] A reply whose story states the expected links in another order misses one fact. A test in `crates/horsegirl-bench/tests/bench.rs` holds this.
- [ ] A reply whose story states the expected steps in order scores the fact.
- [ ] `bench/README.md` says that a story task is checked by its steps in order.

## Proposed risk:  -> low (Oddur Sigurdsson, 2026-11-29)

A scorer change in the benchmark only; no public surface changes.
