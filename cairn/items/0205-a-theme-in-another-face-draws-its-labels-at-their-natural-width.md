---
id: 205
uid: 5c2742e8-ba56-466a-adc1-9b6313824147
title: A theme in another face draws its labels at their natural width
type: feature
status: backlog
milestone: later
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: svg
effort: m
area: layout
related:
- 66
---

## Problem

The core measures every label in Arial widths. `svg.rs` holds each label to
that width with `textLength` and `lengthAdjust="spacingAndGlyphs"`. A theme
file that names a wider face, such as a monospace face or Georgia, draws each
label narrower than its natural width. Under a monospace face, the label
`Email provider` in `examples/checkout.horse` is held to 89.48 px against
about 118 px of natural width. For this reason every shipped theme uses the
plain font, and a monospace `blueprint` is not possible.

## Proposal

Give the core a width table for each face that a theme can name, or a
per-theme scale for the Arial table, and measure labels in the face of the
theme. The positions then depend on the theme, so the scene JSON is no longer
the same under each theme. Decide that trade first.

## Acceptance criteria

- [ ] A theme in a monospace face draws `Email provider` in `examples/checkout.horse` within 2 % of its natural width.
- [ ] The plain theme keeps every position in `crates/horsegirl-core/tests/layout.positions`.
- [ ] `docs/theme.md` states how a theme face changes the measured width of a label.
