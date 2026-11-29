---
id: 211
uid: 314a6d23-57ac-4fef-bdb3-6f582d290de9
title: A label finds a part of its own line when the steps of a trunk share theirs
type: bug
status: planned
milestone: v0.2
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: svg
effort: m
area: layout
related:
- 180
- 147
---

## Problem

Item 0180 makes the overlap detector report `LabelOnSharedLine`: a label on a part of a line that two or more links use. The route phase now keeps a label off such a part when it can, and moves a step that joins the line of a label to its own height at the item. Some labels still have no part of their own line to sit on. Over the 300 graphs of `no_generated_graph_has_a_fault` (seed 7), 109 labels sit on a shared line between links that do not join the same two things the other way round. On `10-platform` with a label on every link, `Catalog -> Event bus` and `Inventory -> Event bus` sit on the lines of the other links from `Catalog` and `Inventory`.

The cause is the trunk in `crates/horsegirl-core/src/layout/route.rs`. The steps from one item share one upright line from the item to the farthest end. A step that ends between the ends of its trunk has no part of the upright line of its own, and its level line into the item can be short or shared with an arrival that has no room to move: a box of 36 px gives `shift` four heights.

## Proposal

Give a labelled step that has no part of its own line a track of its own in the corridor, or let a step leave its item a few pixels from the other steps of its trunk, so that its line parts from the trunk before the label.

## Acceptance criteria

- [ ] `each_link_label_sits_on_its_path_and_overlaps_no_box` allows no `LabelOnSharedLine` on `10-platform`.
- [ ] `no_generated_graph_has_a_fault` holds fewer than 109 labels on a shared line that are not of two links between the same two things the other way round.
- [ ] `a_wide_labelled_fan_places_its_labels_in_little_work` passes with its bound.
