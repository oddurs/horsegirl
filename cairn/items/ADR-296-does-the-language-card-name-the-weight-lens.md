---
id: 296
uid: 7bda3cf9-5ffe-4404-88ce-8be4488151a1
title: Does the language card name the weight lens
type: decision
status: done
milestone: v0.3
created: 2026-12-23
updated: 2026-12-23
closed_at: 2026-12-23
priority: p2
risk: low
surface: none
area: language
related:
- 88
- 272
---

## Context

LENS-88 adds the lens `weight` and the channel `area`: `show weight { area: lines }`. The language card, `crates/horsegirl-core/src/spec.txt`, lists the lenses on lines 5 and 6. ADR-272 left `storyline` off the card and named `weight` as following the same pattern. The test `every_lens_is_on_the_language_card` asks for each lens of `check::LENSES` on the card.

## Options and tradeoffs

- Add `| weight` to line 6. The card goes from 197 words to 199, inside its budget of 200. An agent that reads only the card learns the name, but not `area`.
- Leave the card as it is. `suggest`, the `E0300` message and `docs/lenses.md` name the lens. An agent that reads only the card does not find it.

## Decision

Leave the card as it is, as ADR-272 does for `storyline`. The card test excepts `weight` by name.

- The card has 3 words of room. A later change to the language that every file needs can use them.
- A name alone is of little use: the lens needs a number on each thing, and most files state none. `suggest` says what to add.
- An unchanged card cannot lower the benchmark score of a live run.

### Evidence

The card is unchanged at 197 words. `horsegirl-bench gate` passes on this branch, so every recorded run keeps its score.

### Consequences

`spec.txt` does not change. `suggest`, `E0300` and `docs/lenses.md` name `weight`. `every_lens_is_on_the_language_card` excepts `weight`.

## Revisit when

A live benchmark run compares a card that names `weight`, or agents ask for a size picture and do not find the lens.

## Acceptance criteria

- [x] The choice, its evidence and its consequences are recorded.

## Result

The card stays unchanged, as ADR-272 does for storyline; suggest and docs/lenses.md name weight.
