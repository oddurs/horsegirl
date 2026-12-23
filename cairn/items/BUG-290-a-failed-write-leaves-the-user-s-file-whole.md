---
id: 290
uid: 0f36106f-f778-4d4b-bde7-ff8acb903ca2
title: A failed write leaves the user's file whole
type: bug
status: backlog
milestone: later
created: 2026-12-22
updated: 2026-12-22
priority: p2
risk: low
surface: cli
area: cli
effort: s
---

## Problem

`fix`, `fmt`, `add` and `import` write with `std::fs::write`, which empties the file first. When the write fails, the rest of the file is gone. Reproduced with a file size limit: `import cargo --into` cut a file of 63,786 bytes to 8,192 bytes and exited 2.

## Proposal

Write to a temporary file in the same directory, then rename it over the file. Keep the permissions of the file, and write through a symbolic link to its target. One function serves every command that writes a file in place.

## Acceptance criteria

- [ ] A write that fails part of the way leaves the bytes of the file as they were, and the command exits 2. A test holds this for `fmt` and `import`.
- [ ] A file that is a symbolic link stays one, and a file keeps its permissions. A test holds both on Linux and macOS.
