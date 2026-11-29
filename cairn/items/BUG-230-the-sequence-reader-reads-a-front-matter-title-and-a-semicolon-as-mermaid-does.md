---
id: 230
uid: 4f4442f9-30d8-438b-b82c-8de9ff9cfc8d
title: The sequence reader reads a front-matter title and a semicolon as Mermaid does
type: bug
status: backlog
milestone: later
created: 2026-11-29
updated: 2026-11-29
priority: p2
risk: low
surface: none
effort: s
area: interop
---

## Problem

The Mermaid sequence reader of 0195 follows the table of SPIKE-194. Mermaid reads two more things that the table does not list:

- A front-matter block `---\ntitle: T\n---` names the diagram. The reader skips front matter, so the story takes the name of the file.
- A `;` ends a statement, so `A->>B: x; B->>A: y` is two messages. The reader reads it as one message with the label `x; B->>A: y`.

No file of `corpus/sequence` has either form.

## Proposal

Read `title:` in front matter as the name of the story when no `title` line exists. Split a line at a `;` that is outside a message text, as the Mermaid lexer does.

## Acceptance criteria

- [ ] A diagram with front-matter `title: Pay` and no `title` line gives `story Pay`.
- [ ] `A->>B: x; B->>A: y` on one line gives two steps.
- [ ] Every file in `corpus/sequence` converts to the same text as before.
