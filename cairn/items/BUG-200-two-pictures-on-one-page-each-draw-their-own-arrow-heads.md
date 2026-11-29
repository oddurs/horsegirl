---
id: 200
uid: ed5fa6cf-ca42-4602-9c00-4f8041fdcf4b
title: Two pictures on one page each draw their own arrow heads
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-11-29
closed_at: 2026-11-29
priority: p2
risk: low
surface: svg
effort: s
area: render
related:
- 66
---

## Problem

Every SVG defines its arrow head as the marker `hg-head`, and each link
refers to it as `url(#hg-head)`. An id is unique per HTML document, not per
SVG. A page that holds two pictures inline, such as one in light and one
in dark, or one in `plain` and one in `ink`, draws the arrow heads of the
second picture with the marker of the first. Found in 0066: the dark `ink`
picture beside the light one had black heads on black paper, so the heads
vanished.

## Proposal

Give the marker an id that is unique to the picture and still deterministic,
such as `hg-head-` and a hash of the scene JSON, or let the host pass a
prefix. Keep the output byte-identical for the same input.

## Acceptance criteria

- [x] Two different pictures inline on one HTML page each draw their arrow heads with their own marker, and a test holds it.
- [x] The same input still gives the same bytes.

## 2026-11-29

scripts/task check passed. Test two_pictures_on_one_page_draw_their_own_arrow_heads (crates/horsegirl-core/tests/svg.rs) draws one scene in plain and ink plus a second scene and finds 3 distinct marker ids, each used only by its own links. the_marker_id_is_the_same_for_the_same_input holds equal ids across two draws. Golden snapshots were re-blessed; only the marker id moved. Looked at the ink picture with webshot: heads draw.
