---
id: 86
uid: 61999f44-7439-422b-95b9-7e4433f9336e
title: Load data files and bind thickness to a number
type: feature
status: doing
milestone: v0.3
assignee: Oddur Sigurdsson
claimed: 2026-12-01
depends_on:
- 36
created: 2026-11-25
updated: 2026-12-01
priority: p1
risk: medium
surface: language
effort: m
area: interop
track:
- language
- pictures
---

## Problem

Thickness and area need numbers, and the numbers live in other files.

## Proposal

Add `load <file.csv>`, which joins rows to things or links by name and adds the columns as facts. Let a `show` line bind `thickness` to a numeric fact.

## Acceptance criteria

- [x] `show flow { thickness: calls }` draws the reference file with link widths in proportion to the data.
- [x] A row that names no thing is a warning with the name.
- [x] `load` reads only paths inside the repository root.

## 2026-12-01

Decided in ADR-277 under the owner's delegation: load <path> joins CSV rows to things by first cell or to links by from,to; show flow { thickness: calls } binds a channel in braces. Card +2 lines (197 words). The core takes a data::Files map that the host reads with verify's root rules (read_cited, repository_root); check/draw/describe take --root. MCP and wasm read no file, so load is E0800 there; follow-up 0278. Thickness lives on Scene.thickness (the fact key, as Scene.colour) and SVG computes stroke-width from link shape facts; a fold sums numbers.

## 2026-12-01

Evidence: cli.rs load::thickness_draws_the_reference_file_in_proportion_to_the_data (examples/checkout.horse + examples/checkout.calls.csv, widths 6,3,1.5,6,4.5,6,4.5,4.5,3 px for 1200..300 calls) and data.rs thickness_draws_the_reference_file_in_proportion_to_the_data pass (criterion 1); load::a_row_that_names_no_thing_is_a_warning_with_the_name and data.rs a_row_that_names_no_thing_is_w0800_with_the_name pass (criterion 2); load::load_reads_only_paths_inside_the_root, load::a_symbolic_link_out_of_the_root_is_not_loaded and data.rs a_path_outside_the_root_is_never_read pass (criterion 3). All five CLI tests failed on the old source. Watch: thick lines share bus segments where the layout merges links, and a 6 px line nearly fills the 8 px arrow head.

## 2026-12-01

Benchmark limit: the recorded runs replay old replies, so they show only that the new parser and checks do not change how those replies score. They cannot show that the 25 new card words (two lines, card now 197 words) do not lower live scores: no live run was made, because there are no model credentials here. A live run of m1-m3 with the new card is the open evidence before release.

## 2026-12-01

Review fixes: E0307 renumbered to E0308 after #193 took E0307 for rings. Names that read as a load line keep quotes in fmt, N0101 and convert (format::load_text). Quoted dial keys count as dials. Every CLI command that checks reads the tables (fix_all_with, add_with). Width divides before it multiplies; fold sums keep full f64 and skip non-numbers. W0800 is one per table with a count. New W0802 (load-like bare names), W0803 (not UTF-8), W0804 (duplicate rows); E0802 also covers CR-only line ends and duplicate headers. Dials need a space before the brace, so GET /users/{id:int} stays E0004.
