---
id: 293
uid: cf3ebc2c-1b9d-4727-abde-cb0626d3ab66
title: A kept picture sends no link through a group that a fresh one avoids
type: bug
status: backlog
milestone: v0.3
created: 2026-12-23
updated: 2026-12-23
priority: p2
risk: low
surface: none
area: layout
effort: m
---

## Problem

A flow that keeps the places of an earlier picture can send a link through a
group, or put a label on a shared line, where a fresh picture does not.
`horsegirl diff` always keeps the earlier places, so a reader sees it there.

On random pairs of small files (seeds 7801 and 7802, 11,216 pairs), 597 of the
flow pictures of a diff had more overlaps than a fresh picture of the same
union: 278 of `show flow`, 77 at depth 1 and 242 at depth 2. The random files
are denser than real ones. The 20 recorded edits were not counted.

One case. BEFORE:

```
H -> a
K { c, c }
H { owner: Two }
c -> K: l0
c { tier: t1 }
"x & <y>" -> c
```

AFTER:

```
H { e, a }
a -> K
show flow at depth 2
```

The link from `x & <y>` to `c` goes through the group `H`.

## Acceptance criteria

- [ ] The count of extra overlaps on the 20 recorded edits is in this item.
- [ ] The case above has no link through a group when it keeps the earlier places, or this item says why it must.
- [ ] The kept things of 0269 and 0270 move no more than before, on their own tests.
