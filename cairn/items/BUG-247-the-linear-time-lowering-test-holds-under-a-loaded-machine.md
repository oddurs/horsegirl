---
id: 247
uid: 677099b8-88b2-4450-91f0-08bc35a46b46
title: The linear-time lowering test holds under a loaded machine
type: bug
status: backlog
milestone: v0.2
created: 2026-11-30
updated: 2026-11-30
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

- [ ] The linear-time lowering test passes while 10 other test processes run on the machine at the same time.
- [ ] A lowering made quadratic on purpose for the check fails the test.
