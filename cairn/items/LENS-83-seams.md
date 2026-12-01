---
id: 83
uid: d3db49f5-270c-444c-8af0-ae7f002118b5
title: seams
type: lens
status: doing
milestone: v0.3
assignee: Oddur Sigurdsson
claimed: 2026-12-01
depends_on:
- 59
- 80
- 257
created: 2026-11-25
updated: 2026-12-01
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

An owner on at least two things.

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
