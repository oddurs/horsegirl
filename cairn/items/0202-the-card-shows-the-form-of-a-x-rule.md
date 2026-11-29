---
id: 202
uid: 968899d6-1667-44ec-a438-f06a720e98f0
title: The card shows the form of a -x rule
type: feature
status: backlog
milestone: later
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: language
effort: s
area: language
---

## Problem

The language card says '-x forbids a link.' and shows no example. In three benchmark runs on 2026-11-29, two of the three failures wrote the rule in a wrong form: '-x Accounts -> Frontend' (task 056) and 'Web app -x-> Database' (task 051). Both give E0006 with no fix.

## Proposal

Show the form on the card, as in 'A -x B', and keep the card under 200 words. A change to the card needs a decision item. As a second step, give E0006 a safe fix for '-x A -> B' and 'A -x-> B', because each has one reading.

## Acceptance criteria

- [ ] A decision item decides the card line.
- [ ] '-x A -> B' and 'A -x-> B' each give a diagnostic with a safe fix to 'A -x B', and a test holds each one.
- [ ] A benchmark run shows no reply with a wrong form of a rule.
