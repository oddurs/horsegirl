---
id: 302
uid: 9adc5ede-46f4-4d89-81d7-e51f00c45233
title: Down on cells, a label stays off other lines and a group name keeps its row
type: bug
status: backlog
milestone: later
depends_on:
- 300
created: 2026-12-23
updated: 2026-12-23
priority: p2
risk: low
surface: none
area: layout
effort: m
---

The head columns of BUG-294 and BUG-300 move a few labels. Over 9000 generated flows, a label on the line of another link rose from 10 to 19 files, and a group name without a free row rose from 0 to 5. Shared labels fell from 232 to 216 overall, but 18 files are new or worse.
