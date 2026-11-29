# Spike: the scene for stories

This directory holds the prototype for SPIKE-186. It is not part of the crate. `scripts/task`
does not build it. The conclusion is in the Answer section of the item.

## Run it

```sh
cd spikes/scene-for-stories
cargo run            # writes pictures/<story>-<lens>.svg and prints the measurements
```

The program draws each picture twice and stops when the two SVG files differ.

## What is here

| file | what it is |
| --- | --- |
| `src/scene.rs` | The scene that the Answer sketches: the new roles, `StepOf`, the new fields of `Placement`, `build`, and a plain SVG writer for the new roles. |
| `src/sequence.rs` | The sequence solver: a column for each thing, a row for each step, replies and activation bars. |
| `src/lanes.rs` | Lanes as a binding of the layered layout, with the boxes given two ways: one box for each step (`PerStep`, the Answer) and one box for each thing (`PerThing`, rejected). |
| `build.rs` | Copies the layered layout of the crate and applies `PATCH`: eight exact replacements that pin the ranks and the order of the lanes. |
| `stories/` | `checkout.horse` is a copy of `examples/checkout.horse`. `sign-in.horse` has replies, a step from a thing to itself and links that repeat. `fan.horse` has three steps that leave one box of A, then three that leave one box of B. |
| `pictures/` | The SVG files that `cargo run` writes. |

The SVG writer here is not the crate's backend. It does not cut a line at a label, so a line
runs through some labels in the `lanes-per-thing` pictures. The crate's backend cuts them.

## Measurements

The crate's overlap detector reads each picture through `scene::to_core`. A lane becomes a
group. A lifeline and an activation bar are left out, because the crate has no role for them.

| picture | size | steps | arrows | replies | crate overlaps | off under 0214 |
| --- | --- | --- | --- | --- | --- | --- |
| checkout-sequence | 894.28 x 298.48 | 7 | 7 | 0 | LabelOffLink 7 | 0 |
| checkout-lanes | 1353.08 x 496 | 7 | 7 | 0 | LinkThroughGroup 3 | 0 |
| checkout-lanes-per-thing | 1353.08 x 496 | 7 | 7 | 0 | LinkThroughGroup 3 | 0 |
| sign-in-sequence | 502.44 x 445.05 | 11 | 11 | 5 | LabelOffLink 11 | 0 |
| sign-in-lanes | 1857.35 x 288 | 11 | 11 | 0 | none | 0 |
| sign-in-lanes-per-thing | 1397.27 x 288 | 11 | 11 | 0 | LinkOnLabel 3, LabelOnSharedLine 1 | 0 |
| fan-sequence | 121.25 x 265.84 | 6 | 6 | 3 | LabelOffLink 6 | 0 |
| fan-lanes | 782.73 x 232 | 6 | 6 | 0 | Links 6 | 0 |
| fan-lanes-per-thing | 232.15 x 184 | 6 | 6 | 0 | LinkOnLabel 6 | 0 |

- `LabelOffLink` in a sequence: each label sits above its arrow, not on it. The Answer changes
  the rule, not the picture: a label is on its link when its box, grown by `LABEL_CUT`, meets
  the link. The last column counts the labels that this rule still finds off their link. A
  loop label starts `LABEL_CUT` right of its loop, so the rule holds it too.
- `LinkThroughGroup` in lanes: `6. publish` (Growth to Platform) passes through Commerce, and
  `7. send` (Platform to External) passes through Commerce and Growth. A handoff between two
  lanes that are not neighbours must cross the lanes between them. The Answer allows a link
  through a lane.
- `LinkOnLabel` and `LabelOnSharedLine` in `sign-in-lanes-per-thing`: with one box for each
  thing, the steps between Auth and Sessions and the steps between Auth and Browser run side by
  side, and a line runs through the label of another step four times. Five of the 11 steps run
  to the left, against `x: step`. This is why the Answer takes one box for each step.
- `Links` in `fan-lanes`: steps 1, 2 and 3 leave the first box of A, and steps 4, 5 and 6 leave
  the third box of B. The steps that leave one box share one vertical line, and labels sit on
  that line. One box for each step does not solve this. LENS-58 holds the criterion that this
  story draws with no overlap.
