# Reference

This page states the language and the commands of this version. It describes
what the program does today. [Quickstart](quickstart.md) is the short way in.

Every `horsegirl` example on this page is a file in
`crates/horsegirl-core/tests/golden`, and a test fails when the page and the
file differ.

## The five rules

The language card, `horsegirl spec`, states five rules. This section states
each one in full.

A file is a list of lines. Order does not matter outside a story. A line that
starts with `#` is a comment.

Only a line feed (`\n`) or a carriage return and a line feed (`\r\n`) ends a
line. A lone carriage return, U+2028 and U+0085 do not end a line. The reader
treats each as a space, so text on both sides stays on one line.

### 1. A name is a thing

A name is a bare run of words. Spaces are fine: `Web app` is one name. A thing
exists from its first mention. There is no separate declaration and no id.

A name cannot hold a reserved character: `,` `:` `{` `}` `@` or `->`. Write
such a name in double quotes, as in `"Sensors: wind"`. The bare name is the
normal form, so `fmt` removes quotes that a name does not need.

```horsegirl
"Sensors: wind", "a -> b" -> "Hub, main": "GET /users/{id}"
show flow
```

A name holds `-x` only as a part of a longer word: `Dash-x` is a name. `-x` is
a rule only as a whole word.

No name or value can hold a double quote, with quotes or without. `check`
reports a double quote in a bare text with `E0004`, and the message says to
remove it.

A link cannot hold a group. Before or after an arrow, braces that hold one
word and no space are characters of a name, as in `GET /users/{id}`. Such a
name needs quotes, and the fix of `E0004` adds them:
`A -> "GET /users/{id}"`. Any other braces are a group, as in
`Services { Orders } -> Postgres` and `G{ A, B } -> C`, and `check` reports
the arrow with `E0001`. Write the group on its own line. On a line with no
arrow, all braces after a name are a group: `Team@x {A}` gets the quotes
around `Team@x` only, as `Team {A}` is a group with one part.

### 2. An arrow is a link

`A -> B` links `A` to `B`. A comma fans out on either side:
`Web app, Mobile app -> API gateway` states two links. Words after a colon
label the link.

A label runs to the end of the line. It can hold a comma, a colon and an
arrow with no quotes. A `{`, a `}` or an `@` in a label needs double quotes.

```horsegirl
# A label runs to the end of the line.
Web app -> API gateway: POST /checkout, then 200 -> ok
API gateway -> Dash-x
Dash-x -> Orders: "returns {id}"
show flow
```

### 3. `-x` is a link that must not exist

`A -x B` is a rule. It is not a link and the picture does not draw it.
`check` reports `E0500` for a link that breaks a rule in the same direction.

```horsegirl
Web app -> Postgres
Web app -x Postgres
show flow
```

### 4. A final `?` marks a guess

A `?` is a guess only as the final whole word of a statement. A link that ends
in `?` in every statement that states it is a guess, and `check` gives the note
`N0200` so that you confirm it against the system. Every lens draws a guess
dashed, with the classes `link guess` in SVG, and every other link solid.

Write a space before the `?`. `A -> Cache?` is a firm link to a thing named
`Cache?`, and `check` gives the warning `W0111` with a suggested fix that adds
the space. `fix` does not apply it, because it changes the meaning of the line. A name that must
end in `?` is written in double quotes, as in `"Cache?"`. When the file writes `Cache?` where the `?` cannot be a guess, as
in `Cache? -> Store` or `"Cache?"`, the name is a name and there is no warning.

```horsegirl
Web app -> API gateway: POST /checkout
Web app -x Postgres: never directly
API gateway -> Cache ?
show flow
```

### 5. Braces hold what is inside and what is known

A name followed by braces is a group. The braces hold the things inside it.
A group nests, up to 64 levels deep. Deeper braces give `E0007`. A thing is in
one group, and a group is never inside itself. A thing in the braces of a
second group, or of a group inside it, gives `E0420`. So does a part in the
braces after several names: those braces hold facts only.

A `key: value` pair is a fact, and it is a fact only inside braces. A fact
applies to the things that stand before the brace. Write one fact on each
line. The flow lens reads the `owner` fact and gives each owner a colour.

```horsegirl
Services { Orders, Payments { owner: Commerce } }
Notify { owner: Growth }
Web app -> Orders
Orders -> Payments
Payments -> Notify
show flow
```

A link can start or end at a group, as in `Web app -> Services`. The picture
draws it to the border of the group box. A link between a group and a thing
inside it gives the warning `W0110`, and the flow picture leaves it out. The
sequence, the lanes, the matrix, the rings and the storyline lens draw such a
link.

### Stories

A story is links in the order they happen.

```horsegirl
Web app, Mobile app -> API gateway
API gateway -> Payments
Web app, Mobile app -x Postgres: never directly

Services {
  Orders, Payments { owner: Commerce }
  Notify { owner: Growth }
}
API gateway, Postgres, Events { owner: Platform }
Web app, Mobile app { owner: Apps }
Email provider { owner: External }

story checkout {
  Web app -> API gateway: POST /checkout
  API gateway -> Orders: create
  Orders -> Payments: charge
  Orders -> Postgres: save
  Payments -> Notify: paid
  Notify -> Events: publish
  Events -> Email provider: send
}

show flow
```

A story keeps its links in the order the lines state them. Each link is one
step. A link in a story is also a plain link, so `show flow` draws it. A link
written twice in one story is two steps and one link.

A story holds links only, at the top level:

- A line with a list expands left to right, the sources outside and the
  targets inside. `A, B -> C` is the steps `A -> C`, `B -> C`, and
  `A -> B, C` is the steps `A -> B`, `A -> C`.
- A story inside a story, or inside the braces of a group, is the error
  `E0012`. It is no story, and its links are plain links.
- Two stories with one name is the error `E0013`.
- A line in a story that is not a link, such as `A { owner: X }`, `A: note`,
  `A -x B` or `show flow`, gives the warning `W0012`. It is no step. A fact on
  a thing stays a fact, and a bare `key: value` states nothing.

