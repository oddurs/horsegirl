---
id: 84
uid: d93e7755-d8c2-41cf-be54-063a8ed24b79
title: Which storyline layout method?
type: spike
status: doing
milestone: v0.3
assignee: Oddur Sigurdsson
claimed: 2026-12-01
depends_on:
- 55
created: 2026-11-25
updated: 2026-12-01
priority: p2
risk: medium
surface: none
effort: m
area: layout
track:
- pictures
---

## Question

Which storyline layout method gives readable lines for stories of up to 12 things and 40 steps?

## Why it matters

Storyline layout is a research topic. The lens cannot have honest acceptance criteria until a method is chosen.

## Time box

Three days.

## Answer

Draw each thing as a line, and give each step a slot from left to right. Choose the order of the lines in each slot by a beam search over one kind of move: the two things of the step move as one block, and no other line moves. Then give the lines heights slot by slot, so that the two things of a step are 10 apart, any other two neighbours are at least 30 apart, and the lines move as little as possible (least sum of absolute moves). 0265 builds this solver with a beam width of 16, and LENS-85 draws it.

On the 19 real stories of this repository the method gives 59 crossings, against 53 for the exact optimum and 83 for greedy. It equals the optimum on 16 of the 19 stories, and it is never worse than greedy. It gives no overlap of two lines and no line through a label. The same input gives the same bytes on two runs.

#### Evidence

The prototype is `spikes/storyline/`. Its README, `spikes/storyline/README.md`, gives the command for each number below and the method name of each row. It reads each story through `model::lower`, lays it out by each method, measures the result, and writes an SVG and a text picture. I looked at the SVG of checkout, sign-in and `corpus/sequence/0016` with webshot.

Inputs:

- Real: 19 stories. `examples/checkout.horse`, `crates/horsegirl-core/tests/stories/sign-in.horse` (the login story), `fan.horse`, and the 16 diagrams of `corpus/sequence` through `mermaid::convert`. They have 2 to 8 things and 6 to 29 steps.
- Synthetic: 20 stories at the size the question names, 12 things and 40 steps, from fixed seeds. Ten pick each pair at random. Ten follow a call stack, as a real story does: a call goes from the current thing, and a reply returns to the caller.

Measures. Crossings and wiggles are those of Tanahashi and Ma ("Design considerations for optimizing storyline visualizations", 2012):

- crossings: two lines change order between two slots;
- wiggles: a line changes height between two slots; distance is the sum of those changes, in units of 30;
- overlaps: two lines that are not the pair of the step are less than 10 apart in a slot;
- label hits: a line runs through a step label, or two labels overlap.

| method | real: crossings | wiggles | distance | overlaps | label hits | 12 x 40: crossings | wiggles |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fixed tracks, the pair bends to meet (the concept page) | 138 | 563 | 414.3 | 124 | 32 | 2536 | 2293 |
| greedy order, least-squares heights | 83 | 689 | 328.1 | 0 | 0 | 1271 | 4113 |
| greedy order, least-absolute heights | 83 | 337 | 304.0 | 0 | 0 | 1271 | 2008 |
| greedy, then barycentre sweeps and sifting | 82 | 337 | 304.7 | 0 | 0 | 1253 | 1992 |
| **beam, width 16, least-absolute heights (chosen)** | **59** | **316** | **268.7** | **0** | **0** | **1023** | **2013** |
| beam, width 32, least-squares heights relaxed to both neighbours | 59 | 1132 | 292.9 | 0 | 0 | 996 | 6278 |
| beam, width 32 | 59 | 316 | 268.7 | 0 | 0 | 996 | 1966 |
| beam, width 128 | 59 | 316 | 268.7 | 0 | 0 | 949 | 2030 |
| beam, width 500, a start from each greedy slot | 56 | 310 | 259.7 | 0 | 0 | not run | |
| exact order (dynamic programming, at most 8 things) | 53 | 307 | 261.0 | 0 | 0 | not possible | |

Crossings by beam width, on the same inputs:

| beam width | 4 | 8 | 12 | 16 | 24 | 32 |
| --- | --- | --- | --- | --- | --- | --- |
| real | 60 | 58 | 59 | 59 | 59 | 59 |
| 12 x 40 | 1154 | 1121 | 1049 | 1023 | 1012 | 996 |

What the numbers say:

- Fixed tracks fail. When the two things of a step are not neighbours, they meet between other lines: 124 overlaps and 32 label hits on real stories. A storyline must reorder its lines.
- The order decides the crossings. Local refinement, as StoryFlow (Liu et al., 2013) and layered drawing use it, moves almost nothing after greedy: 82 against 83. Greedy makes a good local choice in each slot, so a sweep that tries one slot at a time finds no better one. The beam searches whole sequences of moves and closes most of the gap to the optimum. Crossing minimisation in storylines is NP-hard (Kostitsyna et al., "On minimizing crossings in storyline visualizations", 2015), and the exact method (Gronemann et al., 2016, solve it with integer programming; this prototype uses a dynamic program over permutations) took up to 7 s on 8 things. It cannot run at 12 things.
- A move that keeps every other line in place loses little. The exact method may move any line, and it is better on 3 of 19 stories: `seq0004` 6 against 4, `seq0009` 7 against 5, `seq0013` 10 against 8.
- The heights decide the wiggles. Least squares moves a whole block of lines a little, so most lines wiggle: 689. Least absolute moves keep most lines straight: 337 against 689 with the greedy orders, 316 against 693 with the beam orders. The cost is height: the lines drift apart, and a 12 x 40 picture is 280 to 480 high, against at most 330 when packed tight (30 for each line after the first).
- Width 16 is the knee. Real stories gain nothing past 8. At 12 x 40, width 16 is 3 % above width 32 at about half the time.

