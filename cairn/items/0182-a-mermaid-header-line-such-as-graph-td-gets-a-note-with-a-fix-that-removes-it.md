---
id: 182
uid: 2219a186-81fa-4f45-ba7e-62fb97c753b5
title: A Mermaid header line such as graph TD gets a note with a fix that removes it
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-27
updated: 2026-11-29
closed_at: 2026-11-29
priority: p2
risk: low
surface: diagnostics
effort: s
area: check
related:
- 142
- 64
---

## Problem

A file pasted from Mermaid often starts with `graph TD` or `flowchart LR`. horsegirl reads that line as a thing named `graph TD`, and `check` gives W0107: the thing stands alone. The message tells the author to link the thing, which is the wrong advice. Seen with the v0.1.0 release binary.

## Proposal

Read a first line that is `graph` or `flowchart` with an optional direction (`TD`, `TB`, `BT`, `LR`, `RL`) as a Mermaid habit. Give the note N0101 with a safe fix that removes the line, and no W0107.

## Acceptance criteria

- [x] `graph TD`, `flowchart LR` and `graph` alone on the first line give N0101 with a safe fix that deletes the line, and no W0107.
- [x] A thing named `graph TD` on a later line, or in quotes, stays a thing.
- [x] `fix` on a pasted Mermaid flowchart with a header leaves no header line.

## 2026-11-28

For criterion 3, copy corpus/flowcharts/0001.mmd into the tests as the fixture. The summary of N0101 in codes.rs must name the header, so the generated catalogue changes.

## 2026-11-29

scripts/task check passed. New tests in crates/horsegirl-core/tests/syntax.rs: a_mermaid_header_gets_a_note_whose_fix_removes_the_line (graph TD, flowchart LR, graph, graph TD;), a_header_word_later_or_in_quotes_stays_a_thing, fix_leaves_no_header_on_a_pasted_flowchart (corpus/flowcharts/0001.mmd). By hand: horsegirl check on 'graph TD', 'flowchart LR', 'graph' each printed one N0101 note with a safe fix and 0 warnings; horsegirl fix on the corpus file removed the 'flowchart TB' line. Bench hand report blessed for the new N0101 summary.

## 2026-11-29

Fix round 1: header is one Comment token; fmt keeps 'graph TD' whole and is a fixed point; a quoted header word keeps its quotes in fmt and in the N0101 unquote check. scripts/task check passed; new tests in crates/horsegirl-core/tests/syntax.rs pass.
