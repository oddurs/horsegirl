---
id: 208
uid: 73bebeb0-e844-490e-a748-0debc1c111e7
title: How a story keeps the place of a note among its steps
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
effort: s
area: language
---

## Context

SPIKE-194 maps a Mermaid `Note` to the fact `note` on a thing. ADR-184 says a story holds links only, so the place of the note among the steps is lost. In the 16 files of `corpus/sequence`, 17 of the 31 notes head a phase or a numbered stage.

## Options and tradeoffs

- Keep the loss. A note stays a fact. The converter says nothing.
- One story for each phase. The converter splits a story at each phase note. Each story keeps the order of its steps.
- A step with no link. A story may hold a line that is a heading. This changes the card and ADR-184.

## Decision

Open. Take the option that the sequence lens can draw and that the card can state in one line.

## Revisit when

Item 0195 is merged and a reader of the converted corpus misses the phases.

## Acceptance criteria

- [ ] The choice, its evidence and its consequences are recorded.
- [ ] The decision says what `convert` writes for each of the 17 phase notes of `corpus/sequence`.
