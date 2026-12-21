---
id: 272
uid: 7e28e66d-66d5-4764-a335-663e620bec63
title: Does the language card name the storyline lens
type: decision
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 84
created: 2026-12-01
updated: 2026-12-21
closed_at: 2026-12-21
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

Leave `crates/horsegirl-core/src/spec.txt` as it is. LENS-85 adds `storyline` to `check::LENSES`, `suggest`, and `docs/lenses.md`, so `show storyline of S` is a valid lens that `suggest` and the lens reference name, while the one-page card stays unchanged.

Why:

- The language card currently holds 197 words of its 200-word budget (`the_card_fits_in_a_prompt` in `crates/horsegirl-core/src/lib.rs`, noted in ADR-277). Adding `| storyline of S` adds 4 words (201 words) and exceeds the budget.
- Leaving the card unchanged guarantees no prompt drift on `sequence of S`, `lanes of S`, or other existing syntax. A live model run is not available during this decision, and `bench/README.md` notes that a card regression only appears in the nightly live run.
- `suggest` and `docs/lenses.md` already expose every supported lens to agents, matching the pattern for v0.3 lenses such as `weight` (LENS-88).

### Evidence

Scored with `cargo run -p horsegirl-bench -- score` against the card as it stands after this decision (unchanged, 197 words):

| Run | First try | After `fix` | Expected facts | Read-back matches intent |
| --- | ---: | ---: | ---: | ---: |
| `bench/runs/story` | 98 / 100 | 98 / 100 | 93 / 100 | 82 / 86 |
| `bench/runs/show-clauses` | 96 / 100 | 96 / 100 | 95 / 100 | 83 / 86 |

Both runs match their thresholds in `bench/gate.tsv` (98 98 93 82 and 96 96 95 83).

### Consequences

- `crates/horsegirl-core/src/spec.txt` does not change in LENS-85 and remains at 197 words.
- LENS-85 adds `"storyline"` to `check::LENSES`, so `check`, `draw`, `suggest`, and `docs/lenses.md` list `storyline`.
- An agent that reads only the language card, without calling `suggest` or reading `docs/lenses.md`, does not see `storyline` on line 5.

## Revisit when

A live benchmark run evaluates a shortened card (or a larger word budget) that adds `storyline of S` without lowering `story` or `show-clauses` scores, or agents repeatedly miss `storyline` when working from the card alone.

## Acceptance criteria

- [x] The choice, its evidence and its consequences are recorded.
- [x] The decision gives the benchmark score on `bench/runs/story` and `bench/runs/show-clauses` with the card as it would be after the change.
