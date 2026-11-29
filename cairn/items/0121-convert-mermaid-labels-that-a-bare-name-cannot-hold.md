---
id: 121
uid: 2a3ad3e6-a4b6-4ca6-9b69-35abc3224785
title: Convert Mermaid labels that a bare name cannot hold
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 64
- 119
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
priority: p2
risk: low
surface: cli
area: interop
effort: m
related:
- 17
- 40
---

## Problem

SPIKE-17 found three kinds of Mermaid label that do not map to a bare horsegirl name. 169 of 3052 names are a title and a description joined by a line break. 93 nodes in 14 of 239 flowcharts share a label with another node of the same flowchart, such as `true`, `false` and `Description`; Mermaid keeps them apart by id, and names as identity would merge them. 10.5% of names hold a colon, a comma or another reserved character.

## Proposal

`convert` keeps the first line of a label as the name and writes the other lines as a `note` fact on the thing. Two nodes that share a label get distinct names, the second with its Mermaid id after it, and a warning that names both lines. A name or a fact value that still holds a reserved character is written in the quoted form that ADR-119 decides. SPIKE-17 found that 130 of the 133 names freed by the first-line rule hold a comma, a colon or a brace in the other lines.

## Acceptance criteria

- [x] `api["api<br/><sub>django :8000</sub>"]` converts to the thing `api` with one `note` fact whose value is `django :8000`, written in the form ADR-119 decides, and the output parses back to that one fact.
- [x] `wally["wally<br/>install, list"]` converts to the thing `wally` with one `note` fact whose value is `install, list`, and the output parses back to that one fact.
- [x] In the converted corpus, every label with a second line of text carries one `note` fact (686 notes), and this includes all 169 names that need quotes and hold a line break, as SPIKE-17 counted.

## 2026-11-29

Criteria 1 and 2: tests the_second_line_of_a_label_is_a_note_with_a_colon and _with_a_comma convert the two labels to api { note: "django :8000" } and wally { note: "install, list" }, and parse back to one note fact each. They pass in scripts/task check.

## 2026-11-29

Criterion 3: test the_corpus_is_what_convert_writes counts 686 note facts, at most one per thing, all parsing. measure.py defines the 169 as names that need quotes and hold a break. A script over its functions finds 686 labels with a second line of text, and 169 of them need quotes in full. So all 169 carry a note, and 686 notes exist in all.

## 2026-11-29

Criterion 3 reworded. The 169 is the count 'names that also hold a line break' that 'python3 corpus/measure.py' prints. The corpus holds 686 labels with a second line of text. Test the_corpus_is_what_convert_writes asserts 686 notes, and a per-file check against rest_of_label found a note on all 169. The earlier text misread SPIKE-17: 169 is a subset of the 686.
