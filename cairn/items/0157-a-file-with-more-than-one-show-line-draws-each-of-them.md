---
id: 157
uid: 6affc4b2-1721-479c-bb64-cd63aa333456
title: A file with more than one show line draws each of them
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-25
updated: 2026-11-28
closed_at: 2026-11-28
priority: p0
risk: low
surface: cli
area: cli
effort: s
related:
- 37
---

## Problem

`horsegirl draw` draws the lens of the first `show` line and ignores the others. A file that states `show flow` and `show lanes of S` gets one picture, and nothing says that the second line was left out.

## Proposal

Draw one picture for each `show` line, named after the file and the lens, or give a warning that names each `show` line that was not drawn. Decide which when a second lens draws.

`picture()` reads only `shows.first()` (`crates/horsegirl/src/main.rs:368-392`), and so does the MCP `draw` tool (`mcp.rs:346`). Fix both. Until a second lens draws, a file with two `show` lines can draw each `flow` line.

## Acceptance criteria

- [x] A file with two `show` lines of lenses that this version draws gives two pictures, or a warning that names the second line.
- [x] An integration test holds the file names or the warning.

## 2026-11-26

Triage: v0.2 at p1. v0.2 adds the sequence and lanes lenses, so one file with show flow and show sequence of S becomes the normal case.

## Proposed priority: p1 -> p0 (Oddur Sigurdsson, 2026-11-28)

Milestone 0008 has a criterion that this item delivers. Criterion 1 needs every show line drawn, and draw reads only the first one today.

## Accepted priority: p0 (Oddur Sigurdsson, 2026-11-28)

Proposed by Oddur Sigurdsson on 2026-11-28.

## 2026-11-28

scripts/task check passed. horsegirl draw on a file with show flow and show flow of A wrote shop-flow.svg and shop-flow-2.svg; viewed one with webshot. Tests: cli draw::a_file_with_two_show_lines_writes_a_picture_for_each, several_pictures_do_not_go_to_standard_output, a_second_show_line_of_a_lens_not_drawn_gives_e0302; mcp draw_returns_one_picture_for_each_show_line.
