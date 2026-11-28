---
id: 160
uid: 78a6dc66-bb5e-42c3-be6b-902d80120a6c
title: The SPIKE-21 prototype leaves the tree now that the server exists
type: chore
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-25
updated: 2026-11-28
closed_at: 2026-11-28
priority: p2
surface: none
area: mcp
effort: s
related:
- 38
risk: low
---

## Problem

`spikes/mcp/` holds the throwaway prototype of SPIKE-21. `horsegirl mcp` (0038) now serves the same tools from the binary, with tests. The prototype has its own `Cargo.lock` with a second copy of the rmcp tree, so a dependency update must touch it or let it go stale. A reader can take it for the real server.

## Proposal

Delete `spikes/mcp/`. Change the Evidence section of SPIKE-21 to say that the prototype was removed and that 0038 holds its tests, so the answer does not point at a path that is gone.

## Acceptance criteria

- [x] `spikes/mcp/` is not in the tree.
- [x] `git grep -n 'spikes/mcp'` prints only lines in dated sections of items, or in this item.
- [x] `scripts/task check` passes.

## Proposed risk:  -> low (Oddur Sigurdsson, 2026-11-25)

It deletes a prototype that no build, test or document depends on.

## 2026-11-28

Criterion 1: test -e spikes/mcp printed PRESENT not; git rm -r removed nine files (Cargo.toml, Cargo.lock, src/main.rs, check.golden.json, README.md, .gitignore). ls spikes shows 0019-text-metrics and layered-layout only.

## 2026-11-28

Criterion 2: git grep -n 'spikes/mcp' prints three kinds of line: 0038 line 39 and SPIKE-21 line 210, both in dated sections (## 2026-11-25); and 0160 itself. SPIKE-21 Answer lines 128-139 no longer name the path.

## 2026-11-28

Criterion 3: scripts/task check exited 0. Log at .scratch/160/check.log: 16 'test result: ok' lines, 0 FAILED, biome lint passed, lighthouse every score 95 or more, a11y no serious finding.

## 2026-11-28

Correction to the criterion 1 note: the check printed 'criterion 1: spikes/mcp absent' (test -e spikes/mcp failed, so the path is gone).
