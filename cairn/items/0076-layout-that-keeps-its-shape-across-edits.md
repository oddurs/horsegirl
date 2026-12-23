---
id: 76
uid: aa72a1ad-8690-4af0-bf31-c7c7744317a6
title: Layout that keeps its shape across edits
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 75
- 268
- 270
created: 2026-11-25
updated: 2026-12-23
closed_at: 2026-12-23
priority: p0
risk: high
surface: none
effort: m
area: layout
track:
- pictures
---

## Problem

One new node can rearrange a whole picture. Readers lose their place and picture diffs become noise.

## Proposal

SPIKE-75 designed the seeded layout and split the work:

- 0267: the `Seed` type, and a picture seeded with itself does not move.
- 0269: after an edit, the kept picture keeps the rest in place.
- 0270: the choice between kept, swept and fresh, with an area guard.
- 0268: a seed keyed by name, so that it maps across versions.

This item proves the whole on data that chose nothing. It ports two generators from `spikes/stable-layout/prototype.patch` into a test: `chain` (random chains of edits) and `adds` (single additions). It holds the thresholds below.

SPIKE-75 set each threshold from its test sets B and LX with a margin, then ran the gate below once, at commit `aad12b3` of its branch (second review, 2026-12-01). Four of its first bounds failed there, and the lead set the bounds below after that run, without retuning the method. The gate seeds are now spent too. **The final acceptance runs on new generator seeds, chosen when this item is built and written into this item before the run.** Each criterion gives the spike's B or LX value and its gate value.

"Moved" is `layout::moved` of 0267. "Raw" counts things whose centre moved more than half their box in either axis, with no alignment. Each picture is seeded with the picture before it in its chain, through `lens::NamedSeed`, with the flow lens. "Unseeded" is the fresh layout of the same edited file.

The gate that the spike ran, as the shape of the final one:

- Chains G: 12 chains of 5 edits, specs `0012@61 0024@62 0044@63 0054@64 0071@65 0097@66 0115@67 0130@68 0150@69 0181@70 0193@71 0213@72`.
- Long chains GL: 6 chains of 30 edits (180 edits), specs `0003@81 0128@82 0155@83 0183@84 0204@85 0232@86`.
- Small additions: 100 for each of `0012@91 0024@92 0044@93 0054@94 0071@95 0097@96 0115@97 0130@98 0150@99 0181@100 0193@101 0213@102`, 1200 in all. Each is a new thing with one link to or from a random thing of the unedited file.
- Large additions: 100 for each of `0142@103 0096@104 0137@105 0182@106 0235@107 0208@108` (21 to 88 things, 30 to 148 links), 600 in all.

The final run keeps the files and changes only the seeds.

What the gate measured, method against unseeded:

| | px | cells |
| --- | --- | --- |
| G moved | 128 against 270 (0.47) | 161 against 305 (0.53) |
| G raw | 212 against 390 (0.54) | 336 against 495 (0.68) |
| G crossings added | +14 against +16 | +10 against +8 |
| GL moved | 669 against 1605 (0.42) | 635 against 1717 (0.37) |
| GL crossings added | +114 against +115 | +99 against +102 |
| GL area, mean and worst | 1.03, 1.28 | 1.07, 1.29 |
| small additions, fewer than three | 80.2 % | 73.7 % |
| large additions, mean moved against unseeded | 0142 0.51, 0096 0.37, 0137 0.87, 0182 0.60, 0235 0.99, 0208 0.47; pooled 0.63 | 0142 0.53, 0096 0.48, 0137 0.09, 0182 0.50, 0235 0.95, 0208 0.12; pooled 0.43 |
| all additions, crossings of the method less the unseeded picture's, summed | -743 over 1800 | -960 over 1800 |

On `0235` the method gives almost nothing over the unseeded layout: 6.60 against 6.67 moved in px, 7.93 against 8.32 in cells. On `0137` in px, only 28 of 100 additions move fewer than three other things (unseeded: 11). Item 0273 looks into both. This item does not wait for it.

## Acceptance criteria

