---
id: 187
uid: 3b47e6f7-3bc8-44a5-b49a-2974dd5e7dd7
title: Can a terminal picture of the reference file fit in 100 columns, and how?
type: spike
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-28
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: medium
surface: none
effort: s
area: render
---

## Question

The scene is in pixels. The reference SVG is 1125 px wide with 7 ranks. Box widths alone come to about 89 columns, before gaps and labels such as `POST /checkout`. Item 0063 asks for 100 columns. Which of these works: scale the scene, run the layout again on a cell grid, or draw top to bottom?

## Why it matters

0063 (the text backend) cannot be written until this is answered. "A backend reads only the scene" (`scene.rs:3`) may not survive a cell grid.

## Time box

One day.

## Answer

Draw the terminal picture top to bottom, from a second scene that the layout builds in character cells. That picture of `examples/checkout.horse` is 35 columns wide. Scaling the pixel scene cannot fit 100 columns, and no left-to-right picture of this file can.

The prototype is `spikes/terminal/`. `cargo run --release` there prints `spikes/terminal/results.txt` and writes each picture to `spikes/terminal/pictures/`. Main at adfaa7f draws the reference file 1194 px wide (not 1125 px), with 7 ranks, 9 things and 9 links. The widest box of each rank, at its name plus four cells, is 14 + 15 + 10 + 12 + 10 + 10 + 18 = 89 columns.

| option | columns | rows | what goes wrong |
| --- | --- | --- | --- |
| scale to 100 columns (11.94 px per column) | 100 | not drawn | all 16 names and labels overflow: `Email provider` gets 9 of 16 cells, `POST /checkout` 8 of 14 |
| scale at a monospace cell (8.4 px, 0.6 em at 14 px) | 143 | not drawn | 12 of 16 names and labels overflow |
| scale until every label fits (6.34 px, set by `publish`) | 189 | not drawn | fits, but at 189 columns |
| layout again across, in cells (`across-12`) | 157 | 14 | nothing overflows; too wide |
| layout again across, with smaller cells (`across-6` to `across-10`) | 178 to 160 | 14 | the same, wider |
| layout again down, in cells (`down-12`) | 35 | 55 | 6 label cells on the line of another link, and a box covers the group name `Services` |
| down, 24 px rows (`down-24`) | 36 | 39 | a corridor of 2.7 rows is too short: a jog collapses and an arrow head points the wrong way |
| down, 36 px rows (`down-36`) | 36 | 34 | 4 label cells on a box |

Why across cannot fit, with any solver: the boxes take 89 columns and leave 11 for 6 corridors. A corridor needs at least two cells (`->`), so a picture with no labels is at least 101 columns. With each label on its corridor, the widest label of each corridor is 14 + 6 + 6 + 4 + 7 + 4 = 41 cells, plus a line cell and an arrow head in each: at least 142 columns. The prototype gives 157 with the gaps of today. Scale fails for another reason: the pixel scene sizes a name in a proportional face, about 6 px for each character at 14 px. A cell wider than 6.34 px makes some label longer than its box, and 100 columns need a cell of 11.94 px.

Down fits, because a terminal is wide enough for the widest rank and scrolls for the rest. The width is the widest rank, not the sum of the ranks. Nine of the ten files of `spikes/layered-layout/corpus` are 35 to 94 columns wide down, and 113 to 330 across. `10-platform.horse` is 224 columns down, so the text backend needs a width limit that gives an error, not a cut picture.

The prototype only swaps the axes and divides by 12 px. Three faults in `down-12` come from that, and not from the direction:

- The room for a group name (`GROUP_TITLE`) comes out at the left of the group, not at its top, so the box of `Orders` covers `Services`.
- Gaps under one cell collapse: `LABEL_PAD` is 11 px and `HEAD_LENGTH` is 8 px. A label covers an arrow head, or the jog of another link (6 cells).
- Positions are rounded after the layout, so two lines that the layout keeps 12 px apart can share a cell.

So the layout needs a direction and spacings in whole cells, in place of its px constants (0203). A thing name is counted as one cell per `char`; a wide character takes two cells in a terminal (0204).

"A backend reads only the scene" (`scene.rs:3`) survives. The text backend reads a scene and nothing else. What does not survive is the next sentence, "so the SVG and the text backend draw the same picture": there are two scenes of one model, one in px and one in cells, from the same layout code. 0063 rewrites that comment. The drawer in `spikes/terminal/src/main.rs` (`Grid`) draws boxes, lines, corners, arrow heads and labels from positions alone, and counts each conflict, which 0063 turns into tests.

Follow-ups: 0203 (the layout ranks top to bottom on whole cells, which 0063 now depends on), 0204 (a wide character takes two cells), and 0063 rewritten with criteria from this answer.

## Acceptance criteria

- [x] The Answer section states a conclusion and the evidence for it, with the column count each option gives for `examples/checkout.horse`.
- [x] Follow-up items exist for the work the answer implies, and 0063 is rewritten to match.

## 2026-11-29

Ran cd spikes/terminal && cargo run --release on examples/checkout.horse (main adfaa7f): pixel scene 1194 x 170 px, 7 ranks; widest boxes 89 columns. Scale: 100 columns overflows 16 of 16 labels, 143 columns at 8.4 px overflows 12, every label fits at 189. Across in cells: 157 to 178 columns. Down in cells: 35 columns x 55 rows (down-12). Two runs gave identical bytes in pictures/ and results.txt (md5 diff empty). Corpus of spikes/layered-layout: down 35-94 columns for 9 files, 224 for 10-platform; across 113-330.

## 2026-11-29

Filed 0203 (layout ranks top to bottom on whole cells; proposed priority p1 and risk medium) and 0204 (a wide character takes two cells, milestone later). Rewrote 0063: proposal and six criteria from the answer, depends_on now includes 0203. cairn check: ok, 197 items, 0 warnings. scripts/task check exited 0.
