---
id: 73
uid: d64153e0-329b-469c-947b-84eccbbaf5ad
title: Select what a lens shows with where
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 36
- 190
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
priority: p2
risk: low
surface: language
effort: m
area: lens
track:
- language
related:
- 156
- 72
---

## Problem

A lens says how to look. Nothing says at what.

## Proposal

Add `where <field> is <value>` to a `show` line to select things, and document the grammar.

ADR-190 decides the grammar. A field or value that matches nothing is E0304, which is free.

## Acceptance criteria

- [x] `show flow where owner is Commerce` draws only those things and the links among them.
- [x] An unknown field is an error that lists the fields the file uses.

- [x] `show flow where owner is Nobody` gives E0304, and the message lists the owners the file has.

- [x] `crates/horsegirl-core/src/spec.txt` holds the show line that ADR-190 gives, unless 0072 added it first.

## 2026-11-29

Criterion 1: lens test where_owner_is_commerce_draws_only_those_things_and_the_links_among_them ... ok: examples/checkout.horse with 'show flow where owner is Commerce' draws things Payments and Orders, no group, one link Orders -> Payments, no collision. cli test draw::where_draws_only_the_things_that_state_the_fact ... ok (2 things, 0 groups and 1 link). horsegirl describe of the same file in the scratch folder printed '2 things, 0 groups and 1 link.' and webshot of commerce.svg showed Orders -charge-> Payments. Choice: a thing is selected by its own facts; a group gives its facts to no part, as colour does. Services states no owner, so its box is gone and its parts are at the top.

## 2026-11-29

Criterion 2: check test where_with_an_unknown_field_lists_the_fields_of_the_file ... ok: 'show flow where team is Commerce' gives E0304 on 'team', and the message says 'The fields of this file are: `owner`, `tier`.' horsegirl check of checkout with 'where team is Commerce' printed error[E0304] at 23:17. The item named E0304 for both a field and a value that match nothing, so the unknown field is E0304 too. A file with no fact gives E0304 that says how to state one (where_in_a_file_with_no_fact_says_how_to_state_one ... ok).

## 2026-11-29

Criterion 3: check test where_with_an_unknown_value_lists_the_values_of_its_field ... ok: checkout with 'show flow where owner is Nobody' gives W0010 (the story) and E0304 on 'Nobody', with 'The values of `owner` in this file are: `Apps`, `Platform`, `Commerce`, `Growth`, `External`.' (order of first mention). horsegirl draw of that file exits 1 with error[E0304] at 23:26 and draws no picture.

## 2026-11-29

Criterion 4: 0072 added the line first. spec.txt line 9 is 'show L of S at depth N where F is V: any clause, any order.' This item does not change the card. W0300 (unreleased) leaves the catalogue, because where now selects. Benchmark: the card is the same, so the prompt is the same; horsegirl-bench score bench/runs/show-clauses printed 97, 97, 97 of 100, as in 0072. No recorded reply has a where clause. scripts/task check exit 0.

## 2026-11-29

Rebased on origin/main at 84cc939 (stories, Mermaid export). Resolved conflicts in codes.rs, parser.rs, docs and tests; lens::select now renumbers story steps. scripts/task check: exit 0, 598 tests passed, 1 skipped. horsegirl draw with where owner is Commerce drew Orders -charge-> Payments; webshot read.
