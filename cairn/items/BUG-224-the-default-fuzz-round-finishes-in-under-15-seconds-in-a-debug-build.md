---
id: 224
uid: 7487b22a-c422-4697-8d3c-e964b19b536a
title: The default fuzz round finishes in under 15 seconds in a debug build
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: low
surface: none
effort: s
area: language
---

## Problem

`crates/horsegirl-core/tests/fuzz.rs` says that 300 rounds take about one second, so the default 3000 rounds should take about 10 seconds. On 2026-11-29, `cargo test -p horsegirl-core --test fuzz no_input_makes_the_parser_panic_or_lose_a_byte` finished in 52.87 s in a debug build at a load average of 3. Under a load of 11, a test runner stopped it at 20 s, and the pre-push check of 0073 failed. Every push runs this test, so a slow round makes every push slow and fragile.

## Proposal

Measure where the time goes, round by round, on main and at v0.1.0. If a function in the parser, the checker or the fixes has become worse than linear, fix it, with a test that holds its bound. If the work of a round grew on purpose, lower the default number of rounds so that the round takes about 10 s again, and correct the comment.

## Acceptance criteria

- [x] The pull request gives the time of the default round in a debug build on main, at v0.1.0, and with the change, measured on the same machine.
- [x] The default round takes under 15 s in a debug build on this machine at a load average under 4.
- [x] The comment at the top of `fuzz.rs` states the true time of 300 rounds.
- [x] If the cause is a slow function, a test holds its bound.

## 2026-11-29

Measured 2026-11-29, debug build, this machine (10 cores). Default round (3000 rounds) via cargo test: main 84cc939 66.85 s at load 2.1-6.1; v0.1.0 42.13 s at load 5.8-6.1. So the comment '300 rounds take about one second' was false at v0.1.0 too. Scratch harness, 300 rounds by step on main: soup 0.03 s, checkout mutants 0.11 s, forms mutants: parse 0.24 s + determinism parse 0.23 s + render 0.10 s + E0004 fix checks 6.26 s for 4133 fixes. At v0.1.0 the fix checks took 3.32 s for 4117 fixes. The fix check parses the whole fixed input twice, about 14 fixes for each mutant of fuzz-seed.horse.

## 2026-11-29

No function became worse than linear. parse() of fuzz-seed.horse repeated 1, 2, 4, 8, 16 times: main 0.87, 1.13, 2.27, 4.31, 9.41 ms; v0.1.0 0.38, 0.85, 2.07, 3.03, 6.00 ms. Both linear. The cost grew because the seed grew from 1296 to 1619 bytes and the fix check parses the whole input for each fix. Change: one parse of the fixed text serves both fix checks, and the default falls to 900 rounds. Same-load runs of 300 rounds (load 9-10.5): v0.1.0 3.85-5.04 s, main 6.03-6.14 s, change 3.33-3.49 s.

## 2026-11-29

Low-load runs, same machine: cargo test -p horsegirl-core --test fuzz no_input_makes_the_parser_panic_or_lose_a_byte with the change (900 rounds) printed 'finished in 8.93s' at load 3.13 -> 3.04. 300 rounds: v0.1.0 3.60 s, main 5.65 s, change 3.10 s (load 2.96-3.12). Default round: main 69.27 s at load 3.16; v0.1.0 36.84 s at load 8.70; the single-parse change at 3000 rounds 30.35 s at load 5.98. In scripts/task check (591 tests in parallel) the round passed in 13.826 s.

## 2026-11-29

Criterion 4: the cause is not a slow function. parse() scales linearly on main and at v0.1.0 (earlier note), so no bound test applies. The comment at the top of fuzz.rs now says 300 rounds take about 3.5 s in a debug build (measured 3.10-3.49 s).
