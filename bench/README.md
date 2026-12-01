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
`bench/runs/habits` holds replies written by hand for [the gate](#the-gate).

## The gate

A change to the reader, `check`, `fix` or a task can make the recorded
replies score worse. The gate finds that change before it merges.
`scripts/task test` runs it, so CI runs it on every pull request:

```sh
cargo run -p horsegirl-bench -- gate
```

The gate does not find every change that makes models worse. The recorded
replies were written from an older card, so a change to the card in
`crates/horsegirl-core/src/spec.txt` that makes models write worse does not
change them. Only a live run shows that drop, and the live run happens each
night, after the change has merged.

`bench/gate.tsv` holds the scores on record. Each row is one run, where its
scores were taken (a release, a commit or a backlog item), its four totals
and, on a row that is lower than the row before it, the id of a decision.
The rows of a run are in order, the oldest first. Every directory in
`bench/runs` must have rows, or the gate fails. The gate scores the replies
of each run with the checkout. A recorded score passes when it equals its
threshold: the last score on record for the run. The report shows the last
three scores on record, the threshold, the score now and the verdict, and
the job summary in CI shows the same report.

A recorded reply does not change, and the scorer is deterministic, so a
score moves only when the reader, `check`, `fix` or a task changes:

- When a score falls, the gate fails. Restore the rule that read the replies,
  or record the decision that accepts the drop in a backlog item of type
  `decision`, and close it, in the same change. Then add a row with the new
  scores and the id of the decision in a seventh field, as in `190`.
- When a score rises, the gate also fails, and asks for a new row. The row
  keeps the gain, so a later change cannot lose it unseen.

The gate also holds `bench/gate.tsv` to its history: the file at the base of
the change. CI sets the base to the commit that the pull request merges into;
on a computer it is the merge base with `origin/main`. When the base has no
row, the change adds the file, and its rows are the history as they stand:
only the scores of the checkout are held to the last rows. Against a base
with rows:

- The file only gains lines at its end. A change that edits, moves or removes
  a line fails. This holds for the comment at the top of the file too.
- A new row that is lower than the last row of its run, in any score, names a
  backlog item of type `decision` in its seventh field. The change adds or
  changes that item, and its status is `done`. A row that names no decision,
  an item of another type, an open decision or a decision that the change
  does not touch fails.
- No recorded reply in `bench/runs` is changed, removed, renamed or
  replaced, for example by a symlink. A rewritten reply would hide a drop, so
  the replies are history too.
- No reply is added to a run that exists at the base. The totals are for
  each run, so a new reply that scores could make up for a reply that lost
  its score. Put new replies into a new run, with its own rows.
- A `report.md` or `report.txt` is output, not a reply, and can change.

The models of the recorded runs write few Mermaid habits, so their replies
need few rules of the forgiving reader. `bench/runs/habits` holds 16 replies
written by hand. Each one uses one habit that the reader accepts. The gate
fails when a change removes one of these rules:

| Rule of the reader | Code | Replies |
| --- | --- | --- |
| A `-->` arrow | `N0101` | 001, 008 |
| A `;` at the end of a line | `N0101` | 002 |
| A space before the colon of a label | `N0101` | 006 |
| A `graph` or `flowchart` header | `N0101` | 005, 007 |
| A label between pipes, as in `-->\|yes\|` | `N0101` | 008 |
| A label between dashes, as in `-- yes -->` | `N0101` | 015 |
| `==>`, `-.->`, `---`, `--x`, `--o`, `~~~`, `<->` and `<-->` | `W0112` | 003, 009, 010, 011, 012, 017, 021, 022 |

Each removal was tried once: each failed the gate. The labels between pipes
and between dashes lose their facts today, because the fix that moves the
label is only suggested. A two-way arrow states one link, so replies 021 and
022 lose the link back.

The gate does not cover the note on quotes that a name does not need (004).
The quotes are valid without the rule, so a change that removes the note
changes no score.

### The live run

`scripts/bench-live OUT` runs each model whose command is set in
`HORSEGIRL_BENCH_M1`, `HORSEGIRL_BENCH_M2` or `HORSEGIRL_BENCH_M3`, and then
the gate. A run with no command keeps its recorded replies. A live model does
not give the same reply twice, so the threshold of the live gate is lower by
`HORSEGIRL_BENCH_TOLERANCE` tasks, 5 when it is not set, and a score above
the last row passes. The script writes the report of each live run and of
the gate to `OUT`. It fails when no command is set.

The workflow `bench` runs the script each night. Each command is a repository
secret of the same name, so no command and no key is in the repository. When
no secret is set, the job skips the run and says so in a notice.
