---
id: 259
uid: 389a9a24-2b33-40cd-8dbc-1ad705047d19
title: verify as an MCP tool
type: feature
status: backlog
milestone: later
created: 2026-12-01
updated: 2026-12-01
priority: p2
surface: mcp
area: mcp
effort: s
risk: low
related:
- 77
- 258
---

## Problem

`horsegirl verify` exists on the command line (item 77), and the MCP server has no `verify` tool. An agent that works only through MCP cannot find a stale citation.

## Proposal

Add a `verify` tool that takes the source and returns the diagnostics of `verify::verify`. The server reads cited paths from its working directory as the root, with the same rules as the command line: no absolute path, no `..` part and no symbolic link out of the root (ADR-258).

## Acceptance criteria

- [ ] The MCP `verify` tool gives the same diagnostics as `horsegirl verify --json` for the same file and root.
- [ ] The tool reads no path outside the root of the server.

## 2026-12-01

Proposed risk: medium. The tool would let an MCP client make the server read files from its working directory, so the root rules need review line by line.
