---
id: 73
uid: d64153e0-329b-469c-947b-84eccbbaf5ad
title: Select what a lens shows with where
type: feature
status: planned
milestone: v0.2
depends_on:
- 36
- 190
created: 2026-11-25
updated: 2026-11-28
priority: p2
risk: low
surface: language
effort: m
area: lens
track:
- language
related:
- 156
- 72
---

## Problem

A lens says how to look. Nothing says at what.

## Proposal

Add `where <field> is <value>` to a `show` line to select things, and document the grammar.

ADR-190 decides the grammar. A field or value that matches nothing is E0304, which is free.

## Acceptance criteria

- [ ] `show flow where owner is Commerce` draws only those things and the links among them.
- [ ] An unknown field is an error that lists the fields the file uses.

- [ ] `show flow where owner is Nobody` gives E0304, and the message lists the owners the file has.

- [ ] `crates/horsegirl-core/src/spec.txt` holds the show line that ADR-190 gives, unless 0072 added it first.
