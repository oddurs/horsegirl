---
id: 189
uid: c7748044-b936-456b-8f36-4ce1631fe9f0
title: 'What the npm package horsegirl holds: the library, the command, or both'
type: decision
status: planned
milestone: v0.2
created: 2026-11-28
updated: 2026-11-28
priority: p0
risk: medium
surface: none
effort: s
area: release
---

## Context

Item 0115 reserved `horsegirl` on npm with a 0.0.0 placeholder. Item 0067 wants an npm package with a typed API (`check`, `fix`, `draw`, `describe`) on the WebAssembly build. Item 0096 (v1.0) wants `npm install horsegirl` to install the command. One name cannot be two things unless the package is both.

A scratch build of the core for `wasm32-unknown-unknown` with LTO, `panic=abort` and `strip` measured 162,995 B after gzip at `opt-level=s` (2026-11-28).

## Options and tradeoffs

- **Both (leading).** `horsegirl` exports the typed API, and its `bin` runs the `wasm32-wasip1` build of the command under Node. One install serves a page and a terminal. The package carries two WebAssembly files.
- **Library only.** `horsegirl` is the API. The command ships as `@horsegirl/cli` or through `install.sh`. 0096 changes.
- **Command only.** `horsegirl` is the command. The API ships as `@horsegirl/core`. 0067 changes.

## Decision

## Revisit when

The package size passes the budget that 0067 sets.

## Acceptance criteria

- [ ] The choice, its evidence and its consequences are recorded.
- [ ] 0067 and 0096 name the package that each one publishes.
