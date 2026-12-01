---
id: 271
uid: a2ce35ba-437b-44bf-9fd1-5651efd26a6a
title: What show rings from T draws
type: decision
status: done
milestone: v0.3
created: 2026-12-01
updated: 2026-12-01
closed_at: 2026-12-01
priority: p1
risk: low
surface: language
effort: s
area: lens
related:
- 81
---

## Context

LENS-81 draws `show rings from <thing>`. The language card names `rings from T` since v0.1, and the parser reads `from`, `of` and `by` as one clause (ADR-190). No decision states what the picture draws: which way a hop counts, what happens to a thing that no path reaches, how a group draws, what an unknown focus gives, and what the lens does with a label that the radial solver (0080) reports as crowded.

## Options and tradeoffs

- Hops along the arrow, against it, or in either direction. Along the arrow answers "what does this thing call". Against it answers "who calls this thing". Either direction answers "what lies within n links", the question on the card, and the radial solver test of 0080 binds it that way.
- A thing that no path reaches: leave it out, or put it on a ring of its own. A ring of its own says nothing about the focus and makes the picture larger.
- A crowded label: drop it, move it off its line, or draw it where the solver puts it. A dropped label loses a fact, and a label off its line is an `overlap` of its own.

## Decision

- The syntax is the card line: `show rings from <thing>`. `of` and `by` read the same, as for every lens. The card does not change.
- A hop is one link, in either direction. A `-x` rule is no link. The focus is at the centre, and ring `n` holds the things `n` hops from it.
- A thing that no path reaches is not drawn.
- The lens binds no `inside`, so a group is a box like any other thing, and braces are no hop. `at depth` changes nothing. `where` selects first, and the rings count the links among the selected things.
- A line with no name after `from`, a name that is no thing, and a name that `where` drops each give `E0307`. The message names the closest thing of the file. The fix is suggested, never safe: it writes the closest name, or adds `from` and the thing with the most links.
- A crowded label is drawn where the solver puts it. The read-back counts it as an overlap, so an agent sees it.
- `describe` reads the rings back from the scene: the focus, and the things of each ring in sort order.

Why: the card question is "what lies within n links of a thing", and a failure travels to a caller and to a callee. A picture that leaves out an unreached thing answers the question with less to read.

## Revisit when

A benchmark run shows that agents write `show rings` without `from`, or a user asks for the direction of a failure.

## Acceptance criteria

- [x] The choice, its evidence and its consequences are recorded.
- [x] LENS-81 implements the Decision, and the card needs no change.

## Result

show rings from T: hops in either direction, unreached things not drawn, groups as plain boxes, crowded labels drawn and counted as overlaps by describe, E0307 for a missing or unknown focus with a suggested fix. The card does not change.
