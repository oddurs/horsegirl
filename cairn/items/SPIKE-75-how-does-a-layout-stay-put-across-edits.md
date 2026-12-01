---
id: 75
uid: d92f1b3c-2eb3-480a-a94c-28c957158808
title: How does a layout stay put across edits?
type: spike
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 32
created: 2026-11-25
updated: 2026-12-01
closed_at: 2026-12-01
priority: p0
risk: high
surface: none
effort: l
area: layout
track:
- pictures
---

## Question

How does the layered solver use earlier positions so that a small edit moves few nodes, and where do the earlier positions come from?

## Why it matters

Stability is the property no open tool has. The design decides whether a sidecar file exists, which is a contract.

## Time box

Five days.

## Answer

Revised on 2026-12-01 after a review. The first answer chose its weight on
the 20 recorded edits, which it then reported. It counted moves only against
the most common shift, and it did not measure long chains. This answer
chooses on tuning data and reports test data that the choice never saw.

### Conclusion

The layered solver keeps an earlier picture in four steps:

1. **Rank.** A thing keeps its earlier rank unless a link needs a higher one.
2. **Order.** Each rank keeps its earlier order. A new box goes to the mean
   position of its neighbours.
3. **Place.** The place phase starts at the earlier positions, with each new
   box at the mean of its neighbours. It runs from two starts: pushed down
   from there, and pushed up. The start that leaves fewer things off their
   earlier place stays. Things are counted against the top edge of the
   picture.
4. **Choice.** After an edit, three candidates are drawn: the kept picture, a
   crossing search that starts from the kept order, and the fresh picture.
   A candidate more than 1.3 times the area of the fresh picture is out. Of
   the rest, the lowest `crossings + 0.5 × moved` stays. The fresh picture is
   always a candidate, so the area guard is also the reset rule: when no kept
   picture fits, the picture starts again.

When the new graph has exactly the entries of the earlier graph (no new
thing, group or link, and none gone), no candidate but the kept picture is
weighed. With no edit at all, the kept picture is exactly the earlier picture.
The area guard still applies to it, because a label-only edit has the same
entries and a wider label can grow the picture. That costs one unseeded draw.
Adding this guard changed no number on B, LT or the recorded edits. Every other edit, a removed link included,
runs the guarded choice. A second review probed a looser rule: kept picture
alone whenever every entry of the new graph has a seed. Under that rule a
removed link skips the area guard, and the worst area rose to 1.38 times
fresh on B in cells and 1.44 on LT in px.

The earlier positions live in the picture. `draw` writes the seed into the SVG
in a `<metadata>` element. The seed does not come from git, and there is no
sidecar file. The comparison is under "Where positions live".

What this buys, on test data:

| measure | px | cells |
| --- | --- | --- |
| things that move more than half a box, raw, against fresh | about half | about two thirds |
| crossings added, against fresh | fewer on chains; more on single additions (+460 against +395) | fewer on long chains and single additions; 5 more on 60 short edits |
| area against fresh | mean 0.97 to 1.01, worst 1.30 | mean 0.97 to 1.03, worst 1.29 |

The first answer said "about a fifth of fresh". That number was aligned
on the most common shift and measured on the tuning edits. Unaligned, on
held-out data, the honest number is about half.

### What the seed carries

The picture moves no thing when it is seeded with itself only when the seed
carries all of these, for the entries of the graph:

- For each thing: its rank, and its centre along the rank.
- For each bend of a link: its rank, and its centre along the rank.
- For each end of a link at a group: the centre of its port along the rank.
- For each group: its top and bottom edge along the rank.
- On cells: the extra label room that the layout gave each link.
- Every number before the layout rounds it to whole cells.

The place phase must also start at the seed, not from a packed picture.

Results on 250 diagrams with 2824 things (`corpus/horse`,
`spikes/layered-layout/corpus`, `examples`), each seeded with its own
picture and no edit:

| seed | px: things moved | cells: things moved |
| --- | --- | --- |
| centres of things only (SPIKE-18 prototype, 10 diagrams) | 33 of 189 | not measured |
| things, bends, ports, group edges; the place phase starts packed | 24, in 16 diagrams | not measured |
| things, bends, group edges, no ports | 93, in 13 diagrams | 100, in 16 diagrams |
| all, read from the picture after it is rounded to cells | (px is not rounded) | 219, in 84 diagrams |
| all, unrounded, without the label rooms | 0 | 6, in 1 diagram (`0181`) |
| all | **0** | **0** |