- [x] On the chains, moved is at most 0.65 times the unseeded total in px (B 0.52, gate 0.47) and 0.6 times in cells (0.44, 0.53). Raw is at most 0.65 times in px (0.50, 0.54) and 0.85 times in cells (0.73, 0.68).
- [x] On the chains, the crossings added are at most the unseeded total plus 10, in px (B +15 against +23; gate +14 against +16) and in cells (+16 against +11; +10 against +8).
- [x] On the long chains, moved is at most 0.5 times the unseeded total in px (LX 0.40, gate 0.42) and in cells (0.40, 0.37). The crossings added are at most the unseeded total plus 2 for each 10 edits, which is plus 36 for 180 edits (LX: +180 against +201 px, +179 against +218 cells; gate: +114 against +115, +99 against +102). The mean area is at most 1.10 times the unseeded area (LX 1.01 and 1.03; gate 1.03 and 1.07).
- [x] Of the small additions, at least 70 % move fewer than three other things in px (B's 12 files 80.1 %, gate 80.2 %) and at least 63 % in cells (72.9 %, 73.7 %).
- [x] For each file of the large additions, the mean moved is at most 1.1 times the unseeded picture's mean moved, in px and in cells (gate worst: `0235`, 0.99 px and 0.95 cells; 0273 tracks that file). Pooled over those files it is at most 0.7 times in px (gate 0.63) and 0.6 times in cells (gate 0.43).
- [x] For each addition, take the crossings of the method's picture less the crossings of the unseeded picture of the same edited file. Summed over all additions, this is at most 0.1 times the number of additions: 180 for 1800 (B: px +65 and cells -84 over 1300; gate: px -743 and cells -960 over 1800).
- [x] No picture in these tests is more than 1.3 times the unseeded area.

## 2026-12-01

SPIKE-75, revised after review: this item is now the end-to-end proof. The design is split into 0267 (Seed, still), 0269 (edit phases), 0270 (choice and area guard) and 0268 (NamedSeed). The thresholds come from the spike's held-out sets with a margin, not from the 20 recorded edits, which the first version tuned on. Effort lowered from l to m because the code moved to the four items.

## 2026-12-01

Second SPIKE-75 review, 2026-12-01: the gate now runs on new generator seeds (B and LX are spent), splits the additions into 12 small files and 6 large ones (0142, 0096, 0137, 0182, 0235, 0208), and bounds the large files by mean moved against the unseeded picture, because 12 of the 13 earlier files had only 8 to 17 things.

## 2026-12-01

Third SPIKE-75 review, 2026-12-01: the gate ran once at aad12b3 and four first bounds failed (GL cells area 1.07 > 1.05; large files 0137 px 0.87 and 0235 0.99/0.95 > 0.7; pooled large px 0.63 > 0.6). The additions crossings ratio passed only because both totals were negative. By the lead's decision the method was not retuned: the bounds are now large files <= 1.0x per file and pooled <= 0.7x px / 0.6x cells, GL area <= 1.10, GL crossings <= unseeded + 36, additions crossings additive against the unseeded picture of the same file (<= 0.1 per addition). The final acceptance runs on new seeds recorded here when the item is built. 0273 covers 0137 and 0235; this item does not depend on it.

## 2026-12-23

Seeds of the final run, chosen before any run. No earlier measurement used them: the spike used 1 to 12, 21 to 33, 41 to 46, 51 to 56, 61 to 72, 81 to 86 and 91 to 108. The files are those of the gate.

- Chains, 12 of 5 edits: 0012@7601 0024@7602 0044@7603 0054@7604 0071@7605 0097@7606 0115@7607 0130@7608 0150@7609 0181@7610 0193@7611 0213@7612.
- Long chains, 6 of 30 edits: 0003@7621 0128@7622 0155@7623 0183@7624 0204@7625 0232@7626.
- Small additions, 100 each: 0012@7631 0024@7632 0044@7633 0054@7634 0071@7635 0097@7636 0115@7637 0130@7638 0150@7639 0181@7640 0193@7641 0213@7642.
- Large additions, 100 each: 0142@7651 0096@7652 0137@7653 0182@7654 0235@7655 0208@7656.

How the run measures, fixed with the seeds. Generators: chain and adds of the prototype, unchanged. Pictures: the flow lens, px at size 14 and cells, seeded through lens::NamedSeed and drawn by layout::layout, as lens::draw_in does. Moved: layout::moved over the names in both pictures. Raw: the centre of a thing moved more than half its earlier box in either axis. Crossings: the count of the layout over its paths. Crossings added on a chain: the sum over edits of the picture less the picture before it. Area: the right edge of the furthest box times the bottom edge of the lowest box, over things, as SPIKE-75 and the guard of 0270 read it. Unseeded: the fresh layout of the same text, and the fresh layout of the version before it on the same chain. The harness is checked on the spent seeds of the gate before it runs once on these.

## 2026-12-23

The run on the recorded seeds, once, at commit 5703f94b: crates/horsegirl-core/tests/stability.rs, 3 tests passed, all 7 criteria hold. Method against unseeded, px then cells.

1. Chains: moved 143 against 317 (0.451), 179 against 395 (0.453). Raw 200 against 414 (0.483), 393 against 527 (0.746).
2. Chains, crossings added: +23 against +14, bound +24; +17 against +28.
3. Long chains: moved 697 against 1589 (0.439), 650 against 1698 (0.383). Crossings added +193 against +260, +183 against +228. Mean area 1.026, 1.056.
4. Small additions, fewer than three moved: 962 of 1200 (80.2 %), 888 of 1200 (74.0 %). The lowest file in px is 0115, 45 of 100.
5. Large additions, mean moved against unseeded, per file: px 0142 0.544, 0096 0.297, 0137 0.843, 0182 0.507, 0235 0.936, 0208 0.284, pooled 0.589; cells 0.503, 0.343, 0.061, 0.404, 0.926, 0.118, pooled 0.378.
6. Crossings less the unseeded picture, over 1800 additions: -543, -969.
7. Worst area: 1.293 (long chains, cells).

The margin of criterion 2 in px is one crossing. Before the run, the harness was checked on the spent seeds of the gate: it gives the px numbers of the gate for the chains (128 against 270, raw 212 against 390, crossings +14 against +16) and every unseeded total. Its method numbers for the long chains and for cells differ from those in the 0270 note (cells long chains 696, that note has 616). The cause is not known: that note does not keep its harness.
