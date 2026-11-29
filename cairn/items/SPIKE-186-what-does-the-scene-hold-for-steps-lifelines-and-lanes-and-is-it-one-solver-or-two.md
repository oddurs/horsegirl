---
id: 186
uid: 05f54834-7c05-41de-8acf-b2838d047184
title: What does the scene hold for steps, lifelines and lanes, and is it one solver or two?
type: spike
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-28
updated: 2026-11-29
closed_at: 2026-11-29
priority: p0
risk: medium
surface: none
effort: m
area: layout
---

## Question

The scene holds one box per thing and one path per model link (`Placement`, `scene.rs:113-121`). A sequence needs one arrow per step, and a link can repeat. It also needs lifelines and step rows. Lanes need lane bands, and perhaps one box each time a thing appears. What must `Placement` and `Role` gain? Is lanes the layered layout with ranks pinned to the step and the order pinned to the owner, so it reuses `place` and `route`? Is sequence a small solver of its own?

## Why it matters

0056 (the grid solver), LENS-57 (sequence) and LENS-58 (lanes) cannot have exact criteria until this is answered. A change to the scene is a change to the SVG contract.

## Time box

Two days. Hypothesis: two solvers. Lanes reuses the layered phases with pinned ranks and order. Sequence is a column solver with rows, about 300 lines.

## Answer

Two solvers, as the hypothesis says. Sequence is a small solver of its own: 230 lines in the prototype, with replies and activation bars, and no search. Lanes is the layered layout with pinned ranks and pinned lanes: the prototype runs the crate's order, place and route phases with a patch of eight exact replacements, and skips the rank phase. Lanes draws one box for each step, not one box for each thing. Steps that leave one box still share a line, and LENS-58 must separate them. The scene gains three roles, a step mark on a shape, and six fields of `Placement`. No grid solver is needed for v0.2: matrix (LENS-82) is the first lens that needs one, and 0216 now holds it.

#### Evidence

The prototype is `spikes/scene-for-stories/` (README there). `cargo run` draws three stories through each solver, draws each picture twice and stops when the bytes differ. They did not differ. The crate's overlap detector read each picture through a conversion that makes a lane a group and leaves out lifelines and bars.

| picture | size | arrows | crate overlaps |
| --- | --- | --- | --- |
| [checkout-sequence](../../spikes/scene-for-stories/pictures/checkout-sequence.svg) | 894.28 x 298.48 | 7 | LabelOffLink 7 |
| [checkout-lanes](../../spikes/scene-for-stories/pictures/checkout-lanes.svg) | 1353.08 x 496 | 7 | LinkThroughGroup 3 |
| [sign-in-sequence](../../spikes/scene-for-stories/pictures/sign-in-sequence.svg) | 502.44 x 445.05 | 11, 5 of them replies | LabelOffLink 11 |
| [sign-in-lanes](../../spikes/scene-for-stories/pictures/sign-in-lanes.svg) | 1857.35 x 288 | 11 | none |
| [sign-in-lanes-per-thing](../../spikes/scene-for-stories/pictures/sign-in-lanes-per-thing.svg) (rejected) | 1397.27 x 288 | 11 | LinkOnLabel 3, LabelOnSharedLine 1 |
| [fan-sequence](../../spikes/scene-for-stories/pictures/fan-sequence.svg) | 121.25 x 265.84 | 6, 3 of them replies | LabelOffLink 6 |
| [fan-lanes](../../spikes/scene-for-stories/pictures/fan-lanes.svg) | 782.73 x 232 | 6 | Links 6 |

Every collision that remains in checkout and sign-in is a rule to change, not a fault of the picture. The collisions in fan-lanes are a fault of the picture, and LENS-58 must remove them. I looked at each SVG with webshot.