With the full seed, every picture equals its seed's picture in px and in
cells, for all 250 diagrams. The sweep candidate fails this run on one
diagram (11 things), so the no-edit run uses the kept picture only.

### How moves are counted

The choice and every table count a thing of both pictures as **moved** when
any of these is true. This is the union of three rules, and the choice uses
the same rule.

- Its rank shift differs from the most common rank shift.
- Its shift along the rank, rounded to the nearest half unit, differs from
  the most common rounded shift. A tie between two shifts goes to the
  smaller size, then to the larger value.
- Another shared thing that had the same rank before and has the same rank
  now is on the other side of it.

The tables also give a stricter count with no alignment: things whose centre
moved more than half their box in either axis ("raw > half box"). A count
aligned on the median shift is in the same column group.

### The data sets

The chains are random edits of corpus files from the generator `chain` in
`spikes/stable-layout`. Each edit adds a thing with a link, adds a link
between two things, removes a link, or adds a thing between two things.

- **Tuning set A**: 12 chains of 5 edits (60 edits, 1465 shared things).
- **Tuning long chains LT**: 6 chains of 30 edits (180 edits).
- **Test set B**: 12 chains of 5 edits on 12 other files (60 edits, 842 shared things).
- **Test long chains LX**: 6 chains of 30 edits on 6 other files (180 edits).
- **The 20 recorded edits** in `crates/horsegirl-core/tests/edits`. They
  tuned nothing in this answer.

### Choosing the weight and the guard

On A and LT, the grid was weight 0.5, 1 and 2; area limit 1.15, 1.3 and
none; crossing limit 0, 3 and none above the fresh picture. The rule was
fixed before the test sets ran. Keep the points that add no more crossings
than fresh and stay within 1.3 times the fresh area, in all four tuning
tables. Of those, take the one with the fewest moved things. It is weight
0.5, area limit 1.3, no crossing limit (2078 moved). The next is weight 2
with crossing limit 3 (2469).

Without an area limit, long chains drift. On LT, weight 2 with no guard
averages 1.38 times the fresh area, worst 3.05, with 85 of 180 pictures over
1.25. In cells the mean is 1.68, worst 3.70. Weight 2 adds more crossings
than fresh on A in px (+39 against +36). With the 1.3 area limit it also adds
more on LT in cells (+325 against +273). A crossing limit cost moves and
saved few crossings on LT: weight 0.5 with the 1.3 area limit moved 1028 and
added +209 with a crossing limit of 3, against 841 and +217 with none.

### Test results

Totals over each set. "Moved" is the union rule. "Raw" is "raw > half box".
"Area" is the mean and the worst ratio to the fresh area.

| set | candidate | px moved | px raw | px crossings added | px area | cells moved | cells raw | cells crossings added | cells area |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| B | fresh | 257 | 400 | +23 | 1.00 | 323 | 422 | +11 | 1.00 |
| B | **chosen** | 134 | 201 | +15 | 0.97, 1.30 | 143 | 307 | +16 | 0.97, 1.27 |
| B | weight 2, no guard (first answer) | 101 | 174 | +40 | 1.04, 1.57 | 94 | 247 | +39 | 1.02, 1.64 |
| LX | fresh | 1437 | 1566 | +201 | 1.00 | 1517 | 2066 | +218 | 1.00 |
| LX | **chosen** | 571 | 769 | +180 | 1.01, 1.29 | 612 | 1280 | +179 | 1.03, 1.29 |
| LX | weight 2, no guard (first answer) | 389 | 621 | +219 | 1.27, 2.11 | 338 | 1211 | +202 | 1.25, 2.17 |
| recorded 20 | fresh | 187 | 247 | +42 | 1.00 | 210 | 281 | +27 | 1.00 |
| recorded 20 | **chosen** | 99 | 141 | +36 | 1.01, 1.09 | 93 | 226 | +16 | 1.06, 1.26 |

Other counts for the chosen rule. On B px it changes rank or order for 54
things against 136 for fresh. Aligned on the median shift, 150 move more
than half a box, against 270. The first answer's rule moves fewer things.
But on B it adds +40 and +39 crossings against +23 and +11 for fresh, and on
LX it lets a picture grow to more than twice the fresh area.

Single additions, a new thing with one link to or from a random thing, 100 for
each file (generator `adds` in `spikes/stable-layout`). Pooled:

