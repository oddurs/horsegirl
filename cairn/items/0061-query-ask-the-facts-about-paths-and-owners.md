---
id: 61
uid: 334851c8-15b5-47b9-8819-7662e899d9d2
title: 'query: ask the facts about paths and owners'
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 25
- 37
- 55
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: medium
surface: cli
effort: m
area: describe
track:
- agent-loop
---

## Problem

A horsegirl file is a small map of a system. An agent should ask it questions without reading every line.

## Proposal

`horsegirl query` answers a fixed set of questions: paths between two things, what reaches a thing, what a thing reaches, and the owners along a story. The questions are a small grammar, not free text.

The grammar has four forms: `paths A to B`, `reaches X`, `from X`, `owners of S`. A name is quoted as in the language. A path starts at a thing with no incoming link. `docs/reference.md` states the grammar.

## Acceptance criteria

- [x] `horsegirl query 'reaches Postgres' examples/checkout.horse` prints the two paths that start at `Web app` and `Mobile app`, and a CLI golden file holds them.
- [x] `horsegirl query 'owners of checkout' examples/checkout.horse` prints the owners in step order, and a CLI golden file holds them.
- [x] `horsegirl query 'foo' examples/checkout.horse` exits 2 and lists the four forms.

## 2026-11-29

Criterion 1: horsegirl query 'reaches Postgres' examples/checkout.horse printed 'Web app -> API gateway -> Orders -> Postgres' and 'Mobile app -> API gateway -> Orders -> Postgres', exit 0; diff with crates/horsegirl/tests/golden/checkout.query-reaches.txt is empty; test query_reaches_lists_each_path_from_a_thing_no_link_reaches passes.

## 2026-11-29

Criterion 2: horsegirl query 'owners of checkout' examples/checkout.horse printed Apps: Web app / Platform: API gateway, Postgres, Events / Commerce: Orders, Payments / Growth: Notify / External: Email provider, the order of first appearance in the steps; diff with crates/horsegirl/tests/golden/checkout.query-owners.txt is empty; test query_owners_lists_the_owners_of_a_story_in_step_order passes.

## 2026-11-29

Criterion 3: horsegirl query foo examples/checkout.horse printed the four forms (paths A to B, reaches X, from X, owners of S) on standard error and exited 2; test query_names_the_four_forms_for_a_text_that_is_no_question passes. scripts/task check exited 0.

## Result

horsegirl query answers paths A to B, reaches X, from X and owners of S; horsegirl_core::query holds parse and answer, with no I/O, so the MCP tool of 0069 can call it. A path follows links, never a rule, holds no thing twice, and a loop ends it; an answer lists at most 100 paths.

## 2026-11-29

Fix round 2: merged origin/main f71f8a5 (d033a0d), ROADMAP.md re-rendered; cairn check: ok, 213 items, 0 warnings; scripts/task check exit 0; pushed, ls-remote shows d033a0d.

## 2026-11-29

Round 3: merged origin/main 7dab9ec (suggest, #127) into the branch as 229d9ef. The conflicts in CHANGELOG.md, main.rs, cli.rs and reference.md keep both query and suggest. scripts/task check exit 0: 527 tests run, 527 passed, 1 skipped (the ignored release-build measure in layout.rs). cairn check: ok, 213 items.
