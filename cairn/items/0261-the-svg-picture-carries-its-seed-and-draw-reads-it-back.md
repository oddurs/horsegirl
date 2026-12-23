---
id: 261
uid: 330f99f4-1fab-4e23-a7c4-611a0dc8b90a
title: The SVG picture carries its seed, and draw reads it back
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 76
- 268
created: 2026-12-01
updated: 2026-12-23
closed_at: 2026-12-23
priority: p2
risk: low
surface: svg
area: render
effort: m
related:
- 78
---

## Problem

A picture keeps its shape across edits only when the next draw has the seed of the picture that a reader saw (0076). The CLI keeps no state between two runs. SPIKE-75 decided that the seed lives in the picture, not in git and not in a sidecar file. Its Answer weighs the four options.

## Proposal

The SVG that `draw` writes holds the `NamedSeed` (0268) of its picture, in a `<metadata>` element with the id `horsegirl-seed`.

- The first line names the format, its version, the lens and the unit: `horsegirl-seed 1 flow px`.
- Each further line is one entry, keyed by name as `NamedSeed` keys it. A name is quoted as the formatter quotes it.
- Each number is in the shortest form that reads back to the same `f64`; Rust's `{}` for `f64` does this.

SPIKE-75 measured the size: 523 bytes for `examples/checkout.horse` (its SVG is 6.4 KB), and 12 KB for `corpus/horse/0208.horse` (40 KB).

**Determinism.** The output of `draw` is a function of the source, the options and the seed. With a seed, the earlier SVG is an input like the source. The same three inputs give the same bytes. A draw seeded with its own picture gives that picture again (SPIKE-75, 250 of 250 diagrams), so a second `draw -o x.svg` with no edit changes no byte. The changelog and `docs/design.md` state this contract.

**Where the seed comes from.**

- `draw -o x.svg` reads the seed from `x.svg` when that file exists and holds a valid seed for the same lens and unit. `--fresh` ignores it.
- `--seed <svg>` reads the seed from another picture, on `draw`, `describe` and `diff`. For `diff`, the seed applies to the picture of the first version.
- The MCP tools `draw`, `describe` and `diff` take the text of a seed as a parameter. `describe` and the MCP tools never look for a file on their own.

**Checks.** A seed is used only when the format is version 1 and the lens and the unit match. Every number must be finite, and every centre and edge at most 10^7 in size. Every rank must be lower than the number of things. An entry that fails is dropped. A seed with another lens, unit or format is ignored. A missing seed, in an `x.svg` that exists but holds no seed, is ignored too. SVGO and most editors strip `<metadata>`. In every such case `draw` prints a note that names the reason, and draws unseeded. The seed only sets where the solver starts. The solver may move anything, so the rule "a file does not place a thing by hand" still holds.

**Text.** A text picture has no metadata. `draw --text` and the terminal pictures are always unseeded. `--seed` with a text picture is an error that says so.

**The action.** The GitHub Action draws each file unseeded, because it keeps no earlier picture. A picture diff on a pull request comes from `diff` (0078, 0079), which has both versions.

**Merge conflicts.** A committed SVG already conflicts when two branches redraw it. After a merge, `draw -o x.svg` with the merged source and either side's SVG gives a valid picture. `--fresh` starts again.

## Acceptance criteria

- [x] `horsegirl draw examples/checkout.horse -o x.svg` run twice gives the same bytes both times.
- [x] After the edit `crates/horsegirl-core/tests/edits/checkout/v0.horse` to `v1.horse`, `draw -o x.svg` over the picture of v0 gives the picture that the layout gives with the seed of v0. `--fresh` gives the unseeded picture.
- [x] `describe --seed x.svg` prints the size and the crossings of the picture in `x.svg`.
- [x] A seed with another lens, another unit, format 2, a NaN or a rank past the graph is ignored or dropped, and the note names the reason. An `x.svg` passed through `svgo` draws unseeded with a note.
- [x] `diff --seed a.svg a.horse b.horse` draws `a` with that seed.
- [x] `draw --text --seed x.svg` fails with a message that says text pictures take no seed.
- [x] The golden SVGs change only by the `<metadata>` element. The changelog states the element and the determinism contract.

## Proposed risk: low -> medium (Oddur Sigurdsson, 2026-12-01)

SPIKE-75 review: the seed in the SVG makes an earlier picture an input of draw, which changes the determinism contract, and it reads numbers from files that tools and people may edit.

## 2026-12-01

SPIKE-75 revised this body on 2026-12-01 after a review: the determinism contract, the checks on seed values, --seed on diff, the rule for text pictures, the note when a tool strips the metadata, the action, merge conflicts, and the measured seed sizes.

## Proposed priority: p2 -> p1 (Oddur Sigurdsson, 2026-12-01)

SPIKE-75: without it, the shape that 0076 keeps is lost between two CLI runs; the v0.3 outcome 'a layout keeps its shape when the source changes' needs it for committed pictures.

## 2026-12-01

The p1 priority proposal of the first SPIKE-75 round was not withdrawn on purpose. The body rewrite of the second round replaced the section that held it. It is proposed again with the same reason.

## 2026-12-23

Evidence, 2026-12-23. Criteria 1, 3, 5: tests in crates/horsegirl/tests/cli.rs, mod seed. Criterion 2: the same module; checkout v0 to v1 gives the same bytes seeded and fresh, so compiler v0 to v1 is the case where the two differ. Criterion 4: crates/horsegirl-core/tests/seed_text.rs, and a run of svgo by hand. Criterion 6: the CLI has no --text option, so the message is on draw --to text --seed. Criterion 7: 264 .horse files give the same SVG as main apart from the metadata element; no golden SVG changed. The WebAssembly package is 317758 B (main: 316856 B). A trait object for the seed closure linked the seeded layout into the package (about +14 KB), so pictures_seeded is generic.
