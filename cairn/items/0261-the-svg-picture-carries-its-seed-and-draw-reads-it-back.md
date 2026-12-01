---
id: 261
uid: 330f99f4-1fab-4e23-a7c4-611a0dc8b90a
title: The SVG picture carries its seed, and draw reads it back
type: feature
status: backlog
milestone: v0.3
depends_on:
- 76
created: 2026-12-01
updated: 2026-12-01
priority: p2
risk: low
surface: svg
area: render
effort: m
related:
- 78
---

## Problem

A picture keeps its shape across edits only when the next draw has the seed of the picture that a reader saw (0076). The CLI keeps no state between two runs. SPIKE-75 decided that the seed lives in the picture: not in git, and not in a sidecar file.

## Proposal

The SVG that `draw` writes holds the `NamedSeed` of its picture in a `<metadata>` element with the id `horsegirl-seed`. The first line names the format and its version, `horsegirl-seed 1`, and the lens and the unit of the picture. Each further line is one entry, keyed by name as `lens::NamedSeed` keys it, with each number in the shortest form that reads back to the same `f64` (Rust's `{}` for `f64` does this). A name is written as the formatter quotes it.

`draw -o x.svg` reads the seed from `x.svg` when that file exists and holds a seed of format 1 for the same lens and unit. `--fresh` ignores it. `--seed <svg>` reads the seed from another picture. `describe --seed <svg>` describes the seeded picture, so that an agent reads back the picture that `draw` writes. A seed of another format, lens or unit is ignored, with a note that says so. The MCP tools `draw` and `describe` take the same seed as a parameter.

SPIKE-75 showed that a draw seeded with its own picture gives the same picture, so a second `draw -o x.svg` with no edit gives the same bytes.

## Acceptance criteria

- [ ] `horsegirl draw examples/checkout.horse -o x.svg` run twice gives the same bytes both times.
- [ ] After the edit `crates/horsegirl-core/tests/edits/checkout/v0.horse` to `v1.horse`, `draw -o x.svg` over the picture of v0 gives the picture that `layout` gives with the seed of v0, and `--fresh` gives the unseeded picture.
- [ ] `describe --seed x.svg` prints the size and the crossings of the picture in `x.svg`.
- [ ] A seed with another lens, another unit or format 2 is ignored, and the note names the reason.
- [ ] The golden SVGs change only by the `<metadata>` element, and the changelog states the new element.

## Proposed priority: p2 -> p1 (Oddur Sigurdsson, 2026-12-01)

SPIKE-75: without it, the shape that 0076 keeps is lost between two CLI runs; the v0.3 outcome 'a layout keeps its shape when the source changes' needs it for committed pictures.
