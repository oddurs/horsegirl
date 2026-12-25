---
id: 306
uid: 837b0bcf-cf7d-445e-b350-045e3fc944fc
title: The home page shows one file through every lens
type: feature
status: done
milestone: v1.0
assignee: Oddur Sigurdsson
created: 2026-12-25
updated: 2026-12-25
closed_at: 2026-12-25
priority: p1
risk: low
surface: none
area: site
effort: m
---

## Problem

The home page never shows the main idea: one file of facts draws many pictures. It shows one picture, too small to read on a phone. Three equal cards say what the page does not show. The docs index is ten link cards in alphabetical order with no descriptions.

## Acceptance criteria

- [x] The first screen of the home page lets a reader switch one example file between the lenses, and the `show` line and the picture change together.
- [x] Each picture is drawn by the build with the binary of the same commit, and the page says which lenses the released version does not have.
- [x] At 390 px wide the picture is readable and the page does not scroll sideways.
- [x] The docs index groups the pages by what a reader wants to do, with one line for each page.
- [x] scripts/task check passes, and each changed page was looked at, desktop and phone, light and dark.

## 2026-12-25

scripts/task check passes. Looked at: home at 1280 and 390 px, light and dark; docs index the same; each of the seven pictures at 1280 px. At 390 px the page does not scroll sideways (scrollWidth 390). weight is not shown because checkout.horse states no size. Gallery and playground are unchanged.
