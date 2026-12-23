---
id: 301
uid: b40dbb5c-e3b3-43de-b651-796799158a62
title: scripts/action-draw fails on some directory and file names
type: bug
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-12-23
updated: 2026-12-23
closed_at: 2026-12-23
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

- [x] A run on a source directory whose name starts with `-` draws its files.
- [x] A run on a file with such a character in its name ends with a clear result: a picture that uploads, or an error that names the file.
- [x] A test covers both cases.

## 2026-12-23

tests/action.sh passes with the change. Without the change in scripts/action-draw it fails on the directory case. A file or directory name with one of " : < > | * ? is an error that names the file; the other files still draw. No run of the Action has uploaded such a name, so the refusal rests on the documentation of actions/upload-artifact.
