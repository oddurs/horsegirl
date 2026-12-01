# Spike: which storyline layout method

This directory holds the prototype for SPIKE-84. It is not part of the crate. It is a
stand-alone package with its own `[workspace]`, so `scripts/task` does not build, lint or
test it. The conclusion is in the Answer section of the item.

The prototype reads stories through `horsegirl-core` by path, so it measures the parser,
`model::lower` and `mermaid::convert` of this checkout.

## Run it

Every command runs from this directory, with a release build.

```sh
cd spikes/storyline
cargo run --release > results.tsv                 # every method on every story
cargo run --release -- checkout                   # one story, or the stories whose name starts so
cargo run --release -- --widths                   # crossings and time of the chosen method by beam width
cargo run --release -- --time                     # time of the chosen method at width 16, 31 runs
cargo run --release -- --held > held.tsv          # crossings on held-out stories, seeds 101 to 130
cargo run --release -- --height > height.tsv      # picture height against packed height, each height phase
cargo run --release -- --work                     # moves the beams evaluate, against the bound
cargo run --release -- --dump checkout            # the heights of each slot for one story
```

The first command writes `results.tsv` and, for each story and method, `pictures/<story>-<method>.svg`
and `pictures/<story>-<method>.txt`. The `exact` method runs only on stories of at most 8 things,
and `beam500all` on stories of at most 8 things. A full run takes several minutes, most of it in
`exact` on `seq0004` and `checkout`.

## Where each number of the Answer comes from

| Answer | command | where to read it |
| --- | --- | --- |
| the table of methods | `cargo run --release > results.tsv` | the summary at the end of `results.tsv`: the `real` and `synthetic` rows |
| equal to the optimum on 3 of the 6 stories with 7 or 8 things, greedy equal on 8 of 19 | the same | compare the `crossings` column of `chosen16/home30`, `exact/L1` and `greedy/L1` for each real story; the `things` column gives the size |
| the held-out crossings | `cargo run --release -- --held > held.tsv` | one row for each size and kind; `w16 equal exact` counts the stories |
| the height table and the cost in wiggles | `cargo run --release -- --height > height.tsv` | `max height / packed` and `wiggles` for each phase |
| the work bound | `cargo run --release -- --work` | the most moves over 80 stories of 12 x 40, and the bound; it panics if a story exceeds the bound |
| crossings by beam width | `cargo run --release -- --widths` | the table it prints |
| time | `cargo run --release -- --time` | the median and the maximum of 31 runs for each story |
| two runs give the same bytes | run the first command twice, moving `pictures` aside between the runs, then `diff -r` the two directories and the measure columns of the two `results.tsv` | |
| the pictures of checkout and login | the first command | `pictures/checkout-chosen16-home30.txt`, `pictures/login-chosen16-home30.txt` |

The rows of the table of methods map to these method names:

| Answer row | method |
| --- | --- |
| fixed tracks | `fixed` |
| greedy order, least-squares heights | `greedy/L2` |
| greedy order, least-absolute heights | `greedy/L1` |
| greedy, then barycentre sweeps and sifting | `sift/L1` |
| beam, width 16, least-absolute heights | `chosen16/L1` |
| beam, width 16, held within 30 of packed (chosen) | `chosen16/home30` |
| beam, width 16, every slot packed | `chosen16/home0` |
| beam, width 32, least-squares heights relaxed | `chosen32/relax` |
| beam, width 32 | `chosen32/L1` |
| beam, width 128 | `chosen128/L1` |
| beam, width 500, a start from each greedy slot | `beam500all/L1` |
| exact order | `exact/L1` |

`results.tsv` has rows that the Answer does not quote: `beam32x2/L1`, a beam from the order of
first mention only, `chosen8/L1`, `chosen16/home60` and `chosen32/L2`.

`chosen` keys each order by `[u8; 16]`, so it falls back to greedy for a story of more than 16
things.

## The inputs

- Real: `examples/checkout.horse` (story `checkout`), `crates/horsegirl-core/tests/stories/sign-in.horse`
  (named `login` here), `crates/horsegirl-core/tests/stories/fan.horse`, and each `.mmd` file of
  `corpus/sequence`, in name order, through `mermaid::convert` (named `seq<number>`).
- Synthetic: `synthetic(seed, 12, 40, calls)` for the seeds 1 to 10, once with `calls` false
  (`random-<seed>`: each step picks two things at random) and once with `calls` true
  (`calls-<seed>`: each step follows a call stack). The random generator is a fixed
  xorshift in `src/main.rs`, so the stories are the same on every machine. A story has 40
  steps and 12 things to choose from; a call-stack story can leave some unused (`calls-3` names 10).
- Held out: `synthetic(seed, n, t, calls)` for the seeds 101 to 130 and both kinds, at the sizes
  5 x 15, 6 x 20, 7 x 30, 12 x 40, 16 x 60 and 10 x 100 for `--held`, and 12 x 40, 16 x 60,
  12 x 200, 12 x 1000 and 6 x 300 for `--height`. No choice of the method used them.

## The measures

- **crossings**: two lines change order between two neighbouring slots.
- **wiggles**: a line changes height between two neighbouring slots. **distance** is the sum
  of those changes, in units of 30.
- **overlaps**: two lines that are not the pair of the slot are less than 10 apart.
- **labels**: a line runs through a step label, or two labels overlap, in the geometry that
  the SVG draws.
- **micros**: the time of one layout, the mean of three runs (one run for `exact` and
  `beam500all`).
- **same**: two calls in one process give the same heights.

## Timing

The times in the Answer were taken while other work loaded the machine (a load of 16 to 28 on
10 cores). Run `--time` on an idle machine before you trust them.
