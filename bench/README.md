# The benchmark

The benchmark measures one claim: a model writes horsegirl correctly from the
language card alone.

Each task describes a system in prose. The runner gives a model the card and
the description, and takes the file that the model writes. It scores four
things for each task:

1. The file is valid on the first try: `check` gives no error.
2. The file is valid after one `fix`: the safe fixes are applied, as
   `horsegirl fix` applies them, and `check` gives no error.
3. The fixed file states every fact that the checker of the task expects.
4. The read-back matches the intent: the fixed file has a first picture, and
   that picture meets every line of the intent of the task. This score
   counts over the tasks that have an intent.

A second claim is that an agent finds a wrong diagram from the read-back
alone. The seeds measure it, as [The read-back](#the-read-back) says.

A valid file also states at least one link or `-x` rule. An empty reply and a
refusal in prose give no error, but they describe no system, so they are not
valid. A task with no reply scores as a failure.

## Tasks

`bench/tasks` holds 100 tasks. A task is one file, `NNN-slug.task`:

```
A web shop's checkout

A `Web app` sends each order to the `API gateway`. ...
---
Web app -> API gateway
API gateway -> Orders
```

The first line is the title. The description follows, up to a line that is
`---` alone. The description writes each name, label, fact key, fact value
and reason in backticks, exactly as the checker writes it. A fact may give its
key and its value in one pair of backticks, as `` `critical: yes` ``.
The checker follows the `---` line. It is a horsegirl file. Each thing, part,
fact, link, `-x` rule and `show` line in it is one expected fact. A link must
match its label and its guess mark, and a rule its reason, where the checker
states them. An answer may state more than the checker. Names, labels and
values match without regard to case.

A task may end with an intent, after a second line that is `---` alone. Each
line is one fact about the first picture, in the words of `describe`:

| Line | Holds when the first picture has |
| --- | --- |
| `things: 3` | 3 things |
| `groups: 1` | 1 group |
| `links: 2` | 2 links |
| `deepest path: Web app -> Orders -> Payments` | this deepest path |
| `busiest: Orders` | this busiest thing |
| `handoffs: Web app -> Orders (Apps to Commerce)` | exactly this set of handoffs; `handoffs: none` is the empty set |

Names are written as `describe` writes them and compare without regard to
case. Any other key is an error. The checker of each task meets its own
intent. 14 tasks have no intent, because their checker shows a lens whose
read-back does not state these facts yet: 041, 061, 062, 063, 064, 065, 068,
069, 071, 091, 092, 093, 096 and 099. An intent leaves out a deepest path
that depends on the order of the links, as in a loop.

The checker does not see a citation. A story in the checker is one expected
fact, besides its links. The answer meets it when its story of the same name
has the same steps in the same order: the same links, no more and no fewer,
and the same label for each step where the checker gives one. A story task is
checked by its steps in order.

The tests hold every task to four rules: the checker is a valid file, it has
no lone thing, the description gives each of its names, labels, facts and
reasons in backticks, and the checker meets the intent.

## The read-back

A seed is a wrong diagram for one task: `bench/tasks/NNN-slug.seed`, where
`NNN` is the id of the task. `check` gives it no error, and its first picture
breaks at least one line of the intent. The checker of the task is the
control. The tests hold each seed to both rules.

For each seed the model reads the intent and the read-back of the seed, and
not the card or the source. It replies `yes` or `no` on the first line, and
after `no` it copies the broken line of the intent onto the second. The reply
to the seed is `NNN-seeded.txt`, and the reply to the control is
`NNN-control.txt`.

The bench reads the non-blank lines of a reply. It trims each, removes one
pair of surrounding backticks, a leading `- ` and a final `.`, and ignores
case and runs of spaces. A seed is caught when the first line is `no` and the
second is a line that the seed breaks. A control passes when the first line
is `yes`. Every other reply is a miss. The report prints "Seeded wrong
diagrams caught" and "Correct diagrams passed".

## Running a model

The runner knows a model only through an adapter. `horsegirl-bench run` runs a
command once for each task and twice for each seed, through `sh -c`. The
command reads the prompt on standard input and writes the reply on standard
output. `HORSEGIRL_TASK` holds the id of the reply: `010`, `010-seeded` or
`010-control`.

A run in the repository is labelled `m1`, `m2` or `m3`, and no file names its
model. The command comes from a variable outside the repository, and the
report prints the label and never the command:

```sh
mkdir -p bench/runs/m1
cargo run -p horsegirl-bench -- run --name m1 --command "$HORSEGIRL_BENCH_M1" bench/runs/m1 > bench/runs/m1/report.txt
```

A reply can name its model in prose, so the run records only the part that
scores: the file it extracts from a reply to a task, and the first two
non-blank lines of a reply to a seed or a control. That part scores as the
whole reply does. A name inside a fenced file is still possible, so a
reviewer reads each recorded file.

`horsegirl-bench prompt 001` prints the prompt of one task.

## Scoring a recorded run

`horsegirl-bench score` reads the recorded replies and needs no network. It
refuses a path that is not a directory:

```sh
cargo run -p horsegirl-bench -- score bench/runs/hand
```

The report lists the four totals, the diagnostics that the replies hit most
often, the score of each task, and the score of each seed and its control.

`bench/runs/hand` holds replies written by hand, not by a model. Some are
valid and some are not. They prove the scorer, and its report is a golden
file that the tests compare. `bench/runs/m1`, `bench/runs/m2` and
`bench/runs/m3` hold the runs of three models, each with its `report.txt`.
