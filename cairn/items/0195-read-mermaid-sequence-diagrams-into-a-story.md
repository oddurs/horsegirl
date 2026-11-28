---
id: 195
uid: 6acdd63e-be80-489f-b8bc-4942942672bc
title: Read Mermaid sequence diagrams into a story
type: feature
status: planned
milestone: v0.2
depends_on:
- 55
- 64
- 194
created: 2026-11-28
updated: 2026-11-28
priority: p1
risk: medium
surface: cli
effort: m
area: interop
---

## Problem

Item 0064 reads Mermaid flowcharts. A sequence diagram needs the story order from 0055 and a mapping from the spike, so it was split out of 0064 on 2026-11-28.

## Proposal

`horsegirl convert` reads `sequenceDiagram` and writes one story whose steps are the messages in order. Each other construct follows the table in the spike's Answer.

## Acceptance criteria

- [ ] `horsegirl convert corpus/sequence/0001.mmd` writes a story with the same messages in the same order. A golden file holds the output.
- [ ] Every file in `corpus/sequence/` converts, and the result passes `check` with no error.
- [ ] Each construct the spike marks as a warning gives a warning that names its line.
