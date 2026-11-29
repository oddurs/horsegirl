---
id: 183
uid: a77acb78-bafa-40e2-9dd4-d7f0701fe543
title: A push survives a pre-push check that outlasts the idle SSH connection
type: chore
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-28
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: low
surface: none
effort: s
area: workflow
---

## Problem

The pre-push hook runs `scripts/task check`. On a loaded machine that takes more than 10 minutes. GitHub drops the idle SSH connection meanwhile. Then `scripts/agent pr` and `scripts/agent land` end with no branch pushed and no clear error. This happened in BUG-161 and in two backlog pull requests on 2026-11-27. The workaround today is to export `GIT_SSH_COMMAND="ssh -o ServerAliveInterval=15 -o ServerAliveCountMax=40"` by hand.

## Proposal

In `scripts/agent`, set the keepalive options for the two pushes (lines near `push --quiet -u origin` and `push --quiet --force-with-lease`) when `GIT_SSH_COMMAND` is not set already. After each push, compare `git ls-remote origin <branch>` with the local head. When they differ, fail with a message that names the branch and both commits.

## Acceptance criteria

- [x] With `GIT_SSH_COMMAND` unset, `scripts/agent pr` pushes with `ServerAliveInterval=15`, shown by a test that replaces `ssh` with a stub that records its arguments.
- [x] A value of `GIT_SSH_COMMAND` that the caller sets is kept unchanged, shown by the same test.
- [x] When the remote head differs from the local head after a push, `scripts/agent` exits non-zero and the message names both commits, shown by a test with a bare origin.

## 2026-11-28

Ran sh tests/agent.sh: prints ok. With the old scripts/agent the same test fails with 'the push set no keepalive'. scripts/task check passed.
