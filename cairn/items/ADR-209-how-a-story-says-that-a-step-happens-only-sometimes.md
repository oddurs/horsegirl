---
id: 209
uid: 966c5704-2a74-4633-8f03-a9da99a19bb9
title: How a story says that a step happens only sometimes
type: decision
status: backlog
milestone: later
depends_on:
- 55
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: medium
surface: language
effort: m
area: language
---

## Context

SPIKE-194 maps `alt`, `opt`, `loop` and `par` to a warning, because a story is a flat list of links in order (ADR-184). The steps inside the block stay in the story, and the condition is lost. The 16 files of `corpus/sequence` hold 19 such blocks in 9 files, and 9 of them sit inside another block or a `rect`.

## Options and tradeoffs

- Keep the warning. An agent places the condition in a label.
- A condition on a step, such as a `when` fact on a link.
- One story for each path. The count of paths grows with nested blocks.

## Decision

Open. Measure first: how many of the 19 blocks hold a condition that a label can carry.

## Revisit when

Item 0195 is merged and the warnings are the most common finding on converted files.

## Acceptance criteria

- [ ] The choice, its evidence and its consequences are recorded.
- [ ] The decision says what `convert` writes for the 19 blocks of `corpus/sequence`.
