---
id: 59
uid: 07887224-1539-4558-80e7-1610c6be58aa
title: 'describe: read a picture back as text'
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 31
- 37
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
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

- [x] `horsegirl describe examples/checkout.horse` matches the committed snapshot `crates/horsegirl/tests/golden/checkout.describe.txt`, and `--json` matches `checkout.describe.json`.
- [x] `overlap::crossings` gives the same counts as the test helper on the corpus of `tests/layout.rs`.
- [x] A test builds a scene with two boxes that overlap, and the describe text says `1 overlap`.
- [x] The `<desc>` of each golden SVG equals the describe text of its source.

## 2026-11-29

Criterion 1: cargo test -p horsegirl --test cli describe ran describe_reads_the_reference_file_back_as_its_snapshot and describe_json_reads_the_reference_file_back_as_its_snapshot: 5 passed, 0 failed. The JSON snapshot holds one line and leads with "picture":"flow".

## 2026-11-29

Criterion 2: the_detector_counts_the_crossings_that_the_layout_counts in tests/layout.rs compares overlap::crossings on the scene with the test helper on the layout for all 11 corpus diagrams (counts 0,0,0,1,0,0,4,1,11,0,18): 1 passed.

## 2026-11-29

Criterion 3: two_boxes_that_overlap_read_back_as_one_overlap in tests/describe.rs builds a scene with two overlapping thing boxes; the text ends with '1 overlap and 0 crossings.': 1 passed.

## 2026-11-29

Criterion 4: the_desc_of_each_golden_picture_is_the_read_back_of_its_source in tests/golden.rs unescapes the desc of each of the 11 golden SVGs and compares it with describe(scene).text(): 1 passed. scripts/task check exited 0 on the branch.

## 2026-11-29

Choices: the deepest path drops a link that closes a loop with the links before it, then takes the longest chain, ties to the first in sort order. A handoff needs an owner on both ends. Names that need quotes in a file are quoted in the text. Drawn size is the scene size, without the SVG margin.

## 2026-11-29

Review round 1: deepest() now expands a group end to the things inside its box, as layout::orient does. 'G { A, B } / A -> C / C -> G / G -> D / show flow' prints 'Deepest path: A -> C, 1 link.' (was A -> C -> G -> D, 3 links); webshot shows two columns. Chain search now iterative, one (length, next) per name. Release draw of a 6000-link chain: 3282 ms, peak 14156 KB. Unit test reads a 100000-link chain. scripts/task check exit 0; criteria 1-4 still hold (golden tests pass).
