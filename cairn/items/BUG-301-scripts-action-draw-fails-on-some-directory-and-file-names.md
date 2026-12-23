---
id: 301
uid: b40dbb5c-e3b3-43de-b651-796799158a62
title: scripts/action-draw fails on some directory and file names
type: bug
status: doing
milestone: v0.3
assignee: Oddur Sigurdsson
claimed: 2026-12-23
created: 2026-12-23
updated: 2026-12-23
priority: p2
risk: low
surface: none
area: release
effort: s
---

## Problem

`scripts/action-draw` is the work of the GitHub Action in `action.yml`. It has two faults with names.

- A source directory whose name starts with `-` fails. The script gives the name to `find` as its first argument, and `find` reads it as an option.
- A source file whose name holds one of `" : < > | * ?` gives a picture with the same character in its name. `actions/upload-artifact` documents that it refuses such a file name, so the upload step would fail. This fault comes from that documentation and from the script; no run has shown it.

## Acceptance criteria

- [ ] A run on a source directory whose name starts with `-` draws its files.
- [ ] A run on a file with such a character in its name ends with a clear result: a picture that uploads, or an error that names the file.
- [ ] A test covers both cases.
