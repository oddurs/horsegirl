---
id: 62
uid: 91ccbf98-b99a-41d6-8608-38f1a294311f
title: 'add: append a fact without rewriting the file'
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 29
- 37
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: low
surface: cli
effort: s
area: cli
track:
- agent-loop
---

## Problem

An agent that rewrites a whole file to add one fact can damage the rest.

## Proposal

`horsegirl add <file> '<fact>'` appends the fact in canonical form, skips a fact that is already there, and reports the lines added.

The fact is fixed with `fix_all`, formatted, and appended at the end of the file. No other byte changes. A duplicate is the same link with the same labels, or the same key with the same value. A key with a different value is refused, and so is a file with an error.

## Acceptance criteria

- [x] Every byte before the appended lines equals the old file. A test holds this.
- [x] `horsegirl add examples/checkout.horse 'Orders -> Postgres'` leaves the file unchanged, prints the line where the link already is, and exits 0.
- [x] `horsegirl add f 'A -> B -> C'` appends `A -> B` and `B -> C`.
- [x] `horsegirl add examples/checkout.horse 'API gateway { owner: X }'` exits 1, and the file is unchanged.

## 2026-11-29

scripts/task check exited 0. cargo test -p horsegirl-core --test add: 12 passed (prefix test over 5 files incl. CRLF and no final newline, times 5 facts). cargo test -p horsegirl --test cli: 42 passed, incl. add tests. By hand on a copy of examples/checkout.horse: Orders -> Postgres printed 'c.horse:17: already there: Orders -> Postgres', exit 0, file equal; API gateway { owner: X } printed the conflict with owner: Platform, exit 1, file unchanged; A -> B -> C on a file with X -> Y gave A -> B and B -> C on lines 2 and 3.
