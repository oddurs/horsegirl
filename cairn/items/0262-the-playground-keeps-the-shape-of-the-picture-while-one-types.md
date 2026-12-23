---
id: 262
uid: aaf7a9bd-8447-46d2-afba-ad7dac9a8689
title: The playground keeps the shape of the picture while one types
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 76
- 268
created: 2026-12-01
updated: 2026-12-23
closed_at: 2026-12-23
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

- [x] In the playground, typing a new line `New thing -> Payments` at the end of `examples/checkout.horse` changes no rank and no order of the things already drawn.
- [x] The keystroke median of `site/scripts/check-playground.mjs` does not rise by more than 1 ms against the main branch.
- [x] The "re-layout" button gives the unseeded picture.

## 2026-12-23

2026-12-23: built, and blocked on the WebAssembly budget. The package is 334978 B against 327680 B (main 316856 B). The seeded layout costs about 15 KB; a build with the kept layout only is 332827 B. Criteria 1 to 3 were watched pass in a build with WASM_BUDGET=400000: check-playground, and keystroke medians of 7.3, 7.3, 7.1, 7.3 ms against 7.6, 7.8, 7.7, 7.6 ms on main. Do not merge before a decision on the budget.
