---
id: 65
uid: 0cb41fed-2e3f-4cdc-bfb3-cb1e609df6d7
title: Write Mermaid for hosts that do not know horsegirl
type: feature
status: planned
milestone: v0.2
depends_on:
- 64
created: 2026-11-25
updated: 2026-11-28
priority: p0
risk: medium
surface: cli
effort: m
area: interop
track:
- language
---

## Problem

GitHub renders Mermaid and does not render horsegirl. A README needs a picture today.

## Proposal

`draw --to mermaid` writes a Mermaid block for the flow and sequence lenses.

Ids are `n1` to `nN`, and each name is the label. A group becomes a `subgraph`, and a `?` guess becomes `-.->`. A `-x` rule and the facts have no Mermaid form, and each one gets a warning that names its line. The site tests check the output with a pinned `mermaid` package as a dev dependency only.

## Acceptance criteria

- [ ] `horsegirl draw --to mermaid examples/checkout.horse` passes `mermaid.parse` in a site test.
- [ ] For every file in `corpus/flowcharts`, `fmt(convert(draw --to mermaid F))` equals `fmt(F)`, apart from the warned constructs. A test holds this.
- [ ] Each construct with no Mermaid form gives a warning that names its line.

## Proposed priority: p1 -> p0 (Oddur Sigurdsson, 2026-11-28)

Milestone 0008 has a criterion that this item delivers. The Ships line says Mermaid goes out, and criterion 4 now states it.

## Accepted priority: p0 (Oddur Sigurdsson, 2026-11-28)

Proposed by Oddur Sigurdsson on 2026-11-28.
