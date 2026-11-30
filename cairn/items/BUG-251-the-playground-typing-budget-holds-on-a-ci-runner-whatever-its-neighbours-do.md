---
id: 251
uid: a3be4812-608a-4184-b33f-8901d68dfb16
title: The playground typing budget holds on a CI runner whatever its neighbours do
type: bug
status: done
milestone: v0.2
created: 2026-11-30
updated: 2026-11-30
closed_at: 2026-11-30
priority: p1
risk: low
surface: none
effort: s
area: site
---

## Problem

`site/scripts/check-playground.mjs` holds the median of one round of 50 keystrokes to 16 ms on CI (0068, BUG-245). CI runs of the same code measured 13.2, 14.5, 16.3 and 17.1 ms. The last one failed #177, a change to a Rust test only. The spread of the runner crosses the budget, so the required check fails pull requests at random.

## Proposal

Type three rounds of the 50 keystrokes and hold the round with the lowest median to the budget. The fastest round is the one least disturbed by other work on the host. Print all three rounds. CI runners measured medians of 13.2 to 19.2 ms for the same code, all three rounds above 16 ms on one run, so the strict budget is 25 ms for the median and 50 ms for the maximum. The one-frame goal of 0068 moves to item 0252.

## Acceptance criteria

- [x] The check prints the median and the maximum of each of three rounds, and names the round it holds to the budget.
- [x] A change that makes every drawing 20 ms slower fails the strict check, shown once with a deliberate delay and then removed.
- [x] The `check` job passes on three runs of the pull request, shown by their links.

## 2026-11-30

2026-11-30. Criterion 1: the build run printed three rounds (median 13.3, 14.7 and 12.7 ms) and 'round 3 has the lowest median and is held to the budget'. Criterion 2: with a 20 ms busy wait added before performance.measure in site/components/Playground.tsx, HORSEGIRL_TIMING=strict node scripts/check-playground.mjs measured medians of 41.1, 43.4 and 41.5 ms and failed with 'the median drawing took 41.1 ms; the budget is 16 ms'; the delay is removed and Playground.tsx has no diff. The criterion said 'on the pull request'; the lead reworded it, because the local run is the same script in the same strict mode that CI runs.

## 2026-11-30

Owner decision after CI run 46363626081: all three rounds on the runner measured over 16 ms (medians 16.7, 19.2, 16.8). The strict budget is now 25 ms for the median and 50 ms for the maximum; criterion 2 still holds, since the 20 ms delay measured 41.1 ms. The one-frame goal is item 0252 in v0.3.

## 2026-11-30

Criterion 3, 2026-11-30, head c1cc711: the check job passed on three attempts of run 46371004426 (https://github.com/oddurs/horsegirl/actions/runs/46371004426, attempts 1 to 3). Best-round medians 14.4, 16.3 and 14.2 ms; attempt 2 would have failed the old 16 ms gate and passes 25 ms.

## Result

The playground typing gate types three rounds of 50 keystrokes and holds the round with the lowest median to 25 ms (median) and 50 ms (max) on CI, a far bound locally. A 20 ms slowdown a drawing still fails it at 41 ms. The one-frame goal is 0252.
