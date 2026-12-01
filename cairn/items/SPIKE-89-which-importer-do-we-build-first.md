---
id: 89
uid: beb5e8c9-e238-4a55-a3e3-83385d80e10b
title: Which importer do we build first?
type: spike
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 77
created: 2026-11-25
updated: 2026-12-01
closed_at: 2026-12-01
priority: p1
risk: medium
surface: none
effort: m
area: interop
track:
- language
---

## Question

Which source of truth gives the most useful facts for the least work: OpenTelemetry service graphs, Terraform state, or a service catalog?

## Why it matters

Nobody should type what a machine already knows. The first importer sets the pattern for the rest.

## Time box

Three days.

## Answer

Build a Cargo workspace importer first (item 0090). It is first because it sets the mechanism that every later importer reuses: the region, `--check`, and a citation on each link. It is not first because it gives the product. horsegirl is for systems, owners and stories, and that needs a system importer; the service catalog (0281) is the first of those. None of the three sources that the question names is the best first importer. The order is: a Cargo workspace, then a service catalog (0281) and a pnpm or npm workspace (0283), then an OpenTelemetry service graph after a spike on what its facts cite (SPIKE-282). Terraform state and Docker Compose get no importer.

The test that decides is this: an imported fact must cite a line that `verify` can hold. Item 0077 does not force this test; the spike chose it, because a citation is the only way the language has to say where a fact came from. A source that a repository commits, with one line that names an end of each dependency, passes. A source that only a running system holds does not. The order rests on that structural test, and on whether the source is enforced by a machine. The count of real inputs below only breaks ties. The spike did not measure a public catalog. The prototypes, the samples and the exact commands are in `spikes/importers`.

### A sample of each source, converted by hand

Each sample describes the reference system of `examples/checkout.horse`, as a real deployment of it would hold it. The reference file has 22 facts: 9 links, 2 rules, 9 owners, 1 group and 1 story. The files are in `spikes/importers/samples`, and `run.sh` checks and verifies them.

| Source | Facts of the 22 | Wrong facts | `verify` | What a person must do |
| --- | --- | --- | --- | --- |
| OpenTelemetry service graph and one trace | 10: 9 links, 1 story of 7 steps | 0 | 16 of 16 pass | Give owners and groups. The citations pass only because the sample has one span on each line; a real export is not committed and changes on each export. |
| Terraform state | 8: 2 links, 6 owners from tags | 1 (`payments -> events` is a deploy dependency, not a call) | 3 of 3 links pass | Leave out 11 of 14 dependencies, which name plumbing (a cluster, a role, a subnet). State is not committed: it holds secrets and lives in a remote backend. |
| Service catalog (`catalog-info.yaml`) | 17: 8 links, 8 owners, 1 group | 0 | 6 of 8 links pass | Cite the consumer name line for an API join: a `consumesApis` line names neither end (`E0703`). Owner citations are not verified (ADR-258; item 0280). |

The OpenTelemetry sample, cut short:

```
web-app -> api-gateway @ otel/dependencies.json:2
story checkout {
  web-app -> api-gateway: POST /checkout @ otel/trace.jsonl:2
  api-gateway -> orders: create @ otel/trace.jsonl:3
}
```

The Terraform sample, cut short:

```
orders -> postgres @ terraform/terraform.tfstate:30
orders { owner: commerce } @ terraform/terraform.tfstate:28
```

The catalog sample, cut short:

```
orders -> payments @ catalog/catalog-info.yaml:47
services { orders, payments, notify }
orders, payments { owner: commerce }
```

A real Terraform configuration on the machine (a public Azure module of 4 files) has 6 blocks and 3 references between them. All 3 are plumbing or modules; none is a service that calls another.

### Real inputs

The machine of the spike has 15 git repositories in its code folder. They hold 0 catalog files, 0 Terraform state or configuration files, 0 Kubernetes manifests and 0 trace exports. 4 have a Cargo workspace, 4 a pnpm workspace, and 4 a compose file. Two folders that are not repositories hold one more compose file each. Two prototypes ran on every real input, offline:

| Importer | Inputs | Things | Links | Cited and passing `verify` | Same bytes twice |
| --- | --- | --- | --- | --- | --- |
| Cargo workspace (`cargo metadata --no-deps --offline`) | 6 Cargo projects: 4 workspaces and 2 single packages. 2 are public: this repository (4 crates, 3 links) and `nether-c` at `9b365ac` (8 crates, 17 links); 4 are private | 36 crates | 113 between members | 113 of 113 | 6 of 6 |
| Docker Compose (a YAML subset reader, no dependency) | 7 files: 5 private, and `tests/docker-compose.yml` of `sqlx` 0.8.6 and 0.9.0 | 60 services | 2, in one file | 2 of 2 | 7 of 7 |

