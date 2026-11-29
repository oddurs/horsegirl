---
id: 196
uid: ec75f682-4c14-40aa-af6f-d0060bb0aadf
title: The safe fix for W0111 turns a firm link to a name ending in ? into a guess
type: bug
status: doing
milestone: v0.2
assignee: Oddur Sigurdsson
claimed: 2026-11-29
created: 2026-11-28
updated: 2026-11-29
priority: p1
risk: low
surface: diagnostics
effort: s
area: check
related:
- 193
---

## Problem

`A -> Archive?` states a firm link to a thing named `Archive?`. W0111 gives it a safe fix that writes `A -> Archive ?`. That line states a guess to a thing named `Archive`. The fix changes what the line means, and `horsegirl fix` applies it with no question. The fix is `glued_guess` in `crates/horsegirl-core/src/syntax/parser.rs`. Found while checking every safe fix for the fault in BUG-193.

## Proposal

Give the W0111 fix the confidence `Suggested`, so `fix` leaves the line alone and an agent chooses between the guess and the quoted name `\"Archive?\"`. Keep the warning and its message.

## Acceptance criteria

- [ ] `fix` on `A -> Archive?` leaves the line as it is, and `check` still gives W0111 with a suggested fix. A test in `crates/horsegirl-core/tests/check.rs` holds this.
- [ ] A test applies every safe fix to each file of `corpus/horse` and the fixtures of `tests/syntax.rs`, and the model before and after is the same.

## 2026-11-29

Owner triage 2026-11-29: moved to v0.2 at p1. A safe fix must never change what a line means; fix applies safe fixes with no question, so this breaks the core promise of fix.
