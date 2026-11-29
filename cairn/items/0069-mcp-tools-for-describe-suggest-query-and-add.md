---
id: 69
uid: 758a1fbd-b61a-4a2c-afa6-5f962bcde4e5
title: MCP tools for describe, suggest, query and add
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 38
- 59
- 60
- 61
- 62
- 138
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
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

- [x] `crates/horsegirl/tests/golden/tools.json` lists 9 tools, and the test that lists them passes.
- [x] A test in `crates/horsegirl/tests/mcp.rs` runs spec, check, fix, add, describe and draw on one source with no shell.
- [x] `docs/mcp.md` documents each tool.

## 2026-11-29

Criterion 1: crates/horsegirl/tests/golden/tools.json has 9 entries (jq length: 9): add,check,describe,draw,fix,fmt,query,spec,suggest. the_server_lists_nine_tools_and_their_schemas and the_tool_list_is_the_committed_contract_in_both_eras pass (legacy and modern eras give the same list). No schema has a type list or a format outside JSON Schema 2020-12 (no_schema_has_a_format_that_json_schema_does_not_define passes).

## 2026-11-29

Criterion 2: an_agent_reads_the_card_then_checks_fixes_adds_describes_and_draws_one_source opens one horsegirl mcp process and sends spec, check, fix, add, describe and draw in turn, each call taking the source the call before returned: check 1 error and 1 note, fix applied 2, add appended lines 5 and 6, describe 4 things, 3 links, 1 handoff, 0 overlaps, draw an SVG that holds Bank. No CLI command runs in it. It passed. cargo test -p horsegirl --test mcp: 30 passed.

## 2026-11-29

Criterion 3: docs/mcp.md lists all nine tools in the table and has a section with the JSON shape for check, fix, draw, fmt, add, describe, suggest and query; spec takes no argument and returns the card. Each example in the new sections was sent to the server by hand and the output matches (width 333.13, the add refusal message, the fmt text). scripts/task check exited 0, including the site build and a11y of /docs/mcp/.
