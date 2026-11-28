---
id: 63
uid: 370ac248-bc2e-4803-8464-dae807e3f57a
title: A text backend for terminals
type: feature
status: planned
milestone: v0.2
depends_on:
- 31
- 37
- 187
created: 2026-11-25
updated: 2026-11-28
priority: p1
risk: high
surface: cli
effort: l
area: render
track:
- pictures
- agent-loop
---

## Problem

An agent answers in text, and a commit message or a code comment cannot hold an SVG.

## Proposal

Write a text backend that draws the scene with ASCII characters, with an option for box-drawing characters and a width limit.

The scene is in pixels, and the box widths of the reference file alone come to about 89 columns. SPIKE-187 decides how the picture fits a terminal. Rewrite the criteria from its Answer before work starts.

## Acceptance criteria

- [ ] The reference flow fits in 100 columns and a snapshot holds it.
- [ ] A label never overflows its box.

## Proposed risk: medium -> high (Oddur Sigurdsson, 2026-11-28)

A terminal grid may need its own layout, which breaks the rule that a backend reads only the scene (SPIKE-187).

## Accepted risk: high (Oddur Sigurdsson, 2026-11-28)

Proposed by Oddur Sigurdsson on 2026-11-28.