- `LabelOffLink`: a sequence puts each label above its arrow, as every sequence notation does. The rule changes: a label is on its link when its box, grown by `LABEL_CUT`, meets the link. A flow label is centred on its line, so the flow keeps passing. A loop label sits `LABEL_CUT` right of its loop, as a level label sits `LABEL_CUT` above its arrow, so the one rule holds both. The prototype applies this rule to each picture, and it finds no label off its link in any of the nine.
- `LinkThroughGroup`: in checkout lanes, `6. publish` passes through Commerce and `7. send` passes through Commerce and Growth. A handoff between two lanes that are not neighbours must cross the lanes between them. A link through a lane is no collision.
- One box for each thing fails on a story with replies. In sign-in, Auth and Sessions talk four times and Auth and Browser four times, so the steps between two boxes run side by side in one corridor. Four collisions remain after #130 gave each of two links between two things a lane: `1. POST /login` lies on step 7, `7. 200 and cookie` lies on step 1, `5. create` lies on step 6 and on step 2. Five of the 11 steps (3, 6, 7, 10 and 11) run to the left, against `x: step`, so the reader cannot follow time along x. With one box for each step, every step runs to the right, and the same story has no collision. On checkout, where no thing is reached twice, the two pictures are the same. The cost is width: it grows with the steps, as the height of a sequence does.
- One box for each step still has a corridor fault when two or more steps leave one box. In fan (`A -> B` three times, then `B -> A` three times), steps 1, 2 and 3 leave the first box of A, and steps 4, 5 and 6 leave the third box of B. The steps that leave one box share one vertical line, and the crate finds 6 `Links` overlaps. With webshot, `1. one`, `2. two` and `4. r3` sit on a shared line. The prototype does not solve this. LENS-58 holds the criterion that fan gives no overlap. LENS-58 chooses how: a lane for each step that leaves a box, as #130 gives each of two links between two things a lane, or a detector rule that allows a fan from one box.
- The three phases needed three guards for lanes, all in `build.rs`: `group_keys` returns the order of the lanes, `untangle` does not run (it moves a group past a neighbour), and `keep_out` does not run (it moves lanes so that a handoff misses a middle lane, which put External at the top of checkout before the guard). Every lane spans every rank, so each band is as wide as the picture. A handoff label lands in the gap between two bands, off every border, with no change to `route`.
- Sequence columns follow the order of the things in the model, as SPIKE-194 decided for the Mermaid round trip. In checkout this puts Payments left of Orders, so `charge` and `save` run to the left. A label takes the gap between two lifelines nearest the middle of its arrow that holds it. No label of the three stories lies across a lifeline. When no gap holds a label, the column pass must move the far column right until the gap next to it holds the label, so a label never lies across a lifeline or an activation bar. The prototype does not do this yet: `A, B, C` with `story bar { A -> B: open; A -> C: mmmmmmmmmm; C -> A: done; B -> A: closed }` puts the label of step 2 across the B bar, and 0056 holds the fix.

#### The scene, as Rust

```rust
pub enum Role {
    Thing, Group, Link, Label,
    /// The line of time under the box of a thing in a sequence.
    Lifeline,
    /// A bar on a lifeline from a call to its reply.
    Activation,
    /// The band of one owner across a lanes picture, behind its things.
    Lane,
}

/// The step of a story that a shape draws.
pub struct StepOf {
    /// The number of the step in its story, from 1.
    pub number: usize,
    /// The step answers the open call between the same two things.
    pub reply: bool,
}

pub struct Shape {
    // role, of, rect, points, text, facts: as today.
    /// Set on the link and the label of a step, on an activation (the step
    /// of its call) and on a lanes box (the step that reaches it).
    pub step: Option<StepOf>,
}

pub struct Placement {
    // things, links, labels: as today. A story picture leaves links and
    // labels empty, and a lanes picture leaves things empty too.
    /// The story that `steps` draws, as an index into `Model::stories`.
    pub story: Option<usize>,
    /// One entry for each step of the story, in step order.
    pub steps: Vec<Routed>,
    /// The top and the bottom of the lifeline of each thing.
    pub lifelines: Vec<Option<[Point; 2]>>,
    /// Every activation bar, in the order of the calls.
    pub activations: Vec<Activation>,
    /// Every lane, from top to bottom.
    pub lanes: Vec<Band>,
    /// The boxes of a picture that draws a thing once for each step that
    /// reaches it.
    pub occurrences: Vec<Occurrence>,
}

pub struct Routed { pub points: Vec<Point>, pub label: Option<Point>, pub reply: bool }
pub struct Activation { pub thing: ThingId, pub call: usize, pub reply: usize, pub rect: Rect }
pub struct Band { pub owner: String, pub rect: Rect }
pub struct Occurrence { pub thing: ThingId, pub step: Option<usize>, pub rect: Rect }
```

