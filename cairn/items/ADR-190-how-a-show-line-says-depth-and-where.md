---
id: 190
uid: fef789bb-a680-4e11-ac8e-cdcd3feb8e62
title: How a show line says depth and where
type: decision
status: planned
milestone: v0.2
created: 2026-11-28
updated: 2026-11-28
priority: p1
risk: medium
surface: language
effort: s
area: language
---

## Context

Item 0072 wants `show flow at depth 1`, and item 0073 wants `show flow where owner is Commerce`. Both give E0008 today. Both change the card, so `docs/conventions.md` requires a decision. Both touch `is_show_line` (`syntax/parser.rs:1185`) and `show_argument` (`parser.rs:1207`), and so does BUG-156.

## Options and tradeoffs

The leading option: one grammar, `show <lens> [of <story>] [at depth <n>] [where <field> is <value>]`, with the clauses in that order. An unknown clause is one error that lists the clauses. A clause out of order is an error with a safe fix that reorders it.

## Decision

## Revisit when

A benchmark run shows that agents write the clauses in another order.

## Acceptance criteria

- [ ] The choice, its evidence and its consequences are recorded.
- [ ] `crates/horsegirl-core/src/spec.txt` gives the grammar in one line.
