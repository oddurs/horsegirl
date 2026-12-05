---
id: 288
uid: 2eb79aa9-2695-4b36-8b1b-896f80f0dceb
title: Whether a group gives its owner to its parts, in every lens
type: decision
status: backlog
milestone: v0.3
created: 2026-12-05
updated: 2026-12-05
priority: p2
risk: low
surface: language
area: lens
effort: s
related:
- 279
- 83
---

## Context

A fact in braces belongs to the thing it is written on. Every lens follows "a group gives its facts to no part": the colour of a thing is its own, and `show lanes` puts a part with no `owner` of its own in the lane `no owner`, whatever its group states. ADR-279 keeps `show seams` to that rule too, after LENS-83 first drew a part in the box of the owner of its group.

Writers state an owner on a group and mean its parts. Benchmark task 099 said "the team `Nursing` owns the `Ward`", and the ward holds the nurse station and the bedside monitor. Every recorded reply wrote `Ward { owner: Nursing }` and nothing on the parts. Under the rule, seams draws the two parts in `no owner`, the ward has no link and is not drawn, and the file gets `E0309`. The task now states the owner of each part (ADR-279).

The two lenses must not differ. If seams inherits and lanes does not, one file says in one picture that Nursing owns the nurse station and in another that no one does.

## Options and tradeoffs

- **No lens inherits (today).** One rule, and a fact means what it says where it is written. Writers who state an owner on a group get `no owner` on its parts, with `W0221` in lanes and `E0309` in seams, and must repeat the fact on each part.
- **Every lens inherits `owner`, and only `owner`.** The nearest group that states one gives it to a part with none. Lanes, seams and the colour of each thing then agree, and task 099's reply is right as written. The rule is special to one key, so `team` or `tier` would not inherit.
- **Every lens inherits every fact.** The same, for every key. A `where` clause, a colour and a lane would all read inherited facts. A group with `critical: yes` would make each part critical, which a writer may not mean.
- **Inherit only with a marker**, such as a fact on the group that says its parts inherit. Explicit, and one more thing on the card to learn.

## Decision

## Revisit when

## Acceptance criteria

- [ ] The choice, its evidence and its consequences are recorded, with a benchmark run of the chosen option.

## 2026-12-05

Filed from the review of LENS-83 (ADR-279). The lead's example: with inheritance in seams only, task 099 draws the nurse station in the Nursing box of seams and in the no-owner lane of lanes.
