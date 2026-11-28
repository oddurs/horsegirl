---
id: 184
uid: fcf54716-0013-41b3-b9c5-f90176153f30
title: 'What a story holds: nesting, braces, step order, repeated names and facts'
type: decision
status: planned
milestone: v0.2
created: 2026-11-28
updated: 2026-11-28
priority: p0
risk: medium
surface: language
effort: s
area: language
---

## Context

Item 0055 keeps the links of a story as ordered steps. Today the parser accepts five forms with no diagnostic, and the model drops some of them silently (`syntax/parser.rs:1302-1344`, `model.rs:180-223`):

- a story inside a story;
- a story inside the braces of a group;
- `A, B -> C` in a story, which states two steps;
- two stories with one name;
- a bare fact in a story, which the model drops (`model.rs:213`).

0055 cannot have acceptance criteria for these until each has a rule. A change to the card is a change to the language.

## Options and tradeoffs

The leading option, one rule each:

- A nested story is an error with its own code. A story has one level, so the order is never ambiguous.
- A story inside group braces is the same error. A story is about links between things, not a part of one.
- `A, B -> C` gives the steps `A -> C` then `B -> C`, in written order.
- Two stories with one name is an error that names both lines.
- A bare fact in a story is a warning. The fact stays a fact, as if written outside the story.

The other option is to accept each form silently and define an order. That keeps old files valid, but an agent gets no signal that the picture is not what it meant.

## Decision

## Revisit when

A benchmark run shows that agents write one of these forms often.

## Acceptance criteria

- [ ] The choice, its evidence and its consequences are recorded.
- [ ] `crates/horsegirl-core/src/spec.txt` states each rule in one line, or the Decision says why the card leaves it out.
