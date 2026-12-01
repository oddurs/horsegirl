# Recorded edits

Twenty edits in four chains. SPIKE-75 measured the seeded layout on them, and
item 0076 tests it on them. In each chain, `vN.horse` is `v(N-1).horse` after
one edit. `v0.horse` is a copy of an existing file.

| chain | v0 | the five edits |
| --- | --- | --- |
| checkout | `examples/checkout.horse` | a new thing with a link; a wider label; a new link between two things; a thing moves into a new group; a thing goes |
| compiler | `spikes/layered-layout/corpus/07-compiler.horse` | a new thing in a group; a link goes; a link inside a group; a new thing with two links; a link that closes a loop |
| platform | `spikes/layered-layout/corpus/10-platform.horse` | a new thing in a group; a link goes; a new thing in a nested group with two links; a new link across groups; a thing goes |
| drizzle | `corpus/horse/0142.horse` | a new thing with a link; a new link between two things; a link goes; a new thing in a group; a new thing in a group with three links |

The `drizzle` files derive from `corpus/horse/0142.horse` and stay under its
licence, MIT. The row of `0142.mmd` in `corpus/manifest.tsv` names the source,
`mgaebler/drizzle-rest`, `dependencies.mmd` at commit `3b3c6eb`. The licence
text is `corpus/licences/MIT-4dfc803afb5a.txt`. A note of 2026-12-01 on ADR-16 names
this directory with `corpus/` as files that keep their authors' licence.
