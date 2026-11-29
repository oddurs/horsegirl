---
id: 65
uid: 0cb41fed-2e3f-4cdc-bfb3-cb1e609df6d7
title: Write Mermaid for hosts that do not know horsegirl
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 64
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
priority: p0
risk: medium
surface: cli
effort: m
area: interop
track:
- language
---

## Problem

GitHub renders Mermaid and does not render horsegirl. A README needs a picture today.

## Proposal

`draw --to mermaid` writes a Mermaid block for the flow and sequence lenses.

Ids are `n1` to `nN`, and each name is the label. A group becomes a `subgraph`, and a `?` guess becomes `-.->`. A `-x` rule, the facts and the citations have no Mermaid form, and each one gets a warning that names its line. The site tests check the output with a pinned `mermaid` package as a dev dependency only.

## Acceptance criteria

- [x] `horsegirl draw --to mermaid examples/checkout.horse` passes `mermaid.parse` in a site test.
- [x] For every file in `corpus/flowcharts`, `fmt(convert(draw --to mermaid F))` equals `fmt(F)`, apart from the warned constructs. A test holds this.
- [x] Each construct with no Mermaid form gives a warning that names its line.

## Proposed priority: p1 -> p0 (Oddur Sigurdsson, 2026-11-28)

Milestone 0008 has a criterion that this item delivers. The Ships line says Mermaid goes out, and criterion 4 now states it.

## Accepted priority: p0 (Oddur Sigurdsson, 2026-11-28)

Proposed by Oddur Sigurdsson on 2026-11-28.

## 2026-11-29

Claimed with --force: 0064 is still open, but its code merged in PR 131 (7c4b7bb). It stays open only so a reviewer can restate its baseline criterion 4. This item needs only the merged convert code.

## 2026-11-29

Criterion 1: site/tests/mermaid.test.ts runs 'horsegirl draw --to mermaid -o - examples/checkout.horse' and mermaid.parse (mermaid 12.3.0, site dev dependency only). scripts/task check printed: 'the reference file passes mermaid.parse as a flowchart', 'the story of the reference file passes mermaid.parse as a sequence', 'every file of corpus/horse passes mermaid.parse' (239 files). A test also proves that mermaid.parse rejects bad text.

## 2026-11-29

Criterion 2: crates/horsegirl-core/tests/mermaid.rs every_corpus_flowchart_comes_back_through_mermaid checks fmt(convert(blocks(convert(F)))) == fmt(convert(F)) for all 239 files of corpus/flowcharts, with no warning on either side. scripts/task check printed PASS for it. Before, 16 files differed. Two converter faults caused the last 4: a node in nested subgraphs went to the outer one (0106, against what mermaid's own db reports), and an edge drawn twice gave two identical lines (0032, 0033, 0132). Both are fixed in convert, and corpus/horse 0032 0033 0106 0132 0192 changed. The corpus overlap baseline stays 229 of 239.

## 2026-11-29

Criterion 3: W0602 names the line of each -x rule, each fact, and each 'at depth' or 'where' clause. Unit test a_rule_and_a_fact_each_warn_on_their_line gives [(W0602,2),(W0602,3),(W0602,4)]. The CLI test to_mermaid_warns_for_a_rule_and_a_fact_on_their_lines checks line 2 and line 3 in --json output. On examples/checkout.horse the command printed W0602 for the rule on line 3 and for the five owner facts on lines 6, 7, 9, 10 and 11. A lens with no Mermaid form gives E0601.

## 2026-11-29

Review round 1: a citation on a link or a names line now gives W0602 on its line. cargo test -p horsegirl-core a_rule_and_a_fact_each_warn_on_their_line passed with [(W0602,2),(W0602,3),(W0602,4),(W0602,5),(W0602,6),(W0602,7)]; lines 5 and 6 carry a citation. With the cite collection removed the test failed with left [(W0602,2),(W0602,3),(W0602,4),(W0602,7)]. 'draw --to mermaid -o -' on 'A -> B @ src/a.rs:3' printed warning[W0602] at 1:8. A citation on a -x rule is covered by the warning for the rule. scripts/task check exited 0.
