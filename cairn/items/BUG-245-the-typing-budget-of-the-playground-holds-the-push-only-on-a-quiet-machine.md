---
id: 245
uid: a51e9b49-8bbd-4e45-b2c9-457f7c25382c
title: The typing budget of the playground holds the push only on a quiet machine
type: bug
status: done
milestone: v0.2
created: 2026-11-30
updated: 2026-11-30
closed_at: 2026-11-30
priority: p2
risk: low
surface: none
effort: s
area: site
related:
- 68
- 233
---

## Problem

`site/scripts/check-playground.mjs` fails when the median drawing of 50 keystrokes into `corpus/horse/0208.horse` takes 16 ms or more, or the slowest takes 50 ms or more. `scripts/task build` runs it, so the pre-push check runs it on the machine of the person who pushes. On a machine with 10 cores and a load average of 21, the same commit of 0068 measured a median of 33.6 ms and a maximum of 98.2 ms, and the push failed. With a load below 6, it measured a median of 12.5 ms. CI measured 14.5 ms. So a push can fail for a reason that the change did not cause.

## Proposal

Keep the budget as a gate in CI, where criterion 1 of 0068 asks for it. In a local run, print the measurement and fail only past a far bound that a real regression still crosses, for example a median of 100 ms. Choose the mode with one environment variable that `.github/workflows/ci.yml` sets.

## Acceptance criteria

- [x] The pre-push check passes on a commit that CI passes, while 10 other test processes run on the machine.
- [x] The CI check job still fails when the median drawing is 16 ms or more.

## 2026-11-30

Criterion 1: on 2026-11-30 at a load average of 19.5, scripts/task check on dee5174 failed only on the strict budget (median 26.8 ms, max 84.5 ms). With the local bound of 100 ms and 400 ms, those numbers pass, and the full check on the change exited 0 at a load average of 11 (median 13.4 ms, max 20.3 ms). Criterion 2: .github/workflows/ci.yml sets HORSEGIRL_TIMING=strict on the step that runs scripts/task check, and the strict path is the code that failed the 26.8 ms run.
