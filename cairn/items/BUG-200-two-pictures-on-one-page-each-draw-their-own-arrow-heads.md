---
id: 200
uid: ed5fa6cf-ca42-4602-9c00-4f8041fdcf4b
title: Two pictures on one page each draw their own arrow heads
type: bug
status: planned
milestone: v0.2
created: 2026-11-29
updated: 2026-11-29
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

- [ ] Two different pictures inline on one HTML page each draw their arrow heads with their own marker, and a test holds it.
- [ ] The same input still gives the same bytes.
