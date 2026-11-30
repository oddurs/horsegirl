---
id: 74
uid: 0c6d796b-0371-4e09-ac3f-43ab8e738855
title: A reference page for every lens
type: docs
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 47
- 57
- 58
created: 2026-11-25
updated: 2026-11-30
closed_at: 2026-11-30
priority: p1
risk: low
surface: none
effort: m
area: site
track:
- site
---

## Reader and question

Somebody choosing a picture. Question: which lens answers my question, and what must my file contain?

## Change

Write one reference page for each lens with its dials, the facts it needs and a live example, and a page that maps questions to lenses.

## Acceptance criteria

- [x] `docs/lenses.md` has one section each for `flow`, `sequence` and `lanes`, and a table that maps each question to a lens.
- [x] Each section has an example block that the site build draws with the binary of the same commit.
- [x] A broken example fails `scripts/task build`.

## 2026-11-30

Criteria 1 and 2: scripts/task check exit 0. site/out/docs/lenses/index.html holds 4 drawn figures (flow twice, sequence, lanes), made by the debug binary. webshot at 1280 and -m read: tables, code and pictures show; the lanes picture was not in the tall shot, but the test docs/lenses.md draws an example for each lens with the real binary passes. Criterion 3: appended an empty 'show flow' block fenced 'horsegirl draw' to docs/lenses.md; next build failed with 'lenses.md: an example block does not draw ... E0301'. I restored the file.
