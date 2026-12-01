---
id: 279
uid: edd8e50b-60c6-4144-89e9-775231c4f785
title: What show seams by owner draws
type: decision
status: done
milestone: v0.3
created: 2026-12-01
updated: 2026-12-01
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
- A part of a group with no owner of its own: no owner, or the owner of the nearest group that states one. In task 099 the ward holds the nurse station, and the intent says the team `Nursing` owns the ward. Without the group owner the seam reads `no owner -> IT`, which is not what the writer stated.
- The rings: the busiest owner at the centre and the others around it, or every owner on one ring. A centre makes one owner the subject, and no owner is the subject of the question. One ring keeps the boxes apart with no box in the middle, so no line routes round a centre box.
- A line: one for each link, or one for each pair of owners. One for each link would draw up to seven lines on one path (the solver limit of 0257). One for each ordered pair keeps the direction of the dependency and two-way pairs bend apart.
- Thickness: proportional with no limit, or proportional with a limit. A line much wider than the 8 px arrow head hides the head and the label.

## Decision

- The syntax is the card line: `show seams by <key>`. `show seams` alone groups by `owner`. `of` and `from` read as `by`, as for every lens. The card does not change.
- A box stands for one value of the key. A thing that states no value takes the value of the nearest group around it that states one. A thing with no value at all goes in the box `no owner` (a longer name when a thing states `no owner` itself), last.
- Size: the box of `n` things is `36 * sqrt(n)` px high and at least as wide, and at least as wide as its name. The scene gives the shape the weight `n`.
- A line joins two boxes for each ordered pair of values with at least one link from the first to the second. Its label is the number of links, its scene weight is that number, and the SVG draws it 1 px wide for each link, up to 6 px. A link inside one box is no seam and is not drawn. A line is a guess when each of its links is a guess.
- Every box stands on one ring of the radial solver, in the order of first mention, with `no owner` last. The solver puts the boxes with the most lines between them next to each other.
- The lens binds no `inside`: braces give an owner and draw no group box. `at depth` changes nothing. `where` selects first, and the boxes count the selected things.
- The lens needs a value of the key on at least two things of the picture. Fewer gives `E0308`, which names the things that state none and shows a fact to add. A key that no thing states and that is within `check::NEAR` edits of a key of the file gets a suggested fix that writes that key. No fix is safe, because only the writer knows who owns what.
- `W0110` is spared for a link between a group and its part only when the seams picture draws it: the two ends have different owners.
- `describe` reads the picture back from the scene: each box with its things, in sort order, and each seam with its links, the most first.

Why: the question is "where do owners depend on each other". A box per owner and a line per direction answer it with the fewest shapes, and the numbers on the lines make the thickness exact.

## Revisit when

A user asks for the things inside each owner box, a benchmark task gives an intent for a seams picture, or a file has more owners than one ring holds well (about 12).

## Acceptance criteria

- [x] The choice, its evidence and its consequences are recorded.
- [x] LENS-83 implements the Decision, and the card needs no change.

## 2026-12-01

Evidence: tests/seams.rs (19 tests) implements each point: boxes per owner value with group owner inherited (task 099 shape), no owner box last, size 36*sqrt(n), lines per ordered pair with count label and weight, stroke-width up to 6, guess only when every link is a guess, by takes any key, of/from read as by, where selects first, W0110 spared only for drawn crossing links, E0308 with suggested key fix within check::NEAR. spec.txt unchanged: the card already has 'seams by owner'. Benchmark gate scores byte-identical before and after (tasks 041 and 099 end in show seams by owner and stay valid).

## Result

show seams by <key> (owner by default): a box per value on one radial ring, parts take the owner of their nearest owning group, no-owner box last, box area grows with things owned, one line per ordered owner pair labelled and weighted by its links (1 px per link, max 6), links inside one owner not drawn, E0308 when fewer than two things state the key. The card does not change.
