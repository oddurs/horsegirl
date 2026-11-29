---
id: 229
uid: a9691017-c200-482f-934f-5837982f26c6
title: A release moves the tag v0.<minor> so a workflow can pin the action to a minor version
type: chore
status: backlog
milestone: later
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: none
effort: s
area: release
related:
- 71
---

## Problem

The GitHub Action of item 0071 resolves only by a full release tag, such as
`uses: oddurs/horsegirl@v0.2.0`. `scripts/release-tag` pushes only
`v<version>`. A workflow that wants each patch release of v0.2 must change its
`uses:` line on every release.

## Proposal

After `scripts/release-tag` pushes `v<version>`, it also moves the tag
`v<major>.<minor>` to the same commit with a forced push. `docs/action.md`
then shows `@v0.<minor>` and states that the tag moves.

## Acceptance criteria

- [ ] A dry run of `scripts/release-tag` on a release commit for 0.2.1 names both `v0.2.1` and `v0.2`.
- [ ] A test of `scripts/release-tag` shows that `v0.2` moves from the commit of 0.2.0 to the commit of 0.2.1.
- [ ] `docs/action.md` shows the one-line use with `@v0.<minor>`.
