---
id: 225
uid: 4b54d048-9443-4bab-be5d-c79b674eeccc
title: draw names a line of the Mermaid file for each diagnostic of a .mmd file
type: feature
status: backlog
milestone: later
depends_on:
- 71
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: diagnostics
effort: m
area: interop
---

## Problem

`horsegirl draw FILE.mmd` converts the file, then checks the converted text. A diagnostic of that check names a line of the converted text, not a line of the `.mmd` file. The GitHub Action (0071) cannot put such a diagnostic on its line, so it names the file and writes "Line of the converted text N" in the message.

## Proposal

convert keeps, for each line it writes, the line of the `.mmd` file it came from. draw and check map the span of each diagnostic of the converted text back to that line before they print it.

## Acceptance criteria

- [ ] `horsegirl draw --json` on a `.mmd` file with a node that has no link prints a W0107 whose span names the line of that node in the `.mmd` file.
- [ ] The GitHub Action annotates that W0107 on its line of the `.mmd` file, and `tests/action.sh` holds it.
