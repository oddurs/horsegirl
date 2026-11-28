---
id: 55
uid: 79beeb54-06ff-4612-bce4-9b923a5ef9ef
title: 'Stories: links in the order they happen'
type: feature
status: planned
milestone: v0.2
depends_on:
- 25
- 184
created: 2026-11-25
updated: 2026-11-28
priority: p0
risk: medium
surface: language
effort: m
area: model
track:
- language
---

## Problem

A link outside a story is always true. A sequence needs links in the order they happen.

## Proposal

The parser already reads `story <name> { ... }` and lowers its lines as plain links (`syntax/parser.rs:1302-1344`, `model.rs:180-223`). The model keeps no order. Add `Model.stories`: each story has its name, its span and its steps, and each step is `{link, label, span}`. A link written twice in one story is two steps and one link. A story link still counts as a plain link. W0010 stays in the catalogue and is no longer given.

The rules for a nested story, a story inside braces, `A, B -> C`, two stories with one name and a bare fact in a story come from ADR-184. Resolving `show <lens> of <story>` and the quote fix inside a story are in 0185. The E0301 criterion moved to LENS-57 and LENS-58, because `needs()` skips a lens that is not drawn (`check.rs:630`).

## Acceptance criteria

- [ ] `examples/checkout.horse` lowers to one story `checkout` with 7 steps in source order. A test in `crates/horsegirl-core/tests/model.rs` holds this.
- [ ] A link written twice in one story is two steps and one link. The same test file holds this.
- [ ] `horsegirl check examples/checkout.horse` gives no W0010.
- [ ] Each form that ADR-184 names gives the diagnostic it decides, and a test holds each one.
- [ ] A benchmark run is in `bench/runs`, and its scores are not lower than the last run.

## 2026-11-25

From the review of item 23 (PR #27): inside braces, the fix for 'Sensors: wind -> Hub' is 'Sensors: "wind -> Hub"', a fact. In a story block the author meant a link, so the fix there must be '"Sensors: wind" -> Hub'.
