---
id: 253
uid: de261bb3-b6cd-4d04-93f9-f0c067ecc72f
title: Whether the E0412 typo fix is ever safe
type: decision
status: backlog
milestone: v0.3
created: 2026-11-30
updated: 2026-11-30
priority: p1
risk: medium
surface: diagnostics
effort: s
area: check
---

## Context

`horsegirl fix` applies every safe fix with no question. The E0412 typo fix is safe, and it has merged two distinct things four times: version names (BUG-162), plurals (0153), names that differ in a digit (BUG-249), and short abbreviations. On the corpus, the typo fix merges `APP` into `API` in `0095.mmd` and `EXS` into `ES` in `0174.mmd`, found while working on BUG-249. Each case so far got its own exception. The model test in `crates/horsegirl-core/tests/check.rs` cannot include the typo fix, because 10 flowcharts still change meaning under it.

## Options and tradeoffs

- **A typo fix is never safe (leading).** E0412 keeps its suggested fix, and `fix` stops applying it. An agent reads the suggestion and decides. The benchmark measures the cost: replies that hit E0412 would need one more step.
- **Keep it safe with more exceptions.** Short names of three letters or fewer, all capitals, and names in a sequence. Every exception so far came from a bug report, so the next one will too.

## Decision

## Revisit when

A benchmark run shows that agents leave E0412 unfixed often when its fix is only suggested.

## Acceptance criteria

- [ ] The choice, its evidence and its consequences are recorded, with a benchmark run of both options.

## 2026-11-30

Evidence from the review of #179 (BUG-249): these pairs still get E0412 with a safe fix that merges two different things: "Phase II" and "Phase III", PhaseI and PhaseII, ServiceA and ServiceB, Room٣A and Room٣B, and Han numerals such as 步骤一 and 步骤二 (category Lo, so char::is_numeric is false). Each is a letter series that the final-word rule misses when the series has no space. A fifth exception would be needed for these alone.