- `check` gives 0 errors on all 13 imports, and `fmt --check` passes on all 13.
- Compose gives structure only by accident: 58 of 60 services stand alone (`W0107`). Most compose files on the machine start a database for development. Host names in environment URLs (`postgres://...@postgres:5432`) found the same 2 links as `depends_on`, and no other.
- The YAML subset reader of the compose prototype read all 7 files with 0 lines it did not understand, and 0 values that differ from `yq`. So a catalog reader needs no YAML dependency.
- The largest workspace (18 crates) gives 74 links and a flow with 464 crossings, and 379 without dev dependencies. A person picks a part of a graph that size. The flow of `nether-c` (8 crates) drew 2 labels on other lines (BUG-284, with its real crate names shortened).
- Drift: a line added at the top of a manifest made `verify` report `E0703` on the old import (1 of 1 in this repository, 2 of 2 in a compose file), and a new import verified with 0 errors. A service renamed in a compose file left 1 of 2 stale links passing `verify`, because the cited line still names the other end (the lenient rule of ADR-258). So `--check` in item 0090 is the real guard, and `verify` is a weak backstop. `verify` accepts a line when the squeezed line holds the squeezed name of either end. A member manifest names its own crate, and sibling crates with a shared prefix (`nether-*`) can hold each other's name, so a citation can slide onto a sibling line and still pass.

### Why a Cargo workspace first

- It has real inputs: 4 of 15 repositories here have a Cargo workspace, this repository among them, so its tests run on a public input. This only breaks the tie with a pnpm workspace.
- The compiler enforces it. A catalog `dependsOn` is typed by a person and can be stale in the same way as a hand-written fact.
- Every dependency has one line that names it, so every link cites. `--check` holds the whole import; `verify` holds each citation only loosely.
- It needs no new dependency: the command line already has `serde_json`, and `cargo metadata` resolves the workspace.

It gives only links. It has no owners, no groups and no stories, and it describes code, not a running system. The catalog fills owners and groups next; it waits on item 0280, so that `verify` holds an owner citation.

### Where the pattern is set

Item 0090 sets the pattern for each importer that follows: the import is a region between two comment lines in a file, so a hand-written fact outside it stays; the order is fixed, so two runs give the same bytes; each link cites a line inside the root; the region is in the canonical form of `fmt`; and `--check` fails in CI when the source changed and the import did not. Item 0090 states the rules of the region for every importer.

## Acceptance criteria

- [x] The Answer section states a conclusion and the evidence for it.
- [x] Follow-up items exist for the work the answer implies.
- [x] The answer includes a sample of each source converted by hand, and names the first importer.

## 2026-12-01

Evidence: spikes/importers/run.sh (with the horsegirl binary of 727d5be) printed: otel check 0/0/0 verify 0 errors; terraform check 0 errors 1 warning (api-gateway alone) verify 0 errors; catalog check 0 errors verify 2 errors (E0703 on the two consumesApis joins); cargo import of this repository 4 things, 3 links, repeat same, check and verify 0; drift E0703 on the old import and 0 errors after a new import. measure.sh on 7 compose files (60 services, 2 links, 58 W0107) and 6 Cargo projects (36 crates, 113 links, 0 uncited, verify 0 errors, repeat same in all). imp.py yaml against yq -o json: 0 differences on all 7 compose files.

## 2026-12-01

Decided under the owner's delegation: a Cargo workspace first (0090), because it is the only source here that has real inputs, is enforced by a machine, and cites a line that verify holds. The catalog has the richest facts (17 of 22 on the sample) but 0 inputs on this machine; it is second (0281, after 0280). OpenTelemetry waits on SPIKE-282. Terraform state and Compose get no item. Watch: the inventory is one maintainer's machine, mostly Rust; the samples were written for this spike and favour each source as a well-kept deployment would.

## 2026-12-01

Revised after an adversarial review. The prototype now writes one space before @, as fmt does, and fmt --check passes on all 13 imports and the 3 samples (catalog.horse was reformatted); its section match no longer takes [dev-dependencies] for [dependencies], and the 113 citations did not change. Corrected the inputs: nether-c is public, so 2 of 6 Cargo projects are public. The Answer now says that Cargo is first for the mechanism, that the verify filter is the spike's choice, that --check is the real guard, and that the input count only breaks ties. 0090 now holds the rules of the region for every importer, instead of a separate decision item, because 0281 and 0283 already point to 0090 for them.
