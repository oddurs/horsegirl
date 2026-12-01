---
id: 112
uid: 977f8282-4acf-4314-a367-1b124b235d44
title: More importers
type: feature
status: backlog
milestone: later
depends_on:
- 281
- 283
created: 2026-11-25
updated: 2026-12-01
priority: p2
risk: medium
surface: cli
effort: l
area: interop
track:
- language
related:
- 89
- 282
---

## Problem

One importer covers one source of truth.

## Proposal

Add importers for the sources the first importer spike ranked second and third.

Closing this item means checking that each child importer (0281, 0283) cites every link it writes, and adding what SPIKE-282 answers for facts from a running system.

## Acceptance criteria

- [ ] Each importer writes facts that cite their source.

## 2026-12-01

SPIKE-89 ranked the sources and split this item into specific items, each with real criteria: 0281 (a service catalog), 0283 (a pnpm or npm workspace) and SPIKE-282 (what an OpenTelemetry fact cites, before an importer). Terraform state and Docker Compose get no importer: see the Answer of SPIKE-89.

## 2026-12-01

Reopened after review: this item stays as the umbrella for the importers after the first, with its criterion unticked. It waits on 0281 (a service catalog) and 0283 (a pnpm or npm workspace); SPIKE-282 decides whether an OpenTelemetry importer joins it.
