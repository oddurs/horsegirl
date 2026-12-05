---
id: 287
uid: 89d386f1-bdb0-4a97-9829-70659ff382e1
title: The WebAssembly package drops the code that the playground never runs
type: chore
status: backlog
milestone: v0.3
depends_on:
- 286
created: 2026-12-05
updated: 2026-12-05
priority: p2
risk: low
surface: none
effort: m
area: wasm
related:
- 274
---

## Problem

The npm package is near its budget (see the decision this depends on). Some of its code can never run in WebAssembly, because the host reads no file there. Examples: `verify` (a `BTreeMap<String, verify::Found>` appears in the WebAssembly build), and parts of `load`. Each lens that lands makes the package larger, so the budget must not be the only control.

## Proposal

Build the package with names kept:

    CARGO_PROFILE_WASM_STRIP=none CARGO_PROFILE_WASM_DEBUG=0 cargo build --locked -p horsegirl-wasm --target wasm32-unknown-unknown --profile wasm

List the largest functions and the data section. For each module that the playground cannot reach, move it behind one `cfg(not(target_arch = "wasm32"))` seam, or into the CLI crate. Remove code from no path that the playground can reach. Every SVG must stay byte-identical.

## Acceptance criteria

- [ ] A note on this item lists the 20 largest functions and the size of the data section before and after, from the build above.
- [ ] Each module that moves out of the WebAssembly build is named in the note, with the reason that the playground cannot reach it.
- [ ] `node --test crates/horsegirl-wasm/test/*.test.mjs` passes, so every corpus file still gives the SVG of the command.
- [ ] `scripts/wasm-package` prints a smaller package than before. The note records both numbers.
