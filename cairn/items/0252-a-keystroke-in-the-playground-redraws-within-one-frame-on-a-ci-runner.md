---
id: 252
uid: bf8e2c3d-2da7-49b2-aeda-b79e0fe34bf5
title: A keystroke in the playground redraws within one frame on a CI runner
type: feature
status: backlog
milestone: v0.3
created: 2026-11-30
updated: 2026-11-30
priority: p1
risk: low
surface: none
effort: m
area: site
---

## Problem

0068 set the goal that each keystroke redraws in 16 ms, one frame. The number came from the core alone under Node: 3.3 ms for `corpus/horse/0208.horse`. The page measures more: the input event, check, draw, describe, highlighting and the SVG swap. On a desktop the page measures a median of 12.7 ms. On CI runners the same code measured medians of 13.2 to 19.2 ms. So the CI gate holds 25 ms (BUG-251), and the one-frame goal is not met on a runner.

## Proposal

Profile one keystroke in headless Chrome on a CI runner, and cut the work that does not need to run on every keystroke. For example, describe only when the read-back panel is open, or reuse the check result for the highlighting. Then lower the strict budget in `site/scripts/check-playground.mjs` to 16 ms.

## Acceptance criteria

- [ ] The pull request gives a profile of one keystroke on a CI runner, with the time of each step.
- [ ] The strict budget in `site/scripts/check-playground.mjs` is 16 ms for the median, and the `check` job passes on three runs in a row.
