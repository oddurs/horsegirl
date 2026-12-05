---
id: 286
uid: fb90444e-ecfe-4953-bf51-7ed1ee837c18
title: Hold the WebAssembly package to 320 KiB
type: decision
status: done
milestone: v0.3
created: 2026-12-05
updated: 2026-12-05
closed_at: 2026-12-05
priority: p1
risk: low
surface: none
effort: s
area: wasm
related:
- 274
---

## Context

ADR-274 builds the core at `opt-level = "s"` and holds the npm package to 307,200 B (300 KiB) after gzip -9. When ADR-274 was decided, the package measured 276,202 B. Its "Revisit when" says: the package passes 300 KiB.

The v0.3 solvers and lenses that merged since then used the 31 KB of space. Measured on 2026-12-05 with `scripts/wasm-package`, each branch rebased on main:

| state | package after gzip -9 (B) | change (B) |
|---|---|---|
| main at #196 (8704bc31) | 304,735 | |
| with 0216, the grid solver (#195) | 305,485 | +750 |
| with 0267, the layout seed | about 307,000 | +1,518 |
| with 0265, the storyline solver | about 307,570 | +563 |

So 0265 cannot land at 300 KiB, although it adds only 563 B. 0086 (`load` and thickness) added 25,694 B. Most of that is CSV code and float tables that the playground can never run, because `load` is E0800 in WebAssembly. That is a defect in 0086, and 0086 removes that code from the WebAssembly build. It is not a reason for a larger budget. v0.3 still holds three lenses that each add a solver or a drawing: LENS-82, LENS-83 and LENS-85.

## Options and tradeoffs

- **Keep 300 KiB.** Every v0.3 lens must first find bytes to remove in other code. No such work is planned, and the next lens is blocked until then.
- **320 KiB, 327,680 B (chosen).** About 22 KB of space for the rest of v0.3. That is about 7 % more on the first load of the playground. The load happens once, and each keystroke does not change it.
- **Go to opt-level `"z"` and keep 300 KiB.** That gives about 36 KB of space, but the drawing takes twice the time and breaks the one-frame goal of 0252 (ADR-274).

## Decision

Raise the budget in `scripts/wasm-package` to 327,680 B (320 KiB). Keep `opt-level = "s"`.

Why: the space was used for real solvers, and each one costs less than 2 KB. The one-frame keystroke counts for more than 20 KB on a load that happens once. A second item finds the code that the playground pays for and never runs, so the budget does not only grow.

## Revisit when

The package passes 320 KiB, or the size audit item finds more than 20 KB to remove.

## Acceptance criteria

- [x] `scripts/wasm-package` holds 327,680 B, and its comment names this decision and the measurements.
- [x] `scripts/wasm-package` passes on main with the new budget.

## 2026-12-05

Evidence: on this branch (main at 0de73d45 plus the change) scripts/wasm-package prints 'the package is 305485 B after gzip -9; the budget is 327680 B'. Branch sizes measured the same day: 0216 305,485 B on main; 0267 306,253 B before 0216 merged; 0265 305,298 B before 0216 merged.
