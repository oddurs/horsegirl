---
id: 192
uid: 7ab12497-b46a-4448-866d-a86d67666247
title: Whether a file can define a theme, and in what syntax
type: decision
status: backlog
milestone: later
depends_on:
- 66
created: 2026-11-28
updated: 2026-11-28
priority: p2
risk: medium
surface: language
effort: s
area: language
---

## Context

Item 0066 first proposed `theme <name> { ... }` blocks in a file. That is new syntax, so it needs a decision and a benchmark run. It was split out of 0066 on 2026-11-28, so that `--theme` and `theme check` can ship in v0.2 without new syntax.

## Options and tradeoffs

- **No theme syntax (leading).** A page restyles a picture through the `--hg-*` CSS variables (`docs/theme.md`). A file states facts, not styles.
- **Theme blocks.** A file carries its tokens. That mixes style into the facts, and an agent gets one more thing to write wrong.

## Decision

## Revisit when

Users ask for a theme that travels with the file.

## Acceptance criteria

- [ ] The choice, its evidence and its consequences are recorded.
