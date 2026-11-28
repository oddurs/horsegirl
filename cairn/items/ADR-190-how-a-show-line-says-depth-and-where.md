---
id: 190
uid: fef789bb-a680-4e11-ac8e-cdcd3feb8e62
title: How a show line says depth and where
type: decision
status: done
milestone: v0.2
created: 2026-11-28
updated: 2026-11-28
closed_at: 2026-11-28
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

One grammar: `show <lens> [of <story>] [at depth <n>] [where <field> is <value>]`.

- The clauses can come in any order, and each clause at most once. `fmt` writes them in the order above.
- A clause written twice is an error that names both. An unknown word where a clause starts is an error that lists the three clauses.
- `<n>` is a whole number from 0. `<field>` and `<value>` are written as a fact key and a fact value are.

The card line, which 0072 or 0073 adds, whichever lands first: "show L of S at depth N where F is V: any clause, any order."

Why: an agent writes clauses in the order it thinks of them. A fixed order would add an error that teaches nothing, and `fmt` gives the canonical form anyway.

## Revisit when

A benchmark run shows that agents write the clauses in another order.

## Acceptance criteria

- [x] The choice, its evidence and its consequences are recorded.
- [x] The Decision gives the grammar and the card line, and 0072 and 0073 add the line to `crates/horsegirl-core/src/spec.txt`.

## Result

show <lens> [of <story>] [at depth <n>] [where <field> is <value>]: clauses in any order, each at most once, and fmt writes them in that order. Card line: "show L of S at depth N where F is V: any clause, any order."
