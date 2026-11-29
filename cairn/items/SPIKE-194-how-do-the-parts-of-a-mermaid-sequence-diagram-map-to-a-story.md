---
id: 194
uid: 4f3dd66a-68e7-4538-a083-e5ca74312483
title: How do the parts of a Mermaid sequence diagram map to a story?
type: spike
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-28
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: low
surface: none
effort: s
area: interop
---

## Question

A Mermaid sequence diagram has messages, and also `alt`, `opt`, `loop`, `par`, `Note`, `activate` and `autonumber`. Which ones become steps of a story? Which become facts, which become warnings, and which are dropped? The corpus holds no sequence diagram, so the spike also picks a fixture set.

## Why it matters

The item that reads sequence diagrams cannot have exact criteria until this is answered.

## Time box

One day.

## Answer

A story holds links only (ADR-184). So a message becomes a step, and everything else is a fact, a group, a warning or nothing. The rule: a construct that changes who talks to whom, or when, and that a story cannot say, gives a warning. A construct that only changes how the picture looks is dropped without a diagnostic.

#### Fixtures

`corpus/sequence/` holds 16 sequence diagrams from 12 public repositories. Each file keeps the licence of its repository. `corpus/manifest.tsv` lists each file with its repository, path, line, commit, SPDX identifier and licence text, in the form that the flowcharts use. The method is the method of `corpus/README.md`: GitHub code search for `sequenceDiagram`, a fixed shuffle (seed 194), no fork, only the licences that README lists, at most two files from one repository, at most 6000 bytes. The corpus is small on purpose. It holds every construct below except the ones marked "not in corpus".

Corpus counts for the 16 files: 257 messages, 31 notes (10 files), 19 `alt`, `opt`, `loop` and `par` blocks (9 files), 8 `rect` blocks (2 files), 15 `activate` lines and 15 `deactivate` lines (3 files), `autonumber` (6 files), 66 `participant` lines (13 files), 4 `actor` lines (3 files), 1 `create` pair and 2 `destroy` lines (1 file).

#### The mapping

| Mermaid | Becomes | Diagnostic | Corpus |
| --- | --- | --- | --- |
| Message `A->>B: text` | One step `A -> B: text`, in source order. A repeated message is a repeated step. | none | 257 in 16 files |
| Arrow kinds `->`, `->>`, `-->`, `-->>`, `-)`, `--)` | The same step. The kind is dropped. A reply is inferred by the sequence lens from a step that returns to its caller (LENS-57). | none | 240 |
| Lost message `-x`, `--x` | The same step, and a warning. In horsegirl `-x` forbids a link, so the converter must never write it. | W: names the line | 17 in 2 files |
| Message to self `A->>A` | The step `A -> A`. `check` accepts it. | none | in 9 files |
| `+` and `-` after the arrow | Dropped from the target name. | none | 35 lines in 3 files |
| `participant A as Long name` | A thing named `Long name`. Later lines that write `A` mean that thing. | none | 66 in 13 files |
| `actor` | The same as `participant`. The stick figure is dropped. | none | 4 in 3 files |
| Order of the participants | The converter writes the things first, in the order of the columns, then the story. The sequence lens takes its x axis from that order. | none | |
| A participant with no message | A thing with no link. `check` gives W0107 as it does for any such thing. | none from the converter | 1 file |
| Two participants with one display name | Two things (item 0165). | none | |
| `Note over A,B: t`, `Note left of A: t`, `Note right of A: t` | The fact `note: t` on the first thing that the note names. A line break tag becomes a space (item 0121). Its place in the order of the steps is lost, because a story holds no facts (W0012). | none | 31 in 10 files |
| `alt`, `opt`, `loop`, `par`, `critical`, `break` | The messages inside stay as steps, in source order. The block, its condition and its branches are lost. | W: names the line of the opening word and says the condition | 19 in 9 files |
| `else`, `and`, `option` | Dropped. The warning of the block covers them. | none | 6 |
| `end` | Dropped. | none | 27 |
| `rect` | Dropped. It colours a background. | none | 8 in 2 files |
| `activate`, `deactivate` | Dropped. The sequence lens draws a bar from a call to its reply. | none | 30 lines in 3 files |
| `autonumber` | Dropped. The order of the steps is the number. | none | 6 files |
| `create participant`, `create actor` | A thing, as for `participant`. | none | 2 in 1 file |
| `destroy A` | Dropped. | none | 2 in 1 file |
| `%%` comment and `%%{init}%%` directive | Dropped. | none | 4 lines in 3 files |
| `#` comment | Dropped. | none | 3 lines in 1 file |
| `box Name ... end` around participants | A group `Name { ... }`. | none | not in corpus |
| `title T` | The name of the story. Without a title the story takes the name of the file. | none | not in corpus |
| `link`, `links`, `properties`, `details`, `accTitle`, `accDescr`, `<<->>`, any line the reader does not know | Dropped. | W: names the line | not in corpus |

The converter ends the file with `show sequence of <story>`.

#### Why these choices

- **Blocks give a warning, not a story each.** A story has no branch. If `alt` kept its steps in a flat story, the story says that both branches happen. That is wrong, so the converter says so. A story for each branch needs a rule for a block inside a block: 0195 would need a path count and a naming scheme for it. Nine of the 19 blocks in the corpus sit inside another block or a `rect`. The warning gives the agent the line and the condition, and the agent decides.
- **`-x` is the one dangerous arrow.** It means a lost message in Mermaid and a forbidden link in horsegirl. A reader that copied the arrow would invert the fact.
- **A note is kept as a fact, and a note is not a warning.** Its text stays. Its place is lost. In the corpus, 17 of the 31 notes head a phase or a numbered stage (`Note over A,B: Setup Phase`). A phase is a better fit for a second story or a future lens than for a fact. That choice changes the language, so it is a follow-up and not part of this answer.
- **Activation and numbering are derived.** The order of the steps gives the numbers. A call and its reply give the bars. Keeping them as facts would state twice what the story already states.

#### Evidence

I wrote a throwaway converter in Python with exactly this table, and ran it on the 16 files. It is not in the repository. Each file gave one story, and the steps summed to 257, the number of messages that a count of arrows gives. `horsegirl check` gave no error for any of the 16 results. The only warnings were W0010 (stories are not yet ordered at this commit) and one W0107 for a participant that sends and receives nothing. The converter gave 36 warnings: 19 for blocks and 17 for lost messages.

#### What the answer leaves open

- Where a note sits among the steps (a phase heading).
- A conditional step in a story.
- `box`, `title` and `create` are not in the corpus. 0195 adds a hand-written fixture for them.

Follow-ups: item 0195 now holds the criteria that match this table. ADR-208 holds the place of a note. ADR-209 holds the conditional step.

## Acceptance criteria

- [x] The Answer section states a conclusion and the evidence for it, as a table of each construct and its mapping.
- [x] At least 10 sequence diagrams with known licences are in `corpus/sequence/`, listed in the corpus manifest.
- [x] Follow-up items exist for the work the answer implies.

## 2026-11-29

Ran a throwaway converter (scratch, not committed) with the Answer table on the 16 files of corpus/sequence: 257 steps for 257 messages, 36 warnings (19 blocks, 17 lost messages). target/debug/horsegirl check on each of the 16 outputs gave 0 errors (W0010 and one W0107 only). scripts/task check exit 0.
