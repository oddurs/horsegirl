---
id: 83
uid: d3db49f5-270c-444c-8af0-ae7f002118b5
title: seams
type: lens
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 59
- 80
- 257
created: 2026-11-25
updated: 2026-12-05
closed_at: 2026-12-05
priority: p1
risk: low
surface: language
effort: s
area: lens
track:
- pictures
related:
- 279
---

## The question this picture answers

Where owners depend on each other.

## Dials

`thing: owner` · `size: things owned` · `thickness: crossing links`

## Facts it needs

Two values of `owner`, or of the key after `by`, among the things that the picture draws.

## Solver

Radial.

## Example

```
show seams by owner
```

## Acceptance criteria

- [x] The lens draws the example with no overlap.
- [x] `describe` reads the picture back as text.
- [x] Missing facts produce a diagnostic that names them.
- [x] The lens is in the language reference with its dials.

## 2026-12-01

Design (ADR-279): show seams by <key>, owner when no by; of/from read as by. A box per value of the key, all on one ring of the radial solver, no-owner box last; a part with no owner takes the owner of the nearest group that states one. Box height 36*sqrt(things), width at least that and the name. One line per ordered owner pair, label = link count, Shape::weight = count, SVG stroke-width = count up to 6 px (svg::THICKEST). Links inside one owner are not drawn; W0110 is spared only for a group-to-part link whose ends have different owners. Need::Owner: at least two things state the key; E0308 otherwise, naming the things without it, with a suggested fix only for a key within check::NEAR of a key of the file. Scene::by marks the picture; describe::SeamsRead reads boxes (sort order) and seams (most links first). Playground Seams tab keeps a key after by, never applies the E0308 fix, and treats E0308 as the line's own error so the tab switches and the error shows. The npm types add SeamsRead. Scene JSON and SVG of every other lens keep their bytes (weight and by are written only for seams). The WebAssembly package went 5672 B over 256 KiB; ADR-285 raises the budget to 288 KiB.

## 2026-12-01

Evidence: criterion 1: tests/seams.rs the_example_draws_a_box_for_each_owner_with_no_overlap (checkout with show seams by owner: overlaps() empty, 6 boxes, 6 lines) and the checkout.seams.json golden; CLI describe of the docs example prints '0 overlaps and 0 crossings'; webshot of the CLI SVG and of the SVG the site build put in docs/lenses shows a clean picture. Criterion 2: describe_reads_each_owner_and_each_seam_back (exact text and JSON). Criterion 3: E0308 tests for no owner, one owner, a near key (suggested fix) and a far key (keys listed, no fix). Criterion 4: docs/lenses.md table row from reference_markdown, a seams section with a drawn example; docs.test.ts draws it with the real binary. cargo test -p horsegirl-core -p horsegirl: 0 failed. scripts/task fmt and lint exit 0. site tests 57 pass; pnpm build with check-playground: 'each lens button drew its picture', Tab reaches button Seams. Benchmark gate against the base: every score identical before and after; the gate passes.

## 2026-12-05

Rebased on dd5e6fed with the review fixes (ADR-279 edited in place, 2026-12-05). ADR-285 and its budget commit are dropped: main holds 327680 B (ADR-286). Seams follows 'a group gives its facts to no part'; a group is drawn only with a link of its own; the error is E0309 and counts only the values of drawn things; lines take the thickness binding of 0086 (fact links, Scene::thickness), and Shape::weight is gone. Evidence, watched on this branch: criterion 1: tests/seams.rs the_example_draws_a_box_for_each_owner_with_no_overlap (5 boxes, Services no longer drawn, overlaps() empty) and the re-blessed checkout.seams.json; horsegirl describe of checkout with show seams by owner prints '0 overlaps and 0 crossings'; a webshot of the SVG shows five boxes and six labelled lines, widths 6 and 3. Criterion 2: describe_reads_each_owner_and_each_seam_back (text and JSON). Criterion 3: E0309 tests for no owner, one value, task 099 with and without the ward's own link, a where clause, a near and a far key, a value and a thing after of/from/by, and a line with no by in a file of one key. Criterion 4: the_seams_lens_is_declared_as_dials_and_listed_in_the_reference. The npm package test draws seams with the widths of the command (6,6,3,3,3,3). Package 321832 B against 327680 B.
