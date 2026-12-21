---
id: 275
uid: b696feec-4d48-4dfa-8024-e7b64ae4910b
title: land finishes after a rebase conflict it asked to resolve
type: bug
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-12-01
updated: 2026-12-21
closed_at: 2026-12-21
priority: p2
risk: low
surface: none
effort: s
area: workflow
---

## What happens

`scripts/agent land` rebases the branch onto the default branch. On a
conflict it stops and says: resolve it, run `git rebase --continue`, then
run this command again. The rerun then refuses with "origin/<branch> has
commits that this worktree lacks", because the branch on the remote still
holds the commits from before the rebase, and the guard asks that the
remote branch be an ancestor of HEAD. So `land` cannot finish the flow that
it prescribes. Found while landing #187, #188 and #189 in v0.3: each one
conflicted in `CHANGELOG.md`, where every change adds a line under
Unreleased.

## What should happen

After a rebase that `land` started, the rerun pushes the rebased branch with
`--force-with-lease` against the remote branch as it was when `land` first
read it, and the guard still refuses commits that no run of `land` has seen.
One way: record the remote commit in `.git` before the rebase, and accept a
remote that equals it.

## Reproduction

1. Open two pull requests that both add a line under Unreleased in
   `CHANGELOG.md`, and merge one.
2. Run `scripts/agent land` on the other. It stops on the conflict.
3. Resolve, `git rebase --continue`, and run `scripts/agent land` again.

## Acceptance criteria

- [x] tests/agent.sh runs the reproduction above in a scratch repository, and the second `land` pushes and merges.
- [x] tests/agent.sh shows that `land` still refuses when another clone pushed a commit to the branch between the two runs.
