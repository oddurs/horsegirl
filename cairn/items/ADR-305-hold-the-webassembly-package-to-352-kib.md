---
id: 305
uid: 648a2305-744f-4a6d-8f8c-6acb3b01d040
title: Hold the WebAssembly package to 352 KiB
type: decision
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 286
created: 2026-12-23
updated: 2026-12-23
closed_at: 2026-12-23
priority: p2
risk: low
surface: none
area: wasm
effort: s
---

## Context

ADR-286 holds the npm package to 327,680 B (320 KiB) after gzip -9. Its "Revisit when" says: the package passes 320 KiB. The rest of v0.3 passes it. Measured on 2026-12-23 with scripts/wasm-package, or reported for the branch against its own base:

| change | package after gzip -9 (B) |
|---|---|
| main at 83a90a0e | 324,826 |
| with 0264, the matrix guides | 325,210 |
| 0294, 0295 and 0300, arrow heads on cells | +1,724 |
| BUG-297, the quadratic weight check | +878 |
| 0299, the owner of a group | +432 |
| 0261, the seed in the SVG | +1,921 |
| 0262, the playground keeps the shape | about +19,000 |

With all of them the package is about 349,000 B.

## Options and tradeoffs

- **Keep 320 KiB.** BUG-297 and later items cannot land until other code leaves the package. No such work is found. 0262 is over by about 21 KB.
- **352 KiB, 360,448 B (chosen).** About 11 KB stays free after v0.3. The first load of the playground grows by about 10 %. The load happens once.
- **336 KiB.** Holds everything except 0262.

## Decision

Raise the budget in scripts/wasm-package to 360,448 B (352 KiB). The owner can revert it: it is one number.

## Revisit when

The package passes 352 KiB.

## Acceptance criteria

- [x] scripts/wasm-package holds 360,448 B, and its comment names this decision.
- [x] scripts/wasm-package passes on main with the new budget.

## 2026-12-23

On this branch scripts/wasm-package printed: wasm-package: the package is 324826 B after gzip -9; the budget is 360448 B