A line that holds `,` `:` `{` or `->` and starts with `show` or `story` is not a
`show` line or a story. It is a link.

### Evidence

End a line with `@`, a path and a line number to cite evidence. A citation is
a space, `@`, a path with no space inside, a colon and a line number, as in
` @ src/repo.ts:17`. Write the path from the root of the repository. The cited
line names one end of the link or rule, or both. `verify` reports a citation
that no longer holds. A link with a citation and no final `?` draws solid. A
final `?` still makes the link a guess, which draws dashed: a citation says
where to look, and a guess says that nobody has looked.

```horsegirl
Orders -> Postgres: save  @ src/repo.ts:17
show flow
```

### Data

`load` and a path add the columns of a CSV table as facts. Write the line at
the top level, as in `load data/calls.csv`. The path holds a `.` or a `/`, so
`load balancer` stays a thing. Write a path with a space in double quotes.

The first row of the table names the columns. When the first two are `from`
and `to`, each row names a link, from its first cell to its second. Otherwise
the first cell of each row names a thing. Each other column is a fact, keyed
by its header, and an empty cell states no fact. A fact that the file states
wins over a fact from a table, and an earlier table wins over a later one.

```text
from,to,calls
Web app,API gateway,1200
API gateway,Orders,900
```

A path is read from the repository root, as `verify` reads a cited file: the
root is `--root DIR`, or the nearest folder above the file that holds `.git`,
or else the folder of the file. An absolute path, a `..` part and a symbolic
link that leads out give `E0801`, and nothing is read. A table that cannot be
read gives `E0800`, and a file that is not a CSV table gives `E0802`: a name
that does not end in `.csv`, lines that end in a carriage return alone, no
header row, a header with one column, an empty header or one header twice, a
row with more cells than the header, or a double quote that does not close.
Rows that name no thing or no link, or that have an empty first cell, give
one `W0800` for the table, which counts them and names the first three. A
row that names a thing or a link of an earlier row gives `W0804`, and the
earlier row wins. A table with bytes that are not UTF-8 gives `W0803`. A
cell is trimmed of spaces, a cell in double quotes can hold a comma, `""` in
it is one double quote, and a byte order mark at the start is left out.

A bare name that starts with `load` and a path, as in `load a.csv, b.csv`,
`load x.csv extra` or `G { load x.csv }`, is a thing and gives `W0802`. A
name such as `"load x.csv"` keeps its quotes in `fmt`, in the fixes and in
`convert`, so it never becomes a `load` line. `fmt` writes a thing whose
name starts with `show`, `story`, or `load` and a path in double quotes, so
moving its braces can never make it a line of that kind.

Every command line command that checks a file reads its tables: `check`,
`fix`, `add`, `draw`, `describe`, `query` and `verify`, so they give the same
diagnostics. `check`, `fix`, `draw`, `describe`, `query` and `verify` take
`--root DIR`. `fmt` and `suggest` read no table. The MCP server and the
WebAssembly package read no file, so there each `load` line gives `E0800`.

### The `show` line

