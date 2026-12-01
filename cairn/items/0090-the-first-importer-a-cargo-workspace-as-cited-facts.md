---
id: 90
uid: e42b5ffd-0795-4a5c-bcf9-cdaf07ada21c
title: 'The first importer: a Cargo workspace as cited facts'
type: feature
status: backlog
milestone: v0.3
depends_on:
- 89
created: 2026-11-25
updated: 2026-12-01
priority: p1
risk: high
surface: cli
effort: m
area: interop
track:
- language
---

## Problem

Facts typed by hand go stale. A machine already knows some of them. SPIKE-89 chose the first source: the dependency graph of a Cargo workspace. The compiler enforces it, every repository that builds with Cargo commits it, and each dependency has a line that `verify` can hold a citation to. On the machine of the spike, the prototype imported 6 Cargo projects (4 workspaces, 2 single packages): 36 crates and 113 dependencies between members, each cited, with 0 errors from `check` and `verify`, and the same bytes on a second run.

## Proposal

Add `horsegirl import cargo [--root DIR] [--into FILE] [--check] [MANIFEST]`.

Read `spikes/importers/imp.py` (function `cargo`) and `spikes/importers/README.md` first: the prototype does the import, and this item makes it part of the program.

Input:

- The root is `--root DIR`; else the repository root of `--into FILE`, with the rules of `verify` (`repository_root` in `crates/horsegirl/src/main.rs`); else the current folder. `MANIFEST` is the workspace manifest, relative to the root, and is `Cargo.toml` when absent.
- The command line runs `cargo metadata --format-version 1 --no-deps --offline --manifest-path ROOT/MANIFEST` and parses the output with `serde_json`, which it already has. When `cargo` is missing or fails, the command exits 1, prints what cargo printed, and writes nothing.
- It reads each member manifest with `read_cited`, so it never reads outside the root. A member whose manifest is outside the root gives a warning that names it, and the import leaves it out.

Facts:

- The writing is pure and lives in the core: `horsegirl_core::import::cargo(&Workspace) -> Imported { text, diagnostics }`. The core gets the members, their manifest paths relative to the root, the text of each manifest and the dependencies. It adds no dependency (`scripts/check-core-deps`).
- Each member is a thing, named by its package name. A member with no link is a line with its name alone.
- A dependency that has a `path` and names a member is a link from the member to it. A normal dependency has no label. A dev dependency has the label `dev` and a build dependency the label `build`. The same link with the same label is written once.
- Each link cites the line of the member manifest that declares the dependency: under a header that ends in `dependencies`, `dev-dependencies` or `build-dependencies` (a `[target.'cfg(...)'.dependencies]` header too), the first line whose key is the dependency key (`key =`, `key.workspace =`, `"key" =`), or a header `[dependencies.key]`. The key is the rename when the dependency has one. The path is relative to the root, with `/`. When no line matches, the link has no citation and a warning names the member and the dependency.
- Order: members by name, then dependencies by target name, then normal, dev, build. The same workspace gives the same bytes on every machine.

Output:

- The import is a region of lines:

  ```
  # import cargo begin: written by horsegirl import cargo. Edit outside this region.
  horsegirl -> horsegirl-core  @ crates/horsegirl/Cargo.toml:15
  # import cargo end
  ```

- Without `--into`, the command prints the region. With `--into FILE`, it replaces the region of FILE, or appends a blank line and the region when FILE has none, and creates FILE when it is missing. No other byte of FILE changes, so hand-written facts and `show` lines stay. Two regions, or a begin line with no end line, is an error, and nothing is written.
- `--check` (with `--into`) writes nothing. It exits 0 when the region is what the import would write, and 1 when it is not, with the first line that differs.
- `import` is not an MCP tool and not in the WebAssembly package: it runs a process and reads files, as `convert` and `verify` do not over MCP.
- Document the command in `docs/reference.md`, in the command table of `docs/design.md` and in `--help`, and add a changelog entry, because the surface is `cli`. The language card does not change, so no benchmark run is needed.

Out of scope: dependencies on crates outside the workspace (the prototype counted 257 of them in 6 projects), owners (item 0281 reads them from a catalog), and other package managers (item 0283).

## Acceptance criteria

- [ ] A fixture workspace in `crates/horsegirl/tests/` with at least 5 members imports into a committed file byte for byte. The members hold a normal, a dev, a build, a renamed, a `workspace = true` and a target-specific dependency on other members, one member with no link, and one dependency on a registry crate that gives no link. `check` reports 0 errors and `verify --root` on the fixture reports 0 diagnostics.
- [ ] On this repository, `horsegirl import cargo --into F` writes one thing for each member of the root `Cargo.toml` and one link for each path dependency between members, and `verify` on F reports 0 errors.
- [ ] Running the import twice with `--into` changes no byte, and `--check` then exits 0. After a dependency on another member is added to a copy of a fixture manifest, `--check` exits 1.
- [ ] Lines before and after the region, a `show` line among them, keep every byte after an import.
- [ ] After a line is added at the top of a member manifest of a copy of the fixture, `verify` on the old import reports at least one `E0703`, and on a new import 0 errors.

## Proposed risk: high -> medium (Oddur Sigurdsson, 2026-12-01)

SPIKE-89 chose a Cargo workspace: the import reads committed manifests offline, runs cargo metadata with --no-deps --offline, reads only inside the root with the rules of verify, and writes only between its own two marker lines. The prototype gave 0 errors from check and verify on 6 real workspaces.

## 2026-12-01

SPIKE-89 rewrote this item for a Cargo workspace. The prototype is spikes/importers/imp.py (function cargo); run.sh reproduces the numbers on this repository. Effort set to m: the prototype is about 60 lines and the work is the region, --check and tests. Risk proposed down to medium.
