---
id: 241
uid: 8c31dedd-e024-469d-b8f6-5b89d97afa79
title: Many steps that leave one lanes box stay apart as lines
type: bug
status: backlog
milestone: later
depends_on:
- 58
created: 2026-11-29
updated: 2026-11-30
priority: p2
risk: low
surface: svg
effort: s
area: layout
related:
- 58
---

## Problem

LENS-58 gives each step that leaves one lanes box a height of its own (`fans` in `crates/horsegirl-core/src/layout/route.rs`). The heights are `Spacing::bend_gap` apart, but stay `Spacing::close` inside the box, so the distance shrinks as the fan grows. A box of 36 px holds 28 px of heights. A fan of nine steps from one box (`A -> B` nine times, A and B in two lanes) leaves at heights 3.5 px apart, which is under `Spacing::close` (4 px), the distance at which two lines read as one. `overlap::overlaps` finds nothing, but the nine lines read as a block with webshot.

## Proposal

Grow a lanes box that starts more than seven steps, so that its heights stay at least `Spacing::close` apart, or route the extra steps from the bottom side of the box.

## Acceptance criteria

- [ ] A lanes picture of `A -> B` nine times, with A and B in two lanes, has every two start heights of the nine steps at least `Spacing::close` apart. A test holds this.
- [ ] The picture gives `overlap::overlaps(&scene) == []`, and it is looked at with webshot.

## 2026-11-29

PR #163 (LENS-58 fix round 1) adds layout::fan_room: a lanes box grows so its fan heights stay a label step apart (at least bend_gap, 12 px). A -> B nine times now leaves A at heights 12 px apart with 0 overlaps (looked at with webshot). Criterion 1 may already hold after #163 merges; it still needs its test.

## 2026-11-30

Lead review of PR #163: fan_room (crates/horsegirl-core/src/layout.rs) already removes this fault. A -> B nine times leaves A at heights 12 px apart with 0 overlaps. After #163 merges, add the test of criterion 1 and close this item, or close it with that evidence.
