---
id: 223
uid: b35a722d-ebd8-4e7c-bb62-27e66c427ad5
title: The MCP draw tool and the npm package write Mermaid
type: feature
status: backlog
milestone: later
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: mcp
effort: s
area: interop
related:
- 65
---

## Problem

`horsegirl draw --to mermaid` writes a Mermaid block since 0065, through `horsegirl_core::mermaid::blocks`. Only the command line calls it. An agent in an MCP client and a page that uses the npm package cannot get the Mermaid text of a file.

## Proposal

Give the MCP `draw` tool an optional `to` argument, `svg` (the default) or `mermaid`. With `mermaid`, return the text of each block and the `W0602` warnings as diagnostics. Export the same from `crates/horsegirl-wasm`. Both give the same bytes as `horsegirl draw --to mermaid -o -`.

## Acceptance criteria

- [ ] The MCP `draw` tool with `to: "mermaid"` returns the text of `horsegirl draw --to mermaid -o - examples/checkout.horse` and its `W0602` warnings. A test in `crates/horsegirl/tests/mcp.rs` holds this.
- [ ] The npm package returns the same text for every file of `corpus/horse`. A test in `crates/horsegirl-wasm/test` holds this.
- [ ] `docs/mcp.md` and the package README state the argument.
