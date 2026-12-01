# Spike: which importer first

This directory holds the prototypes and the samples of SPIKE-89. It is not
part of the workspace, and `scripts/task` does not run it. The conclusion is in
the Answer section of the item.

- `imp.py` holds two prototype importers. `compose` reads a Docker Compose
  file with a reader for the subset of YAML that compose files use. `cargo`
  reads `cargo metadata --no-deps --offline` and finds the line of each
  dependency in its `Cargo.toml`. Each prints a horsegirl file whose links cite
  the line that names the far end, and a JSON line of counts on standard
  error. It needs Python 3.11 or later and no package.
- `measure.sh` runs one importer twice, compares the bytes, then runs `check`
  and `verify` on the result.
- `run.sh` runs every experiment that needs no private input.
- `samples/` holds one sample of each source that the item names, written for
  the reference system of `examples/checkout.horse`, and the same facts
  converted by hand: `otel.horse`, `terraform.horse` and `catalog.horse`.

## Run it

From any folder, with a `horsegirl` binary built from this checkout:

```sh
cargo build --release -p horsegirl
spikes/importers/run.sh target/release/horsegirl
```

It prints the result of `check` and `verify` for each hand-converted sample,
imports the workspace of this repository, and repeats the drift experiment on
a copy of the workspace from `git archive`.

To measure one more input:

```sh
spikes/importers/measure.sh HORSEGIRL TAG ROOT compose ROOT ROOT/docker-compose.yml
spikes/importers/measure.sh HORSEGIRL TAG ROOT cargo ROOT
python3 -I spikes/importers/imp.py yaml FILE > mine.json   # compare with: yq -o json . FILE
```

## Where each number of the Answer comes from

| Answer | where to read it |
| --- | --- |
| the three samples: links, owners, groups, stories and verify | `run.sh`, part 1, and the files in `samples/` |
| the workspace of this repository: 4 crates, 3 links | `run.sh`, part 2 |
| drift: one stale citation found, none after a new import | `run.sh`, part 3 |
| the compose files and the other workspaces | `measure.sh` on each input; five of the compose files and five of the workspaces are private repositories, so only the counts are in the Answer |
| the YAML reader against yq | `imp.py yaml` and `yq -o json`, compared value by value as text |

The two public compose files are `tests/docker-compose.yml` of the `sqlx`
crates 0.8.6 and 0.9.0, which Cargo keeps under
`~/.cargo/registry/src/*/` once a project has used them.
