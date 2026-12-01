---
id: 81
uid: d8955fad-f01e-41aa-88e5-77d93d9b8e29
title: rings
type: lens
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 59
- 80
created: 2026-11-25
updated: 2026-12-01
closed_at: 2026-12-01
priority: p1
risk: low
surface: language
effort: s
area: lens
track:
- pictures
---

## The question this picture answers

How far a failure spreads from one thing.

## Dials

`radius: hops from focus` · `colour: owner`

## Facts it needs

A focus thing that exists. An unknown focus is an error with the nearest name.

## Solver

Radial.

## Example

```
show rings from Payments
```

## Acceptance criteria

- [x] The lens draws the example with no overlap.
- [x] `describe` reads the picture back as text.
- [x] Missing facts produce a diagnostic that names them.
- [x] The lens is in the language reference with its dials.

## 2026-12-01

Design (ADR-271): show rings from T, with of and by read as from. Hops count links in either direction; a -x rule is no link. An unreached thing is not drawn. No inside dial, so a group is a plain box and braces are no hop; at depth has no effect; where selects first. Crowded labels (Layout::crowded) are drawn where the solver puts them; the read-back counts what they cover as overlaps, so nothing is dropped and no new note is needed. The spec card already had 'rings from T', so it did not change. New error E0307 for no from, an unknown name or a focus that where drops, with a suggested fix (closest name, or the thing with the most links). Scene::focus carries the centre; describe recomputes hops by BFS over drawn links. lens::draw_in takes the focus. radial.rs and tests/radial.rs are untouched.

## 2026-12-01

Evidence: tests/rings.rs (15 tests) pass. Criterion 1: the_example_draws_around_payments_with_no_overlap (checkout with show rings from Payments: overlaps() empty, 9 things on 4 rings, Services left out) plus the checkout.rings.json scene golden; webshot of the CLI SVG and of docs/lenses and the playground Rings tab show a clean picture. Criterion 2: describe_reads_the_rings_back_from_the_focus_out (exact text and JSON). Criterion 3: E0307 tests for no from, unknown focus (names Payments for Paymnts), focus dropped by where, empty file. Criterion 4: docs/lenses.md table row from reference_markdown and a rings section with a drawn example; docs.test.ts draws it with the real binary. Benchmark score of every recorded run (hand, m1, m2, m3, show-clauses, story) is byte-identical before and after; no live run, no model credentials.

## 2026-12-01

Review round 1: the Rings tab takes only the E0307 fix that adds from <busiest> (lensFix in site/lib/playground.ts), shows a notice that names it and selects the name; a typed name such as Paymnts stays (playground.test.ts and a browser check). npm index.d.ts types story, rings and Handoff.step. W0110 now marks only links whose ends the hop search reaches (test: sequence plus rings keeps the warning for H -> E). E0307 names the closest thing within check::NEAR = 2 edits, the limit query.rs used, now shared; otherwise lists up to LISTED = 8 things and gives no fix. lens::draw has a debug_assert and a doc line that RINGS needs draw_in. lenses.md states that a self-loop is not drawn or counted until 0257. fmt, lint, core and CLI tests, site tests, next build and check-playground pass.
