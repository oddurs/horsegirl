---
id: 207
uid: 3b7ab4c8-b810-4201-81fd-d50daf9b1230
title: describe states labels, group members and -x rules
type: feature
status: backlog
milestone: later
depends_on:
- 59
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: cli
effort: m
area: describe
---

## Problem

SPIKE-188 found three faults that leave the read-back unchanged, apart from the drawn size. In task 010, `push image` changed to `pull image` changes only the drawn size. In task 094, `Notify` moved out of the group `Services`, or both `-x` rules removed, gives the same text. An agent that reads only the read-back cannot find those faults, and the benchmark cannot seed them.

## Proposal

`describe` states the label of each drawn link, the things inside each group, and each `-x` rule. Then add intent keys for the new lines to the benchmark, and seeds that use them.

## Acceptance criteria

- [ ] The describe text of task 010 with `pull image` in place of `push image` differs from the describe text of its checker in a line other than the drawn size.
- [ ] The describe text of task 094 with `Notify` outside `Services` differs from that of its checker, and so does the text with the `-x` rules removed.
- [ ] `docs/reference.md` names each new line, and the snapshots `checkout.describe.txt` and `checkout.describe.json` hold them.
