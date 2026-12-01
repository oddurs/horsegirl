---
id: 280
uid: 116846b2-36cc-4204-a5ca-0d593749ae54
title: verify holds a citation on a line of facts
type: feature
status: backlog
milestone: later
depends_on:
- 77
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: low
surface: diagnostics
effort: s
area: check
related:
- 258
---

## Problem

ADR-258 keeps a citation on a line of facts, as in `Orders { owner: Commerce }  @ catalog-info.yaml:44`, and `verify` does not read it. An imported owner fact then goes stale in silence. SPIKE-89 found that an owner is the main fact a service catalog adds, so an importer of a catalog needs this.

## Proposal

Let `verify` hold a citation on a line of facts as it holds one on a link: the cited line must name the thing, or one of the things, that the line gives facts to. Use the same name match and the same codes (`E0700` to `E0703`) as for a link. A line of names with a citation (`A, B  @ x:3`) stays unverified. Record the change in ADR-258 or in a new decision that supersedes it.

## Acceptance criteria

- [ ] `verify` reports `E0703` for `Orders { owner: Commerce }  @ f.yaml:2` when line 2 of `f.yaml` does not name `Orders`, and reports nothing when it does.
- [ ] Every test of `crates/horsegirl-core/tests/verify.rs` that passes today still passes.
- [ ] `docs/diagnostics.md` and the decision state the rule for a line of facts.

## Proposed milestone: later -> v0.3 (Oddur Sigurdsson, 2026-12-01)

The v0.3 outcome says facts cite their evidence. An owner fact is a fact, and today verify skips its citation (ADR-258), so a stale owner passes in silence. The work is small (effort s) and touches only verify.
