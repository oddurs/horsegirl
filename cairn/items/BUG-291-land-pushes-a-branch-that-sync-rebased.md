---
id: 291
uid: e14a6eaa-17ee-403a-a362-200a9266e2a5
title: land pushes a branch that sync rebased
type: bug
status: backlog
milestone: later
created: 2026-12-22
updated: 2026-12-22
priority: p2
risk: low
surface: none
area: workflow
effort: s
---

## Problem

`scripts/agent sync` rebases the branch and says to push it with `scripts/agent land`. When the branch was pushed before, the remote head is not an ancestor of the rebased branch, so `land` refuses with "has commits that this worktree lacks". `land` keeps a record of the remote head for its own rebase (BUG-275), and `sync` writes none.

## Proposal

`sync` writes the same record as `land` before it rebases, after the same check that the worktree has every remote commit.

## Acceptance criteria

- [ ] In `tests/agent.sh`, a pushed branch goes through `sync` and then `land` with no error, and the remote holds the rebased branch.
- [ ] `land` still refuses when another clone pushed to the branch after `sync`. The same test holds this.
