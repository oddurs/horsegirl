---
id: 173
uid: a93d9d76-fe0b-42c1-801b-edfb76164d16
title: A link to a group that other links split meets the border of the group
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-26
updated: 2026-11-29
closed_at: 2026-11-29
priority: p2
risk: low
surface: svg
area: layout
effort: m
---

## Problem

Item 0123 draws a link to a group to the border of the group box. When other links put things of the group on both sides of the other end, as in `Orders -> Audit`, `Audit -> Payments` and `Audit -> Services` with `Services { Orders, Payments }`, no rank of the group faces the other end. The link then ends at a port in a middle rank, inside the group box. The picture shows an arrow that ends in the empty room of the group.

## Acceptance criteria

- [x] A decision states how such a link reads: an end on the top or bottom border of the group, a warning, or the present port.
- [x] The flow lens draws the example above to the chosen form, with no collision from the overlap detector.

## 2026-11-28

Criterion 1 is a choice, so ADR-191 decides it first. Reproduced 2026-11-28: Audit -> Services ends at (49, 138), inside the group box.

## 2026-11-29

Criterion 1: ADR-191 (done 2026-11-28) decides it. Its Result: a link to a group ends on the side of the group's box that faces its other end, and never enters the box. docs/lenses.md 'A link to a group' now states the rule.

## 2026-11-29

Criterion 2: cargo test -p horsegirl-core --test layout a_link_to_a_group_that_other_links_split_ends_on_the_side_that_faces_it passed. For the item's example, with and without a label on Audit -> Services, Audit stands above the box of Services, the last point of the path has y equal to the top of the box and an x inside it, no point of the path is inside the box, faults() reports nothing and the overlap detector reports no collision. horsegirl draw of the example: path M148.79,18 L124.71,18 L124.71,60, group box top at y=60; describe prints '0 overlaps and 0 crossings'. faults() now holds every group end to the border of its box: on main it fails 306 of 3000 generated graphs with links to groups; on this branch 0. Over 3000 such graphs the collisions are the same 4 that main has (1234, 1834, 2585, 2761). scripts/task check exited 0. Corpus: 216 of 239, as on main. layout.positions unchanged. The bound on labels on a shared trunk line in no_generated_graph_with_links_to_groups_has_a_fault rose from 10 to 17: a cut link's label has less line to sit on.

## 2026-11-29

Review round 1: the cut start of a link from a split group lay on the trunk of Audit -> Payments (Services -> Audit: reads gave 1 overlap). The step that ends at a port inside its box now has a trunk of its own, and a label of a cut line that only a shared line can hold widens the tracks beside it. horsegirl describe: Services -> Audit, Services -> Audit: reads, and both Audit -> Services: logs and Services -> Audit: reads each print '0 overlaps and 0 crossings'. New test a_link_from_a_group_that_other_links_split_starts_on_a_line_of_its_own fails on the PR head (path lies on Audit -> Payments) and passes now. no_generated_graph_with_links_to_groups_has_a_fault holds trunks <= 10 again: the 10 shared labels are the same 10 as on main 5d6b84e (rounds 34, 63, 77 x2, 85 x2, 112, 114, 221 x2). scripts/task check exited 0. layout.positions unchanged.
