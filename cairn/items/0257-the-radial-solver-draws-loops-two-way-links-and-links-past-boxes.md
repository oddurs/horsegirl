---
id: 257
uid: e8ebbfb1-9b24-4969-8b97-bf9414e90428
title: The radial solver draws loops, two-way links and links past boxes
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 80
created: 2026-12-01
updated: 2026-12-01
closed_at: 2026-12-01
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

- [x] A graph with a loop, a two-way link and a link past a box draws with no overlap.
- [x] A test in `tests/radial.rs` draws that graph and finds no overlap.

## Proposed priority: p2 -> p1 (Oddur Sigurdsson, 2026-12-01)

LENS-83 seams is p1 in v0.3 and now depends on 257: two owners that link both ways draw on one line until 257 is done.

## 2026-12-01

Design: each link is a polyline. Loops first: three sides of a rectangle on the outer side of the box along its radius, 10/15/20 px from the radius (shared out on a narrow box), reaching past the box by 12 px plus the label, and never past the corridor of the ring. Each loop reaches 5 px past the one before. A fourth loop of one node is drawn on the third. Then each other link keeps its straight line if it crosses no box and lies on no line the detector forbids. Links between the same two nodes bend once each at a point beside the middle of the line, to opposite sides, APART=12 px or more when a label needs it. Last, each link that is left tries paths that bend once on a corridor (the middle circle of the free band outside a ring), then routes: out along its radius to a corridor, round it, through the middle of the gap between two boxes of each ring it crosses, and in along the radius of the other end, in one of five lanes (0, +-5, +-10 px). The rule of equal angles keeps half the node gap free on each side of a gap middle, and the band is at least the ring gap wide, so a route crosses no box. Of the clean paths (no box, no other line, no bend within 4 px of another line) it takes the one with the fewest crossings, then the first. Uses the detector's own predicates (inside, lie_on, cross, distance), now pub(crate) in overlap.rs. Public API unchanged: Graph, Node, Layout and layout keep their shape. Layout::paths now has more than two points for a bend, a route or a loop, and a loop has a path and a label. A lens that reads paths as polylines needs no change.

## 2026-12-01

Evidence. Before (f412205) on random graphs, 300 each, release build: random rings: line crosses a box 157/300, two links between one pair on one line 144/300, loop with no path 176/300, unrelated links on one line 8/300, a crowded label 158/300. Graphs ringed by BFS hops, 8/16/32/64 nodes: box 175/270/300/300, same pair 258/265/269/275, unrelated on one line 26/32/19/11, crowded 248/273/288/299. After: box 0 everywhere, same pair 0, lost loop 0, unrelated on one line 0; crowded 100 (random), 92/102/154/290 (BFS). Crossings between links change little: 1783->1936, 221->278, 2340->2002, 13766->12463, 59039->57582. A stress run of 6000 more graphs (up to 62 nodes, boxes 30x20 up to 220x70, up to 9 links on one pair, 3 to 6 loops on a node) found 0 lines across a box and 0 unrelated links on one line; every same-pair failure was a node with 4 or more loops. The new tests fail on f412205: random_graphs and graphs_ringed_by_hops ('link 2 has no path'; past that check 'link 4 crosses box 0' and 'links 0 and 1 lie on one line'), and the criterion test (no loop drawn; past that 'North -> South crosses thing Hub', 'South -> West lies on West -> South').

## 2026-12-01

What remains: labels crowd more as a graph grows (290/300 BFS graphs of 64 nodes have a crowded label); Layout::crowded reports each. A route round the outer ring can be long. Only three loops of a node draw apart. Nothing forbids two links on one line: the tests find none, but when every candidate lies on a line the link takes the first that crosses no box. The criterion graph first put the two-way link between North and East; the bend of North -> South then ran beside it and crossed the label 'answer'. The committed graph puts the two-way link between South and West. radial.positions gains two sections (the criterion graph and a BFS graph with a route, a loop and bends) so that routes and loops are compared across targets; the reference section is unchanged but for a title line.

## 2026-12-01

Criteria evidence: tests/radial.rs a_loop_a_two_way_link_and_a_link_past_a_box_draw_with_no_overlap builds the scene of Hub with North, East, South, West around it, North -> North, South -> West, West -> South and North -> South, first asserts that the straight line North -> South crosses a box, then asserts that every link and label is drawn and overlap::overlaps is empty of every kind and crowded is empty. Passed natively and in wasm32-wasip1. Looked at the SVG: the loop stands above North, the two-way links bend apart, North -> South bends once outside East.

## 2026-12-01

Correction to the last note: North stands at the bottom of that picture, so its loop is under North, on the outer side of its box.

## 2026-12-01

Correction to the evidence note: the stress run did not test 'up to 9 links on one pair' cleanly. The review found a group of 9 or more links between two nodes, and 7 on a graph whose links skip many rings, lying on one line. The module doc now states the limit: at most six links between two nodes draw apart in the tests, and a group of seven or more can lie on one line. It also states that no line crosses a box only while every box is at least 20 px wide and high, twice the widest lane, which every box of a lens is.

## 2026-12-01

Review fixes. The test helper crosses now shrinks the box by 0.01 px, as overlap::inside does. A loop can no longer get a negative width on a box under 2 px. paths documents the last tier, which can cross a box. New tests: a unit test routes inside and outside round a hub and holds each route on its corridor (it fails when Inside reads corridors[ring]). links_both_ways_bend_apart_by_the_room_their_labels_need holds the bends on opposite sides and 12 px or the label room apart. The criterion test now holds each bend of North -> South at least 4 px from every other line (it fails without the touch rule). Speed: the solver prunes by bounds per part, and a link whose bends all fail tries only the routes and the straight line before the fallbacks. Output is the same bytes on 6 large graphs, and the goldens did not change. Best of three, release, before -> after: hops 200 0.02 -> 0.01 s, hops 500 0.21 -> 0.09 s, random rings 441 0.19 -> 0.11 s, 841 1.15 -> 0.52 s; with twice the links 441 0.81 -> 0.42 s, 841 5.66 -> 2.27 s. The growth stays faster than square; filed as 0276.
