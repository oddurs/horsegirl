---
id: 279
uid: edd8e50b-60c6-4144-89e9-775231c4f785
title: What show seams by owner draws
type: decision
status: done
milestone: v0.3
created: 2026-12-01
updated: 2026-12-05
closed_at: 2026-12-01
priority: p2
risk: low
surface: language
area: lens
effort: s
related:
- 83
---

## Context

LENS-83 draws `show seams by owner`. The language card names `seams by owner` since v0.1, and the parser reads `of`, `from` and `by` as one clause (ADR-190). No decision states what the picture draws: what a box stands for, whether the key after `by` can change, where a thing with no owner goes, whether a part takes the owner of its group, how the boxes stand on the radial solver (0080), what a line shows, and what a file with too few owners gives. Two benchmark tasks (041 and 099) already end in `show seams by owner`, and 099 states the owner on a group only.

## Options and tradeoffs

- The key: only `owner`, or the key after `by`. Only `owner` makes `by` a word with no meaning and refuses `by team`, a key that real files use. The key after `by` costs one string.
- A thing with no value: leave it out, or put it in a box `no owner`. Leaving it out hides links. The lanes lens already puts such things in a lane `no owner` (`lens::no_value_lane`).
- A part of a group with no owner of its own: no owner, or the owner of the nearest group that states one. In task 099 the ward holds the nurse station, and the description says the team `Nursing` owns the ward. Without the group owner the seam reads `no owner -> IT`. With it, seams says that Nursing owns the nurse station while lanes puts the same nurse station in the lane `no owner`: two lenses of one file disagree on who owns a thing. Every other lens follows "a group gives its facts to no part".
- A group as a box: a group stands for its parts, or for itself. A group with no link of its own adds a thing to a box and no line, so its value counts for nothing that the picture shows.
- The rings: the busiest owner at the centre and the others around it, or every owner on one ring. A centre makes one owner the subject, and no owner is the subject of the question. One ring keeps the boxes apart with no box in the middle, so no line routes round a centre box.
- A line: one for each link, or one for each pair of owners. One for each link would draw up to seven lines on one path (the solver limit of 0257). One for each ordered pair keeps the direction of the dependency and two-way pairs bend apart.
- Thickness: its own rule, 1 px for each link up to 6 px, or the `thickness` binding of `show flow` (0086), which draws the line of the most links 6 px wide and every other line in proportion. A second rule for one channel is a second thing to learn and to keep in step; the label gives the exact number either way.

## Decision

- The syntax is the card line: `show seams by <key>`. `show seams` alone groups by `owner`. `of` and `from` read as `by`, as for every lens. The card does not change.
- A box stands for one value of the key. A thing goes in the box of the value that it states itself. A group gives its facts to no part, as in every other lens, so a thing that states no value goes in the box `no owner` (a longer name when a thing states `no owner` itself), last.
- A group is drawn only when it has a link of its own. A group with no link adds no thing to a box, and its value does not count. The links of its parts do not count as its own.
- Size: the box of `n` things is `36 * sqrt(n)` px high and at least as wide, and at least as wide as its name. The box has the fact `things: n`.
- A line joins two boxes for each ordered pair of values with at least one link from the first to the second. Its label is the number of links, and it has the fact `links` with that number. The scene binds `thickness` to `links`, so the SVG draws the line of the most links 6 px wide and each other line in proportion, never under 1 px, as `show flow { thickness: ... }` draws a link. A link inside one box is no seam and is not drawn. A line is a guess when each of its links is a guess.
- Every box stands on one ring of the radial solver, in the order of first mention, with `no owner` last. The solver puts the boxes with the most lines between them next to each other.
- The lens binds no `inside`: braces give an owner and draw no group box. `at depth` changes nothing. `where` selects first, and the boxes count the selected things. `where` changes no owner.
- The lens needs two values of the key among the things that it draws, each stated by a thing itself. The box `no owner` does not count. Fewer gives `E0309` (E0307 and E0308 went to rings and to the thickness binding first). The message names the drawn things that state none and shows a fact to add, with a value that the file states and the picture lacks, such as the value of a group with no link. A word after `of`, `from` or `by` that is a value of a key gets a suggested fix that writes `by` and that key; a word that is a thing gets one that writes `rings from` the thing; a key within `check::NEAR` edits of a key of the file gets one that writes that key. A line with no `by`, in a file with no `owner` and one key, gets one that adds `by` and that key. A `where` clause that leaves fewer than two values, where the file has two, gets the error on the clause. No fix is safe, because only the writer knows who owns what.
- `W0110` is spared for a link between a group and its part only when the seams picture draws it: the two ends state different values themselves.
- `describe` reads the picture back from the scene: each box with its things, in sort order, and each seam with its links, the most first.

