---
id: 298
uid: e81c8f21-eba2-4b18-bfb6-12f9c5ec269e
title: A kept storyline is drawn afresh when it crosses far more than a new one
type: feature
status: backlog
milestone: later
depends_on:
- 266
created: 2026-12-23
updated: 2026-12-23
priority: p2
risk: low
surface: none
related:
- 266
---

## Problem

A storyline that keeps an earlier picture never searches a kept step again
(0266). A story that grows one step at a time with the seed gets 58 to 97 %
more crossings than a fresh draw, as the review of 0266 measured. Nothing
brings it back.

## Proposal

A reset rule, as the area guard of SPIKE-75 is for the layered solver: draw
fresh too, and keep the fresh picture when the kept one crosses far more.
Choose the bound on measured growth and edit sequences. The rule costs one
search for each drawing.

## Acceptance criteria

- [ ] A table gives the crossings of stories grown one step at a time, kept and fresh, before and after the rule.
- [ ] A story grown one step at a time stays within the bound that the item states, and a test holds it.
- [ ] One step added to checkout or sign-in still moves no line in an earlier step.
