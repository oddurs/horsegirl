---
id: 222
uid: f0f1318d-2106-4c74-8e30-b0780d671c22
title: A command whose reader closes the pipe exits quietly
type: bug
status: backlog
milestone: later
created: 2026-11-29
updated: 2026-11-29
priority: p2
surface: cli
effort: s
area: cli
---

## Problem

`horsegirl suggest --json | head -3` prints three lines, then a panic on
standard error: `failed printing to stdout: Broken pipe (os error 32)`. Each
command that prints with `println!` panics when the reader closes the pipe
early. A script that reads the first line of an answer sees a panic message
and exit code 101.

## Proposal

Write standard output through one writer that returns the error. On a
broken pipe, the command stops and exits with no message, as `cat` and `grep`
do. Any other write error is named and exits 2.

## Acceptance criteria

- [ ] A test runs `horsegirl suggest --json` with a reader that closes after the first line, and standard error is empty.
- [ ] The exit code is not 101.
