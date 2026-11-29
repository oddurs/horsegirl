---
id: 195
uid: 6acdd63e-be80-489f-b8bc-4942942672bc
title: Read Mermaid sequence diagrams into a story
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 55
- 64
- 194
created: 2026-11-28
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: medium
surface: cli
effort: m
area: interop
---

## Problem

Item 0064 reads Mermaid flowcharts. A sequence diagram needs the story order from 0055 and a mapping from the spike, so it was split out of 0064 on 2026-11-28.

## Proposal

`horsegirl convert` reads `sequenceDiagram` and writes one story whose steps are the messages in order. Each other construct follows the table in the Answer of SPIKE-194. In short:

- A message is a step. The arrow kind is dropped, and the sequence lens infers a reply.
- A participant is a thing, written first in the order of its column. An alias is the name.
- A `Note` is the fact `note` on the first thing it names.
- A `box` is a group. A `title` is the name of the story.
- `alt`, `opt`, `loop`, `par`, `critical` and `break` keep their steps and give a warning. `-x` and `--x` keep the step and give a warning, because `-x` forbids a link in horsegirl.
- A line the reader does not know gives a warning.
- `activate`, `deactivate`, `autonumber`, `rect`, `destroy` and comments are dropped without a diagnostic.

The file ends with `show sequence of <story>`. A label follows the quoting of ADR-119.

## Acceptance criteria

- [x] `horsegirl convert corpus/sequence/0001.mmd` writes a story with the same 22 messages in the same order. A golden file holds the output.
- [x] Every file in `corpus/sequence/` converts, and the result passes `check` with no error. The steps of each story are as many as the messages of its file (257 in all).
- [x] The 16 files give 36 warnings, each with its line: 19 for blocks and 17 for lost messages. A test holds the count.
- [x] A hand-written fixture covers `box`, `title`, `create` and a line the reader does not know. `box` gives a group, `title` names the story, and the unknown line gives a warning with its line.
- [x] `-x` is never written in the output. A test holds this for the lost messages in `corpus/sequence`.

## 2026-11-29

cargo test -p horsegirl-core --test sequence: 5 passed. the_first_corpus_diagram_is_its_golden_story (22 steps match the 22 messages in order; golden tests/sequence/0001.horse), every_corpus_diagram_is_a_story_that_checks (16 files, 0 errors, steps = messages per file, 257 total), the_corpus_gives_a_warning_for_each_block_and_each_lost_message ((19, 17); each warning has its line), a_lost_message_is_never_a_rule (17 lost messages, no -x in output, 0 rules), a_box_a_title_a_create_and_an_unknown_line_convert (group Front end {Web app, User}, story Sign in, Store from create, W0600 at line 13). The CLI also gave 36 warnings by hand: 19 W0603 and 17 W0601. scripts/task check exit 0 (643 tests passed).

## 2026-11-29

Fix round 1: cargo test -p horsegirl --test cli draw_gives_e0302 passed (draw on corpus/sequence/0001.mmd exits 1 with E0302; --to mermaid exits 0). scripts/task check exited 0. Pushed d59ef8c.
