---
id: 60
uid: bb1c812b-3795-4fe5-92d1-09e16024bd03
title: 'suggest: which lenses these facts support'
type: feature
status: planned
milestone: v0.2
depends_on:
- 55
created: 2026-11-25
updated: 2026-11-28
priority: p1
risk: low
surface: cli
effort: s
area: describe
track:
- agent-loop
related:
- 57
- 58
---

## Problem

An agent does not know which pictures its facts can support.

## Proposal

`horsegirl suggest` lists each lens the facts support, the question it answers, and for the others the facts that are missing.

For each lens on the card, `suggest` gives one of three states: drawn, missing facts (it names them), or not drawn by this version. A lens that needs a story needs `Need::Story`, which does not exist yet (`lens.rs:56`).

## Acceptance criteria

- [ ] On `examples/checkout.horse`, `suggest` lists `flow` as drawn and `matrix` as not drawn by this version. A CLI golden file holds the output.
- [ ] On a file with no story, `suggest` lists `sequence` and `lanes` as needing a story, and the message says to add `story <name> { ... }`.
