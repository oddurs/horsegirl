---
id: 283
uid: d8fa8399-0c4f-4111-a986-e9ba48f321bf
title: Import a pnpm or npm workspace
type: feature
status: backlog
milestone: later
depends_on:
- 90
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: medium
surface: cli
effort: m
area: interop
related:
- 89
- 281
---

## Problem

Item 0090 imports a Cargo workspace. On the machine of SPIKE-89, 4 of 15 repositories had a pnpm workspace and 4 had a Cargo workspace; together, 6 had one or the other. A JavaScript project gets no import.

## Proposal

Add `horsegirl import pnpm` with the region, the order, the `--into` and the `--check` of item 0090.

- Read the member globs from `pnpm-workspace.yaml` (`packages:`) or from `workspaces` in the root `package.json`.
- Each member `package.json` with a `name` is a thing.
- A link goes from a member to each member that it names in `dependencies`, `devDependencies` (label `dev`) or `peerDependencies` (label `peer`), cited at the line that names the dependency.
- Read JSON with `serde_json`, which the command line already has. Read `pnpm-workspace.yaml` with the YAML reader of item 0281 when it exists, or with a reader of its `packages:` list only.

## Acceptance criteria

- [ ] A fixture workspace of 4 packages, with a `workspace:*` dependency, a dev dependency and a scoped name such as `@acme/ui`, imports into a file that `check` and `verify` pass with 0 errors.
- [ ] Running the importer twice changes nothing.
- [ ] Every link cites a line, and the import of the fixture has 0 uncited links.
