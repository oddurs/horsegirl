---
id: 71
uid: 75208f60-3db7-4e40-be8a-d2cd3f8c5c0a
title: A GitHub Action that checks and draws every file
type: feature
status: doing
milestone: v0.2
assignee: Oddur Sigurdsson
claimed: 2026-11-29
depends_on:
- 42
- 64
created: 2026-11-25
updated: 2026-11-29
priority: p0
risk: medium
surface: none
effort: m
area: workflow
track:
- release
- workflow
---

## Problem

A team should adopt horsegirl by changing CI, not by changing habits.

## Proposal

Publish a GitHub Action that checks every horsegirl and Mermaid file in a repository and writes the pictures as SVG, as a commit or as an artifact.

A composite `action.yml` at the root of the repository installs the release with `install.sh`, checks every `.horse` and `.mmd` file, and uploads the SVGs as an artifact. A workflow uses it in one line: `uses: oddurs/horsegirl@v0.2`. Committing the pictures back needs `contents: write`, so it waits for a later item.

## Acceptance criteria

- [ ] A CI job runs `uses: ./` on `tests/action/`, which holds 10 `.mmd` files, and uploads an artifact with 10 SVGs.
- [ ] A fixture with an E0010 makes the job fail with an `::error file=...,line=...::` annotation.
- [ ] `docs/action.md` shows the one-line use.

## Proposed priority: p1 -> p0 (Oddur Sigurdsson, 2026-11-28)

Milestone 0008 has a criterion that this item delivers. Criterion 3 is the one line of CI.

## Accepted priority: p0 (Oddur Sigurdsson, 2026-11-28)

Proposed by Oddur Sigurdsson on 2026-11-28.
