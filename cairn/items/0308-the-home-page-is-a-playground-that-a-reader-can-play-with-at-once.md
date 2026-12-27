---
id: 308
uid: 93effd76-88a6-4def-8b11-902333274dae
title: The home page is a playground that a reader can play with at once
type: feature
status: doing
milestone: v0.3
assignee: Oddur Sigurdsson
claimed: 2026-12-27
depends_on:
- 307
created: 2026-12-27
updated: 2026-12-27
priority: p2
risk: low
surface: none
area: site
---

## Problem

The home page explains the language before a reader can try it.

## Proposal

The home page is the playground, drawn by the core in the browser, in the plain brand of item 307.

## Acceptance criteria

- [ ] The home page draws an example with the core of this commit, and typing changes the picture within the budget of the playground check
- [ ] A reader starts from one of the examples, adds a suggested line, and undoes it
- [ ] In the flow lens, picking one box and then another adds the link between them, with a pointer or a keyboard
- [ ] The site uses the brand of item 307, in light and dark
- [ ] The five rules and the install command stay on the home page
- [ ] axe finds nothing at 1280 px and 390 px, and the page does not scroll sideways at 390 px
- [ ] scripts/agent check passes
