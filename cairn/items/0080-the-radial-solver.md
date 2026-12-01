---
id: 80
uid: 32804470-ba0d-4e03-91ef-27bbd87a0ca3
title: The radial solver
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 31
created: 2026-11-25
updated: 2026-12-01
closed_at: 2026-12-01
priority: p1
risk: medium
surface: none
effort: m
area: layout
track:
- pictures
related:
- 257
---

## Problem

Rings and seams place things around a centre. Neither existing solver does that.

## Proposal

Build the radial solver: a field gives the ring, and angle is chosen to keep linked things close.

## Acceptance criteria

- [x] The reference file draws around Payments with no overlapping labels.

## 2026-12-01

Design: crates/horsegirl-core/src/layout/radial.rs takes its own small Graph (node sizes, a ring per node, links, label sizes) and knows no lens, like the layered solver. The lens computes the ring (hops for 81, a single ring of owners for 83) and node sizes (83 sizes by things owned). Radius: each ring clears the ring inside by the half diagonals of both rings plus max(48 px, widest label diagonal + 8 px), and is long enough for equal angles with no two boxes overlapping. A single node on the innermost ring is the centre. Angle: a chain order per ring (most links to the node before), then three barycentre sweeps out, in, out; each ring sorts by the mean angle of its neighbours on the sweep side and turns to fit them. Labels: first place of 7 fixed fractions along the straight line that covers no box, earlier label or other line. Determinism: sine and cosine are own Taylor series (sums and products only) because the platform functions can differ in the last bit; tests/radial.positions is the golden file and passed natively and in wasm32-wasip1. Layout gives centre and radii so a lens can draw ring guides. Px only; no seed input yet. Not handled: loops, two-way links, links past boxes; filed as 0257. Solver::Radial is not in lens.rs yet: 81 adds it with the first lens that uses it, so no variant without a caller.

## 2026-12-01

Criterion 1 evidence: tests/radial.rs the_reference_draws_around_payments_with_no_overlap rings checkout.horse by hops from Payments (4 rings), builds the scene and asserts overlap::overlaps is empty of every kind, not only Labels. 7 labels drawn. Looked at the SVG: Payments at the centre, API gateway, Orders and Notify on ring 1.

## 2026-12-01

Correction to the design note: a label does not always find a clean place. The solver takes the place of 7 with the fewest boxes, earlier labels and other lines it covers, and Layout::crowded lists each link whose label still covers one. The only promise on any graph is that no two boxes overlap; the property test now also checks that every label outside crowded is clean. Lines can still cross a third box (0257). Ring numbers now count by order only: Layout::radii is (ring, radius) for each ring that holds a node, so a ring of usize::MAX costs nothing. Review fixes: centre of an empty graph is +0, not -0; the series doc states the 1e-15 test instead of 'exact to the last bit'. 257 added to depends_on of LENS-83; priority p1 proposed for 257.
