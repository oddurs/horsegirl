---
id: 260
uid: f45f496b-232f-4ffc-91ba-2140b4c4609c
title: The text backend draws a guess dashed
type: feature
status: backlog
milestone: later
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: low
surface: cli
area: render
effort: s
related:
- 77
- 114
---

## Problem

Item 77 draws a guess dashed in every SVG picture. `draw --to text` still draws a guess as it draws a firm link, so a picture in a terminal or a commit message hides the doubt.

## Proposal

Draw the cells of a guessed link with a dashed character where the line is straight: `┄` and `┆` with `--chars boxes`, and a character that no group uses in ASCII. A joint with a firm line draws as a firm joint.

## Acceptance criteria

- [ ] A guessed link and a firm link draw differently in `draw --to text`, in both character sets.
- [ ] A picture with no guess keeps its bytes.
