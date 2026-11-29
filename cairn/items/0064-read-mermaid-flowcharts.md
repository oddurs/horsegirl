---
id: 64
uid: 01e42e8b-e19c-44b9-8546-ff78ae83c181
title: Read Mermaid flowcharts
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 37
- 55
- 119
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
priority: p0
risk: high
surface: cli
effort: l
area: interop
track:
- language
related:
- 195
- 182
---

## Problem

A new language with no importer starts with no users.

## Proposal

Port the line parser of `corpus/measure.py` to Rust as a module of `horsegirl-core`, with no new dependency. That parser reads all 239 corpus flowcharts with no line it does not understand, and no mature Mermaid crate exists. The module lives in the core, so the playground and the Action can use it.

`horsegirl convert <file>` reads `graph` and `flowchart` and writes horsegirl. A node label becomes a name. Two nodes that share a label stay two things (the note from 0165), quoted in the form ADR-119 decided. `convert` and `draw` treat a file as Mermaid only by its `.mmd` extension or by `--from mermaid`. A construct that cannot be converted is a warning that names the line. Sequence diagrams are in 0195.

## Acceptance criteria

- [x] `horsegirl convert` exits 0 for each of the 239 files in `corpus/flowcharts`.
- [x] `horsegirl check` gives no error on any converted file.
- [x] Two nodes labelled `true` in one flowchart become two things. A unit test holds this.
- [x] `corpus/convert.py` is deleted, and `examples/corpus.rs` reads the output of `convert`. BASELINE stays at 225 or more.
- [x] `horsegirl convert` on a `pie` file exits 1, and the message lists `flowchart`, `graph` and `sequenceDiagram`.

## 2026-11-25

From item 0040: corpus/convert.py is a stand-in converter that writes corpus/horse/*.horse for the corpus count in CI. When 'horsegirl convert' exists, make the corpus count read its output and remove the stand-in.

## 2026-11-26

From 0165, dropped: two Mermaid nodes that share a label must stay two things after conversion. The stand-in corpus/convert.py merged them, which hid E0420 in 11 corpus files and cost two clean files (0031, 0207). Check the converted corpus for this case.

## 2026-11-29

scripts/task check exit 0 at 556662c (518 tests passed, 1 skipped). Criterion 1: horsegirl convert on each of the 239 files of corpus/flowcharts exited 0 (exit0=239 nonzero=0); test convert::the_corpus_is_what_convert_writes in crates/horsegirl/tests/cli.rs holds it. Criterion 2: horsegirl check --json on each converted file printed no error (files_with_error=0); the same test asserts it. The stand-in left 12 files refused (E0420 from merged labels, E0412 in 0036). Criterion 3: unit test mermaid::tests::two_nodes_labelled_true_are_two_things: 'A{x} -->|yes| T1[true]' and 'A --> T2[true]' give 'x -> true: yes' and 'x -> true T2', 3 things, 2 links. Criterion 5: horsegirl convert pie.mmd printed error[E0600] naming pie, flowchart, graph and sequenceDiagram, and exited 1; test convert::a_pie_chart_exits_1_and_names_what_convert_reads.

## 2026-11-29

Criterion 4 left unticked. corpus/convert.py is deleted, scripts/task no longer runs it, and corpus/horse is the output of horsegirl convert (the cli test fails on any difference), which examples/corpus.rs reads. The corpus example printed 'corpus: 212 of 239 files draw with zero overlaps and every link'; BASELINE is now 212, up from 205 on main. The criterion asks for 225 or more, the baseline at 34eca40. Main lowered it to 205 when the overlap detector began to report a label on a line that two links use (26 files have one now), so 225 is a layout target, not a convert target. A reviewer should decide whether to restate the criterion as 'BASELINE does not fall' and close the item.

## 2026-11-29

Review round 1. Fixed: a double quote is rewritten as ' inside names() before the uniqueness check; a CRLF line end is read as a space before the line end; a name that is its id now gets the id after it when E0412 flags it, and a name flagged again gets a number, so distinct() no longer stops with E0412 in the output. New unit tests a_crlf_file_converts_as_an_lf_file, two_labels_that_differ_only_in_a_double_quote_are_two_things and a_name_that_is_its_id_and_one_edit_from_another_carries_its_id failed on the previous code (3 failed, 14 passed) and pass now (17 passed). The cli test draw_reads_a_mermaid_file_by_its_extension now sends 'graph TD\nA -> B' to draw and asserts N0101 and no W0600. corpus/horse is unchanged; the corpus example printed 'corpus: 212 of 239 files draw with zero overlaps and every link (baseline 212)'. scripts/task check exited 0. Criterion 4 stays unticked: it asks for BASELINE 225 or more, and needs the owner to restate it.

## 2026-11-29

Round 2, after the rebase on main 7dab9ec: corpus/convert.py is gone (ls: No such file), and cargo run --release -p horsegirl --example corpus printed 'corpus: 229 of 239 files draw with zero overlaps and every link (baseline 229)' and 'files that check refuses to draw: 0'. BASELINE is 229.

## 2026-11-29

Round 2: a lone \r is space to the reader (ID_STOP, skip_space), so 'graph TD\r\nB[Bee] --> C\r\nA --> B\r' gives 3 things. bare() in format.rs and bare_is_safe() in the parser keep quotes on a name with a Mermaid arrow word (==>, ---, ~~~, --x, --o), so convert, fmt and the N0101 fix no longer write a line that check refuses with E0010. scripts/task check exited 0.

## 2026-11-29

Round 3: scripts/task check exited 0 (nextest 540 tests passed). convert of graph TD with A["p ---|q"] --> B, B[";"], B["b;"] and -->|x ;| now writes quoted names, and check on each gives 0 errors, 0 warnings. convert ow.mmd -o ./ow.mmd and draw ow.mmd -o ./ow.mmd exit 2 and leave ow.mmd unchanged. A W0600 line now adds no node or link: A --> B junk junk [ writes nothing.

## 2026-11-29

Round 4: rebased on main 5d6b84e (kept the mermaid and query modules and commands). Fixed decode() for HTML numeric references (&#38;, &#x26;, &#91; now give &, &, [) and bare() refusing U+FEFF; both new tests fail without the fix. corpus/horse/0167.horse regenerated (Dataset[T]). scripts/task check exit 0: 561 passed, 1 skipped. Corpus example: 229 of 239 (baseline 229). Open minors filed as BUG-220 (reader inputs) and BUG-221 (hard link past -o).

## Result

horsegirl convert reads graph and flowchart files into horsegirl with a Rust port of the measure.py line parser and no new dependency. Two nodes that share a label stay two things. corpus/convert.py is gone; the corpus count reads the output of convert.

## 2026-11-29

Closed by the owner, 2026-11-29: criterion 4 holds on main, where BASELINE is 229, above 225.
