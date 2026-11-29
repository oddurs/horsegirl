---
id: 142
uid: 2ae301a9-5240-4d93-8b9d-b6aa9eda286e
title: Say what to do with Mermaid arrows that horsegirl has no form for
type: feature
status: doing
milestone: v0.2
assignee: Oddur Sigurdsson
claimed: 2026-11-29
created: 2026-11-25
updated: 2026-11-29
priority: p2
risk: low
surface: diagnostics
area: language
effort: m
related:
- 64
- 193
---

### Problem

Item 28 reads `-->` as `->`. Mermaid has other arrows: `<->`, `---`, `-.->`, `==>` and `--x`. Today `A <-> B` gives a thing named `A <`, with no diagnostic.

### Proposal

The reader gives a diagnostic for each of these arrows and says what to write instead. A two-way link is two lines, and a line without an arrowhead has no horsegirl form.

Seen on 2026-11-28: `A <-> B` becomes `A < -> B` with no diagnostic. `A -.-> B` becomes the thing `A -.`. `---`, `==>`, `--x`, `--o` and `~~~` each become one bare name with W0107. The lexer reads only a run of dashes and then `>` (`syntax/lexer.rs:86-91`). Add one code, for example W0112. For `<->` and `<-->` the fix writes two lines. For `-.->` and `==>` a suggested fix writes `->`. For `---`, `--o` and `~~~` the message says the line has no arrowhead. `--x` must never be read as the `-x` rule. The wrong fix for pipe labels is BUG-193.

## Acceptance criteria

- [ ] A test covers `<->`, `<-->`, `-.->`, `==>`, `---`, `--x`, `--o` and `~~~`. Each form gives the new code and no W0107.
- [ ] `A --x B` states no `-x` rule.
- [ ] `docs/diagnostics.md` lists the new code.

## 2026-11-29

From the review of BUG-193: `A -.->|yes| B` gets no diagnostic on main and names the thing `|yes| B`. The fix for `-.->` must also move a label in pipes after the target, as N0101 does for `-->`.
