---
id: 62
uid: 91ccbf98-b99a-41d6-8608-38f1a294311f
title: 'add: append a fact without rewriting the file'
type: feature
status: doing
milestone: v0.2
assignee: Oddur Sigurdsson
claimed: 2026-11-29
depends_on:
- 29
- 37
created: 2026-11-25
updated: 2026-11-29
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

- [ ] Every byte before the appended lines equals the old file. A test holds this.
- [ ] `horsegirl add examples/checkout.horse 'Orders -> Postgres'` leaves the file unchanged, prints the line where the link already is, and exits 0.
- [ ] `horsegirl add f 'A -> B -> C'` appends `A -> B` and `B -> C`.
- [ ] `horsegirl add examples/checkout.horse 'API gateway { owner: X }'` exits 1, and the file is unchanged.
