---
id: 57
uid: a490f22b-3f49-42cd-947c-40b86f8f7d28
title: sequence
type: lens
status: doing
milestone: v0.2
assignee: Oddur Sigurdsson
claimed: 2026-11-29
depends_on:
- 55
- 56
- 59
- 186
- 214
created: 2026-11-25
updated: 2026-11-29
priority: p0
risk: medium
surface: language
effort: m
area: lens
track:
- pictures
---

## The question this picture answers

What happens next.

## Dials

`x: thing` · `y: step`

## Facts it needs

A story. A reply is inferred when a step returns to the thing that called: a step `B -> A` answers the open call `A -> B` on top of the stack, and the call and its reply give an activation bar on `B`.

## Solver

The sequence solver (0056): a column for each thing of the story, in model order, and a row for each step. SPIKE-186 decided it.

## Example

```
show sequence of checkout
```

## Acceptance criteria

- [ ] `show sequence of checkout` draws 8 head boxes, 8 lifelines and 7 links, and `overlap::overlaps(&scene) == []`. A test in `crates/horsegirl-core/tests/lens.rs` holds this.
- [ ] `describe` of that picture names the story, says 7 steps between 8 things, and lists the things in column order. A test in `crates/horsegirl-core/tests/describe.rs` holds the text.
- [ ] `show sequence` in a file with no story gives E0301, and the message says to write `story <name> { ... }`.
- [ ] A step `B -> A` that follows an open step `A -> B` is drawn as a link with `reply: true` and the classes `link reply`, and the pair gives an activation bar on `B`. A test holds this.
- [ ] `docs/lenses.md`, from `lens::reference_markdown`, lists `sequence` with the dials `x: thing` and `y: step`, the need `story` and the solver `sequence`.
- [ ] `CHANGELOG.md` has an entry under Unreleased.