A lane shape has `of: [owner]` and the fact `owner: <owner>`, so a theme colours it as it colours a thing. A lane has a label at its top left, as a group has. A reply is a `Link` with `reply: true`, not a role of its own: every rule for a link holds for a reply, and the SVG gives it the classes `link reply`. A flow sets none of the new fields, so its JSON and SVG stay the same bytes.

For the layered layout: `Graph` gains `pin: Option<Pin>`, with `Pin { ranks: Vec<usize> }`. A pinned graph skips the rank phase, and its groups are lanes in the order of `Graph::groups`.

#### The rules the lenses take from this

- Sequence: a column for each thing of the story, in model order. A row for each step. A step `B -> A` answers the open call on top of the stack when that call is `A -> B`; the call and its reply give an activation bar on `B`, half a bar width deeper for each bar of `B` that holds it. A step from a thing to itself is a loop to the right and no call. Its label starts `LABEL_CUT` right of the loop.
- Lanes: a lane for each owner, in the order the story first meets it; `no owner` for a thing without one (W0221). Rank 0 holds the source of the first step. Step `k`, counted from 1, runs from the latest box of its source to a new box of its target in rank `k`; a source with no box yet gets one in rank `k - 1`. Each step label starts with its number, `1. POST /checkout`, because a reader follows the numbers across lanes. Lanes marks no reply: each lanes step has `reply: false`, because every step runs to the right to a new box and no call stays open.

#### What the answer leaves open

- A lanes picture of a long story is wide: sign-in is 1857 px for 11 steps. No budget holds it yet. 0219 sets one.
- Two or more steps that leave one lanes box share one line (fan-lanes, `Links 6`). LENS-58 holds the fix.
- The prototype's SVG writer is its own. The crate's backend must learn the new roles (item 0214).

Follow-ups: 0214 holds the scene change. 0056 is rewritten as the sequence solver. 0215 holds the pinned layered layout. LENS-57 and LENS-58 have criteria from this answer. 0216 is the grid solver that LENS-82 now depends on.

## Acceptance criteria

- [x] The Answer section states a conclusion and the evidence for it.
- [x] The Answer gives the `Placement` and `Role` changes as Rust type sketches.
- [x] A prototype draws the checkout story in both pictures, and the Answer links the SVGs it made.
- [x] Follow-up items exist for the work the answer implies, and 0056 is rewritten or split to match.

## 2026-11-29

Prototype run: cd spikes/scene-for-stories && cargo run printed checkout-sequence 894.28 x 298.48, 7 arrows, crate overlaps LabelOffLink 7; checkout-lanes 1353.08 x 496, 7 arrows, LinkThroughGroup 3; sign-in-sequence 511.44 x 445.05, 11 arrows (5 replies), LabelOffLink 11; sign-in-lanes 1857.35 x 288, crate overlaps {}; sign-in-lanes-per-thing 1195.69 x 288, LabelOnSharedLine 13. md5sum -c after a second run: all six SVG files OK. Each SVG looked at with webshot.

## 2026-11-29

Lane order: before the keep_out guard, checkout-lanes put External at the top (webshot); untangle alone moved it too. With group_keys, untangle and keep_out guarded, the lanes stand Apps, Platform, Commerce, Growth, External. The lanes patch is 8 exact replacements in build.rs; sequence.rs is 230 lines with comments.

