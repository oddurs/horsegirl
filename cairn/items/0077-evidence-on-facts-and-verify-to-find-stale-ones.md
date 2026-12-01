---
id: 77
uid: d45db747-e735-49be-bff8-2bb424b5dcf4
title: Evidence on facts, and verify to find stale ones
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 25
- 37
created: 2026-11-25
updated: 2026-12-01
closed_at: 2026-12-01
priority: p0
risk: medium
surface: language
effort: m
area: check
track:
- agent-loop
- language
---

## Problem

A diagram written from code goes stale in silence.

## Proposal

Parse `@ path:line` at the end of a fact as its evidence. `horsegirl verify` reads each cited file and reports a fact whose line no longer mentions either end of the link, or whose file is gone.

## Acceptance criteria

- [x] A moved file gives a diagnostic with the old path.
- [x] `verify` reads only paths inside the repository root.
- [x] Facts with evidence draw solid, and guesses draw dashed, in every lens.

## 2026-12-01

Built: Link::evidence and Rule::evidence in the model; core verify::verify(source, read) with the host reading files; horsegirl verify [--root DIR] [--json] FILE; E0700 (file gone, names the old path), E0701 (path outside the root: absolute, .. part, or symlink out; never read), E0702 (line past end or 0), E0703 (line names neither end). E0702/E0703 carry a suggested fix to the nearest line that names both ends. Scene Shape::guess and SVG class 'link guess' with stroke-dasharray 3 3. Semantics recorded in ADR-258. Not done here: MCP verify tool (0259), dashed guesses in draw --to text (0260), verify of citations on name or fact lines (kept by the tree, not verified).

## 2026-12-01

Benchmark: the card, parser and formatter did not change, so no live run was needed and none was possible (HORSEGIRL_BENCH_M1..M3 are not set here). horsegirl-bench score on bench/runs m1, m2, m3, hand, story, show-clauses gives byte-identical reports before and after: m1 91/91/82 and 71 of 86; m2 95/95/92 and 79 of 86; m3 100/100/98 and 85 of 86.

## 2026-12-01

Criterion 1 evidence: tests verify::a_moved_file_gives_e0700_with_the_old_path and cli verify::a_moved_file_exits_1_and_names_the_old_path pass (file moved from src/repo.rs to src/store/repo.rs; E0700 message says cites `src/repo.rs`).

## 2026-12-01

Criterion 2 evidence: verify::a_path_outside_the_root_is_never_read (absolute, .., C:\, backslash .. paths: host is never asked), verify::a_path_that_the_host_finds_outside_gives_e0701, cli verify::a_path_outside_the_root_is_not_read and cli verify::a_symbolic_link_out_of_the_root_is_not_read pass.

## 2026-12-01

Criterion 3 evidence: svg::a_guess_draws_dashed_and_a_cited_link_solid_in_every_lens passes for flow, sequence and lanes (the three lenses this version draws): the cited link has class 'link', the guess has 'link guess' with stroke-dasharray 3 3. The text backend is not a lens and still draws a guess solid; filed as 0260.

## 2026-12-01

Review fixes: only a regular file of at most 8 MiB is read (a FIFO hung verify before; test kills it after 10 s); I/O errors map to fixed words (no file is there / permission is denied / it is not a file / the file cannot be read); a symlink out of the root is E0701 even when its target is gone; --root must be a folder; E0702 quotes the line number as written, so wasm32 and native agree on overflow; a fanned line gives one E0702, with no fix when its links want different lines. Accepted with no change: one-letter name leniency (ADR-258), no full casefold (Straße vs STRASSE), time-of-check to time-of-use between canonicalize and read, inside() refuses a path whose second character is ':' such as a:b/c.rs.

## 2026-12-01

Second review: a missing path is now resolved part by part against the real folder (settle), following each symbolic link, broken or not, up to 40 hops. So a chain that ends outside, a .. in a target, and an alias of the root are judged as the disk reads them. The file type is checked before the open (opening a FIFO blocks) and again on the open handle; a swap to a FIFO between the two still blocks, and a fix needs O_NONBLOCK from libc, a new dependency.
