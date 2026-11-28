---
id: 69
uid: 758a1fbd-b61a-4a2c-afa6-5f962bcde4e5
title: MCP tools for describe, suggest, query and add
type: feature
status: planned
milestone: v0.2
depends_on:
- 38
- 59
- 60
- 61
- 62
- 138
created: 2026-11-25
updated: 2026-11-28
priority: p0
risk: low
surface: mcp
effort: m
area: mcp
track:
- agent-loop
---

## Problem

The MCP server has four tools. The agent loop needs the read-back and the append.

## Proposal

Add `describe`, `suggest`, `query` and `add` as MCP tools.

Add `fmt` as well. A tool takes the text of a file, not a path (`mcp.rs:4-7`), so `add` returns the new source.

## Acceptance criteria

- [ ] `crates/horsegirl/tests/golden/tools.json` lists 9 tools, and the test that lists them passes.
- [ ] A test in `crates/horsegirl/tests/mcp.rs` runs spec, check, fix, add, describe and draw on one source with no shell.
- [ ] `docs/mcp.md` documents each tool.
