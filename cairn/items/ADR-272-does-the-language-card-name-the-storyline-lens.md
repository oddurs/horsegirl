---
id: 272
uid: 7e28e66d-66d5-4764-a335-663e620bec63
title: Does the language card name the storyline lens
type: decision
status: backlog
milestone: v0.3
depends_on:
- 84
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: low
surface: language
effort: s
area: language
related:
- 85
---

## Context

LENS-85 adds the lens `storyline`: `show storyline of S`. The language card, `crates/horsegirl-core/src/spec.txt`, lists the lenses on line 5 (`show flow | sequence of S | lanes of S`). A new lens name on the card is a change to the language, so docs/conventions.md asks for a decision item. A new piece of syntax must also not lower the benchmark score.

## Options and tradeoffs

- Add `storyline of S` to line 5 of the card. An agent finds the lens where it finds the other story lenses. The line gets longer, and the card has one more word to learn.
- Leave the card as it is. `suggest` and `docs/lenses.md` name the lens. An agent that reads only the card does not find it.

## Decision

Open. Take the option that keeps the benchmark score on `bench/runs/story` and `bench/runs/show-clauses` at least where it is.

## Revisit when

LENS-85 is ready to start.

## Acceptance criteria

- [ ] The choice, its evidence and its consequences are recorded.
- [ ] The decision gives the benchmark score on `bench/runs/story` and `bench/runs/show-clauses` with the card as it would be after the change.
