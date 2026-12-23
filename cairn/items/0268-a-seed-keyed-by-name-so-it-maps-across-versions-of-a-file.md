---
id: 268
uid: 095739be-8018-4b31-99ef-fc5ba989c78d
title: A seed keyed by name, so it maps across versions of a file
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 267
created: 2026-12-01
updated: 2026-12-21
closed_at: 2026-12-21
priority: p2
risk: low
surface: none
area: lens
effort: s
related:
- 75
---

## Problem

`layout::Seed` is in the indices of one graph. After an edit, the indices change. The CLI, `diff` and the playground need a seed that survives an edit.

## Proposal

`lens::NamedSeed` holds the same data as `layout::Seed`, keyed by name:

- a thing that is a node, by its name;
- a group, by its name;
- a link, by the names of its two ends and its place among the links with those two names. The first `A -> B` is 1, the second is 2.

`lens::draw_in` takes an `Option<&NamedSeed>` and returns the new `NamedSeed` with the scene. Mapping a `NamedSeed` onto a graph gives a `layout::Seed`. An entry with no earlier entry of the same name and the same kind gets `None`. So a thing that a fold turns from a group into a box gets no node seed, and the things inside a folded group get none when it opens again. A renamed thing is a new thing. A `NamedSeed` also records its lens and its unit, px or cells. A seed of another lens or unit is not used. Mapping sets `Seed::complete` (0267) when no name of the graph is new and no name of the seed is gone.

## Acceptance criteria

- [x] For every file of `corpus/horse`, mapping the `NamedSeed` of its picture back onto its own graph gives the same `layout::Seed`.
- [x] On each of the 20 recorded edits, every thing in both versions gets its earlier entry, and every new thing gets `None`.
- [x] A test folds a group at depth 1: the folded box gets no node seed, and the picture still draws.
- [x] A test with two links `A -> B` maps each to its own earlier bends.

## Proposed priority: p2 -> p0 (Oddur Sigurdsson, 2026-12-01)

SPIKE-75 split 0076 (p0 in v0.3) into this item; 0076 cannot close without it.

## 2026-12-21

Added lens::NamedSeed, LinkKey, LinkSeed and SeedUnit in crates/horsegirl-core/src/lens/seed.rs, updated lens::draw_in to take Option<&NamedSeed> and return (Scene, Option<NamedSeed>), and added tests/named_seed.rs covering corpus/horse round-trip, all 20 recorded edits, depth-1 group folding and reopening, parallel A -> B links, lens/unit mismatch, and renamed things. scripts/agent check exited 0.
