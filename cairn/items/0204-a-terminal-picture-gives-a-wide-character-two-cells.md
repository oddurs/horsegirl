---
id: 204
uid: 2c050d5f-25e2-4bd3-9558-19b73268ca35
title: A terminal picture gives a wide character two cells
type: feature
status: backlog
milestone: later
depends_on:
- 63
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: cli
effort: s
area: render
---

## Problem

A terminal gives a wide character, such as one of `支付`, two cells. The SPIKE-187 prototype counts one cell for each `char`, as 0063 will at first. A thing named `支付` then gets a box two cells too narrow, and its border is drawn over its name.

## Proposal

Count the cells of a character with a table of East Asian wide and fullwidth ranges, generated into the core as `text/metrics.rs` is, and size each box and label of a terminal picture by that count. A dependency for the table must state what it replaces.

## Acceptance criteria

- [ ] `支付 -> Orders` drawn as text gives a box for `支付` that holds its name with one space on each side, and a snapshot holds it.
- [ ] A name of ASCII characters gives the same picture as before.

## 2026-11-29

PR #155 (0063, review round 2) counts terminal columns with a hand-written table of the common wide and combining ranges in scene::columns, and sizes boxes, labels and the E0306 width by it. What this item still asks: a table generated from Unicode data, and a snapshot of 支付 -> Orders.

## 2026-11-29

PR #155 (0063, review round 4) adds U+1F680-1F6FF and U+1FA70-1FAFF as wide and the skin tones U+1F3FB-1F3FF as 0 columns in scene::columns. A symbol from U+2600 to U+27BF, such as a check mark, still counts as 1; this item holds it.
