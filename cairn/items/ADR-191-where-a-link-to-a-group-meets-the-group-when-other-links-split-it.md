---
id: 191
uid: 4c24cec2-a2a2-4c81-af35-7b665e06afaa
title: Where a link to a group meets the group when other links split it
type: decision
status: done
milestone: v0.2
depends_on:
- 173
created: 2026-11-28
updated: 2026-11-28
closed_at: 2026-11-28
priority: p2
risk: low
surface: svg
effort: s
area: layout
---

## Context

Item 0173: `Audit -> Services` ends at (49, 138), inside the group box, when other links split the group. Its first criterion is a choice, not a test. Decide the rule before the fix.

## Options and tradeoffs

- **The border nearest the source (leading).** The link ends on the group's border at the point nearest the link's source. It never enters the box.
- **The centre of the side.** The link ends at the middle of the side that faces the source. This is easier to read, and the path can be longer.

## Decision

A link to a group ends on the border of the group's box, on the side that faces the link's other end. It never enters the box, however other links split the group. Where the route meets that side is the router's choice, so the rule adds no constraint beyond the stop at the border.

Why: the border is what the reader sees as the group. A line that goes in reads as a link to a thing inside. A fixed point, such as the centre of a side, would add bends for no gain in meaning.

## Revisit when

A reviewer finds a picture in the gallery where the rule reads badly.

## Acceptance criteria

- [x] The choice, its evidence and its consequences are recorded.

## Result

A link to a group ends on the side of the group's box that faces its other end, and never enters the box.
