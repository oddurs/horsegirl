---
id: 210
uid: f00b2a98-137e-4cbc-aebe-427c323fc0b9
title: A show line draws one folded group alone
type: feature
status: backlog
milestone: later
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: language
effort: m
area: lens
related:
- 72
---

## Problem

Over the budget, a picture folds the largest groups into one box each, and N0300 names them. The note cannot say how to see inside a folded group: no `show` line draws one group alone. Today the note says to move the group and its links into a file of its own, which copies facts that then drift apart.

## Proposal

Give the `show` line a way to draw one group and the links that cross its border, with each thing outside the group as one box at the border or left out. ADR-190 gives three clauses; `where group is <name>` (item 0073) or a new clause are the candidates, so this needs a decision item first. N0300 then names the line to write for each folded group.

## Acceptance criteria

- [ ] A decision item records the form, and the language card holds it.
- [ ] A file whose picture folds `Stock` draws the parts of `Stock` alone with the form, and the picture keeps within the budget.
- [ ] N0300 names the line that draws each folded group alone.