## 2026-11-29

Follow-ups: 0214 (scene), 0215 (pinned layered layout), 0216 (grid solver for matrix, LENS-82 retargeted from 0056). 0056 rewritten as the sequence solver; LENS-57 and LENS-58 criteria rewritten. Proposals: 0214 priority p0 and risk high, 0215 priority p0 and risk medium, 0216 milestone v0.3.

## 2026-11-29

Correction to the note above: External stood at the top with no guard and still with the untangle guard; the keep_out guard put it last. Whether untangle alone moves a lane was not measured; the guard stays because untangle exchanges whole groups.

## 2026-11-29

Criteria 1-4 ticked: the Answer states two solvers with the measurements table; it has the Role, StepOf, Shape, Placement, Routed, Activation, Band, Occurrence and Pin sketches; it links the five SVG files under spikes/scene-for-stories/pictures, each viewed with webshot; 0214, 0215 and 0216 exist, 0056 is rewritten as the sequence solver, LENS-57 and LENS-58 have new criteria. scripts/task check exited 0.

## Result

Two solvers. Sequence is its own column solver with rows, replies and activation bars. Lanes is the layered layout with pinned ranks and lanes, one box for each step. The scene gains Lifeline, Activation and Lane roles, Shape::step and six Placement fields (0214).

## 2026-11-29

Review round 1: the loop label sat LABEL_PAD (12) right of its loop, so the LabelOffLink rule of the Answer still found it off its link (sign-in step 4). The prototype now puts it LABEL_CUT right of the loop, and main.rs applies the 0214 rule to each picture. cargo run printed 'labels off their link under the 0214 rule 0' for all six pictures; with the old LABEL_PAD placement it printed 1 for sign-in-sequence. sign-in-sequence is now 502.44 x 445.05. md5sum -c after a second run: all six SVG files OK. sign-in-sequence looked at with webshot.

## 2026-11-29

Review round 2: merged main at f71f8a5 (#130 gives each of two links between two things a lane). cargo run printed sign-in-lanes-per-thing 1397.27 x 288, crate overlaps {LabelOnSharedLine: 1, LinkOnLabel: 3}; the other five pictures unchanged (md5sum -c after a second run: all six OK). The four collisions, from overlap::overlaps: label '1. POST /login' on step 7, '7. 200 and cookie' on step 1, '5. create' on step 6 and on the line of step 2. Steps 3, 6, 7, 10 and 11 run to the left. Looked at with webshot -s 1500x320: lines still run through labels. The Answer table, the per-thing bullet and the README now give these counts; the conclusion, one box for each step, stands.

## 2026-11-29

Review round 3: added spikes/scene-for-stories/stories/fan.horse (A -> B three times, then B -> A three times, A owner X, B owner Y). cargo run printed fan-lanes 782.73 x 232, 6 arrows, crate overlaps {Links: 6}; fan-sequence 121.25 x 265.84, LabelOffLink 6, 0 off under the 0214 rule; fan-lanes-per-thing 232.15 x 184, LinkOnLabel 6. The other six pictures kept their bytes; md5sum -c after a second run: all nine OK. webshot of fan-lanes: steps 1-3 share the vertical line out of the first A box, steps 4-6 share the line out of the third B box, labels '1. one', '2. two' and '4. r3' sit on a shared line. The Answer now says one box for each step leaves this fault, and LENS-58 criterion 4 holds that fan gives overlap::overlaps(&scene) == []. Criteria 1-4 stay true.

## 2026-11-29

Review round 4: Answer now says half a bar width; a label never lies across a lifeline or a bar, and when no gap holds it the column pass moves the far column right (0056 Proposal and a new criterion with the bar and long stories); lanes marks no reply; 0219 holds the lanes width budget; 0056 gains criteria for an empty story and a loop at bar depth 6 or more; 0214 note on the inclusive compare. cargo run printed the nine lines of the table unchanged; md5sum -c: all nine SVG files OK.
