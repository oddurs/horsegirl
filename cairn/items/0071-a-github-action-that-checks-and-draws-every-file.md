---
id: 71
uid: 75208f60-3db7-4e40-be8a-d2cd3f8c5c0a
title: A GitHub Action that checks and draws every file
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 42
- 64
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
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

A composite `action.yml` at the root of the repository installs the release with `install.sh`, checks every `.horse` and `.mmd` file, and uploads the SVGs as an artifact. A workflow uses it in one line: `uses: oddurs/horsegirl@v0.2.0`. Committing the pictures back needs `contents: write`, so it waits for a later item.

## Acceptance criteria

- [x] A CI job runs `uses: ./` on `tests/action/`, which holds 10 `.mmd` files, and uploads an artifact with 10 SVGs.
- [x] A fixture with an E0010 makes the job fail with an `::error file=...,line=...::` annotation.
- [x] `docs/action.md` shows the one-line use.

## Proposed priority: p1 -> p0 (Oddur Sigurdsson, 2026-11-28)

Milestone 0008 has a criterion that this item delivers. Criterion 3 is the one line of CI.

## Accepted priority: p0 (Oddur Sigurdsson, 2026-11-28)

Proposed by Oddur Sigurdsson on 2026-11-28.

## 2026-11-29

Criterion 1: CI run 46256938059, job action (141327590988) on 181d912. The action step logged 'drew tests/action/01-login.mmd' to '10-metrics.mmd' and 'horsegirl-action: 10 pictures'. The next step fetched the artifact horsegirl-pictures by its id and printed '10 files, 10 pictures in the artifact, 10 by the action'. The artifact list of the run holds horsegirl-pictures, 11833 bytes.

## 2026-11-29

Criterion 2: the same run had a temporary second step, uses: ./ on tests/action-bad/bad.horse (A -> B -> C). That step failed, and the job failed. The check-run annotations hold: failure tests/action-bad/bad.horse:1:8 E0010: A line holds one arrow, and this `->` is a second one. The workflow command was ::error file=tests/action-bad/bad.horse,line=1,col=8,endLine=1,endColumn=10,title=E0010::... Commit eeb6f3e removes the fixture and the step. tests/action.sh holds the same annotation format locally and prints 'tests/action.sh: ok'.

## 2026-11-29

Criterion 3: docs/action.md opens with the one line 'uses: oddurs/horsegirl@v0.2' and a full job around it. The v0.2 tag does not exist yet; the v0.2 release makes the line resolve.

## 2026-11-29

Version choice: the action takes a horsegirl input, the path to a binary that an earlier step built, and the CI job of this repository builds from the checkout. With a release binary that has no convert and a .mmd file, the action fails with 'A .mmd file needs horsegirl 0.2.0 or later'. tests/action.sh holds that message with a fake 0.1.0 binary.

## 2026-11-29

Final head e9a4754: CI run 46257888469, job action passed with no bad fixture. It printed '10 files, 10 pictures in the artifact, 10 by the action'.

## 2026-11-29

Review round 1: docs/action.md, README.md and CHANGELOG.md now show uses: oddurs/horsegirl@v0.2.0, because scripts/release-tag pushes only v<version> and @v0.2 would not resolve. Item 0229 asks for a moving v0.<minor> tag. scripts/action-draw now draws each file in an empty directory and fails with an ::error when a picture path in OUT already came from an earlier file (a.horse and a.mmd both give a.svg). tests/action.sh has the case: against the old script it printed 'FAIL: a.horse and a.mmd gave one picture and the run passed'; against the new script it printed 'tests/action.sh: ok'. Criterion 3 stays true: docs/action.md still opens with the one-line use.
