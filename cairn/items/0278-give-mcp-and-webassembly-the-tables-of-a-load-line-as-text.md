---
id: 278
uid: 1630efaf-c8c6-4d27-959f-80917ae8f890
title: Give MCP and WebAssembly the tables of a load line as text
type: feature
status: backlog
milestone: later
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: low
surface: mcp
area: mcp
effort: s
related:
- 86
- 277
---

## Problem

The MCP server and the WebAssembly package read no file, so a `load` line there is `E0800` (ADR-277). An agent through MCP cannot check or draw a file that loads a table.

## Proposal

Let `check`, `draw` and `describe` take the tables as text, as `{ "files": { "data/calls.csv": "..." } }`, and pass them to `data::check` and `picture::pictures_with`.

## Acceptance criteria

- [ ] The MCP `draw` tool and the WebAssembly `draw` give the same bytes as `horsegirl draw` for the reference file with `examples/checkout.calls.csv`.
- [ ] A path that the call does not give is `E0800`, with a message that says to give it.
