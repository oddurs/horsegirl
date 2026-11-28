---
id: 66
uid: 24181aa5-2e29-47f7-ac51-d1119752bdbc
title: 'Themes: pick one with --theme and check its contrast'
type: feature
status: planned
milestone: v0.2
depends_on:
- 35
created: 2026-11-25
updated: 2026-11-28
priority: p1
risk: medium
surface: theme
effort: m
area: render
track:
- pictures
related:
- 192
---

## Problem

A team needs its own accent and font without painting single boxes.

## Proposal

Add `--theme plain|rosette|blueprint|ink` to `draw`, and `horsegirl theme check <theme>`. Move the contrast code from `tests/theme.rs:25` into `theme.rs`. A theme changes colours only, so the scene stays the same. Theme blocks in a file are new syntax, and ADR-192 (in `later`) decides whether they exist.

## Acceptance criteria

- [ ] For each corpus diagram, the scene JSON is byte-identical under each theme.
- [ ] `horsegirl theme check` on a theme with ink `#777777` on paper `#FFFFFF` exits 1 and prints `4.48:1`.
- [ ] Each pair of colour slots of each shipped theme stays apart under simulated deuteranopia, protanopia and tritanopia, by a CIEDE2000 threshold that this item states and a test holds.
