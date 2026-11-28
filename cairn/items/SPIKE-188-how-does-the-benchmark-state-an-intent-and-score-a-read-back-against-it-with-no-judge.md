---
id: 188
uid: 82f60f3a-ca41-4693-9e83-4e7f3ec655c3
title: How does the benchmark state an intent and score a read-back against it with no judge?
type: spike
status: planned
milestone: v0.2
created: 2026-11-28
updated: 2026-11-28
priority: p1
risk: medium
surface: none
effort: s
area: bench
---

## Question

Item 0070 scores whether the read-back of `describe` matches what the task meant. A score from a model is not deterministic. What format states an intent as facts that `describe` can be compared with? What makes a seeded wrong diagram, and what reply counts as a catch? The task format (`Task::parse` in `crates/horsegirl-bench/src/lib.rs`) has no slot for either.

## Why it matters

0070 cannot have exact criteria until this is answered. Milestone 0008 asks that an agent finds a wrong diagram from the read-back in 9 of 10 seeded cases.

## Time box

One day. Hypothesis: an intent is a list of describe-level facts (`deepest path`, `handoff A -> B`). A seeded task gives the intent and the describe text, and the reply is `yes` or `no` plus the fact that is wrong.

## Answer

Write the answer here before closing. A spike that closes without one was wasted.

## Acceptance criteria

- [ ] The Answer section states a conclusion and the evidence for it, with two worked tasks.
- [ ] The Answer says how a run is labelled so that no file in the repository names a model or its vendor.
- [ ] Follow-up items exist for the work the answer implies, and 0070 is rewritten to match.
