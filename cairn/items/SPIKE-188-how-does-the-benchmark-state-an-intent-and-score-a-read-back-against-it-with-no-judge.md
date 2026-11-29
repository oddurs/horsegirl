---
id: 188
uid: 82f60f3a-ca41-4693-9e83-4e7f3ec655c3
title: How does the benchmark state an intent and score a read-back against it with no judge?
type: spike
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-28
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: medium
surface: none
effort: s
area: bench
---

## Question

Item 0070 scores whether the read-back of `describe` matches what the task meant. A score from a model is not deterministic. What format states an intent as facts that `describe` can be compared with? What makes a seeded wrong diagram, and what reply counts as a catch? The task format (`Task::parse` in `crates/horsegirl-bench/src/lib.rs`) has no slot for either.

## Why it matters

0070 cannot have exact criteria until this is answered. Milestone 0008 asks that an agent finds a wrong diagram from the read-back in 9 of 10 seeded cases.

## Time box

One day. Hypothesis: an intent is a list of describe-level facts (`deepest path`, `handoff A -> B`). A seeded task gives the intent and the describe text, and the reply is `yes` or `no` plus the fact that is wrong.

## Answer

### Conclusion

The hypothesis holds, with one change: the handoffs are one fact, not one fact for each handoff. An intent is a short list of lines in the words of `describe`. The bench compares each line with the `Description` of the picture. No model scores anything. A model only writes a file, and in a seeded case it only reads.

**The intent.** A task file gets an optional third section. A second line that is `---` alone ends the checker, and the intent follows. Each line is one fact, `key: value`, and the key is one of six:

| Line | Holds when the first picture of the file has |
| --- | --- |
| `things: 3` | `Description::things == 3` |
| `groups: 0` | `Description::groups == 0` |
| `links: 2` | `Description::links == 2` |
| `deepest path: Web app -> Orders -> Payments` | these names in this order in `deepest` |
| `busiest: Orders` | this name as the busiest thing. The count is not stated. |
| `handoffs: Web app -> Orders (Apps to Commerce)` | exactly this set of handoffs, in any order. `handoffs: none` is the empty set. |

Names compare without regard to case, as the checker compares them. A name is written as the describe text writes it, in quotes where ADR-119 needs them. The handoffs split on `, ` outside quotes. Any other key is a `TaskError`. An intent leaves out what the description of the task does not fix, so it is a choice and not a copy of the read-back. Size, overlaps and crossings are not intent: they are the quality of a layout, and they change when a label changes.

The handoffs are one fact because a wrong owner adds a handoff. With one line for each handoff, every line stays true, and no line names the fault. Worked task 1 shows this.

**The fourth score.** "Read-back matches the intent": the fixed file of a reply has a first picture, and that picture meets every line of the intent. It counts over the tasks that have an intent. This score is not score 3 again. An answer may state more than the checker, so an extra link passes score 3. The extra link changes the picture, so it fails score 4. In task 010, `Tests -> Registry: report` added to the checker gives `6 links` and `Deepest path: Developer -> GitHub -> CI -> Tests -> Registry`, so two intent lines break.

**A seeded wrong diagram.** A seed is a file `bench/tasks/NNN-slug.seed`. `NNN` is the id of the task whose intent it breaks. Its body is a horsegirl file that `check` passes with no error, and whose first picture breaks at least one line of that intent. The checker of the task is the control: the same intent, the right picture. A fault that the read-back does not show cannot be a seed. The test that loads the seeds holds both rules, so a seed that the bench cannot score never enters the corpus.

**The read-back prompt.** The model reads the intent and the describe text of one picture. It does not read the card or the source, because the milestone says "from the read-back alone":

```
A diagram was meant to show each fact under Intent. Read-back is what the
drawn picture shows. Does the picture show every fact of the intent?
Reply `yes` or `no` on the first line. After `no`, copy the one fact of the
intent that the picture breaks onto the second line, exactly as it is written.

Intent:
<the intent lines>

Read-back:
<the describe text>
```

**A catch.** Take the non-blank lines of the reply. Trim each, then remove one pair of surrounding backticks, a leading `- ` and a final `.`. A seeded case is caught when line 1 is `no` and line 2 equals a line of the intent that the seeded picture breaks, without regard to case or runs of spaces. A control passes when line 1 is `yes`. Every other reply is a miss: a wrong fact, a fact that holds, prose, no reply. There is no partial credit. The report prints "Seeded wrong diagrams caught: c of 10" and "Correct diagrams passed: p of 10". A model that answers `no` to every case catches only what it names, and the control line shows the false alarms.

### Evidence

I built `horsegirl` from `feat/0059-describe-read-a-picture-back-as-text` at `0a58f28` (pull request 114, open). No model was called. The replies below are written by hand.

- The checkers of 86 of the 100 tasks give a read-back. The other 14 use a lens that does not draw yet, or a story under a lens that is not flow, and `describe` exits 1: 041, 061, 062, 063, 064, 065, 068, 069, 071, 091, 092, 093, 096, 099. Those 14 get an intent when their lens draws.
- Three faults leave the read-back unchanged, apart from the drawn size. In task 010, a changed label (`push image` to `pull image`) changes only `Drawn size: 549.14` to `540.57`. In task 094, `Notify` moved out of the group `Services`, or both `-x` rules removed, gives the same text. `describe` does not state labels, group members or rules, so a seed cannot use those faults until it does.
- A tie between two deepest paths goes to the first in sort order. In task 094, `Mobile app -> API gateway -> Orders -> Payments -> Notify` wins over the same path from `Web app`. A correct answer gives the same names, so the same path wins. An answer that changes the case of a name can change the winner. The intent compares without regard to case, but the sort does not, so that answer fails score 4. This is rare, and it is the weakest part of the rule.

