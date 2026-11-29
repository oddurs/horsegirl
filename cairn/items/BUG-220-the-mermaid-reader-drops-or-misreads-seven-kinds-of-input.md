---
id: 220
uid: 48eb2caa-a757-4a81-8932-fe0861e7bb43
title: The Mermaid reader drops or misreads seven kinds of input
type: bug
status: backlog
milestone: v0.2
created: 2026-11-29
updated: 2026-11-29
priority: p1
risk: low
surface: cli
area: interop
effort: m
related:
- 64
---

## Problem

The Mermaid reader of 0064 gives a wrong result or a wrong diagnostic for these inputs. Each line is the input file and what `horsegirl convert` does with it today.

1. `graph TD\nA --> B\n--> C junk [\n`: W0600 quotes both lines in one pair of backticks, and the valid fact `A -> B` on line 2 is left out. The reader continues a statement past a newline, and the rollback undoes the whole statement.
2. `graph TD\nA@{ shape: rect\nB --> C\nD{decision}\n`: the output is `A` alone, with no W0600. `Chart::node()` searches the rest of the file for `}` and drops every line between.
3. `graph TD\nsubgraph S\nsubgraph S\nA --> B\nend\nend\n`: the output holds `S { S, A, B }`, which gives E0420 on check. A reverse nesting (`X` in `Y`, then `Y` in `X`) gives `X { Y, B }` and `Y { X, A }`.
4. A file that starts with a byte order mark (EF BB BF) before `graph TD` gives E0600, "The file has no Mermaid header".
5. `graph TD\nA--text-->B\n`: the reader makes two links through a new thing named `text`, and gives W0601. Mermaid reads `text` as the label of one link from `A` to `B`.
6. `flowchart-elk TD\nA --> B\n` gives E0600. Mermaid reads `flowchart-elk` as a flowchart with the ELK layout.
7. Deep subgraph nesting is slow, and `text_link_at` is quadratic in the length of a line.

## Proposal

Fix each input in `crates/horsegirl-core/src/mermaid.rs`. Start the W0600 span and the rollback at the line of the failure. Search for `}` after `@{` only to the end of the line, or give W0600. Refuse a subgraph that holds itself or an ancestor with a warning, not with output that fails check. Skip a leading BOM. Read `A--text-->B` as a labelled link. Accept `flowchart-elk` as a header.

## Acceptance criteria

- [ ] Each of inputs 1 to 6 has a unit test in `mermaid.rs`, and each test fails on main before the fix.
- [ ] For input 1, `A -> B` is in the output, and W0600 names line 3 only.
- [ ] For inputs 2 and 3, the output passes `horsegirl check`, or convert gives a W0600 that names the line.
- [ ] Inputs 4, 5 and 6 convert to `A -> B` (input 5 with the label `text`).
- [ ] A chart of 200 nested subgraphs and a line of 10,000 bytes each convert in under one second in a release build.
- [ ] `corpus/horse` is regenerated, and the corpus example count is not below its BASELINE.