| files | additions | px: move fewer than three | px: mean moved | px: crossings added (fresh) | cells: fewer than three | cells: mean moved | cells: crossings added (fresh) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| tuning, 12 files | 1200 | 67.3 % | 2.08 | +49 (+154) | 65.5 % | 2.50 | +217 (+402) |
| test, 13 files with `0142` | 1300 | 77.0 % | 1.60 | +460 (+395) | 70.7 % | 2.14 | +171 (+255) |

The worst area ratio is 1.28. On `0142` alone (46 things), only 40 of 100
additions move fewer than three. The weight is not the main cause. The mean
moved on `0142` is 19.2 for fresh, 8.0 for the chosen rule, and 7.0 for weight
2 with no guard. Weight 2 gives 49 of 100 under the union rule. One new box in
a large rank pushes the rest of that rank by one slot. The first answer's "91
of 100" came from another count: the larger of rank-or-order and along
instead of their union, generator seed 75, and the start that put a new box at
the top.

Files with at least 25 things, mean moved against fresh: px 0.24 to 0.49,
cells 0.16 to 0.64; pooled, 0.41 in px and 0.48 in cells.

### The two starts and the start of a new box

The review found that the second start, as first built, broke pictures. On
recorded drizzle edit 1, a new box started at the top of the picture. The
upward push then lifted every box by about 1040 px, and the picture grew
from 2032 to 3072 px with an empty band. Two changes fix it. A new item now
starts at the mean of its neighbours. The choice of start counts moved
things against the top edge of the picture, as `to_origin` will see them.
On that edit the kept picture now grows by one 60 px slot. That growth is
real: the new box has no group, so it must stand above the group stack in
its rank.

Ablations with the chosen rule, raw > half box:

| method | A px | A cells | LT px | LT cells | sum | B px | B cells | LX px | LX cells |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **two starts, new box at its neighbours** | 270 | 548 | 894 | 1645 | 3357 | 201 | 307 | 769 | 1280 |
| one start, new box at its neighbours | 269 | 551 | 1042 | 1766 | 3628 | 205 | 310 | 813 | 1382 |
| two starts, new box at the top | 232 | 555 | 779 | 1682 | 3248 | 187 | 275 | 703 | 1267 |
| one start, new box at the top | 236 | 556 | 778 | 1686 | 3256 | not run | not run | not run | not run |

A new box at the top is 3 % better on raw moves in tuning, and better on the
test sets too. It was not chosen, for two reasons. It adds more crossings in
all four tuning tables (+34, +41, +219, +257 against +30, +38, +217, +256).
It also needs the area guard to reject the band pictures that it makes. The
choice is close, and the builder of 0269 may revisit it with these commands.

### The wider label

On recorded checkout edit 2, a label grows by 24 characters. No thing
changes rank or order in px or in cells. In px no thing moves along its
rank: the corridor widens, and the ranks after it shift right as one block.
In cells, pictures read down, so the label lies along the rank and needs
room there. Three things move along their rank (`Orders`, `Postgres` and
`Fraud check`), all in the two ranks that the label's link joins.

### Time

On `corpus/horse/0208.horse` (88 things), release build, on a loaded
machine: fresh 1.2 to 2.6 ms, kept 0.4 to 1.4 ms, sweep 0.7 to 1.5 ms. After
an edit the choice draws three candidates. With a complete seed, no edit
included, it draws the kept picture and the unseeded picture for the area
guard: one kept
draw and one unseeded draw.

### Where positions live

Four options, weighed:

| | git history | sidecar file | SVG `<metadata>` | no seed, a steadier fresh layout |
| --- | --- | --- | --- | --- |
| holds the picture a reader saw | only with a replay from the first commit | yes | yes | no |
| measured | seeding from the parent's fresh picture moved more than no seed. Union rule, px: 232 against 187 moved on the recorded edits, 316 against 257 on B, 1678 against 1437 on LX | as the chains above | as the chains above | not built |
| determinism | depends on clone depth and history shape | the source and the sidecar are the input | the source and the earlier SVG are the input | the source alone |
| merge conflicts | none | on the sidecar | on the SVG, which already conflicts when it is committed | none |
| hand editing | none | numbers a person can edit | the same | none |
| text pictures | possible | possible | none: a terminal picture has no metadata, so `draw --text` is unseeded | yes |
| `describe` and MCP | must replay too | find the file by the source's name | need an explicit `--seed <svg>` | no work |
| tools that strip metadata (SVGO, editors) | not affected | not affected | lose the seed; `draw` then says so in a note | not affected |
| the action, PR comments, `diff` | not needed | not needed | not needed for `diff`: both versions are at hand. The action draws unseeded, so its picture differs from a committed seeded one | not needed |
| size | none | about the seed's size | 523 B for `checkout` (6.4 KB SVG); 12 KB for `0208` (40 KB SVG) | none |

