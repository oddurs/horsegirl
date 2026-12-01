---
id: 84
uid: d93e7755-d8c2-41cf-be54-063a8ed24b79
title: Which storyline layout method?
type: spike
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 55
created: 2026-11-25
updated: 2026-12-01
closed_at: 2026-12-01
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

Draw each thing as a line, and give each step a slot from left to right. Choose the order of the lines in each slot by a beam search over one kind of move: the two things of the step move as one block, and no other line moves. Then give the lines heights one slot at a time. In each slot the two things of the step are 10 apart, any other two neighbours are at least 30 apart, and the lines move as little as possible from the slot before (least sum of absolute moves), with each line held within 30 of its packed height. 0265 builds this solver with a beam width of 16, and LENS-85 draws it.

On the 19 real stories of this repository the method gives 59 crossings, against 83 for greedy and 53 for the best order that the exact method finds: 11 % above the optimum in total. Most real stories are small: 13 of the 19 have at most 6 things, and greedy already reaches the optimum on 8 of the 19. On the 6 stories with 7 or 8 things the method reaches the optimum on 3. It is never worse than greedy, by construction: greedy is one of the candidates and wins a tie. It gives no overlap of two lines and no line through a label. The same input gives the same bytes on two runs.

#### Evidence

The prototype is `spikes/storyline/`. Its README, `spikes/storyline/README.md`, gives the command for each number below and the method name of each row. It reads each story through `model::lower`, lays it out by each method, measures the result, and writes an SVG and a text picture. I looked at the SVG of checkout, sign-in and `corpus/sequence/0016` with webshot. An independent review reproduced every crossings number and checked that the exact method is exact.

Inputs:

- Real: 19 stories. `examples/checkout.horse`, `crates/horsegirl-core/tests/stories/sign-in.horse` (the login story), `fan.horse`, and the 16 diagrams of `corpus/sequence` through `mermaid::convert`. They have 2 to 8 things and 6 to 29 steps.
- Synthetic: 20 stories at the size the question names, 12 things and 40 steps, from the seeds 1 to 10. Ten pick each pair at random. Ten follow a call stack, as a real story does: a call goes from the current thing, and a reply returns to the caller. The width of the beam was chosen on these stories.
- Held out: 30 stories of each kind for each of six sizes, from the seeds 101 to 130, not used for any choice.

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
| beam, width 16, least-absolute heights | 59 | 316 | 268.7 | 0 | 0 | 1023 | 2013 |
| **beam, width 16, least-absolute heights held within 30 of packed (chosen)** | **59** | **319** | **268.3** | **0** | **0** | **1023** | **2133** |
| beam, width 16, every slot packed | 59 | 420 | 317.3 | 0 | 0 | 1023 | 2620 |
| beam, width 32, least-squares heights relaxed to both neighbours | 59 | 1132 | 292.9 | 0 | 0 | 996 | 6278 |
| beam, width 32 | 59 | 316 | 268.7 | 0 | 0 | 996 | 1966 |
| beam, width 128 | 59 | 316 | 268.7 | 0 | 0 | 949 | 2030 |
| beam, width 500, a start from each greedy slot | 56 | 310 | 259.7 | 0 | 0 | not run | |
| exact order, least-absolute heights | 53 | 307 | 261.0 | 0 | 0 | not possible | |

The exact row is one optimal order with the heights of this method. Its 307 wiggles are not an optimum of wiggles.

Crossings by beam width, on the same inputs:

| beam width | 4 | 8 | 12 | 16 | 24 | 32 |
| --- | --- | --- | --- | --- | --- | --- |
| real | 60 | 58 | 59 | 59 | 59 | 59 |
| 12 x 40 | 1154 | 1121 | 1049 | 1023 | 1012 | 996 |

Crossings on the held-out stories, the sum over 30 stories:

| size | kind | greedy | sifting | w4 | w8 | w16 | w32 | w64 | exact | w16 above exact |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 5 x 15 | random | 281 | 277 | 206 | 195 | 193 | 193 | 193 | 191 | 1 % |
| 5 x 15 | calls | 157 | 157 | 105 | 102 | 104 | 104 | 104 | 99 | 5 % |
| 6 x 20 | random | 488 | 481 | 373 | 356 | 340 | 334 | 333 | 314 | 8 % |
| 6 x 20 | calls | 271 | 271 | 219 | 208 | 206 | 203 | 203 | 190 | 8 % |
| 7 x 30 | random | 947 | 936 | 791 | 707 | 662 | 645 | 633 | 595 | 11 % |
| 7 x 30 | calls | 489 | 489 | 417 | 394 | 380 | 377 | 376 | 353 | 8 % |
| 12 x 40 | random | 2631 | 2583 | 2446 | 2215 | 2060 | 1979 | 1885 | | |
| 12 x 40 | calls | 1330 | 1330 | 1209 | 1149 | 1096 | 1066 | 1042 | | |
| 16 x 60 | random | 6079 | 6013 | 5907 | 5661 | 5378 | 5064 | 4851 | | |
| 16 x 60 | calls | 2746 | 2746 | 2613 | 2442 | 2409 | 2305 | 2280 | | |
| 10 x 100 | random | 5827 | 5774 | 5369 | 4889 | 4566 | 4335 | 4193 | | |
| 10 x 100 | calls | 3255 | 3255 | 2912 | 2735 | 2606 | 2512 | 2432 | | |

Height of the picture against the packed height, (things - 1) x 30, the largest ratio over 30 held-out stories. The README gives the command for every row; the table shows a selection:

