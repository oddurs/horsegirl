# Spike: can a terminal picture of the reference file fit in 100 columns

This directory holds the prototype for SPIKE-187. It is not part of the crate. `scripts/task`
does not build it. The conclusion is in the Answer section of the item.

## Run it

```sh
cd spikes/terminal
cargo run --release > results.txt                # examples/checkout.horse
cargo run --release -- ../layered-layout/corpus/02-ci-pipeline.horse
```

The program prints the measurements and writes one picture for each row of its table to
`pictures/`. It reads `horsegirl-core` through its public interface and changes nothing in it.
Two runs gave the same bytes in every file of `pictures/`.

## The three options

- **scale**: the pixel scene of `horsegirl draw`, divided by a cell size. The program counts the
  names and link labels whose box is narrower than their characters.
- **across**: the layout again, left to right, with each size in cells. A box is its name plus
  four cells wide (a border and a space at each side) and three cells high. A link label is its
  characters wide and one cell high. The layout is in px and its gaps are constants, so a cell
  is a number of px: `across-12` is 12 px per column and 12 px per row.
- **down**: the same, with the ranks top to bottom. The layout ranks only left to right, so the
  graph goes in with its two axes swapped and the picture comes out swapped back.

## What the conflict counts mean

The grid drawer (`Grid` in `src/main.rs`) draws groups, then links, then boxes, then labels, as
the scene orders them, and counts what each cell held before:

- `line in box`: a line on a border or inside a box.
- `shared line`: a line along a line of another link. This count includes the trunks that the
  layout shares on purpose, such as two links that fan in to one box.
- `label on line`: a label over a line of another link.
- `label on shape`: a label over a box, a border or another label.
- `overflow`: a name with more characters than its box has room for.

The drawer does not count a box that covers the name of a group. In `down`, the box of `Orders`
covers `Services`: the layout keeps the room for a group name on the wrong axis.