The metadata still wins. The other way to hold a reader's picture is a
sidecar, which is a second file that can drift from the picture that people
see. Git needs a full replay, and that fails on the shallow clones of GitHub
Actions and changes with a rebase or a squash. A steadier fresh layout costs
nothing to store, but the fresh layout optimises the whole picture. On test
set B it changed rank or order for 136 things against 54 for the chosen rule.
How much of that gap a seedless method closes is not measured, and that is
the main open doubt about this choice.

The design rule "a file does not place a thing by hand" still holds. The
seed is an input to the solver, not to the language. The solver checks it
(finite numbers, ranks within the graph) and may move anything. A seed from
another version of the format, another lens or another unit is ignored, with
a note.

The seed is keyed by name: a thing and a group by their names, and a link by
its two names and its place among the links with those two names. A renamed
thing is a new thing to the seed.

### What 0078's diff picture keeps

`diff` lays out the union of the two versions, seeded with the first, kept
order only. On the 20 recorded edits, 2 of 545 earlier things change rank or
order. On test set B, 21 of 844 change. Its random edits add links between
two things of one rank and links against the earlier ranks, and both force a
rank change. The cause of each of the 21 was not checked.

### The gate of 0076, run once

The second review ran the gate of 0076 with this harness, on generator seeds
that had not been run (specs in 0076). Method against unseeded:

| | px | cells |
| --- | --- | --- |
| chains G, moved | 128 against 270 (0.47) | 161 against 305 (0.53) |
| chains G, crossings added | +14 against +16 | +10 against +8 |
| long chains GL, moved | 669 against 1605 (0.42) | 635 against 1717 (0.37) |
| long chains GL, crossings added | +114 against +115 | +99 against +102 |
| long chains GL, area mean and worst | 1.03, 1.28 | 1.07, 1.29 |
| small additions, fewer than three | 80.2 % | 73.7 % |
| large additions, pooled mean moved | 0.63 | 0.43 |

Four bounds that this answer first set for 0076 failed there:

- the GL mean area in cells (1.07 against 1.05);
- two large files: `0137` in px (0.87 against 0.7) and `0235` (0.99 px, 0.95 cells);
- the pooled large files in px (0.63 against 0.6).

The GL crossings passed by only 1 and 3. On `0235` the method gives almost
nothing over the unseeded layout: 6.60 against 6.67 moved in px. On `0137`
in px, only 28 of 100 additions move fewer than three other things. In cells
the same file does well (0.09).

The additions criterion "crossings at most 1.3 times the unseeded total" was
also wrong. Both totals were negative (px -1932 against -1189), so the
multiplier tightened the bound instead of loosening it. 0076 now counts
crossings against the unseeded picture of the same edited file, additively.

The method was not retuned against this gate. The lead set the new bounds of
0076 after this run, and the final acceptance of 0076 runs on new seeds.
Item 0273 looks into `0137` and `0235`.

### Follow-up items

- 0267: the `Seed` type, and a picture seeded with itself does not move.
- 0269: after an edit, the kept picture keeps the rest in place.
- 0270: the choice between kept, swept and fresh, with the area guard.
- 0268: a seed keyed by name.
- 0076: the end-to-end proof. Its thresholds come from sets B and LX with a margin, and it runs on new generator seeds, because B and LX are now spent. It adds a bound for files with 25 or more things.
- 0078: `diff` draws the union, seeded with the first version.
- 0273: the kept layout beats a fresh one on `0137` and `0235`.
- 0261: the SVG carries its seed.
- 0262: the playground keeps the seed between keystrokes.

### How it was measured

`spikes/stable-layout` holds the prototype as a patch to `11e812b`, the
harness, and the exact command for each table. Its README lists the
variables that turn each part off for the ablations. With no variable set,
the harness runs the method of this answer. The recorded edits stay in
`crates/horsegirl-core/tests/edits` for the tests of 0076.