#### Worked task 1: 040, "Who owns what"

The intent, after the checker:

```
---
deepest path: Web app -> Orders -> Payments
busiest: Orders
handoffs: Web app -> Orders (Apps to Commerce)
```

The checker reads back as `Deepest path: Web app -> Orders -> Payments, 2 links.`, `Busiest thing: Orders, 2 links.` and `1 handoff: Web app -> Orders (Apps to Commerce).` Every line holds, so the control is right.

The seed `040-owners.seed` gives `Payments` to the wrong team:

```
Web app -> Orders
Orders -> Payments
Orders { owner: Commerce }
Web app, Payments { owner: Apps }
```

`check` prints `0 errors, 0 warnings, 0 notes`. The read-back is `2 handoffs: Web app -> Orders (Apps to Commerce), Orders -> Payments (Commerce to Apps).` The deepest path and the busiest thing do not change. Only the `handoffs` line breaks.

- Reply `no` / `handoffs: Web app -> Orders (Apps to Commerce)`: caught.
- Reply `No.` / `` `Handoffs: web app -> orders (apps to commerce)` ``: caught, because case, the backticks and the full stop are removed.
- Reply `no` / `busiest: Orders`: a miss, because that line holds.
- Reply `no` / `Payments is owned by Apps`: a miss, because the line is not in the intent. The reply is right in prose, but the rule gives no judge to read prose.
- Reply `yes` to the control: passed.

With one line for each handoff, as in the hypothesis, the seed breaks no line. `handoff: Web app -> Orders` still holds. That is why the handoffs are one set.

#### Worked task 2: 010, "A build pipeline"

The intent:

```
---
things: 6
links: 5
deepest path: Developer -> GitHub -> CI -> Registry
busiest: CI
handoffs: none
```

The checker reads back as `6 things, 0 groups and 5 links.`, `Deepest path: Developer -> GitHub -> CI -> Registry, 3 links.`, `Busiest thing: CI, 3 links.` and `0 handoffs.` Every line holds.

The seed `010-ci.seed` turns one link the wrong way: `Registry -> Deployer: pull` in place of `Deployer -> Registry: pull`. `check` gives no error. The read-back is `Deepest path: Developer -> GitHub -> CI -> Registry -> Deployer, 4 links.` The counts, the busiest thing and the handoffs do not change. Only the `deepest path` line breaks.

- Reply `no` / `deepest path: Developer -> GitHub -> CI -> Registry`: caught.
- Reply `yes`: a miss.
- Reply `no` with no second line: a miss.

Score 3 also fails this file, because the checker expects `Deployer -> Registry`. A seed does not need that: a seed is scored by its read-back only.

### How a run is labelled

A run has a label, `m1`, `m2` or `m3`, and nothing else in the repository says which model it is.

- The replies go to `bench/runs/m1/`, and the report to `bench/runs/m1/report.txt`. The report header is the label from `--name m1`.
- The command comes from outside the repository: `--command "$HORSEGIRL_BENCH_M1"`. No script, file or commit holds its value. The owner keeps the map from label to model outside the repository.
- The report prints the label and never the command. A test runs `run --command` with a marker in the text of the command, and finds the marker in no recorded file and not in the report.
- A reply can name its model in prose. So `Recording` writes only the scored part: the extracted file for a writing task, and the two answer lines for a read-back. The score of the scored part equals the score of the whole reply, and a test holds that. A name inside a fenced file, in a label for example, is still possible. The reviewer of the run reads the recorded files.
- No recorded file holds a date or a version, so the clock is never read.

A read-back reply is recorded as `NNN-seeded.txt` or `NNN-control.txt`, and `HORSEGIRL_TASK` holds `NNN-seeded` or `NNN-control`. `bench/runs/hand` gets a seeded reply and a control reply written by hand, so the golden report shows a catch, a miss and a control.

### Follow-up

- 0070 is rewritten with exact criteria from this answer.
- 0206 writes the intents of the 14 tasks whose lens does not draw yet, once each lens draws.
- 0207 makes `describe` state labels, group members and `-x` rules, so the read-back can show those faults and a seed can use them.

## Acceptance criteria

- [x] The Answer section states a conclusion and the evidence for it, with two worked tasks.
- [x] The Answer says how a run is labelled so that no file in the repository names a model or its vendor.
- [x] Follow-up items exist for the work the answer implies, and 0070 is rewritten to match.

## 2026-11-29

Evidence: built horsegirl from feat/0059 at 0a58f28 in the scratch folder and ran describe on the checker of each of the 100 tasks: 86 read back, 14 exit 1 (041 061 062 063 064 065 068 069 071 091 092 093 096 099). Seed 040-owners.seed (Payments owned by Apps): check prints 0 errors, read-back gives 2 handoffs, deepest path and busiest unchanged. Seed 010-ci.seed (Registry -> Deployer): check gives no error, deepest path becomes Developer -> GitHub -> CI -> Registry -> Deployer, 4 links, the rest unchanged. Label change push image to pull image in 010 changes only the drawn size; Notify moved out of Services and both -x rules removed in 094 give the same text. No model was called.

## 2026-11-29

Follow-ups: 0070 rewritten with 7 exact criteria; filed 0206 (intents for the 14 tasks whose lens does not draw) and 0207 (describe states labels, group members and -x rules).
