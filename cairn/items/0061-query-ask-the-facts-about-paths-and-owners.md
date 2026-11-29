---
id: 61
uid: 334851c8-15b5-47b9-8819-7662e899d9d2
title: 'query: ask the facts about paths and owners'
type: feature
status: doing
milestone: v0.2
assignee: Oddur Sigurdsson
claimed: 2026-11-29
depends_on:
- 25
- 37
- 55
created: 2026-11-25
updated: 2026-11-29
priority: p1
risk: medium
surface: cli
effort: m
area: describe
track:
- agent-loop
---

## Problem

A horsegirl file is a small map of a system. An agent should ask it questions without reading every line.

## Proposal

`horsegirl query` answers a fixed set of questions: paths between two things, what reaches a thing, what a thing reaches, and the owners along a story. The questions are a small grammar, not free text.

The grammar has four forms: `paths A to B`, `reaches X`, `from X`, `owners of S`. A name is quoted as in the language. A path starts at a thing with no incoming link. `docs/reference.md` states the grammar.

## Acceptance criteria

- [ ] `horsegirl query 'reaches Postgres' examples/checkout.horse` prints the two paths that start at `Web app` and `Mobile app`, and a CLI golden file holds them.
- [ ] `horsegirl query 'owners of checkout' examples/checkout.horse` prints the owners in step order, and a CLI golden file holds them.
- [ ] `horsegirl query 'foo' examples/checkout.horse` exits 2 and lists the four forms.
