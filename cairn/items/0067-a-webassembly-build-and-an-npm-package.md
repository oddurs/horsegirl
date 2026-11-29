---
id: 67
uid: 820c29d5-03cd-4267-bbb5-4137f9eaadbe
title: A WebAssembly build and an npm package
type: feature
status: doing
milestone: v0.2
assignee: Oddur Sigurdsson
claimed: 2026-11-29
depends_on:
- 37
- 59
- 189
created: 2026-11-25
updated: 2026-11-29
priority: p0
risk: high
surface: none
effort: l
area: wasm
track:
- release
- site
---

## Problem

The same core must run in a browser.

## Proposal

Build the core to WebAssembly and publish an npm package with a typed API: `check`, `fix`, `draw`, `describe`. CI records the compressed size and fails over the budget.

A crate `crates/horsegirl-wasm` builds for `wasm32-unknown-unknown`, with a small hand-written interface and a TypeScript wrapper. Add the target to `rust-toolchain.toml`. Use no `wasm-bindgen` unless the pull request says what the dependency replaces. ADR-189 decides what the package `horsegirl` holds. `describe` joins the API when 0059 lands. Only the owner publishes (0115), so the tests use `npm pack`.

A scratch build measured 162,995 B after gzip at `opt-level=s`, and 141,437 B at `opt-level=z` (2026-11-28). The budget below leaves about 95 KB for the new lenses, `describe` and the importer.

ADR-189 decided: this item publishes the library as the package `horsegirl`. The command joins the same package in 0096.

## Acceptance criteria

- [ ] The `.wasm` file plus its JavaScript is at most 262,144 B after `gzip -9`. CI prints the size and fails above it.
- [ ] `node --test` imports the packed tarball and draws `examples/checkout.horse`.
- [ ] A headless Chrome test draws the same file.
- [ ] For every corpus file, the SHA-256 of the native SVG equals that of the package's SVG.
- [ ] `release.yml` has an npm publish job that only the owner triggers.
