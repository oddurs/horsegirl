---
id: 287
uid: 89d386f1-bdb0-4a97-9829-70659ff382e1
title: The WebAssembly package drops the code that the playground never runs
type: chore
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 286
created: 2026-12-05
updated: 2026-12-23
closed_at: 2026-12-23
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

- [x] A note on this item lists the 20 largest functions and the size of the data section before and after, from the build above.
- [x] Each module that moves out of the WebAssembly build is named in the note, with the reason that the playground cannot reach it.
- [x] `node --test crates/horsegirl-wasm/test/*.test.mjs` passes, so every corpus file still gives the SVG of the command.
- [x] `scripts/wasm-package` prints a smaller package than before. The note records both numbers.

## 2026-12-23

Before, on main at e6f055f2: code 775,583 B, data section 98,692 B, 917 functions. The 20 largest, in bytes: 41914 ::layout::draw;38148 ::check::of_model;30999 ::lens::draw_in;30287 ::describe::describe;21981 ::layout::order::order;17455 ::layout::lay_out;16921 ::layout::radial::layout;16873 ::syntax::parser::Parser>::fact;13887 ::layout::route::lay_corridor;12243 ::svg::draw_with;9384 ::scene::build_in;9080 ::describe::Description>::text;8879 ::layout::route::route::{closure#1};8033 ::picture::texts;7875 core::slice::sort::unstable::quicksort::quicksort::<(usize,;7623 ::model::Lowering>::lines;7483 ::layout::order::arrange;7392 describe;6890 ::syntax::parse;6489 ::syntax::parser::Parser>::lines;

## 2026-12-23

After: code 633503 B, data section 99372 B, 777 functions. The 20 largest, in bytes: 42386 ::layout::draw;38148 ::check::of_model;31292 ::lens::draw_in;30495 ::describe::describe;22516 ::layout::order::order;17751 ::layout::radial::layout;17639 ::layout::lay_out;16873 ::syntax::parser::Parser>::fact;15269 ::layout::route::lay_corridor;12478 ::svg::draw_with;9584 ::scene::build_in;9080 ::describe::Description>::text;8879 ::layout::route::route::{closure#1};8033 ::picture::texts;7881 ::layout::order::arrange;7875 core::slice::sort::unstable::quicksort::quicksort::<(usize,;7623 ::model::Lowering>::lines;7392 describe;7127 ::syntax::parse;6815 ::syntax::parser::Parser>::lines;

## 2026-12-23

No module moved out of the WebAssembly build. The linker already drops what no export reaches: the build with names has no function of verify, mermaid or suggest except suggest::draws_story, which the check calls, and of data only `join` and `table::number`, which an export reaches. The waste was in reachable code. Each sort_by call makes its own copy of the sort of the standard library, 2.5 to 6 KB: 235 functions and 188,799 B, a quarter of the code. crate::sort now shares one copy in WebAssembly. Other targets keep the sort of the standard library.

## 2026-12-23

scripts/wasm-package: 324,185 B before, 282,797 B after. draw, check, fix, describe and the text picture of all 250 .horse files give the same bytes in both builds. Drawing the 250 files takes 170 ms against 160 ms, the 10 largest 26 ms against 24 ms (median of 15 in Node 24). ADR-286 asked to look again at the budget when this item finds more than 20 KB. The budget stays, because the rest of v0.3 needs the room.
