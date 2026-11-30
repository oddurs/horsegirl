---
id: 244
uid: 0888f2c5-9f7d-46d4-a973-7f0ca6eb8a77
title: The read-back prompt makes the handoffs line read as one fact
type: chore
status: backlog
milestone: later
created: 2026-11-30
updated: 2026-11-30
priority: p2
risk: low
surface: none
effort: s
area: bench
related:
- 70
---

## Problem

The read-back runs of 0070 each catch 9 of 10 seeds, and every miss and every false alarm involves the `handoffs` line. In `bench/runs/m1` and `bench/runs/m3`, the reply to `047-owners-many.seed` copies one handoff, `Gateway -> Cart (Edge to Shop)`, and not the whole `handoffs:` line, so the rule scores a miss. In `bench/runs/m2` and `bench/runs/m3`, the reply to the control of task 040 is `no` with `handoffs: Web app -> Orders (Apps to Commerce)`, although the read-back states exactly that handoff. The prompt does not say that the line is one set, and a model may read a handoff as a fault.

## Proposal

Find out whether the words of the prompt or the form of the line cause this. Try a sentence in the prompt that says a `handoffs` line is one fact about the whole set, and that a handoff is not a fault. Run the three labels again and compare the counts. Keep the rule with no judge.

## Acceptance criteria

- [ ] A note on this item gives the counts of the three labels before and after the change of the prompt, from runs with the same seeds.
- [ ] If the change is kept, the golden report of `bench/runs/hand` and the reports of `bench/runs/m1`, `m2` and `m3` are recorded again, and each still says "Seeded wrong diagrams caught" at least 9 of 10.
