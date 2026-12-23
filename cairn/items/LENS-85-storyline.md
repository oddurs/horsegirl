---
id: 85
uid: 5bebdf87-46b9-41ea-ab28-343a4aaeb3dd
title: storyline
type: lens
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 59
- 84
- 265
- 272
created: 2026-11-25
updated: 2026-12-23
closed_at: 2026-12-23
priority: p2
risk: high
surface: language
effort: l
area: lens
track:
- pictures
---

## The question this picture answers

Who works with whom, and when.

## Dials

`x: step` · `y: closeness`

## Facts it needs

A story. `show storyline of <story>` names it, as `show sequence` does.

## Solver

The storyline solver (0265), chosen by SPIKE-84: an order of the lines for each step by beam search over moves of the two things of the step, then heights that keep each line as straight as the gaps allow.

## Proposal

- `lens::STORYLINE`: name `storyline`, question as above, dials `x: step` and `y: closeness`, need `story`, solver `Solver::Storyline`. `Field` gains `Closeness`: the two things of a step are neighbours in its slot.
- The picture has one track (`Role::Track`, from 0265) for each thing that a step of the story names, from left to right, with the name of the thing at its left end. Each step is a link from the track of `from` to the track of `to` in its slot, with the label `k. label`, as lanes numbers it, above the pair. A thing of the file that no step names has no track.
- The story lenses share their diagnostics: no story gives E0301, a `show storyline` with no `of` in a file with several stories gives E0303 with its fix, and a `where` that keeps no step gives E0304. `--to text` gives E0302, as it does for a sequence, because the terminal backend draws no track.
- `describe` reads it back as `Storyline of <story>: <n> steps between <m> things.`, then the order of the tracks from top to bottom at the left, then the number of crossings of two tracks.

## Example

```
show storyline of checkout
```

## Known limits

- The height of the picture is bounded, not least. Each line stays within 30 of its packed height in each slot, so a picture is at most its packed height plus 60. Without that bound the lines drift apart: SPIKE-84 measured 8 times the packed height at 12 things and 1000 steps. The bound costs wiggles: against heights with no bound, 7 to 23 % more on stories that pick pairs at random (23 % at 16 things and 60 steps), and 1 to 3 % more on call-stack stories.
- The order is not optimal. On stories of 7 things the solver is 8 to 11 % above the fewest crossings, and nothing measures the gap at 12 things.

## Example pictures

SPIKE-84 shows `examples/checkout.horse` and `crates/horsegirl-core/tests/stories/sign-in.horse` drawn by the method.

## Acceptance criteria

- [x] `show storyline of checkout` on `examples/checkout.horse` draws 8 tracks, 7 step links and 7 step labels, with 1 crossing of two tracks and `overlap::overlaps(&scene) == []`. A test in `crates/horsegirl-core/tests/lens.rs` holds this.
- [x] `crates/horsegirl-core/tests/stories/sign-in.horse` with `show storyline of sign in` draws 4 tracks and 11 steps, 10 of them drawn as links, with 1 crossing and no overlap. The step from Auth to itself draws its label over the Auth track and no link. A test holds this.
- [x] Each step label starts with its number, such as `1. POST /checkout`, and sits above the upper track of its pair. A test holds this.
- [x] `describe` of the checkout picture says `Storyline of checkout: 7 steps between 8 things.`, lists the tracks from top to bottom, and says `1 crossing`. A test in `crates/horsegirl-core/tests/describe.rs` holds the text.
- [x] `show storyline` in a file with no story gives E0301, and the message says to write `story <name> { ... }`. `horsegirl draw --to text` of a storyline gives E0302.
- [x] `show storyline` with no `of` in a file with two stories gives E0303 with a fix, and `show storyline of checkout where owner is Nobody` gives E0304. A test in `crates/horsegirl-core/tests/lens.rs` holds both.
- [x] The language card, `crates/horsegirl-core/src/spec.txt`, names the lens as ADR-272 decides.
- [x] `docs/lenses.md`, from `lens::reference_markdown`, lists `storyline` with the dials `x: step` and `y: closeness`, the need `story` and the solver `storyline`.
- [x] `CHANGELOG.md` has an entry under Unreleased, and the pull request gives the benchmark score on `bench/runs/story` before and after.

## 2026-12-01

From 0265: the storyline solver has a work budget (layout::storyline::BUDGET, 10,000,000 lines placed by moves). A story whose one beam exceeds it, about 60 things x 200 steps and up, gets fewer beams or the greedy orders, so it can have more crossings. The solver measures step labels as the model states them: number them first (`k. label`), as lanes does. A step label sits LABEL_CUT (3) above its track.

## 2026-12-23

Built. Decisions: overlap::crossings now counts track-track crossings (never link-track), so describe reports them. describe counts storyline steps from labels, because a step from a thing to itself has no link. story.tracks is new in JSON, MCP and npm types. pins_steps() now requires the layered solver, so lanes-only paths skip storyline. ADR-272: spec.txt is unchanged and the card test excepts storyline.
Evidence: tests/lens.rs (8 tracks, 7 links, 7 labels, 1 crossing, no overlap; sign-in 4 tracks, 10 links, 11 labels, self step; labels above upper track; E0301, E0302, E0303 fix, E0304), tests/describe.rs (text and JSON), webshot of checkout and sign-in looked right. cargo test -p horsegirl-core -p horsegirl and clippy pass; site tests 57/57 and tsc pass.
Bench: horsegirl-bench gate on bench/runs/story is 98/98/93/82, equal to the last row (LENS-83) before the change; the card did not change. show-clauses 96/96/95/83, also equal. Criterion 9 stays unticked until the pull request states these.
WebAssembly package: 304520 B of 327680.

## 2026-12-23

After review: a guessed step from a thing to itself now draws a dashed loop under its track, so the guess shows. An unguessed one still draws no link (criterion 2). A reply draws as any other step, as lanes does; docs/lenses.md says so. New tests cover the loop and the step count of describe with a self step.

## 2026-12-23

Rebased on the weight lens (#223). The WebAssembly package was 763 B over the budget, so the beam now keeps its orders in sorted vectors and not in BTreeMap and BTreeSet, and uses crate::sort. The orders, moves and digest tests are unchanged. Package: 322627 B of 327680 B; main alone is 315461 B.
