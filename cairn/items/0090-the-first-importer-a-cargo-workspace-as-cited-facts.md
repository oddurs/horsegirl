---
id: 90
uid: e42b5ffd-0795-4a5c-bcf9-cdaf07ada21c
title: 'The first importer: a Cargo workspace as cited facts'
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 89
created: 2026-11-25
updated: 2026-12-21
closed_at: 2026-12-21
priority: p1
risk: high
surface: cli
effort: m
area: interop
track:
- language
---

## Problem

Facts typed by hand go stale. A machine already knows some of them. SPIKE-89 chose the first source: the dependency graph of a Cargo workspace. It is first because it sets the mechanism that every later importer reuses (the region, `--check`, a citation on each link), not because it gives the pictures horsegirl is for. Systems, owners and stories need a system importer (item 0281 next).

The compiler enforces the graph, every repository that builds with Cargo commits it, and each dependency has one line that names it. On the machine of the spike, the prototype imported 6 Cargo projects (4 workspaces, 2 single packages): 36 crates and 113 dependencies between members, each cited, with 0 errors from `check` and `verify`, the same bytes on a second run, and `fmt --check` passing.

## Proposal

Add `horsegirl import cargo [--root DIR] [--into FILE] [--check] [MANIFEST]`.

Read `spikes/importers/imp.py` (function `cargo`) and `spikes/importers/README.md` first. The prototype does the import. This item makes it part of the program, and differs from it as listed under "Changes from the prototype".

### Input

- `MANIFEST` is the workspace manifest, as a path from the current folder. It is `Cargo.toml` when absent. It can be in a subfolder of the repository.
- The root is the folder that `verify` uses for the output file: `--root DIR`; else the nearest folder above `--into FILE` that holds `.git`; else the nearest such folder above the current folder; else the current folder. `repository_root` in `crates/horsegirl/src/main.rs` reads `options.input`, so adapt it to take the path of `--into FILE` (or nothing for the current folder). `MANIFEST` must be inside the root; otherwise the command exits 1 and writes nothing.
- The command line runs `cargo metadata --format-version 1 --no-deps --offline --manifest-path MANIFEST` with `RUSTUP_AUTO_INSTALL=0` in its environment, and parses the output with `serde_json`, which it already has. When `cargo` is missing, fails or prints JSON that does not parse, the command exits 1, prints what cargo printed, and writes nothing.
- Trust: under rustup, `cargo` is the toolchain that the checkout selects in `rust-toolchain.toml`. `RUSTUP_AUTO_INSTALL=0` stops a download, but a `path =` toolchain still runs a program from the checkout. So `import` trusts the checkout as `cargo build` does. `--help` and `docs/reference.md` say so: never run `import` on a checkout you would not build.
- It reads each member manifest with `read_cited`, so it never reads outside the root. A member whose manifest is outside the root gives a warning that names it, and the import leaves it out.

### Facts

- The writing is pure and lives in the core: `horsegirl_core::import::cargo(&Workspace) -> Imported { text, diagnostics }`. The core gets the members, their manifest paths relative to the root, the text of each manifest and the dependencies. It adds no dependency (`scripts/check-core-deps`).
- Each member is a thing, named by its package name. A member with no link is a line with its name alone.
- A dependency that has a `path` and names a member is a link from the member to it. A normal dependency has no label. A dev dependency has the label `dev`, and a build dependency the label `build`. The same link with the same label is written once.
- Each link cites the line of the member manifest that declares the dependency. The section of a normal dependency is a header that is `dependencies` or ends in `.dependencies`, as `[target.'cfg(unix)'.dependencies]` does; for dev and build, `dev-dependencies` and `build-dependencies` in the same way. `[dev-dependencies]` is not a section of a normal dependency. In its section, the cited line is the first whose key is the dependency key (`key =`, `key.workspace =`, `"key" =`), or a header that is `[<section>.key]`. The key is the rename when the dependency has one. The path is relative to the root, with `/`. When no line matches, the link has no citation and a warning names the member and the dependency.
- Order: members by name in byte order, then their dependencies by target name, then normal, dev, build.
- The region is written in the canonical form of `fmt`: run the core formatter over the facts before they go into the region, so one space stands before `@`.

### The region

These rules hold for every importer, so 0281 and 0283 follow them too:

- The region of kind `cargo` is the lines from `# import cargo begin: written by horsegirl import cargo. Edit outside this region.` to `# import cargo end`, both included. Another importer uses its own kind in the same two lines.
- A file holds at most one region of each kind. Regions of different kinds stand side by side in one file, and each import reads and writes only its own kind.
- Two regions of one kind, a begin line with no end line, or an end line with no begin line, is an error. The command exits 1 and writes nothing.
- `fmt` keeps the region as it is: comment lines stay, and the lines inside are already canonical. A hand-written fact outside the region may restate an imported link, for example to add a label.

Example:

```
# import cargo begin: written by horsegirl import cargo. Edit outside this region.
horsegirl -> horsegirl-core @ crates/horsegirl/Cargo.toml:15
# import cargo end
```

### Output

