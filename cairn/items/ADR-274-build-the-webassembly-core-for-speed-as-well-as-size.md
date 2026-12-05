---
id: 274
uid: 4e77fc02-2263-40a6-ac55-11ce6d258be9
title: Build the WebAssembly core for speed as well as size
type: decision
status: done
milestone: v0.3
created: 2026-12-01
updated: 2026-12-01
closed_at: 2026-12-01
priority: p2
risk: low
surface: none
area: wasm
effort: s
related:
- 252
---

## Context

Item 0252 wants each keystroke in the playground to redraw in one frame, 16 ms, on a CI runner. A profile of one keystroke into `corpus/horse/0208.horse` shows that the WebAssembly core takes most of the time. React, the SVG swap and the JSON answer take about 2 ms.

`[profile.wasm]` in `Cargo.toml` built the core at `opt-level = "z"`, the smallest code. `scripts/wasm-package` held the package to 256 KiB after gzip. At `"z"` the package measured 239,713 B, so 22 KB of the budget was left.

Measured on 2026-12-01, CPU time of one `draw` call in Node, the mean of 500 calls on the 50 sources that the typing check makes. The machine had 10 cores and a load average of 11 to 30, so the numbers are CPU time and not wall time.

| opt-level | draw (ms) | check (ms) | horsegirl.wasm after gzip -9 (B) |
|---|---|---|---|
| z | 14.7 | 3.9 | 238,068 |
| s | 7.7 | 1.3 | 274,557 |
| 2 | 6.0 to 6.6 | 1.1 to 1.3 | 310,981 |
| 3 | 5.9 to 6.8 | 1.0 to 1.2 | 323,402 |

Every corpus file gives the same SVG bytes at `"s"` as the command gives (`node --test crates/horsegirl-wasm/test/*.test.mjs`, 14 pass).

## Options and tradeoffs

- **Keep `"z"`.** The package stays small. The core keeps half the speed it can have, and the one-frame goal needs work in the core instead: the read-back in the `desc` element of each SVG, mostly its count of overlaps, took 3.1 to 3.4 ms of about 9 ms of CPU in a native drawing at `"z"`.
- **`"s"` and a budget of 300 KiB (chosen).** The drawing takes half the time. The package grows by 36,489 B after gzip, 15 %.
- **`"2"` or `"3"`.** A further 15 to 20 % of speed for 36 to 49 KB more than `"s"`.

## Decision

Build the package at `opt-level = "s"`, and raise the budget in `scripts/wasm-package` to 307,200 B (300 KiB). The package measures 276,202 B, so 31 KB is left for growth.

Why: the playground draws on every keystroke and loads the package once. Half the time on each keystroke is worth 36 KB on the first load. `"s"` gives most of the speed of `"3"` for less than half its extra bytes.

## Revisit when

The package passes 300 KiB, or the core gets a fast path that makes `"z"` fast enough for one frame.

## Acceptance criteria

- [x] The choice, its evidence and its consequences are recorded.
- [x] `Cargo.toml` and `scripts/wasm-package` hold the choice, and each names its evidence.

## Result

The npm package builds at opt-level=s with a budget of 300 KiB: draw() takes half the CPU of opt-level=z for 36 KB more after gzip (0252).