## Acceptance criteria

- [x] The Answer section states a conclusion and the evidence for it.
- [x] Follow-up items exist for the work the answer implies.
- [x] The answer compares at least two cost functions on 20 recorded edits, by nodes moved and by crossings added.
- [x] A layout seeded with its own picture, with no edit, moves no thing on every corpus diagram, and the answer names what the seed carries to make that true.
- [x] The answer says where positions live: derived from git history, or a committed sidecar.

## 2026-11-25

From the review of SPIKE-18: the prototype seeded with its own picture and no edit moves 33 of 189 things (04-data-pipeline 6, 05-sign-in 2, 07-compiler 6, 08-module-deps 4, 10-platform 15) and crossings go from 80 to 99. The seed held centres of things only, and the bends had none. Measure the no-edit run first: 'cargo run --release -- seed' in spikes/layered-layout prints it. A cost function is not comparable until this run moves nothing.

## 2026-12-01

Criterion 4: the prototype (saved outside the repository) laid out 250 diagrams (corpus/horse 239, spikes/layered-layout/corpus 10, examples 1; 2824 things) with the flow lens in px and in cells, seeded each with its own picture, and got an equal Layout for all 250 in both units: '0 moved in 0 diagrams, 0 pictures not equal, crossings 599 -> 599' (px) and '603 -> 603' (cells). The seed carries rank and centre of each thing, rank and centre of each bend, the port of each end at a group, the edges of each group, the label rooms on cells, all before rounding; the place phase starts at the seed.

## 2026-12-01

Criterion 3: 20 recorded edits (crates/horsegirl-core/tests/edits, four chains of five), each version seeded with the picture before it. Cost functions compared: fresh, order (kept), sweep (crossings-first from the seed), choice of crossings + w x moved for w = 0.5, 1, 2, and one step (git parent). px totals over 543 shared things, rank-or-order / along / crossings added: fresh 77/184/+42, order 2/40/+33, sweep 20/58/+23, choice w=2 9/41/+18, one step 89/205/+42. Cells: fresh 77/208/+27, choice w=2 9/53/+16. Every chained picture of every candidate, seeded with itself, moved nothing.

## 2026-12-01

Decisions: positions live in the picture (an SVG metadata element), not in git and not in a sidecar file; 'one step' from git moves more than no seed. The choice weight is 2 because it gave the fewest along moves in px and the fewest crossings in cells among the weights tried. The place phase tries a start pushed down and a start pushed up and keeps the one that leaves fewer seeded things off their seed; it raised the single additions on 0142 that move fewer than three others from 60 to 91 of 100. Follow-ups: 0076 and 0078 rewritten, 0261 (seed in the SVG) and 0262 (playground) filed. Known limit: a renamed thing loses its place.

## 2026-12-01

Revised on 2026-12-01 after an adversarial review. Changes: a new box starts at the mean of its neighbours (the old start lifted a rank by 1040 px on drizzle edit 1); the choice of start counts against the top edge; the choice now uses the union moved rule, weight 0.5 and an area guard of 1.3 x fresh, chosen on tuning sets A and LT by a rule fixed before the test sets ran; results reported on test sets B and LX with a raw (unaligned) count. Harness committed as spikes/stable-layout/prototype.patch with the command for each table. 0076 split into 0267, 0268, 0269, 0270; 0076 is now the end-to-end proof with thresholds from held-out data.

## 2026-12-01

Second review, 2026-12-01. The kept picture is drawn alone only when the new graph has exactly the entries of the earlier one (Seed::complete in 0267); the harness now does exactly that, and every table reran unchanged except the LX px mean area (1.02 -> 1.01). The looser covered rule the reviewer probed lets a removed link skip the area guard (worst area 1.38 on B cells, 1.44 on LT px), so 0270 forbids it. Corrected: the old '91 of 100' came from the max count, seed 75 and the old start (union rule, weight 2: 49); px single additions add more crossings than fresh (+460 vs +395); git one-step rerun under the union rule (232 vs 187 moved on the recorded edits). The moved rule moved into 0267; Seed::bends is an Option per link.

## 2026-12-01

Third review, 2026-12-01: the 0076 gate ran once; numbers and the four failed first bounds are in the Answer. Not retuned. 0076 bounds set by the lead; 0273 filed for 0137 and 0235. The area guard now applies to a complete seed too (B, LT, recorded: unchanged).
