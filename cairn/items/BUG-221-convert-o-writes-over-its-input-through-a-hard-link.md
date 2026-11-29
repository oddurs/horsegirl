---
id: 221
uid: a7ba87d7-1b04-4a5f-bc73-249f8188559a
title: convert -o writes over its input through a hard link
type: bug
status: doing
milestone: v0.2
assignee: Oddur Sigurdsson
claimed: 2026-11-29
created: 2026-11-29
updated: 2026-11-29
priority: p1
risk: low
surface: cli
area: cli
effort: s
related:
- 64
---

## Problem

`horsegirl convert <in> -o <out>` refuses to write over its input, but `is_input()` in `crates/horsegirl/src/main.rs` compares canonical paths. A hard link has a different path to the same file, so it passes the guard. After `ln hl.mmd hl2.mmd`, `horsegirl convert hl.mmd -o hl2.mmd` exits 0 and replaces the Mermaid source with horsegirl text.

## Proposal

On Unix, compare the device and inode numbers from `std::os::unix::fs::MetadataExt` as well as the canonical path. On other platforms, state the limit in the usage text.

## Acceptance criteria

- [ ] A CLI test makes a hard link to a Mermaid file, runs `convert <file> -o <link>`, and sees a non-zero exit and the source bytes unchanged.
- [ ] The test fails before the fix.
