---
id: 288
uid: 2eb79aa9-2695-4b36-8b1b-896f80f0dceb
title: Whether a group gives its owner to its parts, in every lens
type: decision
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-12-05
updated: 2026-12-23
closed_at: 2026-12-23
priority: p2
risk: low
surface: language
area: lens
effort: s
related:
- 279
- 83
---

## Context

A fact in braces belongs to the thing it is written on. Every lens follows "a group gives its facts to no part": the colour of a thing is its own, and `show lanes` puts a part with no `owner` of its own in the lane `no owner`, whatever its group states. ADR-279 keeps `show seams` to that rule too, after LENS-83 first drew a part in the box of the owner of its group.

Writers state an owner on a group and mean its parts. Benchmark task 099 said "the team `Nursing` owns the `Ward`", and the ward holds the nurse station and the bedside monitor. Every recorded reply wrote `Ward { owner: Nursing }` and nothing on the parts. Under the rule, seams draws the two parts in `no owner`, the ward has no link and is not drawn, and the file gets `E0309`. The task now states the owner of each part (ADR-279).

The two lenses must not differ. If seams inherits and lanes does not, one file says in one picture that Nursing owns the nurse station and in another that no one does.

## Options and tradeoffs

- **No lens inherits (today).** One rule, and a fact means what it says where it is written. Writers who state an owner on a group get `no owner` on its parts, with `W0221` in lanes and `E0309` in seams, and must repeat the fact on each part.
- **Every lens inherits `owner`, and only `owner`.** The nearest group that states one gives it to a part with none. Lanes, seams and the colour of each thing then agree, and task 099's reply is right as written. The rule is special to one key, so `team` or `tier` would not inherit.
- **Every lens inherits every fact.** The same, for every key. A `where` clause, a colour and a lane would all read inherited facts. A group with `critical: yes` would make each part critical, which a writer may not mean.
- **Inherit only with a marker**, such as a fact on the group that says its parts inherit. Explicit, and one more thing on the card to learn.

## Decision

- A part that states no `owner` takes the `owner` of the nearest group around it that states one. The `owner` that a part states itself wins.
- Only `owner` passes from a group to a part. Every other fact belongs to the thing it is written on.
- The rule holds in every lens and every read of the file: the colour in flow and rings, the lanes, the boxes of seams, the handoffs that `describe` reads back, `where owner is X`, and `query "owners of S"`.
- A table that a `load` line names states facts as the file does. An owner from a table is the own owner of a thing, and a group passes it on.
- The language card does not change.

Why `owner` passes. Writers state an owner on a group and mean its parts: every recorded reply to benchmark task 099 did so. An owner answers who is responsible for a thing, and who is responsible for a whole is responsible for its parts until the file says otherwise. No other key has this evidence. A key such as `critical` or a size number would change its meaning if a part took it: a critical group does not make each part critical, and a size on a group is not the size of each part.

Why every lens. One file must not give two owners to one thing. Today it can: for the ward file below, `show lanes` reads two handoffs and `show flow` reads none.

The options "no lens inherits" and "a marker on the group" lose because a writer must learn a rule that the replies show they do not expect. "Every fact inherits" loses on `critical` and on sizes.

### What the rule does in each lens

Checked on this file, with the program of commit bfbc4d72 and with a prototype of the rule:

    Ward { owner: Nursing }
    Ward { Nurse station, Monitor }
    Monitor { owner: IT }
    Records { owner: IT }
    story alarm {
      Monitor -> Nurse station: alarm
      Nurse station -> Records: note
    }

| Read | Today | With the rule |
| --- | --- | --- |
| flow | Nurse station has no colour; 0 handoffs | Nurse station has the colour of Nursing |
| sequence | draws no owner | no visible change; the name label and head box get the class `owner-nursing`; `describe --json` reports the handoffs |
| lanes | lanes IT and `no owner`, with W0221 | lanes IT and Nursing |
| matrix | draws no owner | no visible change; the name labels get the class `owner-nursing`; `describe --json` reports the handoffs |
| rings | Nurse station has no colour | Nurse station has the colour of Nursing |
| seams | E0309: one value only | boxes IT (2 things) and Nursing (1 thing) |
| `where owner is Nursing` | the ward only, with no part | the ward with the nurse station in it |
| `query "owners of alarm"` | `No owner: Nurse station` | `Nursing: Nurse station` |

The Monitor keeps IT in every read, because its own owner wins.

The storyline and weight lenses are on branches that have not merged. They read the same facts, so the rule reaches them from the model. The weight lens takes no size from a group, which this decision does not change.

### Benchmark run

`horsegirl-bench gate` on commit bfbc4d72, with a prototype that gives the owner in `model::lower`. The replies and the tasks are unchanged. Columns: valid on the first try, valid after one `fix`, with every expected fact, read-back matches the intent.

| Run | Today | With the rule |
| --- | --- | --- |
| m1 | 90 90 81 71 | 91 91 82 71 |
| m2 | 94 94 91 79 | 95 95 92 79 |
| m3 | 99 99 97 85 | 100 100 98 85 |
| show-clauses | 96 96 95 83 | 97 97 96 83 |
| story | 98 98 93 82 | 99 99 94 82 |

The runs habits and hand do not change. The gain is the reply to task 099 in each of the five runs: the point that ADR-279 gave up. The gate has no score that falls. This run scores recorded replies; no model was asked again.

### Consequences

- The program does not follow this decision yet. 0299 implements it.
- A file cannot say that a part of an owned group has no owner. The writer gives that part another owner, or moves it out of the group.
- A part that gets an owner gets a colour, and the colour slots of a picture can move.
- In a picture of what changed, a change of the owner of a group is a change of each part that takes it.
- ADR-279 says that a group gives its owner to no part. 0299 replaces that sentence in the program and in the documents.

## Revisit when

A user needs a part with no owner inside an owned group, or a benchmark task or a user shows that a second key must pass from a group to its parts.

## Acceptance criteria

- [x] The choice, its evidence and its consequences are recorded, with a benchmark run of the chosen option.

## 2026-12-05

Filed from the review of LENS-83 (ADR-279). The lead's example: with inheritance in seams only, task 099 draws the nurse station in the Nursing box of seams and in the no-owner lane of lanes.

## Result

A part with no owner of its own takes the owner of the nearest group that states one, in every lens and every read of the file. No other fact passes. The program follows the rule when 0299 lands.
