---
id: 201
uid: 61cf81eb-06cc-4adc-bebd-732fa3a22a4b
title: The MCP draw tool takes a theme
type: feature
status: backlog
milestone: later
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: mcp
effort: s
area: mcp
related:
- 66
---

## Problem

`horsegirl draw --theme` picks `plain`, `rosette`, `blueprint`, `ink` or a
theme file (0066). The MCP `draw` tool takes no theme, so an agent that
works over MCP always gets `plain`.

## Proposal

Add an optional `theme` argument to the MCP `draw` tool that takes the name
of a theme that ships. Leave theme files to the command line, since an MCP
server should not read paths the client names.

## Acceptance criteria

- [ ] The MCP `draw` tool with `theme: "ink"` returns the SVG that `horsegirl draw --theme ink` writes for the same file.
- [ ] An unknown theme returns an error that names the themes.
- [ ] `crates/horsegirl/tests/golden/tools.json` holds the new argument.