Time, native release build, `chosen` with width 16 and the heights, median of 31 runs, over two runs of `--time`: checkout 104 to 160 us, sign-in 30 to 51 us, 12 x 40 stories 3.1 to 8.8 ms. The machine had a load of 16 to 31 on 10 cores while other work ran, so these numbers are high and noisy; I could not measure on an idle machine. The cost grows with steps x width x things. The prototype keeps each order in a `BTreeMap` keyed by a fixed array; 0265 holds a criterion of 5 ms.

Determinism: every method gave the same heights twice in one process. Two separate runs gave the same measures and byte-equal pictures for all 494 files. The method uses only `+`, `-`, comparisons and halving on floats, and no hash map. I did not run it under WebAssembly.

#### Checkout, by the chosen method

Each row is 10 of height. A heavy run marks the two things of a step. A line turns only between two runs, and `┼` is a crossing. The one crossing is Postgres passing Payments to reach Orders at step 4; the exact method also needs one.

```
                  1     2     3     4      5     6     7
        Web app───━━━─────────────────────────────────────
                 ╭━━━─╮
                 │    │
    API gateway──╯    ╰─━━━───────────────────────────────
                       ╭━━━─╮
                       │    │
         Orders────────╯    ╰─━━━───━━━───────────────────
                             ╭━━━─╮╭━━━──╮
                             │    ││     │
       Payments──────────────╯    ││     ╰────────────────
                                  ╰┼────╮
                                   │    │
       Postgres────────────────────╯    ╰──━━━────────────
                                          ╭━━━─╮
                                          │    │
         Notify───────────────────────────╯    ╰─━━━──────
                                                ╭━━━─╮
                                                │    │
         Events─────────────────────────────────╯    ╰─━━━
                                                      ╭━━━
                                                      │
 Email provider───────────────────────────────────────╯
1. POST /checkout
2. create
3. charge
4. save
5. paid
6. publish
7. send
```

#### Login (`tests/stories/sign-in.horse`), by the chosen method

Auth talks to Browser, Users db and Sessions, and has only two neighbours, so one crossing is the least possible. The exact method gives the same picture.

```
            1     2    3    4     5    6    7    8    9    10   11
  Browser───━━━─────────────────────────────━━━──━━━────────────━━━
           ╭━━━─╮                          ╭━━━──━━━─╮         ╭━━━
           │    │                          │         │         │
     Auth──╯    ╰─━━━──━━━────────━━━──━━━─╯         ╰━━━──━━━─╯
                 ╭━━━──━━━─╮     ╭━━━──━━━────────────━━━──━━━─────
                 │         │     │
 Users db────────╯         ╰────╮│
                                ╰┼─────────────────────────────────
                                 │
 Sessions────────────────────────╯
1. POST /login
2. find user
3. user
4. check password
5. create
6. token
7. 200 and cookie
8. GET /me
9. check
10. valid
11. 200
```

#### What the answer leaves open

- Stability across edits. A new step can change which orders survive the cut of the beam. 0266 measures and fixes it.
- Width. Each run is as wide as its label, as in lanes, so a long story with long labels is wide (`corpus/sequence/0016`, 26 steps, is 5808 wide). 0219 holds the width budget of lanes; the storyline has none yet.
- A line that jumps many rows makes a steep slope, because each slope is 36 wide. It reads, but it is not pretty.
- Grouping lines by owner, as StoryFlow groups by location, was not tried.

## Acceptance criteria

- [x] The Answer section states a conclusion and the evidence for it.
- [x] Follow-up items exist for the work the answer implies.
- [x] The answer shows the checkout and login stories drawn by the chosen method.

## 2026-12-01

Prototype at spikes/storyline (untracked, excluded locally). Real set: 19 stories (checkout, sign-in, fan, 16 corpus/sequence via mermaid::convert). Synthetic: 20 seeded 12x40 stories. Chosen = beam width 16 + least-absolute heights: real 59 crossings (exact 53, greedy 83), 316 wiggles, 0 overlaps, 0 label hits; equal to exact on 16/19; never worse than greedy. Two runs: same measures and 456 byte-equal pictures. Timing taken at load 16-28 on 10 cores: 12x40 median 3.1-8.8 ms.

## 2026-12-01

Criterion 1: the Answer states the method and gives the tables from results3.tsv of the prototype run.

## 2026-12-01

Criterion 2: filed 0265 (the solver, depends on 84) and 0266 (stability across edits, depends on 265 and 75); LENS-85 now depends on 265, and its Proposal and criteria follow the answer. cairn check: ok.

## 2026-12-01

Criterion 3: the Answer holds the text pictures of checkout and sign-in (login) that the prototype wrote for beam width 16; they are byte-equal to the width-32 pictures, and the sign-in picture equals the exact one.

## 2026-12-01

Prototype committed under spikes/storyline with a README that maps each number of the Answer to a command and a method name. Rerun with the committed source: the summary tables, crossings by width and 16/19 equal to exact match the Answer; two runs give the same measures and 494 byte-equal pictures; --time gave checkout 104 us, sign-in 30 us, 12x40 medians 3.7 to 8.7 ms at load 25-31.
