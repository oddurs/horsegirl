---
id: 64
uid: 01e42e8b-e19c-44b9-8546-ff78ae83c181
title: Read Mermaid flowcharts
type: feature
status: planned
milestone: v0.2
depends_on:
- 37
- 55
- 119
created: 2026-11-25
updated: 2026-11-28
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

- [ ] `horsegirl convert` exits 0 for each of the 239 files in `corpus/flowcharts`.
- [ ] `horsegirl check` gives no error on any converted file.
- [ ] Two nodes labelled `true` in one flowchart become two things. A unit test holds this.
- [ ] `corpus/convert.py` is deleted, and `examples/corpus.rs` reads the output of `convert`. BASELINE stays at 225 or more.
- [ ] `horsegirl convert` on a `pie` file exits 1, and the message lists `flowchart`, `graph` and `sequenceDiagram`.

## 2026-11-25

From item 0040: corpus/convert.py is a stand-in converter that writes corpus/horse/*.horse for the corpus count in CI. When 'horsegirl convert' exists, make the corpus count read its output and remove the stand-in.

## 2026-11-26

From 0165, dropped: two Mermaid nodes that share a label must stay two things after conversion. The stand-in corpus/convert.py merged them, which hid E0420 in 11 corpus files and cost two clean files (0031, 0207). Check the converted corpus for this case.