| size | kind | least-absolute | held within 30 (chosen) | held within 60 | every slot packed |
| --- | --- | --- | --- | --- | --- |
| 12 x 40 | random | 1.48 | 1.12 | 1.30 | 1.00 |
| 12 x 40 | calls | 1.20 | 1.19 | 1.19 | 1.00 |
| 16 x 60 | random | 1.76 | 1.09 | 1.22 | 1.00 |
| 12 x 200 | random | 2.70 | 1.12 | 1.30 | 1.00 |
| 12 x 1000 | random | 8.06 | 1.12 | 1.30 | 1.00 |
| 12 x 1000 | calls | 3.24 | 1.12 | 1.30 | 1.00 |
| 6 x 300 | random | 7.67 | 1.27 | 1.67 | 1.00 |

What the numbers say:

- Fixed tracks fail. When the two things of a step are not neighbours, they meet between other lines: 124 overlaps and 32 label hits on real stories. A storyline must reorder its lines.
- The order decides the crossings. Local refinement, as StoryFlow (Liu et al., 2013) and layered drawing use it, moves almost nothing after greedy: 82 against 83 on real stories, and at most 2 % on the held-out stories. Greedy makes a good local choice in each slot, so a sweep that tries one slot at a time finds no better one. The beam searches whole sequences of moves.
- The gap to the optimum grows with the size of the story. Crossing minimisation in storylines is NP-hard (Kostitsyna et al., "On minimizing crossings in storyline visualizations", 2015). The exact method here is a dynamic program over the permutations of the lines, slot by slot. It follows the fixed-parameter tractable algorithm of Kostitsyna et al., with the number of lines as the parameter. Gronemann et al. (2016) solve the same problem with integer programming. The dynamic program took up to 7 s on 8 things, and it cannot run at 12. On the held-out stories the beam is 1 to 5 % above the optimum at 5 x 15, 8 % at 6 x 20 and 8 to 11 % at 7 x 30. At 12 things and more there is no optimum to compare with, and the gap is probably larger.
- A move that keeps every other line in place loses little on real stories. The exact method may move any line, and it is better on 3 of 19 stories: `seq0004` 6 against 4, `seq0009` 7 against 5, `seq0013` 10 against 8.
- Width 16 is a time budget, not a knee. On real stories width 8 gives 58 and width 16 gives 59, so a wider beam does not always give fewer crossings. On the held-out stories a wider beam keeps paying: at 12 x 40 random, width 32 is 4 % and width 64 is 8 % below width 16; at 16 x 60 random, 6 % and 10 %. Width 16 is the widest beam that places a 12 x 40 story within a few milliseconds, and the work grows linearly with the width.
- The heights decide the wiggles. Least squares, which is close to the quadratic program that StoryFlow compacts with, moves a whole block of lines a little, so most lines wiggle: 689. Least absolute moves keep most lines straight: 337 against 689 with the greedy orders, 316 against 693 with the beam orders. The minimum is per slot, given the slot before, not over the whole story.
- Least absolute moves alone let the lines drift apart without a bound: 1.48 times the packed height at 12 x 40, 8 times at 12 x 1000. Holding each line within 30 of its packed height in each slot bounds the picture at packed + 60: at most 1.19 times packed on the held-out stories of 10 things and more, and 1.27 at 6 things. It costs more wiggles than plain least-absolute heights: 1 % on real stories (319 against 316) and 6 % on the 12 x 40 stories (2133 against 2013). On the held-out stories that pick pairs at random it costs 7 to 23 %: 11 % at 12 x 40, 23 % at 16 x 60, 17 % at 12 x 200 and 12 x 1000, 7 % at 6 x 300. On the call-stack stories it costs 1 to 3 %. A slot that is always packed costs far more: 420 wiggles.

Time, native release build, `chosen` with width 16 and the heights, median of 31 runs, over three runs of `--time`: checkout 104 to 160 us, sign-in 30 to 51 us, 12 x 40 stories 3.1 to 12.1 ms. The machine had a load of 16 to 35 on 10 cores while other work ran, so these numbers are high and noisy; I could not measure on an idle machine. The work is a better measure. The beams evaluate at most 4 x 2(n - 1) x (2(n - 1) + 16 (T - 1)) moves for n things and T steps, because there are at most four beams, the first slot holds at most 2(n - 1) orders and is never cut, and each later slot keeps 16. That is 56,848 at 12 x 40; the most that a 12 x 40 story used, over 80 stories, was 55,528.

The prototype keys each order by a fixed array of 16 bytes, so it falls back to greedy for a story of more than 16 things. 0265 has no such limit.

Determinism: every method gave the same heights twice in one process. Two separate runs gave the same measures and byte-equal pictures for all 608 files. The heights of the chosen method are lower medians of multiples of 10, so they are multiples of 10, and integer arithmetic in units of 10 gives the same result. 0265 uses it. No phase iterates a hash map. I did not run it under WebAssembly.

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
- Crossings at 12 things and more. The beam is 8 to 11 % above the optimum at 7 things, and nothing measures the gap above that.
- Width. Each run is as wide as its label, as in lanes, so a long story with long labels is wide (`corpus/sequence/0016`, 26 steps, is 5808 wide). 0219 holds the width budget of lanes; the storyline has none yet.
- The height phase is greedy across slots. A line held within 30 of its packed height still wiggles when the packed height moves; a whole-story optimum of wiggles was not tried.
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

## 2026-12-01

Revised after review. The chosen heights now hold each line within 30 of its packed height (y_home): real 59 crossings, 319 wiggles; height at most packed + 60 (1.12 to 1.27 x packed on held-out seeds, against 8.06 x at 12x1000 without it). Added --held, --height and --work to the prototype. Charging and cutting the first slot gives 68 on the real set (reviewer's CHARGE=1 build, rerun here). Work: at most 55,528 moves over 80 stories of 12x40, bound 56,848. Two runs: 608 byte-equal pictures. 0265 now states every tie rule; ADR-272 filed for the card; LENS-85 depends on it.
