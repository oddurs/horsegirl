---
id: 112
uid: 977f8282-4acf-4314-a367-1b124b235d44
title: More importers
type: feature
status: dropped
milestone: later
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
- 281
- 282
- 283
---

## Problem

One importer covers one source of truth.

## Proposal

Add importers for the sources the first importer spike ranked second and third.

## Acceptance criteria, moved to items 0281, 0283 and SPIKE-282

- Each importer writes facts that cite their source.

## 2026-12-01

SPIKE-89 ranked the sources and split this item into specific items, each with real criteria: 0281 (a service catalog), 0283 (a pnpm or npm workspace) and SPIKE-282 (what an OpenTelemetry fact cites, before an importer). Terraform state and Docker Compose get no importer: see the Answer of SPIKE-89.
