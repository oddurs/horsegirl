---
id: 247
uid: 677099b8-88b2-4450-91f0-08bc35a46b46
title: The linear-time lowering test holds under a loaded machine
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-30
updated: 2026-11-30
closed_at: 2026-11-30
priority: p2
risk: low
surface: none
effort: s
area: model
related:
- 233
---

### Problem

`a_long_line_of_names_lowers_in_linear_time` in `crates/horsegirl-core/tests/model.rs` measures `lower` with `std::time::Instant` and fails when it takes 5 seconds or more. The tests run as a debug build. BUG-233 found that a fixed wall-clock limit fails on a busy machine for a reason that the change under test did not cause.

### Proposal

Use the bound of BUG-233 in `tests/syntax.rs`: lower the fan at a quarter of its size four times, lower it at full size once, and fail when the one large run takes twice as long as the four small runs or more. Keep the 5-second limit only as a far bound.

### Acceptance criteria

- [x] The linear-time lowering test passes while 10 other test processes run on the machine at the same time.
- [x] A lowering made quadratic on purpose for the check fails the test.

## 2026-11-30

Criterion 1: ran the built test binary 5 times with 10 busy-loop processes on a 10-core machine; 5 of 5 passed (1.05 to 1.54 s). Criterion 2: a temporary linear scan over links in the link-adding function of src/model.rs made the test fail in all 30 rounds (full fan 1.67 s against 0.45 s for four small fans). The scan is removed; src/model.rs is unchanged.

## 2026-11-30

Review of #177: one holding round of 30 passes the test, and under 40 busy loops a quadratic lowering gave ratios down to 2.1, near the limit of 2. The lead kept the fastest-round design: a true quadratic sits near 4, and the fastest of several rounds is what resists load. If a quadratic ever passes, require 3 holding rounds, here and in tests/syntax.rs (BUG-233). The wasm gate comment also needs the true reason: wasm32-wasip1 has a clock.
