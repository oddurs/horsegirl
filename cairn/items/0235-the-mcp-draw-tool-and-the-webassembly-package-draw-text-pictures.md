---
id: 235
uid: 00c2ea46-deab-4f7b-b64d-5724c962e2ae
title: The MCP draw tool and the WebAssembly package draw text pictures
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-11-29
closed_at: 2026-11-29
priority: p2
risk: low
surface: mcp
effort: s
area: mcp
related:
- 63
---

## Problem

`horsegirl draw --to text` draws a flow as text (0063), but only the command line can do it. The MCP `draw` tool and the WebAssembly package call `picture::pictures`, which gives SVG only. An agent that uses horsegirl over MCP cannot get a picture that it can put in a commit message or a code comment.

## Proposal

Give the MCP `draw` tool a `format` value `text`, and `width` and `chars` arguments, and let the WebAssembly package call `picture::texts` with the same options. `E0306` comes back as a diagnostic, as on the command line.

## Acceptance criteria

- [x] The MCP `draw` tool with format `text` returns the same bytes as `horsegirl draw --to text -o -` for `examples/checkout.horse`, and `tools.json` lists the new arguments.
- [x] The WebAssembly package returns the same bytes for the same file, and a node test holds it.
- [x] A picture wider than its width limit gives `E0306` through both, with no picture.

## 2026-11-29

scripts/task check passed. horsegirl::mcp draw_as_text_returns_the_bytes_of_draw_to_text compares tool text with 'horsegirl draw --to text -o -' for examples/checkout.horse (ascii and boxes); tests/golden/tools.json lists format, chars, width and text.

## 2026-11-29

Node test 'the packed tarball draws examples/checkout.horse as text as the command does' passes (ascii, boxes, defaults). Package gzip size 227677 B of 262144 B.

## 2026-11-29

E0306: mcp test draw_as_text_wider_than_its_width_gives_e0306_and_no_picture, node test 'a text picture wider than its width gives E0306 and no picture', and wasm unit test pass; pictures are empty.
