---
id: 257
uid: e8ebbfb1-9b24-4969-8b97-bf9414e90428
title: The radial solver draws loops, two-way links and links past boxes
type: feature
status: backlog
milestone: v0.3
depends_on:
- 80
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: low
surface: none
effort: m
area: layout
---

## Problem

The radial solver of 0080 draws each link as one straight line between the
borders of its two boxes. Three kinds of link do not draw cleanly:

- A link from a thing to itself gets no path and no label, so the picture
  loses a fact.
- `a -> b` and `b -> a` lie on one line. The overlap detector reports them as
  `Links`, because they read as one link.
- A link that skips a ring, or joins two things of one ring that are not
  neighbours, can cross the box of a third thing. The detector reports
  `LinkOnThing`.

The reference file around Payments has none of these, so 0080 did not need
them. A rings picture of a larger file, or a seams picture with links both
ways between two owners, will.

## Proposal

Draw a loop on the outer side of the box for a link to itself. Bend two
links between the same two things apart by a fixed distance. Route a straight
line that crosses a box along the ring between the two rings instead, or bend
it once outside the box.

## Acceptance criteria

- [ ] A graph with a loop, a two-way link and a link past a box draws with no overlap.
- [ ] A test in `tests/radial.rs` draws that graph and finds no overlap.

## Proposed priority: p2 -> p1 (Oddur Sigurdsson, 2026-12-01)

LENS-83 seams is p1 in v0.3 and now depends on 257: two owners that link both ways draw on one line until 257 is done.
