---
id: 193
uid: f4f37191-cd59-4092-b590-3a1a82fc3d89
title: The safe fix for a Mermaid label in pipes makes a thing named after the label
type: bug
status: planned
milestone: v0.2
created: 2026-11-28
updated: 2026-11-28
priority: p0
risk: low
surface: diagnostics
effort: s
area: check
---

## Problem

`A -->|yes| B` gets N0101 with a safe fix that writes `A -> |yes| B`. That line states a link to a thing named `|yes| B`. `horsegirl fix` applies safe fixes with no question, so the file passes `check` and draws the wrong picture. `A -- yes --> B` gives the thing `A -- yes` the same way. The N0101 fix is in `syntax/parser.rs:1539-1588`. Found on 2026-11-28 while planning v0.2.

## Proposal

The N0101 fix for a pipe label writes `A -> B: yes`. For `A -- yes --> B` it writes the same. When the label cannot be a bare label, the fix quotes it.

## Acceptance criteria

- [ ] `fix` on `A -->|yes| B` writes `A -> B: yes`, and the result checks clean. A test in `crates/horsegirl-core/tests/check.rs` holds this.
- [ ] `fix` on `A -- yes --> B` writes `A -> B: yes`. The same test holds it.
- [ ] No safe fix in the fix tests makes a thing whose name holds `|`. A property test over the Mermaid corpus holds this.
