---
id: 262
uid: aaf7a9bd-8447-46d2-afba-ad7dac9a8689
title: The playground keeps the shape of the picture while one types
type: feature
status: backlog
milestone: v0.3
depends_on:
- 76
- 268
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: low
surface: none
area: site
effort: s
related:
- 252
---

## Problem

The playground draws the picture again on each keystroke. Without a seed, one new link can rearrange the whole picture while a person types.

## Proposal

The WebAssembly API of the playground takes the `NamedSeed` (0268) of the last picture and returns the seed of the new one (0076). The page keeps the last seed in memory and passes it to the next draw. A new file, or a press of a "re-layout" button, draws with no seed.

SPIKE-75 measured the cost: a kept draw takes 0.4 to 1.4 ms on `corpus/horse/0208.horse`, and the choice after an edit draws three candidates, about two unseeded draws. Item 0252 owns the keystroke budget, so this item must not raise the median that it measures.

## Acceptance criteria

- [ ] In the playground, typing a new line `New thing -> Payments` at the end of `examples/checkout.horse` changes no rank and no order of the things already drawn.
- [ ] The keystroke median of `site/scripts/check-playground.mjs` does not rise by more than 1 ms against the main branch.
- [ ] The "re-layout" button gives the unseeded picture.
