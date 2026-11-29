---
id: 138
uid: 91b31eb1-cca9-4296-9062-59541794218d
title: fmt writes a file in place
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: low
surface: cli
area: cli
effort: s
related:
- 29
- 37
---

## Problem

`horsegirl fmt` prints to standard output. An agent that formats a file must redirect the output to a temporary file and move it back. A redirect to the file itself empties it.

## Proposal

Add `fmt --write FILE`. It replaces the file only when the text changes, and it leaves a file with an error untouched.

## Acceptance criteria

- [x] `fmt --write` of a formatted file does not touch the file.
- [x] `fmt --write` of an unformatted file replaces it with the output of `fmt`.
- [x] `fmt --write` of a file with an error leaves the file as it was and exits 1.

## 2026-11-26

Triage: v0.2 at p1. An agent that runs fmt today must redirect the output and move the file.

## 2026-11-28

scripts/task check passed. cli tests fmt::write_leaves_a_formatted_file_untouched (file bytes and modified time unchanged), write_replaces_an_unformatted_file_with_the_fmt_output, write_leaves_a_file_with_an_error_as_it_was_and_exits_1 (exit 1, error[E0006] on stderr, file as it was) all PASS.
