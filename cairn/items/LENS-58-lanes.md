---
id: 58
uid: 6cea6647-3a30-439a-b72d-913888f47abe
title: lanes
type: lens
status: planned
milestone: v0.2
depends_on:
- 55
- 59
- 186
- 214
- 215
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

Where the handoffs between owners are.

## Dials

`x: step` · `y: owner`

## Facts it needs

A story, and an owner on every thing in it. A thing with no owner goes in the lane `no owner`, and warning W0221 lists the things with no owner.

## Solver

The layered solver with pinned ranks and lanes (0215). SPIKE-186 decided it. A lane for each owner, in the order the story first meets it. Rank 0 holds the source of the first step, and step `k` runs from the latest box of its source to a new box of its target in rank `k`; a source with no box yet gets one in rank `k - 1`. So a thing that a story reaches three times has three boxes, and every step runs to the right.

## Example

```
show lanes of checkout
```

## Acceptance criteria

- [ ] `show lanes of checkout` draws 5 lanes from top to bottom in the order Apps, Platform, Commerce, Growth, External, 8 thing boxes and 7 links, and `overlap::overlaps(&scene) == []`. A test in `crates/horsegirl-core/tests/lens.rs` holds this.
- [ ] Each step label starts with its number, such as `1. POST /checkout`, and each box that a step reaches has that step. A test holds this.
- [ ] `spikes/scene-for-stories/stories/sign-in.horse`, copied to a test fixture, draws 12 boxes, 6 of them Auth, and every link ends to the right of where it starts. A test holds this.
- [ ] `describe` of the checkout picture says `7 steps across 5 owners. 6 handoffs.` A test in `crates/horsegirl-core/tests/describe.rs` holds this.
- [ ] `show lanes` in a file with no story gives E0301, and the message says to write `story <name> { ... }`.
- [ ] A file with a thing in the story that has no owner gives W0221, and the message names the thing.
- [ ] `docs/lenses.md`, from `lens::reference_markdown`, lists `lanes` with the dials `x: step` and `y: owner`, the need `story` and the solver `layered`.
- [ ] `CHANGELOG.md` has an entry under Unreleased.

