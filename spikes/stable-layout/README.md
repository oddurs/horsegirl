# Spike: how a layout stays put across edits

This directory holds the prototype for SPIKE-75. It is not part of the crate,
and `scripts/task` does not build it. The conclusion is in the Answer section
of the item.

`prototype.patch` changes `crates/horsegirl-core/src/layout.rs`,
`layout/order.rs` and `layout/place.rs`, and adds the measuring harness as
`crates/horsegirl-core/examples/stay.rs`. It applies to commit `11e812b`.

## Run it

From the root of a clean checkout:

```sh
git checkout 11e812b -- crates/horsegirl-core/src   # only when main has moved on
git apply spikes/stable-layout/prototype.patch
cargo build --release -p horsegirl-core --example stay
stay=target/release/examples/stay
```

Undo it with `git checkout -- crates/horsegirl-core/src` and
`rm crates/horsegirl-core/examples/stay.rs`.

With no variable set, the harness runs the method of the Answer: the seed
carries ports, the place phase has two starts, and a new item starts at the
mean of its neighbours.

| table in the Answer | command |
| --- | --- |
| seeded with itself, 250 diagrams | `$stay still` |
| tuning set A, 12 chains of 5 edits | `$stay tune 0065@7 0066@10 0095@6 0099@5 0120@12 0122@4 0135@8 0157@3 0168@11 0174@9 0225@1 0236@2` |
| tuning long chains, 6 of 30 edits | `LEN=31 $stay tune 0019@41 0045@42 0063@43 0088@44 0124@45 0169@46` |
| test set B, 12 chains of 5 edits | `WS=0.5,2 AREAS=1.3,inf CROSSES=inf $stay tune 0012@21 0024@22 0044@23 0054@24 0071@25 0097@26 0115@27 0130@28 0150@29 0181@30 0193@31 0213@32` |
| test long chains, 6 of 30 edits | `WS=0.5,2 AREAS=1.3,inf CROSSES=inf LEN=31 $stay tune 0003@51 0128@52 0155@53 0183@54 0204@55 0232@56` |
| the git "one step" seed under the union rule | add `ONESTEP=1` to a `tune` command |
| the kept order alone, with the first answer's counts | `$stay edits` |
| the 20 recorded edits | `WS=0.5,2 AREAS=1.3,inf CROSSES=inf $stay tune crates/horsegirl-core/tests/edits/{checkout,compiler,drizzle,platform}` |
| single additions, tuning files | `$stay adds 0065@7 0066@10 0095@6 0099@5 0120@12 0122@4 0135@8 0157@3 0168@11 0174@9 0225@1 0236@2` |
| single additions, test files | `$stay adds 0012@21 0024@22 0044@23 0054@24 0071@25 0097@26 0115@27 0130@28 0150@29 0181@30 0193@31 0213@32 0142@33` |
| the diff picture (0078) | `$stay union crates/horsegirl-core/tests/edits/{checkout,compiler,drizzle,platform}` and `$stay union` with the set B specs |
| the wider label | `$stay label crates/horsegirl-core/tests/edits/checkout 2` |
| single additions with another guard | `ADDS_W=2 ADDS_AREA=inf $stay adds 0142@33` |
| the gate of 0076, as the second review ran it | `$stay tune` and `LEN=31 $stay tune` with the G and GL specs of 0076; `$stay adds` with its small and large specs |
| size of a seed | `$stay seedsize examples/checkout.horse corpus/horse/0208.horse` |

`NNNN@S` names `corpus/horse/NNNN.horse` and the seed `S` of the random
chain that `chain` in the harness writes: a new thing with a link, a link
between two things, a link removed, or a new thing between two things. `LEN`
is the number of versions in a chain, 6 by default. `tune` without `WS`,
`AREAS` and `CROSSES` runs the whole grid: weights 0.5, 1 and 2, area limits
1.15, 1.3 and none, crossing limits 0, 3 and none.

The ablation table of the Answer runs the four set commands with
`WS=0.5 AREAS=1.3 CROSSES=inf` and one or two of these variables, each set
to `1`. They turn a part of the method off:

| variable | effect |
| --- | --- |
| `STAY_ONE_START=1` | the place phase starts only from the seed pushed down |
| `STAY_OLDSTART=1` | a new item starts at the top of the picture, as the first version of the prototype did |
| `STAY_INNER=1` | the choice of start counts moved items without the shift of the top edge |
| `FLOORED=1` | `still` reads the seed from the picture after it is rounded to cells |
| `NOROOMS=1` | `still` leaves the label rooms out of the cells seed |
| `STAY_END=1` | a new item goes to the nearer end of its rank |
| `COVER=1` | the choice draws only the kept picture whenever every entry of the new graph has a seed, even when an entry is gone (the rule the second review probed; not the rule of 0270) |

`SHOW_KEPT=1` makes `tune` print how often the choice drew only the kept
picture. By the rule of 0270, that happens only when the graph has exactly
the entries of the earlier graph.

The run is deterministic: two runs print the same tables.