`show` and a lens name pick the lens. This version draws all six lenses on
the card: `flow`, `sequence`, `lanes`, `matrix`, `rings` and `seams`. It also
draws `weight` and `storyline`, which the card does not name.
`show weight { area: K }` draws each thing as large as its number for the fact
`K`, and `size` when the line has no braces. [Lenses](lenses.md#weight) states
what `check` reports.
`show flow` and `show matrix` need at least one link. `show sequence`,
`show lanes` and `show storyline` need a story with a step, or `check` gives
`E0301`.
`show sequence of S` draws the story `S`, and a `where` clause that keeps no
step of it gives `E0304`. A `show sequence`, `show lanes` or `show storyline`
line with no `of` gives `E0303`, with a fix that adds the first story of the file.
`show lanes of S` gives `W0221` when a thing of the story states no `owner`.
`show rings from T` draws the things around the thing `T`. A line with no
`from`, or a `T` that is no thing of the picture, gives `E0307`. Its
suggested fix names the closest thing, within two edits.
`show seams by K` draws a box for each value of the fact `K`, and `owner`
when the line has no `by`. A picture whose drawn things state fewer than two
values of `K` gives `E0309`.

Each `show` line gives one picture. A file with no `show` line draws as
flow. [Lenses](lenses.md) states what each lens does.

After the lens, a `show` line takes four clauses, in any order and each at
most once:

```text
show <lens> [of <name>] [at depth <n>] [where <field> is <value>] [{ <channel>: <field> }]
```

- `of <name>` names a story. `from` and `by` take a name in the same place, as
  in `show rings from API gateway`.
- `at depth <n>` draws `n` levels of things. A top-level thing is at level 1,
  and a group at level `n` is one box, with no part inside it. A link to a part
  of that group ends at the box. `show flow at depth 1` draws each top-level
  group as one box. `n` is a whole number from 1, and `at depth 0` gives
  `E0305`.
- `where <field> is <value>` names a field, written as a fact key, and a value,
  written as a fact value. The picture draws only the things that state the
  fact `<field>: <value>` in their own braces, and the links among them.
  `show flow where owner is Commerce` draws the things of Commerce. A part
  that states no `owner` takes the `owner` of the nearest group around it that
  states one, and no other fact passes from a group to its parts. A thing that
  has the fact stays in the nearest group around it that has it too, or is at
  the top. A field that no
  thing states, or a value that no thing states for that field, gives
  `E0304`, and the message lists the fields or the values of the file.
- `{ <channel>: <field> }` binds a channel of the picture to a fact. A space
  comes before the `{`, or the `{` follows the lens, as in
  `show flow{thickness: calls}`. Braces glued to any other word, as in
  `GET /users/{id:int}`, are characters of a name. This
  version binds one channel, `thickness`, on `show flow` only: each link draws
  as wide as its number for the field. The link with the largest number is
  6 px wide, the others are in proportion, and none is thinner than 1 px. A
  link with no number draws 1 px wide. A link that a fold draws into a group
  carries the sum of the numbers of its links. A link gets a fact only from a
  table that `load` names, so `show flow { thickness: calls }` needs a table
  with a `calls` column. Another channel, `thickness` on another lens, or one
  channel twice gives `E0308`. A field that no link states as a number, or a
  value that is no number, gives `W0801`. A text picture and a Mermaid block
  draw every link one width.

A bare name, field or value on a `show` line ends before a word that starts a
clause the line does not have yet: `of`, `from`, `by`, `where`, `at depth`, or
a `{`.
The field of a `where` clause also ends before `is`. Write a text that holds
such a word in double quotes, as in `show sequence of "Sign up by email"`.
`fmt` writes the clauses in the order above, and adds those quotes.

A clause written twice, a word that starts no clause and a clause with a
missing part each give `E0008`.

### The budget

A picture draws at most 60 boxes. This number is `lens::BUDGET`, and every
lens has it. A thing is one box, and a group is one box around its parts.
A picture with more boxes folds groups until it fits. It folds the open group
with the most things inside first, and of two equal groups the one that the
file mentions first. Only a group that holds no open group folds, so a group
folds after the groups inside it. A folded group is one box, as with `at depth`, and the
note `N0300` names each folded group and each open group, with the number of
things inside each one. The folds of `at depth` come first, and the budget
counts what they leave.

A lanes picture also has a width budget: 2400 px, the number
`lens::LANES_WIDTH`. Each step of the story adds a box to the right, so a
long story gives a wide picture. A wider picture is still drawn, and the
note `N0301` says to split the story at the step that it names.

## The commands

Every command reads standard input when the file is `-` or absent. Every
command exits 0 when the file has no error, 1 when it has one, and 2 for a
mistake in the command line. A warning or a note does not change the code.
`horsegirl <command> --help` names the options of one command.

### spec

`horsegirl spec` prints the language card. Read it before you write a file.

### check

`horsegirl check [--root DIR] [--json] [FILE]` prints every diagnostic: its
code, its place, what to do next and, where one exists, the exact fix. The last
line counts them. It reads each table that a `load` line names, from the root
that [Data](#data) states, and the checks read the facts of the tables.

```text
$ horsegirl check typo.horse
error[E0412]: `API gatway` is written once and is one edit from `API gateway`. A thing exists from its first mention, so this makes a new thing. Write `API gateway` if you mean that thing; if not, choose a name that differs by more than one character.
 --> typo.horse:4:1
  |
4 | API gatway -> Postgres
  | ^^^^^^^^^^
  = suggested fix: Replace `API gatway` with `API gateway`.

typo.horse: 1 error, 0 warnings, 0 notes
```

With `--json` the command prints one JSON object on one line for each
diagnostic, and nothing else. [Diagnostics](diagnostics.md) states the shape.

```text
$ horsegirl check --json typo.horse
{"code":"E0412","fix":{"confidence":"suggested","description":"Replace `API gatway` with `API gateway`.","edits":[{"span":{"end":{"column":11,"line":4},"start":{"column":1,"line":4}},"text":"API gateway"}]},"message":"`API gatway` is written once and is one edit from `API gateway`. A thing exists from its first mention, so this makes a new thing. Write `API gateway` if you mean that thing; if not, choose a name that differs by more than one character.","severity":"error","span":{"end":{"column":11,"line":4},"start":{"column":1,"line":4}}}
```

### fix

`horsegirl fix [--json] [FILE]` applies every safe fix and changes no other
byte. It checks again and applies each safe fix that appears, until none is
left. It writes the file in place, or prints the result for standard input.
Then it prints each diagnostic that is left to standard error. A suggested fix
is left for you to decide. It exits 1 when an error is left. `api.horse` is
the file of the [quickstart](quickstart.md), `Web app -> API@v2`:

```text
$ horsegirl fix api.horse
api.horse: 1 safe fix applied; left: 0 errors, 0 warnings, 0 notes
$ cat api.horse
Web app -> "API@v2"
```

The typo fix of `E0412` is suggested, so `fix` leaves `typo.horse` as it is
and exits 1.

### fmt

`horsegirl fmt [--check | --write] [FILE]` prints the file in its one canonical form: one
statement on each line, one space around an arrow, and quotes only on a name
that needs them. Comments stay. With `--check` it prints nothing and exits 1
when the file would change. With `--write` it replaces FILE with the canonical
form, only when the text changes, and prints nothing. `--write` needs a FILE
and cannot join `--check`.

A file with an error has no canonical form. `fmt` names each error and exits 1.
A bare name that needs quotes and holds a `"` has none either.

```text
$ printf 'A -> -> B\n' | horsegirl fmt
error[E0006]: A name is missing before `->`. Write the name there.
 --> <stdin>:1:6
  |
1 | A -> -> B
  |      ^^

$ echo $?
1
```

### add

`horsegirl add FILE FACT` appends the fact to the end of the file and changes
no byte before it. The fact is fixed with the safe fixes and printed in
canonical form first, so `A -> B -> C` adds `A -> B` and `B -> C`. The command
prints each line it added.

A statement that the file makes already is skipped: the same link with the
same labels, the same rule, or the same key with the same value. The command
prints the line where the file states it and exits 0. It exits 1, and leaves
the file as it is, when the file has an error, when the fact has one, or when
the fact gives a key a second value. Nothing is written unless every
statement of the fact is accepted.

```text
$ horsegirl add shop.horse 'Orders -> Postgres'
shop.horse:17: already there: Orders -> Postgres
$ horsegirl add shop.horse 'Orders -> Cache -> Postgres'
shop.horse:41: added Orders -> Cache
shop.horse:42: added Cache -> Postgres
```

### draw

`horsegirl draw [--to svg|mermaid|text] [-o OUT] [--theme THEME] [--json] [--width N] [--chars ascii|boxes] [--from mermaid] [--root DIR] [--seed SVG | --fresh] [FILE]` draws the file through the
lens of each `show` line. It reads the tables of the file as `check` does. A file with one `show` line, or none, gives one
picture. It goes beside the file with the extension `.svg`, or to `OUT`. `-o -`,
or standard input with no `-o`, prints the picture.

A file with more than one `show` line gives one picture for each line, in the
order of the lines. `draw` writes `<stem>-<lens>.svg` for each, beside the file.
A second line of the same lens gives `<stem>-<lens>-2.svg`, a third gives `-3`.
`-o` then names a directory, which `draw` makes when it is missing. Standard
input has the stem `diagram`. Several pictures cannot go to standard output, so
`-o -` and standard input with no `-o` exit 2 and name the fix. A file with an error gives no picture:
`draw` names each error and exits 1.

```text
$ horsegirl draw shop.horse
horsegirl draw: wrote shop.svg
```

`--json` prints each diagnostic as one JSON object on one line.

An SVG picture of a flow holds the places of its things, in a `<metadata>`
element. When the file that `draw` writes is there, `draw` reads those places
and keeps them: a thing moves only where a change needs the room. So a small
edit gives a small change to the picture, and a second `draw` with no edit
changes no byte. The picture is a function of the file, the options and the
earlier picture.

- `--seed SVG` reads the places from another picture.
- `--fresh` reads no earlier picture.
- A tool that removes `<metadata>`, such as SVGO, removes the places.
- A picture with no places, of another lens or with a damaged entry gives the
  note `N0900`, which names the reason.
- A lens that keeps no places, such as `show matrix`, takes no seed. With
  `--seed`, it gives the note `N0900`.
- `show storyline` keeps its order in `diff` only. Its picture file holds no
  seed.
- A text picture and a Mermaid block hold no places, and take neither option.

`--theme` picks the colours and the font: `plain` (the default), `rosette`,
`blueprint`, `ink`, or a theme file. A theme moves no shape. [The
themes](theme.md) lists each one and states the theme file.

`--to mermaid` writes Mermaid in place of SVG, for a host that renders
Mermaid and not horsegirl, such as a README on GitHub. Paste the text into a
fenced `mermaid` block. The flow lens becomes a `flowchart LR`, and
`show sequence of S` becomes a `sequenceDiagram` of the steps of `S`. Each
thing has the id `n1` to `nN`, in the order of its first mention, and its
name as the label, and a `note` fact as a second line of it. A group becomes a `subgraph`, and a link that is a guess
becomes `-.->`. The file goes beside the source with the extension `.mmd`, or
`<stem>-<lens>.mmd` for each `show` line. A `-x` rule, a fact other than `note`, a citation,
and an `at depth` or `where` clause have no Mermaid form: each gives `W0602`, which
names its line, and the block leaves it out. Any other lens gives `E0601` and
exits 1. `--theme` cannot join `--to mermaid`.

```text
$ horsegirl draw --to mermaid shop.horse
horsegirl draw: wrote shop.mmd
```

`--to text` draws the flow as text. A `show sequence`, `show lanes` or
`show storyline` line gives `E0302` with `--to text`, because those pictures
draw in pixels only. The text is for a
terminal, a commit message or a
code comment. The ranks run from top to bottom on a grid of character cells,
because a terminal is wide enough for the widest rank of a flow and not for
all its ranks side by side. A box is its name with a border and a space at
each side, and a label takes the columns that a terminal gives its text:
two for a wide character of an East Asian script, none for a mark that
combines with the character before it. A control character, such as an
escape or a tab, is written as U+FFFD, so a name cannot move the cursor or
change the terminal. The name of a group is in the row under its top
border, in a stretch of the row that no line crosses. The layout keeps room
along the rank for half of each label at each side of its line, so that the
label lies clear of the boxes, the borders and the lines beside it. When a
label still lies on the line of another link, the layout gives it more room
and lays the flow out again, up to three times. The layout is the flow
layout with spacings in whole cells, so the text and the SVG show the same
facts, not the same picture. The file goes beside the source with the
extension `.txt`, or `<stem>-<lens>.txt` for each `show` line.

```text
$ printf 'Web app -> API gateway: POST /checkout\nAPI gateway -> Orders\n' | horsegirl draw --to text
  +---------+
  | Web app |
  +---------+
       |
       |
POST /checkout
       |
       v
+-------------+
| API gateway |
+-------------+
       |
       |
       |
       v
  +--------+
  | Orders |
  +--------+
```

The picture is printable ASCII. `--chars boxes` draws it with the
box-drawing characters of Unicode in place of `+`, `-` and `|`. A picture is
at most 100 columns wide, or the number after `--width`. A wider picture gives
`E0306`, which names its width and the limit, and no picture. `--theme`
cannot join `--to text`, and `--width` and `--chars` need it.

`draw` reads a Mermaid flowchart or sequence diagram when the file ends in
`.mmd`, or with `--from mermaid`. It converts the file as `convert` does, prints
the warnings of `convert`, and draws the result. The diagnostics of `check` then
name the lines of the converted text. A converted sequence diagram ends with
`show sequence of` its story, and draws as a sequence.

### convert

`horsegirl convert [--from mermaid] [-o OUT] [--json] [FILE]` reads a Mermaid
`flowchart`, `graph` or `sequenceDiagram` and prints the same facts in
horsegirl, or writes them to `OUT`. `convert` reads a file as Mermaid only when it ends in `.mmd`, or
with `--from mermaid`. Any other file exits 2.

- A node label becomes a name. The first line of a label that holds text is
  the name. Entities are decoded, and HTML tags and icons are removed. The
  other lines become one `note` fact on the thing, as in
  `api { note: "django :8000" }`. A name or a note that holds `,` `:` `{` `}`
  `@` or `->` is written in quotes.
- A node with no label takes its id as its name.
- Two nodes that share a label are two things. The second has its id after
  the name, as in `true T2`. A node with the name of its subgraph, and a name
  that `check` would read as a typo of another name (`E0412`), get their id
  the same way.
- A link label becomes the label of the link, as in `A -> B: yes`.
- A subgraph becomes a group that holds its nodes. A node that two subgraphs
  name is in the one whose `end` comes first, as Mermaid places it.
- `<-->` becomes a link in each direction. `-.->` and `==>` become `->`.
- `---`, `--x` and `--o` become `->` with the warning `W0601`, because the
  direction is a guess. `--x` never becomes a `-x` rule. `~~~` becomes no link,
  with the same warning.
- Styles, classes, clicks, shapes and comments are dropped with no warning.
- A line that `convert` does not understand gives `W0600`, which quotes the
  line, and states nothing.
- A name or a label that needs quotes gets them.

A `sequenceDiagram` becomes one story, and the file ends with
`show sequence of` that story:

- A message becomes a step, in the order of the file. The kind of arrow is
  dropped. `+` and `-` after the arrow are dropped.
- A lost message, `-x` or `--x`, becomes a step with `->` and the warning
  `W0601`. It never becomes a `-x` rule.
- A `participant` or an `actor`, and a `create participant` or a
  `create actor`, becomes a thing. The text after `as` is its
  name. The things come first, in the order of their columns.
- `Note over A,B: text`, `Note left of A: text` and `Note right of A: text`
  become the fact `note: text` on the first thing that the note names.
- `box Title ... end` becomes a group `Title { ... }` of the participants
  inside it. A colour before the title is dropped.
- `title T` names the story. With no title, the story takes the name of the
  file, or `Sequence` for standard input.
- `alt`, `opt`, `loop`, `par`, `critical` and `break` keep the messages inside
  them as steps, and give the warning `W0603`, which quotes the condition.
- `activate`, `deactivate`, `autonumber`, `rect`, `destroy`, `else`, `and`, `option`, `end` and comments are dropped with no warning.
- Any other line gives `W0600`, which quotes the line, and states nothing.

A file whose first line is not `flowchart`, `graph` or `sequenceDiagram` gives
`E0600`, which names the kind of diagram, and exits 1. Warnings exit 0. `--json` prints each diagnostic as one JSON object on one
line.

```text
$ horsegirl convert shop.mmd -o shop.horse
```

### import

`horsegirl import cargo [--root DIR] [--into FILE] [--check] [MANIFEST]`
imports the dependency graph of a Cargo workspace as cited facts inside a
marked region. `MANIFEST` is `Cargo.toml` when absent, and must be inside the
root. The root is `--root DIR`, or else the nearest folder above `--into FILE`
that holds `.git`, or else the nearest such folder above the current folder,
or else the current folder.

The command runs `cargo metadata --format-version 1 --no-deps --offline` with
`RUSTUP_AUTO_INSTALL=0`. Under rustup, `cargo` runs the toolchain that the
checkout selects, so `import` trusts the checkout as `cargo build` does: never
run `import` on a checkout you would not build. Each member manifest is read
inside the root with the rules of `verify`; a member whose manifest leads
outside the root gives a warning that names it and is left out.

Each workspace member becomes a thing named by its package name. A member with
no link is written on its own line. Each path dependency on another member
becomes a link, with no label for a normal dependency, `dev` for a dev
dependency, and `build` for a build dependency. Members are ordered by name in
byte order, and each member's links by target name, then normal, `dev`,
`build`. Each link cites the line in the member's `Cargo.toml` that declares
the dependency, relative to the root with `/`. For a table such as
`[dependencies.kv]`, that line is the header, or the `package` line below it
when the header names neither end of the link.

A new import always passes `verify`. A link has no citation, and a warning
names the member and the dependency, in two cases:

- No line that declares the dependency names an end of the link. An example is
  `db.workspace = true`, where the workspace manifest renames `store` to `db`.
- A citation cannot hold the path of the manifest, because the path has a
  space, an `@` or a double quote, for example.

Every importer follows the same region rules:

- The region of kind `K` is the lines from
  `# import K begin: written by horsegirl import K. Edit outside this region.`
  to `# import K end`, both included. For `cargo`, `K` is `cargo`.
- A file holds at most one region of each kind.
- Regions of different kinds stand side by side in one file. Each import reads
  and writes only its own kind, and leaves every byte outside it unchanged.
- A marker is a whole line, with no white space before or after it.
- Two regions of one kind, a begin line with no end line, an end line with no
  begin line, or a marker with white space around it is an error: the command
  exits 1 and writes nothing.
- `fmt` keeps a region as it is: comment lines stay, and the facts inside the
  region are already written in canonical form.

```text
# import cargo begin: written by horsegirl import cargo. Edit outside this region.
horsegirl -> horsegirl-core @ crates/horsegirl/Cargo.toml:15
# import cargo end
```

Without `--into`, the command prints the region. With `--into FILE`, it
replaces the `cargo` region of `FILE`, or appends a blank line and the region
when `FILE` has none, and creates `FILE` when it is missing. Hand-written
facts and `show` lines outside the region keep every byte. `FILE` must not be
a manifest of the workspace: the command then exits 2 and writes nothing.

`--check` needs `--into` (without it, the command exits 2). With `--check`,
the command writes nothing, exits 0 when the region matches what the import
would write, and exits 1 with the first differing line when it does not. When
only line ends differ, the message says which line end each side has. Any
edit that moves the lines of a member manifest, a comment included, changes
the line numbers of the citations and makes `--check` fail; a new import fixes
it. `import` is not an MCP tool and is not in the WebAssembly package.

### describe

`horsegirl describe [--root DIR] [--seed SVG] [--json] [FILE]` prints what the picture
shows, as `draw` would draw it, with the tables of the file read as `check`
reads them. Read it to learn whether the picture is good without seeing it.

- The count of things, groups and links.
- The deepest path: the longest chain of links with no thing on it twice. A
  link that closes a loop is left out, as the flow lens turns it. A group
  stands for the things inside it, so a link can close a loop through a group.
  A tie goes to the first chain in sort order.
- The busiest thing: the thing with the most links. A tie goes to the first
  name in sort order.
- Each handoff: a link whose two ends have different `owner` values.
- The drawn size in pixels, without the margin.
- The number of overlaps and of crossings. A good picture has 0 overlaps.

A name that needs quotes in a file has them in the text. The `desc` of each
SVG holds the same text. A file with more than one `show` line gives one block
for each, headed by its lens. A file with an error gives no picture:
`describe` names each error and exits 1.

`--seed SVG` reads back the picture that keeps the places of that one, as
`draw --seed` draws it. `describe` looks for no file on its own.

```text
$ horsegirl describe shop.horse
6 things, 0 groups and 5 links.
Deepest path: Mobile app -> API gateway -> Orders -> Postgres, 3 links.
Busiest thing: API gateway, 4 links.
0 handoffs.
Drawn size: 568.58 by 96 pixels.
0 overlaps and 0 crossings.
```

`--json` prints each picture as one JSON object on one line, in the order of
the `show` lines. `picture` names the lens of the picture, and
`deepest_path`, `busiest` and `handoffs` hold the names.

A picture of a story reads as its story. The first line names the story and
counts its steps and its things. The next lines list the things in column
order, from left to right, and count the replies and the activation bars. The
size and the overlaps follow, as for a flow. With `--json`, `story` holds the
`name`, `steps`, `replies` and `columns`. Here `checkout.horse` is
`examples/checkout.horse` with the line `show sequence of checkout`:

```text
$ horsegirl describe checkout.horse
Sequence of checkout: 7 steps between 8 things.
Columns: Web app, API gateway, Payments, Postgres, Orders, Notify, Events, Email provider.
0 replies and 0 activation bars.
Drawn size: 869.21 by 298.48 pixels.
0 overlaps and 0 crossings.
```

A lanes picture reads as its story too. The first line counts the steps, the
owners and the handoffs. The next lines list the lanes from top to bottom,
and each handoff with the number of its step. With `--json`, `story` also
holds `lanes`, and each handoff holds its `step`. Here `checkout.horse` has
the line `show lanes of checkout`:

```text
$ horsegirl describe checkout.horse
Lanes of checkout: 7 steps across 5 owners. 6 handoffs.
Lanes: Apps, Platform, Commerce, Growth, External.
Handoffs: 1. Web app -> API gateway (Apps to Platform), 2. API gateway -> Orders (Platform to Commerce), 4. Orders -> Postgres (Commerce to Platform), 5. Payments -> Notify (Commerce to Growth), 6. Notify -> Events (Growth to Platform), 7. Events -> Email provider (Platform to External).
Drawn size: 1288.7 by 496 pixels.
0 overlaps and 0 crossings.
```

### diff

`horsegirl diff BEFORE AFTER` draws one SVG picture of what changed between two
versions of a file. BEFORE or AFTER can be `-`, for standard input, so git can
give the earlier version:

```
$ git show main:checkout.horse | horsegirl diff - checkout.horse -o changes.svg
```

- What only AFTER states has the accent colour. What only BEFORE states is
  dotted, with its arrow head in the muted colour. No thing has the colour of
  its owner in this picture, and the other arrow heads have the colour of the
  text.
- A thing is the same in both versions when its name is. A link is the same
  when the names of its two ends are. A thing with a new name is one thing
  that was removed and one that was added.
- The `show` lines of AFTER choose the pictures. A flow keeps the places that
  the picture of BEFORE has, and moves a thing only where the change needs the
  room. A story has the steps of both versions, in order and numbered anew.
  A storyline keeps the order of its lines in each step of BEFORE. A new step
  that repeats an earlier one, placed before it, can still move lines.
- A group that the picture of BEFORE folds to keep its budget stays folded,
  unless something inside it changed. No other group folds for the budget, so
  this picture can have more boxes than the budget. `at depth` folds as in
  [draw](#draw), and can hide a change.
- The seams picture counts the things and the links of both versions.
- A weight picture draws a removed box with its earlier number, so the areas
  are parts of both versions together, and the read-back says so. A number
  that changed shows its later value, and the `Changed:` line names the thing.
  A group that `at depth` folds sums what it holds now, and a removed group
  sums what it held. A group that holds nothing now and states a number is one
  box of that number. The picture leaves out what that group held, and the
  `Removed:` line names it.
- A matrix has the crosses of the rules of AFTER.
- When nothing changed, the picture is the one that `draw` gives. The order of
  facts, of labels and of lines outside a story is not a change.

The `desc` of the SVG is the read-back of [describe](#describe) with a line for
what was added and one for what was removed. Two more lines come only when they
hold something: the things and links that both versions state in a different
way, and the stories whose steps differ. These lines come from the files, so
they also name a change inside a folded group. A change of a rule, of a
citation or of a `show` line is not listed.

- `-o OUT` writes the picture to OUT. When it is absent, `diff` prints the
  picture. When AFTER has several `show` lines, OUT is a directory and is
  required.
- `--theme THEME` is as in [draw](#draw).
- `--seed SVG` is the picture of BEFORE that a reader saw, as `draw` wrote it.
  BEFORE keeps its places.
- `--read-back` prints the read-back and no picture. With `--json` it is one
  object, with the fields of `describe` and `changes`: `added`, `removed` and
  `changed`, each with `things` and `links`, and `stories`. Each field is
  there when nothing changed too.
- `--json` prints each diagnostic as one object with one more key, `file`: the
  path of the file as given, or `<stdin>`.
- `--root DIR` is the folder that a `load` path of either file is read from.

A storyline reads as its story too. The first line counts the steps and the
things. The next line lists the tracks from top to bottom at the left. With
`--json`, `story` also holds `tracks`. A crossing is a crossing of two tracks.

### query

`horsegirl query QUESTION [FILE]` answers a question about the paths and the
owners of a file. Read it to learn what a file states without reading every
line. A question is one of four forms:

| Form | Answer |
| --- | --- |
| `paths A to B` | Every path from `A` to `B`. |
| `reaches X` | Every path to `X` from a thing that no link reaches. |
| `from X` | Every path from `X` to a thing that links to nothing. |
| `owners of S` | Each `owner` of a thing in story `S`, with its things. |

A name is written as in a file. A bare name has one space between its words.
A name in double quotes is its exact text. A name that holds the word `to`
needs double quotes in `paths`, as in `paths "Path to prod" to Postgres`.

A path follows links. It never follows a `-x` rule, and it holds no thing
twice. A loop ends a path: in `reaches`, a path also starts at a thing whose
every link in comes from the path, and in `from`, it ends at a thing whose
every link out goes back onto the path. The paths come in the order the file
states the links. An answer lists at most 100 paths, and then a line that
says it stops.

`owners of S` lists the owners in the order their first thing appears in the
steps. Each line names an owner and its things in that story, in step order.
A line `No owner:` comes last and names the things with no `owner`.

```text
$ horsegirl query 'reaches Postgres' checkout.horse
Web app -> API gateway -> Orders -> Postgres
Mobile app -> API gateway -> Orders -> Postgres
$ horsegirl query 'owners of checkout' checkout.horse
Apps: Web app
Platform: API gateway, Postgres, Events
Commerce: Orders, Payments
Growth: Notify
External: Email provider
```

A name that needs quotes in a file has them in the answer. A file with an
error gives no answer: `query` names each error and exits 1. A question that
is none of the four forms exits 2 and lists them. A name that is no thing, or
no story, exits 2 and names the closest one.

### suggest

`horsegirl suggest [--json] [FILE]` prints one line for each lens of the
language card. The line says whether `show <lens>` draws from the facts of the
file. If it does not, the line names the missing facts and what to add. A lens
that this version does not draw says so. The command reads the facts that
parse, so it works on a file that is not finished. It exits 0.

```horsegirl
Web app -> API gateway
API gateway -> Postgres
```

```text
$ horsegirl suggest shop.horse
flow: drawn. What depends on what.
sequence: needs a story. Add one with `story <name> { ... }`. Who calls whom, in what order.
lanes: needs a story. Add one with `story <name> { ... }`. Where the handoffs between owners are.
matrix: drawn. Every link, with no line to cross.
rings: drawn. How far a failure spreads from one thing.
seams: needs two values of `owner`. Add each in braces, as in `Orders { owner: Commerce }` and `Postgres { owner: Platform }`. Where owners depend on each other.
weight: needs a number on a thing. Add it in braces, as in `Orders { size: 120 }`, or name another fact: `show weight { area: lines }`. What is big.
storyline: needs a story. Add one with `story <name> { ... }`. Who works with whom, and when.
```

`--json` prints one JSON object on one line for each lens. `state` is `drawn`,
`missing` or `not-drawn`, and `missing` lists the facts to add.

### verify

`horsegirl verify [--root DIR] [--json] [FILE]` reads the file that each
citation of a link or a rule names, and reports each citation that no longer
holds. It reads a path from the repository root, and never a path outside it:
an absolute path, a `..` part and a symbolic link that leads out give `E0701`,
and nothing is read. The root is `--root DIR`, or else the nearest folder above
the file that holds `.git`, or else the folder of the file. A file that is gone
gives `E0700` with its old path, and so does a path that is no regular file or
is larger than 8 MiB. A line past the end of the file, or line 0, gives
`E0702`.
A line that names neither end of its link gives `E0703`. A line names a thing
when it holds the name with case and every character that is not a letter or
a digit left out, so `webApp` and `web_app` name `Web app`. Each error of `check` comes first. The command
exits 1 when it reports an error.

```text
$ horsegirl verify shop.horse
error[E0700]: `@ src/repo.ts:17` cites `src/repo.ts`, and verify cannot read it: no file is there. Find the file that now holds the fact, and write its path and line after the `@`, or remove the citation.
 --> shop.horse:1:27
  |
1 | Orders -> Postgres: save  @ src/repo.ts:17
  |                           ^^^^^^^^^^^^^^^^

shop.horse: 1 error, 0 warnings, 0 notes
```

### theme

`horsegirl theme check THEME` measures a theme in light and in dark mode. Text
needs a contrast of 4.5:1 with each fill it sits on. Each pair of owner colours
needs a CIEDE2000 distance of 10, in the fill or in the stroke, under typical
vision, deuteranopia, protanopia and tritanopia. The command prints each
measure that fails and what to change, then a count. It exits 0 when every
measure passes, 1 when one fails, and 2 when it cannot read the theme.

```text
$ horsegirl theme check grey.json
grey.json: light: ink #777777 on paper #FFFFFF is 4.48:1. Text needs 4.5:1. Make ink and paper further apart in lightness.
...

grey.json: 36 measures, 5 failed
```

## The diagnostics

Every diagnostic has a stable code. `E` is an error, `W` is a warning and `N`
is a note. Only an error changes the exit code. A diagnostic names the line and
the cause. Where a safe replacement exists, it carries the replacement as a
fix.

[Diagnostics](diagnostics.md) holds the catalogue, made from the source. The
table below says what to do for each code. A test fails when a code is missing
from it.

| Code | What to do |
| --- | --- |
| `E0001` | Remove the stray `@` or the extra word. |
| `E0002` | Close the `{` with a `}`. |
| `E0003` | Remove the `}` or open a group before it. |
| `E0004` | Write the name, the value or the label in double quotes. The fix does it. |
| `E0005` | Close the double quote on the same line. |
| `E0006` | Write the name that is missing. |
| `E0007` | Nest the braces less than 64 deep. |
| `E0008` | Write `show` and a lens, then each clause at most once: `of <name>`, `at depth <n>`, `where <field> is <value>`, `{ <channel>: <field> }`. Write a name that holds a clause word in double quotes. |
| `E0009` | Put a fact inside braces, and keep names and facts on separate lines. |
| `E0010` | Write each link on its own line. The fix does it. |
| `E0011` | Write the Mermaid label after the colon of the link, as in `A -> B: label`, with one target and one label. There is no fix. |
| `E0012` | Move the story to the top level of the file, or write its links without the `story` line. |
| `E0013` | Rename one of the stories, or write the links of both in one story. |
| `E0300` | Write a lens that exists. The fix replaces a name that is one edit away. |
| `E0301` | Add the facts that the lens needs: a link for `flow` and `matrix`, a story for `sequence`, `lanes` and `storyline`, a number for `weight`. Or remove the `show` line. |
| `E0302` | Change that `show` line to a lens that this version draws. The message names them. |
| `E0303` | Write `of` and the name of a story that the file has. The message lists them. |
| `E0304` | Write a field and a value that a thing in the file states. The message lists them. |
| `E0305` | Write `at depth 1` or more. The suggested fix writes 1. |
| `E0306` | Give `draw --to text` a larger `--width`, draw the picture as SVG, or draw a part of it with `at depth` or `where`. |
| `E0307` | Write the thing at the centre after `from`, as in `show rings from Payments`. The suggested fix writes the closest thing. |
| `E0308` | Bind `thickness` on a `show flow` line or `area` on a `show weight` line, once, or remove the braces. |
| `E0309` | Add the fact in braces to the things that state none, with a second value, as in `Orders { owner: Commerce }`, or write a key of the file after `by`. A suggested fix writes the closest key, `by` and the key of a value, or `rings from` a thing. |
| `E0412` | Write the name that you meant. When only one name is near, the suggested fix writes it; apply it only when the two names mean one thing. `fix` does not apply it. |
| `E0420` | Keep the thing in one group, and write a part in the braces after one name. The suggested fix removes the later name; apply it only when the two mentions mean one thing. |
| `E0500` | Remove the link, or remove the rule if it no longer holds. |
| `E0600` | Give `convert` a Mermaid `flowchart`, `graph` or `sequenceDiagram`. Write any other diagram in horsegirl by hand. |
| `E0601` | Change the `show` line to `show flow` or `show sequence of <story>`, or remove it. |
| `E0700` | Find where the code went, and write its path and line after the `@`. Or remove the citation. |
| `E0701` | Write the path of a file inside the repository, from its root. |
| `E0702` | Write the number of the line that holds the fact. The suggested fix cites the nearest line that names both ends. |
| `E0703` | Read the file. Cite the line that holds the fact, or remove the fact if it no longer holds. The suggested fix cites the nearest line that names both ends. |
| `E0800` | Write the path of the table from the repository root, or remove the `load` line. Through MCP or WebAssembly, draw the file with the command line, which reads the table. |
| `E0801` | Write the path of a table inside the repository, from its root. |
| `E0802` | Give `load` a CSV table: a name that ends in `.csv`, a header row with a name for each column, and no row with more cells than the header. |
| `N0101` | Write the canonical form. The fix does it. |
| `N0200` | Confirm the guess against the system, then remove the final `?`. |
| `N0300` | Nothing, or draw less: move a folded group and its links into a file of its own, or write `at depth`. |
| `N0301` | Split the story at the step that the note names, and give the new story a `show lanes of` line of its own. |
| `N0302` | Nothing, or draw the small things larger: state a fact on them and add a `show weight where` line that selects it. |
| `N0900` | Nothing, or name an earlier picture that `draw` wrote with `--seed`. `--fresh` reads none. |
| `W0010` | Nothing. No version since v0.2 gives it. |
| `W0012` | Move the line outside the story. A fact belongs in the braces of a thing. |
| `W0107` | Link the thing, or remove it. |
| `W0108` | Write the whole name in double quotes, as in `"GET /users/{id}"`. |
| `W0109` | Write the second link on its own line, or write the label in double quotes. The suggested fix writes the two lines. |
| `W0110` | Link a thing outside the group to the group, or link two things inside it. The picture leaves the link out. |
| `W0111` | Write a space before the `?` to mark a guess, or write the name in double quotes to keep the `?` in it. The suggested fix adds the space. `fix` does not apply it. |
| `W0112` | Write `->` for a link. For `<->` write one link for each direction; the suggested fix does it. For `-.->` and `==>` the suggested fix writes `->`. For the dotted label `A -. yes .-> B`, horsegirl reads a thing named `A -. yes .`; the suggested fix writes `A -> B: yes`, and a line that also has a label after a colon has no fix. A line with no arrowhead (`---`, `--o`, `~~~`) and a `--x` line have no fix: write `->` if the direction is true, or remove the line. Do not write `-x` for a cross. |
| `W0221` | Add an `owner` in braces to each thing that the warning names, as in `Payments { owner: Commerce }`. |
| `W0310` | State a number above 0 for each thing that the warning names, or change the value that it states. |
| `W0311` | State a fact such as `scale: large` or `scale: small` on each thing, and write a `show weight where scale is ...` line for each. |
| `W0600` | Write the facts of the quoted Mermaid line in horsegirl by hand. |
| `W0601` | Read the link that `convert` wrote. Turn it around when its direction is wrong. For `~~~`, write `->` when the two names are linked. |
| `W0602` | Nothing in the file: it keeps the rule, the fact, the citation or the clause. Say it in words beside the Mermaid picture when its reader needs it. |
| `W0603` | Read the steps of the block again. When two branches must not follow each other, write a story for each branch by hand. |
| `W0800` | Correct the name in the table, or add the thing or the link to the file. |
| `W0801` | Write a number of 0 or more in the column of the field for each link, or bind `thickness` to another field. |
| `W0802` | Write `load` and one path alone on a top-level line, one line for each table. Write the name in double quotes if you mean a thing. |
| `W0803` | Save the table as UTF-8. |
| `W0804` | Keep one row for each thing or link in the table. |

These files each show one mistake:

```horsegirl
Web app -> API@v2
```

```horsegirl
Web app -> Postgres
show flwo
```

```horsegirl
Web app
show flow
```
