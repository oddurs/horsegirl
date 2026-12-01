---
id: 76
uid: aa72a1ad-8690-4af0-bf31-c7c7744317a6
title: Layout that keeps its shape across edits
type: feature
status: backlog
milestone: v0.3
depends_on:
- 75
- 268
- 270
created: 2026-11-25
updated: 2026-12-01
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

SPIKE-75 set each threshold from its test sets B and LX, with a margin; the spike's value is in brackets. Those sets are now spent, so the gate uses new generator seeds that nobody has run. "Moved" is `layout::moved` of 0267. "Raw" counts things whose centre moved more than half their box in either axis, with no alignment. Each picture is seeded with the picture before it in its chain, through `lens::NamedSeed`, with the flow lens.

- Chains G: 12 chains of 5 edits, specs `0012@61 0024@62 0044@63 0054@64 0071@65 0097@66 0115@67 0130@68 0150@69 0181@70 0193@71 0213@72`.
- Long chains GL: 6 chains of 30 edits, specs `0003@81 0128@82 0155@83 0183@84 0204@85 0232@86`.
- Small additions: 100 for each of `0012@91 0024@92 0044@93 0054@94 0071@95 0097@96 0115@97 0130@98 0150@99 0181@100 0193@101 0213@102`, 1200 in all. Each one is a new thing with one link to or from a random thing of the unedited file.
- Large additions: 100 for each of `0142@103 0096@104 0137@105 0182@106 0235@107 0208@108`. These files have 30 to 148 links.

## Acceptance criteria

- [ ] On G, moved is at most 0.65 times the unseeded total in px (B: 0.52) and 0.6 times in cells (0.44). Raw is at most 0.65 times in px (0.50) and 0.85 times in cells (0.73).
- [ ] On G, the crossings added are at most the unseeded total plus 10, in px (B: +15 against +23) and in cells (+16 against +11).
- [ ] On GL, moved is at most 0.5 times the unseeded total in px (LX: 0.40) and in cells (0.40). The crossings added are at most the unseeded total in px (+180 against +201) and in cells (+179 against +218). The mean area is at most 1.05 times the unseeded area (1.01 and 1.03).
- [ ] Of the small additions, at least 70 % move fewer than three other things in px (B's 12 files: 80.1 %) and at least 63 % in cells (72.9 %).
- [ ] For each file of the large additions, the mean moved is at most 0.7 times the mean moved of the unseeded picture, in px and in cells (the spike's files with 25 or more things: at most 0.49 and 0.64). Pooled over those files it is at most 0.6 times (0.41 and 0.48).
- [ ] Over all the additions, the crossings added are at most 1.3 times the unseeded total (B: px 1.16 times, cells 0.67 times).
- [ ] No picture in these tests is more than 1.3 times the unseeded area.

## 2026-12-01

SPIKE-75, revised after review: this item is now the end-to-end proof. The design is split into 0267 (Seed, still), 0269 (edit phases), 0270 (choice and area guard) and 0268 (NamedSeed). The thresholds come from the spike's held-out sets with a margin, not from the 20 recorded edits, which the first version tuned on. Effort lowered from l to m because the code moved to the four items.

## 2026-12-01

Second SPIKE-75 review, 2026-12-01: the gate now runs on new generator seeds (B and LX are spent), splits the additions into 12 small files and 6 large ones (0142, 0096, 0137, 0182, 0235, 0208), and bounds the large files by mean moved against the unseeded picture, because 12 of the 13 earlier files had only 8 to 17 things.
