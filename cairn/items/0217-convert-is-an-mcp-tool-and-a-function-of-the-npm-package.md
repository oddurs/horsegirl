---
id: 217
uid: 59047276-0f34-4f39-8ee8-26d6d18ebec0
title: convert is an MCP tool and a function of the npm package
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
---

## Problem

`horsegirl_core::mermaid::convert` exists in the core since 0064, but only the command line calls it. An agent in an MCP client and a page that uses the npm package cannot convert a Mermaid flowchart.

## Proposal

Add a `convert` MCP tool that takes `source` and returns the horsegirl text and the warnings, as `check` returns diagnostics. Export `convert` from `crates/horsegirl-wasm` with the same result. Both give the same bytes as `horsegirl convert`.

## Acceptance criteria

- [ ] The MCP tool `convert` returns the text of `horsegirl convert` and its warnings for `corpus/flowcharts/0001.mmd`. A test in `crates/horsegirl/tests/mcp.rs` holds this.
- [ ] The npm package exports `convert`, and its output equals the native command for every file in `corpus/flowcharts`. A test in `crates/horsegirl-wasm/test` holds this.
- [ ] `docs/mcp.md` and the package README state the new tool and function.