Why: the question is "where do owners depend on each other". A box per owner and a line per direction answer it with the fewest shapes, and the numbers on the lines make the thickness exact. One rule for what a group gives its parts keeps two lenses of one file in agreement.

### Consequences

- Benchmark task 099 states the owner on the ward only, and the ward has no link. Its parts go to `no owner`, and only `IT` is a value of the picture, so the checker of 099 gets `E0309`. The checker of every task must be a valid file, so 099 now also states that Nursing owns the nurse station and the monitor, in its description and its checker.
- The recorded replies to 099 in the runs m1, m2, m3, show-clauses and story wrote the old checker, so each gets `E0309` and loses a point on three scores: valid on the first try, valid after one `fix`, and with every expected fact. The read-back score does not move, because 099 has no intent. No other task and no other run moves; hand and habits hold no reply to 099. `bench/gate.tsv` gets one row for each of the five runs, with the scores now and this decision:

| Run | Before | After |
| --- | --- | --- |
| m1 | 91 91 82 71 | 90 90 81 71 |
| m2 | 95 95 92 79 | 94 94 91 79 |
| m3 | 100 100 98 85 | 99 99 97 85 |
| show-clauses | 97 97 96 83 | 96 96 95 83 |
| story | 99 99 94 82 | 98 98 93 82 |

- The WebAssembly package reads no table, so its core has no float reader. Without the feature `tables`, `data::number` reads a whole number, which needs no float tables, so the package draws the same widths as the command.
- Whether a group gives its owner to its parts in every lens is open: ADR-288 holds the question for v0.3.

## Revisit when

A user asks for the things inside each owner box, a benchmark task gives an intent for a seams picture, a file has more owners than one ring holds well (about 12), or ADR-288 decides that a group gives its owner to its parts.

## Acceptance criteria

- [x] The choice, its evidence and its consequences are recorded.
- [x] LENS-83 implements the Decision, and the card needs no change.

## 2026-12-01

Evidence: tests/seams.rs (19 tests) implements each point: boxes per owner value with group owner inherited (task 099 shape), no owner box last, size 36*sqrt(n), lines per ordered pair with count label and weight, stroke-width up to 6, guess only when every link is a guess, by takes any key, of/from read as by, where selects first, W0110 spared only for drawn crossing links, E0308 with suggested key fix within check::NEAR. spec.txt unchanged: the card already has 'seams by owner'. Benchmark gate scores byte-identical before and after (tasks 041 and 099 end in show seams by owner and stay valid).

## Result

show seams by <key> (owner by default): a box per value on one radial ring. A thing goes in the box of the value it states itself; a group gives its owner to no part, and a group is drawn only with a link of its own. The no-owner box comes last and does not count as a value. Box area grows with things owned. One line per ordered owner pair, labelled with its links and as wide as them through the thickness binding (6 px for the most). Links inside one owner are not drawn. E0309 when the drawn things state fewer than two values of the key. The card does not change.

## 2026-12-05

Edited in place after the review of LENS-83. The lead decided that seams follows "a group gives its facts to no part", as every other lens does, and opened the general question as ADR-288. The review found that the error counted values the picture does not draw (the owner of a group with no link), that a group with no owner and no link stood alone in the box `no owner` (Services in the checkout example), that `of` and `from` with a value or a thing got no useful advice, and that `where` and the playground tab dropped or misread the clause. The thickness now comes from the binding of 0086 instead of a rule of its own, and the error moved from E0308, which 0086 took, to E0309. The decision above states each change; the benchmark drop is in its consequences.
