---
id: 219
uid: 80741ddc-c61c-40c6-b56e-e522ac324707
title: A lanes picture of a long story stays within a width budget
type: feature
status: doing
milestone: v0.2
assignee: Oddur Sigurdsson
claimed: 2026-11-30
depends_on:
- 186
created: 2026-11-29
updated: 2026-11-30
priority: p2
risk: low
surface: diagnostics
effort: s
area: lens
related:
- 58
---

## Problem

A lanes picture draws one box for each step, so its width grows with the number of steps. In the SPIKE-186 prototype, sign-in is 1857.35 px wide for 11 steps. No budget limits the width of a lanes picture, and no diagnostic tells the writer when a story is too long for one picture.

## Proposal

Set a width budget for a lanes picture, measured on the sign-in fixture of LENS-58. Over the budget, the lens gives a note that names the story and says to split it, as N0300 does for a folded flow.

## Acceptance criteria

- [ ] The width budget for a lanes picture is written in `docs/lenses.md` or in the lens code, with the reason for the number.
- [ ] A story whose lanes picture is wider than the budget gives a note that names the story and says to split it. A test holds this.
- [ ] The sign-in fixture of LENS-58 stays within the budget, or the test states why not.
