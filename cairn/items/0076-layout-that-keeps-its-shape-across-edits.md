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

This item proves the whole on data that chose nothing. It ports two generators from `spikes/stable-layout/prototype.patch` into a test: `chain` (random chains of edits) and `adds` (single additions). It then holds the thresholds below. Each threshold comes from the spike's test sets with a margin. The spike's value is in brackets. "Moved" is the rule of 0270. "Raw" counts things whose centre moved more than half their box in either axis, with no alignment. Each picture is seeded with the picture before it in its chain, through `lens::NamedSeed`, with the flow lens.

- Set B: 12 chains of 5 edits, specs `0012@21 0024@22 0044@23 0054@24 0071@25 0097@26 0115@27 0130@28 0150@29 0181@30 0193@31 0213@32`.
- Set LX: 6 chains of 30 edits, specs `0003@51 0128@52 0155@53 0183@54 0204@55 0232@56`.
- Additions: 100 for each of `0012@21 0024@22 0044@23 0054@24 0071@25 0097@26 0115@27 0130@28 0150@29 0181@30 0193@31 0213@32 0142@33`, 1300 in all. Each one is a new thing with one link to or from a random thing of the unedited file.

## Acceptance criteria

- [ ] On set B, moved is at most 0.65 times the unseeded total in px (0.52) and 0.6 times in cells (0.44). Raw is at most 0.65 times in px (0.50) and 0.85 times in cells (0.73).
- [ ] On set B, the crossings added are at most the unseeded total plus 10, in px (+15 against +23) and in cells (+16 against +11).
- [ ] On set LX, moved is at most 0.5 times the unseeded total in px (0.40) and in cells (0.40). The crossings added are at most the unseeded total in px (+180 against +201) and in cells (+179 against +218). The mean area is at most 1.05 times the unseeded area (1.02 and 1.03).
- [ ] Of the 1300 additions, at least 70 % move fewer than three other things in px (77.0 %) and at least 63 % in cells (70.7 %). The mean moved is at most 2.0 in px (1.60) and 2.6 in cells (2.14). The crossings added are at most 1.3 times the unseeded total (px 1.16 times, cells 0.67 times).
- [ ] No picture in these tests is more than 1.3 times the unseeded area.

## 2026-12-01

SPIKE-75, revised after review: this item is now the end-to-end proof. The design is split into 0267 (Seed, still), 0269 (edit phases), 0270 (choice and area guard) and 0268 (NamedSeed). The thresholds come from the spike's held-out sets with a margin, not from the 20 recorded edits, which the first version tuned on. Effort lowered from l to m because the code moved to the four items.
