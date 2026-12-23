---
id: 293
uid: cf3ebc2c-1b9d-4727-abde-cb0626d3ab66
title: A kept picture sends no link through a group that a fresh one avoids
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

- [x] The count of extra overlaps on the 20 recorded edits is in this item.
- [x] The case above has no link through a group when it keeps the earlier places, or this item says why it must.
- [x] The kept things of 0269 and 0270 move no more than before, on their own tests.

## 2026-12-23

2026-12-23. Cause: a kept order runs no pass search, and a new bend takes the mean place of its neighbours, so it can stand across a group from the start of its link. Fix: layout::order::kept puts such a bend on the side of the ends of the link. Only bends move. Criterion 1: on the 20 recorded edits, kept pictures have 1 overlap more than fresh pictures of the same union (drizzle v2: one link through two groups), before and after the fix. Criterion 2: the case is a test in tests/diff.rs. Criterion 3: stability.rs passes and 35 of 36 measures are equal; the mean area of long chains on cells goes from 1.056 to 1.057. On 17795 random pairs: overlaps 2087 to 1715, 312 pictures better, none worse. Links through a group remain in other pictures; the fix does not cover them.
