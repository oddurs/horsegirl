---
id: 88
uid: c6021c26-dd3c-4ad7-a420-b8094ba33c69
title: weight
type: lens
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 59
- 87
created: 2026-11-25
updated: 2026-12-23
closed_at: 2026-12-23
priority: p2
risk: low
surface: language
effort: s
area: lens
track:
- pictures
---

## The question this picture answers

What is big.

## Dials

`inside: parent` · `area: size`

## Facts it needs

Groups, and a numeric fact on each thing.

## Solver

Nested.

## Example

```
show weight { area: lines }
```

## Acceptance criteria

- [x] The lens draws the example with no overlap.
- [x] `describe` reads the picture back as text.
- [x] Missing facts produce a diagnostic that names them.
- [x] The lens is in the language reference with its dials.

## 2026-12-22

From 0087: read layout::nested::Layout::error, and give a diagnostic when it is over the bound. A leaf with an exact area can be too thin to read (0.13 by 520 px for a weight of 60 beside 500000), so decide what the picture shows then.

## 2026-12-23

Choices. A box keeps its exact area, however thin. A name or a number that does not fit is left out, and N0302 names the box; describe lists it. A thing with no number, a text or 0 is not drawn (W0310); no number at all is E0301, which names the things and the keys that do hold numbers. Layout::error over 2 percent is W0311. A group is the sum of its parts, and its own number is not read. Links are not drawn, and a file whose show lines are all weight gets no W0107. A number is digits with at most one point, read without parse::<f64>, so the WebAssembly package draws the same bytes. The dial is written inside: group, as flow writes it, not inside: parent. The card does not name the lens (ADR-296).

## 2026-12-23

Evidence. tests/weight.rs: 12 tests pass. 1: the_example_draws_each_area_in_proportion_with_no_overlap, and a webshot of the SVG. 2: describe_reads_the_boxes_back_largest_first. 3: a_file_with_no_number_names_the_things_and_the_key and each_thing_that_the_picture_leaves_out_is_named. 4: docs/lenses.md section weight and its table, held by the_reference_lists_each_lens_with_its_dials. cargo test --workspace exit 0 on main at 092b07cb. WebAssembly package 307951 B of 327680 B; its SVG of a decimal example equals the native SVG.

## 2026-12-23

Review fixes. describe takes the group of each box from the model (scene::Area::inside). One number is 1e15 at the most, so a total stays finite. E0301 suggests only keys that size a box, quoted when they hold a space. A where clause that keeps no part of a group drops the group. N0302 and W0311 name a fact to state and a second show line. The quadratic time of check and draw is a separate bug item.
