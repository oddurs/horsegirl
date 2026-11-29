---
id: 67
uid: 820c29d5-03cd-4267-bbb5-4137f9eaadbe
title: A WebAssembly build and an npm package
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 37
- 59
- 189
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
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

- [x] The `.wasm` file plus its JavaScript is at most 262,144 B after `gzip -9`. CI prints the size and fails above it.
- [x] `node --test` imports the packed tarball and draws `examples/checkout.horse`.
- [x] A headless Chrome test draws the same file.
- [x] For every corpus file, the SHA-256 of the native SVG equals that of the package's SVG.
- [x] `release.yml` has an npm publish job that only the owner triggers.

## 2026-11-29

Criterion 1: scripts/task check (the command CI runs) printed 'wasm-package: horsegirl.wasm is 162104 B after gzip -9', 'index.js is 1190 B', 'the package is 163294 B after gzip -9; the budget is 262144 B' and exited 0. WASM_BUDGET=100000 scripts/wasm-package printed '63294 B over the budget' and exited 1. ci.yml adds the target wasm32-unknown-unknown; the CI run of the pull request is the first remote run.

## 2026-11-29

Criteria 2-4: node --test crates/horsegirl-wasm/test/*.test.mjs printed pass 10, fail 0, skipped 0 (also inside scripts/task check). The tarball target/npm/horsegirl-0.1.0.tgz is installed with npm install --offline into a scratch project and imported by name. checkout.horse SHA-256 equals horsegirl draw -o -. All 239 corpus/horse files: 227 equal the native SVG SHA-256, the 12 the command refuses give no picture and an error. Headless Chromium (--dump-dom) wrote sha256:94d2be85... equal to native; with the title changed the test failed on the hash.

## 2026-11-29

Criterion 5: release.yml job npm needs [tag, check] and runs only when needs.tag.outputs.tag is set (a manual run on a tag with dry-run off), event workflow_dispatch, input npm true, and github.actor and github.triggering_actor equal github.repository_owner. Not run: no release exists. Nothing was published.

## Result

crates/horsegirl-wasm builds the core for wasm32-unknown-unknown with a six-export hand-written interface and no new dependency; the npm package horsegirl (init, check, fix, draw, describe, typed by index.d.ts) is 163,294 B after gzip -9 against a 262,144 B budget, matches the native SVG for every drawable corpus file in Node and headless Chrome, and only a manual owner run of release.yml publishes it.

## 2026-11-29

Review round 1: a trap left the instance unusable, so every later call trapped. index.js now keeps the compiled WebAssembly.Module and makes a new instance after a trap. Evidence: node --test crates/horsegirl-wasm/test/*.test.mjs gives 11 pass, 0 skip, Chrome included. With the old index.js the new Node and Chrome trap tests fail (pass 9, fail 2). The tests trap the module in about 0.1 s with --wasm-max-mem-pages=256 and 'A -> \n' repeated 100,000 times. Criterion 1 is unticked until a CI run on the rebased branch prints the size.

## 2026-11-29

Criterion 1 on CI: run 46223428385, job check (141223016577), on head 3a3417e printed 'wasm-package: the package is 163715 B after gzip -9; the budget is 262144 B' and passed. The same job ran 'headless Chrome draws examples/checkout.horse as the command does, and recovers from a trap' (pass) and 'a call that traps throws, and the next call works' (pass): pass 11, fail 0, skipped 0. scripts/task check is the CI step, so the exit 1 of scripts/wasm-package fails it: WASM_BUDGET=100000 scripts/wasm-package exits 1 locally.

## 2026-11-29

After the rebase over #119 (show depth now passes through horsegirl_core::picture), CI run 46224970058 on 260347e passed: 'wasm-package: the package is 169291 B after gzip -9; the budget is 262144 B', Chrome and Node trap tests pass.
