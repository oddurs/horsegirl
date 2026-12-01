---
id: 253
uid: de261bb3-b6cd-4d04-93f9-f0c067ecc72f
title: Whether the E0412 typo fix is ever safe
type: decision
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-11-30
updated: 2026-12-01
closed_at: 2026-12-01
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

Take the leading option. A typo fix is never safe. E0412 stays an error and keeps its fix, with the confidence `suggested`. `horsegirl fix` and the MCP `fix` tool do not apply it. An agent reads the fix and applies it only when the two names mean one thing.

Why: one edit apart is as often two things as one, and only the writer knows which. A safe fix is applied with no question, so a wrong merge is silent. It deletes a thing and moves its links to another thing, and `check` is clean after it. A suggested fix costs one step, and that step is visible.

The exceptions do not converge. Each of the four came from a bug report, and the review of #179 found five more pairs that need a fifth rule. The corpus shows short names as the main risk, and a rule for short names would also stop the right fixes on short names.

### Evidence

Measured on 2026-12-01 at 47135e4, with each fix that `fix` applies, pass by pass, as `fix_all` makes them.

The Mermaid corpus, `corpus/flowcharts`, 239 files: the safe typo fix fires 15 times in 11 files, and 2 more E0412 have no fix. 9 of the 15 merges join two different nodes, in 9 files:

| File | Merge | What the two names are |
| --- | --- | --- |
| 0025 | `AI` into `API` | an AI module and an HTTP layer |
| 0077 | `API` into `APP` | the API layer and the application layer |
| 0095 | `APP` into `API` | a mobile banking app and an API gateway |
| 0120 | `maodunt` into `maodun` | two nodes, `maodun-techuxing` and `maodun-fenxi` |
| 0133 | `H_R` into `H_W` | a router session and a worker session |
| 0169 | `wakeup` into `Wakeup` | a word of a label and a node |
| 0174 | `EXS` into `ES` | an explanation service and an eligibility service |
| 0178 | `SWD` into `SW` | a debug port and a switch |
| 0201 | `sec` into `svc` | a security layer and a service layer |

The other 6 are right: `OpenAI@` and `Motion@` in 0044, and four names in 0071, each a Mermaid node written once as `id@{ ... }`. All 6 come from one Mermaid form, not from a typo.

The converted corpus, `corpus/horse`, 239 files: no E0412. `convert` lengthens names until none is one edit from another.

The sequence diagrams, `corpus/sequence`, 16 files read as flowcharts: 20 safe typo fixes. Most join a parse remnant such as `>Bob` to `Bob`. At least 6 join two participants: `AI` into `API` in 0007 and 0012, twice each, `D` into `DB` in 0012, and `MI` into `UI` in 0015.

The benchmark, `cargo run -p horsegirl-bench -- score` on each run in `bench/runs`, before and after the change:

| Run | Replies | Replies with E0412 | Valid after one `fix`, safe | Valid after one `fix`, suggested |
| --- | ---: | ---: | ---: | ---: |
| m1 | 100 | 0 | 91 of 100 | 91 of 100 |
| m2 | 100 | 0 | 95 of 100 | 95 of 100 |
| m3 | 100 | 0 | 100 of 100 | 100 of 100 |
| story | 100 | 0 | 99 of 100 | 99 of 100 |
| show-clauses | 100 | 0 | 97 of 100 | 97 of 100 |
| hand | 14 | 1 | 11 of 100 | 10 of 100 |

The five model runs give the same report with either option, byte for byte. No model reply hits E0412. The one hit is the hand reply 030, written with the typo `Paymnets` on purpose to prove the scorer. With the fix suggested, it is invalid after `fix`, and "every expected fact" falls from 9 to 8.

Totals: over the flowcharts and the bench, the safe typo fix made 16 merges, 7 right and 9 wrong. No merge it made in a model reply was right, because it made none.

### Consequences

- `check` gives the same error and the same fix text. Only the confidence changes, from `safe` to `suggested`.
- `fix` on a file with a typo leaves the line and exits 1. The quickstart and the reference show the agent writing the name, and use a quoted name as the example of a safe fix.
- The test `the_safe_fixes_leave_the_model_of_every_corpus_file_and_fixture_as_it_was` now holds every fix that `fix` applies. With the typo fix safe, a fix lost facts in 7 flowcharts: 0044, 0095, 0120, 0133, 0169, 0174 and 0178. The item's context counted 10 before BUG-249.
- The sibling rules stay. They decide whether E0412 is given at all, so an error on a correct numbered series still needs them.
- The playground already shows a suggested fix as "Apply suggestion".

## Revisit when

A benchmark run shows that agents leave E0412 unfixed often when its fix is only suggested.

## Acceptance criteria

- [x] The choice, its evidence and its consequences are recorded, with a benchmark run of both options.

## 2026-11-30

Evidence from the review of #179 (BUG-249): these pairs still get E0412 with a safe fix that merges two different things: "Phase II" and "Phase III", PhaseI and PhaseII, ServiceA and ServiceB, Room٣A and Room٣B, and Han numerals such as 步骤一 and 步骤二 (category Lo, so char::is_numeric is false). Each is a letter series that the final-word rule misses when the series has no space. A fifth exception would be needed for these alone.

## 2026-12-01

Evidence for criterion 1 recorded in the Decision on 2026-12-01: the safe typo fix made 15 merges on corpus/flowcharts, 9 wrong; the five model runs in bench/runs score the same with the fix safe and suggested (0 replies hit E0412); the hand run falls from 11 to 10 valid after fix. The code change is commit 32eed59, with the corpus test that failed before it.
