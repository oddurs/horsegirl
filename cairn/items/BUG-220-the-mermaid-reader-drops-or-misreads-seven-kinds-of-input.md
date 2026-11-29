---
id: 220
uid: 48eb2caa-a757-4a81-8932-fe0861e7bb43
title: The Mermaid reader drops or misreads seven kinds of input
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-11-29
closed_at: 2026-11-29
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

- [x] Each of inputs 1 to 6 has a unit test in `mermaid.rs`, and each test fails on main before the fix.
- [x] For input 1, `A -> B` is in the output, and W0600 names line 3 only.
- [x] For inputs 2 and 3, the output passes `horsegirl check`, or convert gives a W0600 that names the line.
- [x] Inputs 4, 5 and 6 convert to `A -> B` (input 5 with the label `text`).
- [x] A chart of 200 nested subgraphs and a line of 10,000 bytes each convert in under one second in a release build.
- [x] `corpus/horse` is regenerated, and the corpus example count is not below its BASELINE.

## 2026-11-29

Criterion 1: wrote six unit tests in mermaid.rs (a_line_that_fails_after_a_wrapped_link_keeps_the_lines_before_it, metadata_with_no_close_on_its_line_is_named, a_subgraph_inside_itself_or_its_own_part_converts_to_a_file_that_checks, a_byte_order_mark_before_the_header_is_skipped, text_between_two_arrows_with_no_space_is_a_label, flowchart_elk_is_a_flowchart) before any fix. cargo test -p horsegirl-core --lib mermaid:: on the unchanged reader printed: test result: FAILED. 34 passed; 6 failed. After the fix: 41 passed; 0 failed. Main had already fixed input 3 in its first form (subgraph S in S gave S { A, B }, not S { S, A, B }); the reverse nesting still gave X { Y, B } and Y { X, A }, and that case made the test fail.

## 2026-11-29

Criterion 2: horsegirl convert on 'graph TD\nA --> B\n--> C junk [' prints W0600 at 1.mmd:3:1 quoting only '--> C junk [', and writes 'A -> B'. check on the output: 0 errors, 0 warnings.

## 2026-11-29

Criterion 3: input 2 gives W0600 at 2.mmd:2:1 ('A@{ shape: rect') and writes 'B -> C' and 'decision'; check: 0 errors, 1 warning (W0107 on decision, which stands alone in the source too). Input 3 (S in S) gives W0600 at line 3 and 'S { A, B }'; check 0 errors. The reverse nesting gives W0600 at line 8 and 'X { Y, B }', 'Y { A }'; check 0 errors, 2 warnings (W0107). A node mention of an ancestor (subgraph X / subgraph Y / X) gives W0600 at line 4.

## 2026-11-29

Criterion 4: a file with EF BB BF before 'graph TD' converts to 'A -> B' with no warning; 'A--text-->B' converts to 'A -> B: text' with no warning; 'flowchart-elk TD' converts to 'A -> B'. check on each output: 0 errors, 0 warnings, 0 notes.

## 2026-11-29

Criterion 5, release build, horsegirl convert wall time: 200 nested subgraphs (3,507 bytes) 0.074 s; 200 nested subgraphs with a link in each (10,059 bytes) 0.076 s, was 3.3 s; 10,000-byte lines: 'A -- x x x ...' 0.002 s, 'A--A--A--...' 0.064 s, 'A -- x' + 10,000 spaces + 'y' 0.001 s, 'A -- -- -- ...' 0.037 s. The slow part of deep nesting was W0107 in check.rs (check took 4.2 s on the 200-level file, now 0.066 s). The reader alone, timed through the library: at most 1.8 ms on any 10,000-byte line. A file with thousands of warnings on one line is slow in the CLI report, which prints the line under each warning: filed BUG-227.

## 2026-11-29

Criterion 6: HORSEGIRL_BLESS=1 cargo test -p horsegirl --test cli rewrote corpus/horse; 0032, 0033, 0091 and 0132 changed, each because a --text--> or <--text--> link is now one labelled link. cargo run --release -p horsegirl --example corpus printed 'corpus: 229 of 239 files draw with zero overlaps and every link (baseline 229)' before and after the change. scripts/task check exited 0.

## 2026-11-29

Fix round 1: the subgraph loop check now runs in settle on the final parents. Watched: input 'subgraph P/Y/end, subgraph X/Y/end, subgraph Y/X/end' converts to 'P { Y }', 'X', 'Y { X }' with no warning (the previous branch commit gave W0600 at line 9 and a bare Y). Test a_subgraph_inside_itself_or_its_own_part_converts_to_a_file_that_checks holds the case. scripts/task check printed exit 0.
