---
id: 184
uid: fcf54716-0013-41b3-b9c5-f90176153f30
title: 'What a story holds: nesting, braces, step order, repeated names and facts'
type: decision
status: done
milestone: v0.2
created: 2026-11-28
updated: 2026-11-29
closed_at: 2026-11-28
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

Take the leading option. A story is a flat list of links in order, and the checker says so at once when a file treats it as anything else.

- A story inside a story, or inside the braces of a group, is E0011. The message says that a story holds links only and sits at the top level. There is no fix, because the author must choose where the links belong.
- A line with a list expands left to right, with the sources outside and the targets inside. `A, B -> C` is the steps `A -> C`, `B -> C`. `A -> B, C` is the steps `A -> B`, `A -> C`.
- Two stories with one name is E0012. The message names both lines. There is no fix.
- A fact in a story, such as `A { owner: X }` or `A: note`, is W0012. The fact is kept, as if it were written outside the story, and is no step. The message says to move it outside the story.

The card gains one line, written by 0055: "A story holds links only, at the top level." The other rules stay off the card: it must stay under 200 words, and each diagnostic teaches its own rule at the moment an agent needs it.

Why: an agent writes these forms by habit from other languages. A silent rule would draw a picture that the agent did not mean, and a diagnostic is the language's way to teach.

## Revisit when

A benchmark run shows that agents write one of these forms often.

## Acceptance criteria

- [x] The choice, its evidence and its consequences are recorded.
- [x] `crates/horsegirl-core/src/spec.txt` states each rule in one line, or the Decision says why the card leaves it out.

## Result

A story is a flat list of links at the top level. A nested story or a story in group braces is E0011; two stories with one name is E0012; a fact in a story is W0012 and stays a fact. A list expands left to right, sources outside, targets inside. The card gains one line in 0055: "A story holds links only, at the top level."

## 2026-11-29

The codes that this decision names moved when 0055 landed after #108, which took E0011: a nested story is E0012, and two stories with one name is E0013. The rules are unchanged.
