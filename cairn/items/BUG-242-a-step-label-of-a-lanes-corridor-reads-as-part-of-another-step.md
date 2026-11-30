---
id: 242
uid: e09d132e-a726-4e02-ac99-ba9535e308f7
title: A step label of a lanes corridor reads as part of another step
type: bug
status: backlog
milestone: later
created: 2026-11-29
updated: 2026-11-30
priority: p2
risk: low
surface: svg
effort: m
area: layout
related:
- 58
---

## Problem

A step label of a lanes corridor can still read as part of another step. Fix round 3 of LENS-58 ranks a label place lower when a level line of another step goes on from an end of the label, at its height, within `Spacing::close`. The check `goes_on_from_a_label` in `crates/horsegirl-core/tests/lens.rs` finds such a line. The counts below show what it still flags. Three kinds of fault remain.

1. No place in the corridor is free of such a line, so the rank keeps the place it has. Seed 3 of the generator gives this input; the picture reads `E - 2. ok -> C`, but step 2 is D -> C:

```
A { owner: Y }
B { owner: Z }
C { owner: Z }
D { owner: X }
E { owner: Z }
story s {
  C -> E: x
  D -> C: ok
  C -> B: a long label for a step
  E -> A: ok
  D -> D: x
  A -> E: ok
}
show lanes of s
```

2. Two labels stand end to end, or one above the other, at almost one height, so the reader cannot tell which line each label is on. With C in lane X and D, E, F in lane Y:

```
story s {
  C -> D: one
  C -> E: a long label for the fan two
  C -> F: three
  C -> D: four
  C -> C: six
}
show lanes of s
```

After fix round 3, `3. three` is centred at (500.53, 262) and `4. four` at (551.27, 273.67). webshot shows `3. three` and `4. four` touching, with the turn of step 3 between them. `overlaps()` gives 0 and `goes_on_from_a_label` gives 0.

3. Two level segments of different steps lie on one height, end to end, less than `Spacing::bend_gap` apart, so the picture reads as one step. With C in lane X and D in lane Y:

```
story s {
  C -> D: two
  C -> D: a long label for this step
  C -> D: go
}
show lanes of s
```

Step 2 runs at one height up to x=527 (another build gave y=88, to x=511.01), and step 3 starts again at the same height from x=540 (523.01). The picture reads as step 2 going on to the third D. `goes_on_from_a_label` does not flag this, because no label stands between the two segments.

Seed 2 of the generator gives a case of the first kind. With A, B, C in lane Z and D, E in lane X:

```
story s {
  A -> E: handoff
  A -> C: fetch the thing
  A -> A: x
  C -> D: handoff
  C -> E: x
}
show lanes of s
```

The picture reads `C - 4. handoff -> A`: step 3 runs at y=58 from x=392.33, 4 px from the centre of label 4.

Counts of stories that `goes_on_from_a_label` flags, of 300 generated hub stories (the generator of `no_step_goes_on_from_the_label_of_another_in_a_generated_hub_story`): seed 1: 34 before fix round 3, 0 after; seed 2: 36, 3; seed 3: 32, 2; seed 58: 29, 1.

The label places are in `crates/horsegirl-core/src/layout/route.rs`, which the flow lens shares, so this is not only a lanes fault.

## Proposal

For the first kind: count a line that goes on from a label as a line on the label's path in `Obstacles::cost`, so that the moves of `route` try to free the step. A first attempt in fix round 3 did this, and it raised the labels on a trunk line in `no_generated_graph_has_a_fault` from 21 to 22 (graph 225), so it needs a tie-break that keeps a free place over a shared line. For the second kind: rank a place lower when a placed label of another step stands within `Spacing::close` of its end or of its top or bottom. For the third kind: give the two steps different heights, and add a check that flags two level segments of different steps at one height less than `Spacing::bend_gap` apart.

## Acceptance criteria

- [ ] The first two inputs above draw with no step's level line within `Spacing::close` of the end of another step's label at that label's height, and no two labels of different steps less than `Spacing::close` apart. A test in `crates/horsegirl-core/tests/lens.rs` holds this.
- [ ] The third input above draws no two level segments of different steps at one height less than `Spacing::bend_gap` apart. A check in `crates/horsegirl-core/tests/lens.rs` flags such segments, and a test holds this input.
- [ ] The seed 2 input above gives 0 from `goes_on_from_a_label`.
- [ ] The generated hub stories of seeds 1, 2, 3 and 58 give 0 stories that `goes_on_from_a_label` flags.
- [ ] `no_generated_graph_has_a_fault` keeps its bounds.
- [ ] `crates/horsegirl-core/tests/layout.positions` changes only where the pull request says why.
- [ ] The pictures are looked at with webshot.

## Proposed milestone: later -> v0.2 (Oddur Sigurdsson, 2026-11-30)

Fix round 3 of LENS-58 removed most cases, but 1 to 3 of 300 generated lanes stories still draw a step label that reads as part of another step. This is the fault LENS-58 criterion 4 is about, so v0.2 lanes should not ship with it.
