---
id: 59
uid: 07887224-1539-4558-80e7-1610c6be58aa
title: 'describe: read a picture back as text'
type: feature
status: planned
milestone: v0.2
depends_on:
- 31
- 37
created: 2026-11-25
updated: 2026-11-28
priority: p0
risk: medium
surface: cli
effort: m
area: describe
track:
- agent-loop
---

## Problem

An agent cannot see the picture it drew. It needs the picture as text, and a report on whether the picture is good.

## Proposal

`horsegirl describe` prints what the chosen lens shows: counts, the deepest path, the busiest thing, handoffs, then the drawn size and the number of overlaps and crossings. `--json` gives the same as data. Every SVG takes its `title` and `desc` from this text.

Definitions: the deepest path is the longest chain of links. The busiest thing has the most links, and a tie goes to the first name in sort order. A handoff is a link whose two ends have different `owner` values. Overlaps come from `overlap::overlaps(&Scene)` (`overlap.rs:81`). Crossings need a new `overlap::crossings(&Scene)`; the only counter today is a test helper on `Layout` (`tests/layout.rs:1357`). The SVG `<desc>` holds the describe text, and `<title>` stays the file stem. Every golden SVG changes, so the pull request needs a changelog entry for the SVG as well as the command.

## Acceptance criteria

- [ ] `horsegirl describe examples/checkout.horse` matches the committed snapshot `crates/horsegirl/tests/golden/checkout.describe.txt`, and `--json` matches `checkout.describe.json`.
- [ ] `overlap::crossings` gives the same counts as the test helper on the corpus of `tests/layout.rs`.
- [ ] A test builds a scene with two boxes that overlap, and the describe text says `1 overlap`.
- [ ] The `<desc>` of each golden SVG equals the describe text of its source.
