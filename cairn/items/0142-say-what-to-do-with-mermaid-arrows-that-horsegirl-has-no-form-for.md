---
id: 142
uid: 2ae301a9-5240-4d93-8b9d-b6aa9eda286e
title: Say what to do with Mermaid arrows that horsegirl has no form for
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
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

- [x] A test covers `<->`, `<-->`, `-.->`, `==>`, `---`, `--x`, `--o` and `~~~`. Each form gives the new code and no W0107.
- [x] `A --x B` states no `-x` rule.
- [x] `docs/diagnostics.md` lists the new code.

## 2026-11-29

From the review of BUG-193: `A -.->|yes| B` gets no diagnostic on main and names the thing `|yes| B`. The fix for `-.->` must also move a label in pipes after the target, as N0101 does for `-->`.

## 2026-11-29

Criterion 1: test a_mermaid_arrow_with_no_form_gives_w0112_and_no_lone_thing in crates/horsegirl-core/tests/check.rs runs <->, <-->, -.->, -..->, ==>, ===>, ---, ----, --x, --o and ~~~ and gets exactly [W0112] (no W0107), 2 things, 1 link. Criterion 2: a_cross_arrow_is_not_the_cross_rule: 'A --x B' lowers to 1 link and 0 rules beside 'C -x D' with 1 rule. Criterion 3: docs/diagnostics.md table is generated and the catalogue test passes. Pipe label for -.-> and ==> moves to a label: test a_dotted_or_thick_arrow_gets_a_suggested_fix_that_writes_the_arrow. scripts/task check exit 0. W0112 sits after W0111 in codes.rs, as the catalogue sorts.

## 2026-11-29

Round 2: A -- yes --- B, --x, --o and A == yes ==> B now move the label as N0101 does; no E0011. scripts/task check passed; test a_mermaid_text_on_a_link_with_a_foreign_arrow_moves_to_the_label added.