- Without `--into`, the command prints the region. With `--into FILE`, it replaces the region of FILE, or appends a blank line and the region when FILE has none, and creates FILE when it is missing. No other byte of FILE changes, so hand-written facts and `show` lines stay.
- `--check` needs `--into`; without it, the command exits 2, the code for a mistake in the command line. With it, the command writes nothing. It exits 0 when the region is what the import would write, and 1 when it is not, with the first line that differs.
- `--check` is the guard against drift, and `verify` is only a backstop. `verify` holds a citation when the squeezed line holds the squeezed name of either end (`mentions` in `verify.rs`). A member manifest names its own crate in `[package]`, and siblings with a shared prefix (`nether-core`, `nether-core-macros`) can hold each other's name, so a citation that slides onto another line can still pass. `--check` compares every line.
- `--check` fails after any edit that moves the lines of a member manifest, a comment included, because the line numbers of the citations change. A new import fixes it. Document this in `docs/reference.md`.
- `import` is not an MCP tool and not in the WebAssembly package: it runs a process and reads files.
- Document the command in `docs/reference.md`, in the command table of `docs/design.md` and in `--help`, and add a changelog entry, because the surface is `cli`. The language card does not change, so no benchmark run is needed.

### Changes from the prototype

- The prototype keeps the order of `cargo metadata` for the dependencies of a member; this item sorts them (target name, then kind).
- The prototype always reads the `Cargo.toml` of the folder it is given and cites from it; this item takes `MANIFEST`, and cites from the root of `verify`.
- The prototype prints a whole file with a comment on top; this item writes the region.
- The prototype does not set `RUSTUP_AUTO_INSTALL=0`, and reads files with Python, not `read_cited`.

### Not tested by the spike

"The same bytes on every machine" rests on the fixed order and on `cargo metadata` giving the same members and dependencies. The spike ran each import twice on one machine only. It did not test another operating system, a Windows path, another version of Cargo, or a manifest with `\r\n` line ends.

Out of scope: dependencies on crates outside the workspace (the prototype counted 257 of them in 6 projects), owners (item 0281 reads them from a catalog), and other package managers (item 0283).

## Acceptance criteria

- [x] A fixture workspace in `crates/horsegirl/tests/` with at least 5 members imports into a committed file byte for byte. The members hold a normal, a dev, a build, a renamed, a `workspace = true` and a target-specific dependency on other members, one member with no link, and one dependency on a registry crate that gives no link. `check` reports 0 errors and `verify --root` on the fixture reports 0 diagnostics.
- [x] After an import with `--into F`, `horsegirl fmt --check F` exits 0.
- [x] `docs/reference.md` states the region rules that every importer follows: the marker text, one region per kind per file, how regions of two kinds stand together, and that `fmt` keeps a region as it is.
- [x] On this repository, `horsegirl import cargo --into F` writes one thing for each member of the root `Cargo.toml` and one link for each path dependency between members, and `verify` on F reports 0 errors.
- [x] A fixture workspace in a subfolder of a fixture repository (a folder with `.git`) imports with `--into F` at the top of that repository, and `verify F`, with no `--root`, reports 0 errors.
- [x] Running the import twice with `--into` changes no byte, and `--check` then exits 0. After a dependency on another member is added to a copy of a fixture manifest, `--check` exits 1. `--check` without `--into` exits 2.
- [x] In a copy of the fixture, two dependency lines of one member trade places, so that each citation lands on a sibling dependency line. `--check` exits 1.
- [x] Lines before and after the region, a `show` line among them, keep every byte after an import.
- [x] A file with two regions of kind `cargo`, and a file with a begin line and no end line, each make the import exit 1, and neither file changes.
- [x] With a `cargo` that is missing from `PATH`, and with one that exits 1, the import exits 1 and the `--into` file does not change.
- [x] A member whose manifest is a symbolic link out of the root gives a warning that names the member, and the import writes the other members.
- [x] After a line is added at the top of a member manifest of a copy of the fixture, `verify` on the old import reports at least one `E0703`, and on a new import 0 errors.

## Proposed risk: high -> medium (Oddur Sigurdsson, 2026-12-01)

SPIKE-89 chose a Cargo workspace: the import reads committed manifests, runs cargo metadata with --no-deps --offline and RUSTUP_AUTO_INSTALL=0, reads only inside the root with the rules of verify, and writes only between its own two marker lines. The prototype gave 0 errors from check and verify on 6 real Cargo projects. The risk that is left: cargo runs the toolchain that the checkout selects, so import trusts the checkout as cargo build does, and the help says so.

## 2026-12-01

SPIKE-89 rewrote this item for a Cargo workspace. The prototype is spikes/importers/imp.py (function cargo); run.sh reproduces the numbers on this repository. Effort set to m: the prototype is about 60 lines and the work is the region, --check and tests. Risk proposed down to medium.

## 2026-12-21

Implemented horsegirl_core::import and horsegirl import cargo with 6-member fixture workspace, 12 CLI integration tests, 6 core unit tests, docs/reference.md region rules, docs/design.md, and CHANGELOG.md. Full scripts/agent check passed.
