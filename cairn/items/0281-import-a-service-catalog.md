---
id: 281
uid: 5d019d47-1394-4744-b58e-b27aa76ac4a9
title: Import a service catalog
type: feature
status: backlog
milestone: later
depends_on:
- 90
- 280
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: medium
surface: cli
effort: m
area: interop
related:
- 89
---

## Problem

A Backstage service catalog (`catalog-info.yaml`) holds the owner of each service, the system it belongs to, and what it depends on. SPIKE-89 converted a sample of the reference system by hand: the catalog gave 17 of its 22 facts (8 of 9 links, 8 of 9 owners, the group), more than any other source. No repository on the machine of the spike had a catalog, so it is second, after the Cargo importer of item 0090.

## Proposal

Add `horsegirl import catalog FILE...` with the region, the order, the `--into` and the `--check` of item 0090. Read the subset of YAML that catalog files use with a reader in the crate, as `spikes/importers/imp.py` does for compose files; add no YAML dependency.

- A `Component` or a `Resource` is a thing, named by `metadata.name`.
- `spec.owner` is a fact `owner:`, cited at the `owner:` line. Strip a `group:` prefix.
- `spec.system` puts the thing in a group named by the system.
- Each `spec.dependsOn` entry is a link, cited at the entry line, which names the target. Strip the `component:` or `resource:` prefix.
- A thing that consumes an API that another thing provides links to it, with the API as the label, cited at the `metadata.name` line of the consumer. The `consumesApis` line names only the API, so `verify` rejects it (SPIKE-89: 2 of 2 such citations gave `E0703`).
- A target that no file of the input defines is a warning that names it, and the link is still written.

## Acceptance criteria

- [ ] `spikes/importers/samples/catalog/catalog-info.yaml` imports into a file that `check` and `verify` pass with 0 errors, with 8 links, 8 owner facts and 1 group.
- [ ] Running the importer twice changes nothing, and `--check` exits 1 after an entry is added to `dependsOn`.
- [ ] A document with an anchor, a merge key or a flow that spans lines gives a warning that names its line, and the importer reads the other documents.

## Proposed milestone: later -> v1.0 (Oddur Sigurdsson, 2026-12-01)

SPIKE-89: horsegirl is for systems, owners and stories, and the catalog is the first system importer (17 of 22 facts on the sample). v0.3 already holds 0090 and has no public catalog input measured; v1.0 gives time to measure one public catalog first and to land 0280, on which it depends.
