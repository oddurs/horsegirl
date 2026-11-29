---
id: 197
uid: 10d9eb20-3b9f-479f-9884-8e81eeef0ad3
title: The benchmark checks the order of a story
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 55
created: 2026-11-29
updated: 2026-11-29
closed_at: 2026-11-29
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

- [x] A reply whose story states the expected links in another order misses one fact. A test in `crates/horsegirl-bench/tests/bench.rs` holds this.
- [x] A reply whose story states the expected steps in order scores the fact.
- [x] `bench/README.md` says that a story task is checked by its steps in order.

## Proposed risk:  -> low (Oddur Sigurdsson, 2026-11-29)

A scorer change in the benchmark only; no public surface changes.

## 2026-11-29

Ran scripts/task check: exit 0. cargo test -p horsegirl-bench: 27 passed, incl. a_story_in_another_order_misses_one_fact (criterion 1) and a_story_in_order_scores_its_fact (criterion 2). Hand report task 061 moved from 7/8 to 8/9: the story is one new met fact. bench/README.md now says a story task is checked by its steps in order (criterion 3).
