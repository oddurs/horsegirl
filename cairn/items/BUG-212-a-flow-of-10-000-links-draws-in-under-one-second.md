---
id: 212
uid: 1c030793-5fa0-4827-a70d-1759ab2ccd9b
title: A flow of 10,000 links draws in under one second
type: bug
status: backlog
milestone: later
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: none
effort: m
area: layout
related:
- 98
---

## Problem

A source of one line, `A0, ..., A99 -> B0, ..., B99`, states 10,000 links between 200 things. The release command draws it in 3.45 s (`time target/release/horsegirl draw`, measured on 2026-11-29 at the head of the branch of 0067). The npm package draws it in 18.6 s. At 30 by 30, the command takes 0.03 s, so the time grows faster than the number of links. The check of the same shape takes 6.1 s in WebAssembly at 1,000 by 1,000 names.

## Proposal

Profile the draw and the check of a dense fan. Find the step that is quadratic or worse in the number of links, and make it near linear. Add the shape to the benchmarks that 0098 enforces.

## Acceptance criteria

- [ ] The release command draws the 100 by 100 fan in under 1 s on the CI runner.
- [ ] A test or benchmark holds the time, so a regression fails CI.
