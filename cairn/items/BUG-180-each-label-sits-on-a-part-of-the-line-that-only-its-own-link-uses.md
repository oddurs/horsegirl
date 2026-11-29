---
id: 180
uid: 0e73288b-980b-48c4-bb2d-f6e598492eb5
title: Each label sits on a part of the line that only its own link uses
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-26
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: low
surface: svg
effort: m
area: layout
related:
- 170
- 147
- 150
---

## Problem

In `examples/checkout.horse`, `API gateway -> Payments` and `Orders -> Payments` join into one line before Payments. The label `charge` sits on the part that both links use. A reader cannot tell which link `charge` names, and cannot follow either link to its source.

## Proposal

When two links share a line, put each label on a part that only its own link uses, before the two lines join. When no such part is long enough for the label, keep the two lines apart up to the last bend.

## Acceptance criteria

- [x] The overlap detector reports a label on a part of a line that two or more links use.
- [x] `examples/checkout.horse` and the eleven layout test files give no such report. A test holds this.
- [x] The generated graphs of `no_generated_graph_has_a_fault` give no such report, or the test holds the count and names the cause.

## 2026-11-28

Confirmed 2026-11-28: API gateway -> Payments and Orders -> Payments share x 586 to 643 at y=78, and the label charge sits at 610. The fix changes how trunks share a line in route.rs, so effort m may be low.

## 2026-11-29

Criterion 1: Kind::LabelOnSharedLine in crates/horsegirl-core/src/overlap.rs reports a label and each other link whose part inside the label box lies on the line of the label (Meet::Along). a_label_on_a_line_that_two_links_use_is_found in tests/overlap.rs passed natively and on wasm32-wasip1 in scripts/task check: the label on the joined part gives (LabelOnSharedLine, 2, 1); the label before the join and the label that the shared part only touches give nothing; the sentence reads 'label `a -> c` sits on a line that link `b -> c` uses too'. a_link_across_the_label_of_another_link_is_found now expects LabelOnSharedLine for the link that shares the upright line.

## 2026-11-29

Criterion 2: no_label_of_the_eleven_files_sits_on_a_line_that_two_links_use (tests/layout.rs) passed in scripts/task check natively and on wasm. With the detector and the route.rs of main it failed: 'label `Orders -> Payments` sits on a line that link `API gateway -> Payments` uses too'. horsegirl describe examples/checkout.horse prints '0 overlaps and 0 crossings'. API gateway -> Payments now arrives at Payments at y 66; charge sits at x 598.58 on y 78. With a label on every link (each_link_label_sits_on_its_path_and_overlaps_no_box), ten files give none and 10-platform gives 4, which the test names; BUG-211 has the cause.

## 2026-11-29

Criterion 3: no_generated_graph_has_a_fault holds the counts and names the causes: 36 labels on the line of a link the other way round (BUG-147) and 109 labels on the shared line of a trunk (BUG-211), against 66 and 569 with the detector and the route phase of main. LinkOnLabel stays at 1 (graph 17, BUG-176). no_generated_graph_with_links_to_groups_has_a_fault (seed 3) holds 12 and 10. Corpus gate: 162 clean with the detector alone, 205 with this change; BASELINE set to 205. scripts/task check exited 0.

## 2026-11-29

Fix round 1: removed the loose fallback in corridor_of and the strict flag (391942d). scripts/task check exit 0; corpus: 205 of 239 files draw clean (baseline 205); layout.positions unchanged.
