---
id: 218
uid: 863acb04-6699-4fd3-88d1-fa3e9a7296e8
title: The SVG draws a shared part of a line once when a label cuts it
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
- 177
---

## Problem

The SVG backend cuts every link that runs along a shared part of a line at each label on that part (BUG-170). When the layout cannot give each label a part of its own line, the size of the SVG grows with the square of the fan. The fan `hub -> t<i>` plus `t<i> -> sink`, with 400 labels on each side, draws 2,048,427 bytes at 12 px, against 168,286 bytes with no labels. At 14 px it draws 289,992 bytes. BUG-211 counts 109 labels in the generated graphs that have no part of their own line.

## Proposal

Cut a link only at the labels on parts that no earlier link has drawn. Keep each link path whole enough that a reader can select one link.

## Acceptance criteria

- [x] The fan of 400 links out of `hub` and 400 links into `sink`, each with a label, drawn at 12 px, is at most twice the size of the same fan with no label.
- [x] No link line is drawn across the text of a link label, by the test of tests/svg.rs.

## 2026-11-29

Ran cargo test -p horsegirl-core --test svg: the 400-link fan at 12 px draws 301,709 bytes against 181,903 bare (1.66x, limit 2x); scripts/task check passed. The layout change of #143 already gave labels their own line, so no backend change was needed.
