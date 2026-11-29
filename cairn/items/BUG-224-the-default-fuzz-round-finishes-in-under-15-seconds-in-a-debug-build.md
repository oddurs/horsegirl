---
id: 224
uid: 7487b22a-c422-4697-8d3c-e964b19b536a
title: The default fuzz round finishes in under 15 seconds in a debug build
type: bug
status: planned
milestone: v0.2
created: 2026-11-29
updated: 2026-11-29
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

- [ ] The pull request gives the time of the default round in a debug build on main, at v0.1.0, and with the change, measured on the same machine.
- [ ] The default round takes under 15 s in a debug build on this machine at a load average under 4.
- [ ] The comment at the top of `fuzz.rs` states the true time of 300 rounds.
- [ ] If the cause is a slow function, a test holds its bound.
