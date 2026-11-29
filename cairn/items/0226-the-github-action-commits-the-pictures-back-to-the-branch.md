---
id: 226
uid: c4791213-7e66-4554-8f1e-0354a1766ae6
title: The GitHub Action commits the pictures back to the branch
type: feature
status: backlog
milestone: later
depends_on:
- 71
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: none
effort: s
area: workflow
---

## Problem

The GitHub Action (0071) keeps the SVG pictures as a workflow artifact. A README that shows a picture needs the picture in the repository, so a team still draws and commits each one by hand.

## Proposal

An input `commit: true` writes each picture beside its file and commits the changed pictures to the branch of the run. The job then needs `permissions: contents: write`, and `docs/action.md` says so.

## Acceptance criteria

- [ ] A CI run with `commit: true` on a branch that changes a `.horse` file pushes one commit that holds the new SVG, and no commit when no picture changed.
- [ ] `docs/action.md` names the permission and shows the input.
