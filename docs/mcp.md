# The MCP server

`horsegirl mcp` serves nine tools over MCP: `spec`, `check`, `fix`, `fmt`,
`add`, `draw`, `describe`, `suggest` and `query`.
An agent in an MCP client calls them and reads JSON. It does not run a shell
and does not parse terminal text.

## Add the server to a client

The client starts `horsegirl mcp` as a child process and talks to it on
standard input and standard output. The server listens on no port.

`horsegirl mcp --config` prints the entry for the configuration of a client.
The entry names the path of the binary that printed it:

```json
{
  "mcpServers": {
    "horsegirl": {
      "args": ["mcp"],
      "command": "/home/you/.cargo/bin/horsegirl"
    }
  }
}
```

The server speaks both eras of the protocol. A client of `2025-11-25` or
earlier sends `initialize`. A client of `2026-07-28` sends `server/discover`
and puts `_meta` on each request. The server is named `horsegirl` in
`serverInfo`.

## The tools

Each tool takes the whole text of one file, not a path:

```json
{ "source": "Web app -> API\n" }
```

`spec` takes no argument. `add` also takes `fact`, and `query` also takes
`question`. No tool reads or writes a file. `fix`, `fmt` and `add` return the
new text, and the agent writes it where it wants. So no tool reads the table
of a `load` line: `check`, `fix`, `add`, `draw`, `describe` and `query` give
`E0800` for each one.
Draw such a file with `horsegirl draw`, which reads the table.

| Tool | Returns |
| --- | --- |
| `spec` | The language card, as one text block. |
| `check` | Every diagnostic of `source`, each with its fix, and the count of each severity. |
| `fix` | `source` with every safe fix made, the number of fixes made, and every diagnostic that is left. |
| `fmt` | `source` in its one canonical form, and every diagnostic of `source`. |
| `add` | `source` with `fact` appended, each line added, and each statement that was there already. |
| `draw` | The picture as SVG or as text, and every diagnostic of `source`. |
| `describe` | What each picture shows, as text and as counts, and every diagnostic of `source`. |
| `suggest` | Each lens on the language card, and whether the facts of `source` draw it. |
| `query` | The answer to `question` about the paths and the owners of `source`, and every diagnostic. |

Every tool but `spec` returns its result as `structuredContent`, and
each declares the matching `outputSchema`. The result also holds one text
block with the same JSON. The keys of every object are sorted by name.

The `tools/list` result is a public contract. A test holds it to
`crates/horsegirl/tests/golden/tools.json` in both eras, so a change to a
schema shows as a diff in that file. A schema uses only the `format` values
that JSON Schema 2020-12 defines.

### `check`

```json
{
  "diagnostics": [ diagnostic, ... ],
  "errors": 1,
  "notes": 0,
  "warnings": 0
}
```

A diagnostic is the same object that `horsegirl check --json` prints on one
line, and [Diagnostics](diagnostics.md#the-json-form) states its shape: `code`,
`fix`, `message`, `severity` and `span`. A test holds the two to the same
bytes. The diagnostics are sorted by the start of their span and then by code.
One call returns every diagnostic, so an agent can stop when `errors` is 0
without reading the array.

### `fix`

```json
{
  "applied": 2,
  "diagnostics": [ diagnostic, ... ],
  "errors": 0,
  "notes": 0,
  "source": "Web app -> \"API@v2\"\n",
  "warnings": 0
}
```

`source` is the text with every safe fix made and no other byte changed. As
`horsegirl fix` does, the tool checks again after each pass, until a pass
makes no fix. `applied` counts the fixes. `diagnostics` and the counts are
what is left in the new `source`. A suggested fix is left for the agent to
decide.

### `draw`

```json
{
  "diagnostics": [ diagnostic, ... ],
  "errors": 0,
  "notes": 0,
  "pictures": [ { "label": "flow", "svg": "<svg ...", "text": null }, ... ],
  "svg": "<svg xmlns=\"http://www.w3.org/2000/svg\" ...",
  "text": null,
  "warnings": 0
}
```

`draw` draws one picture for each `show` line, or one flow picture when the
file has none. `pictures` holds them in the order of the lines. `label` is the
lens name, with `-2`, `-3` after it for a repeated lens. It is the part of the
file name that `horsegirl draw` writes after the stem. `svg` is the first
picture. For a file with one picture it is the same text that `horsegirl draw`
prints for standard input. A file with an error gives no picture: `svg` is
`null`, `pictures` is empty, and the diagnostics say what to fix.

The argument `format` is `svg` (the default) or `text`. With `text`, each
picture has `text` and its `svg` is `null`, and the top-level `text` is the
first picture. It is the same text that `horsegirl draw --to text -o -`
prints. `chars` is `ascii` (the default) or `boxes`, and `width` is the most
columns, 100 by default. Both need `format` `text`; without it the tool
cannot run. A picture wider than `width` gives `E0306` in `diagnostics` and no
picture, so `errors` is 1 and `text` is `null`. A `show` line with a lens that
has no text form gives the same reason as `horsegirl draw --to text`: the
tool cannot run.

The argument `seed` is the text of an SVG picture that a reader saw before.
The new picture keeps its places: a thing moves only where a change needs the
room. The server reads no file, so the client passes the text. A seed that is
not used in full gives the note `N0900`, and so does a lens that keeps no
places, such as `show matrix`. `seed` with `format` `text` cannot
run.

### `fmt`

```json
{
  "diagnostics": [ diagnostic, ... ],
  "errors": 0,
  "notes": 0,
  "source": "B -> C\n\nA -> B\n",
  "warnings": 0
}
```

`source` is the text that `horsegirl fmt` prints. It is `null` when the file
has an error that stops the formatter, such as a `{` with no `}`.
`diagnostics` and the counts are those of the text as it was given.

### `add`

```json
{ "source": "Web app -> API\n", "fact": "API -> Orders\nWeb app -> API" }
```

```json
{
  "added": [ { "line": 2, "text": "API -> Orders" } ],
  "present": [ { "line": 1, "text": "Web app -> API" } ],
  "refusal": null,
  "source": "Web app -> API\nAPI -> Orders\n"
}
```

`add` does what `horsegirl add` does to a file. It fixes the fact, writes it in
canonical form and appends each statement. Every byte of the old text starts
the new `source`. `added` holds each new line and its number in `source`.
`present` holds each statement that the file states already, and the line
where it does, or `null` for the line when no one line states it.

A refusal is a result: `isError` is `false`. `refusal` then holds why, and
`source` is the text as it was given:

```json
{
  "added": [],
  "present": [],
  "refusal": {
    "checked": "",
    "diagnostics": [],
    "message": "`API` has `owner: Platform` already, and the fact gives it `owner: Commerce`. Nothing was added. ..."
  },
  "source": "API { owner: Platform }\n"
}
```

`add` refuses a file with an error, a fact with an error that no safe fix
removes, a fact that gives a key a second value, a story with the name of
another story, and a fact that would give the file an error. `diagnostics`
holds the errors that caused it. Their spans point into `checked`: the file,
the fact after its fixes, or the file with the fact appended. `checked` is
empty when no diagnostic caused the refusal.

### `describe`

`describe` takes `seed` as `draw` does, and then reads back the picture that
keeps the places of the seed.

```json
{
  "diagnostics": [ diagnostic, ... ],
  "errors": 0,
  "notes": 0,
  "pictures": [ {
    "busiest": { "links": 2, "name": "API" },
    "crossings": 0,
    "deepest_path": [ "Web app", "API", "Orders" ],
    "groups": 0,
    "handoffs": [ { "from": "Web app", "from_owner": "Apps", "to": "API", "to_owner": "Platform" } ],
    "height": 36,
    "label": "flow",
    "links": 2,
    "overlaps": 0,
    "text": "3 things, 0 groups and 2 links.\nDeepest path: ...",
    "things": 3,
    "width": 333.13
  }, ... ],
  "warnings": 0
}
```

`describe` reads back each picture that `draw` draws, in the same order and
with the same `label`. `text` is what `horsegirl describe` prints for the
picture. The other fields of a picture are the fields of the line that
`horsegirl describe --json` prints, with `label` in place of `picture`. A test
holds them to the same values. A picture of a story also has `story`: its
`name`, its `steps`, its `replies` and its `columns`, the names of the things
from left to right. A storyline has empty `columns`, and its `tracks` are the
names of its lines from top to bottom at the left. Its `text` reads the story in place of the paths and the
handoffs of a flow. A rings picture has `rings`: its `focus`, and `hops`,
the names on each ring from the centre out. A seams picture has `seams`: its
key `by`, `owners`, each box with its `name` and its `things`, and `seams`,
each line with `from`, `to` and `links`. A weight picture has `weight`:
the key, the total and each box with `name`, `value` and `inside`. A matrix picture has `matrix`:
`order`, the names of the rows and columns, `marks`, each marked cell, and
`rules`, each cell with a `-x` rule. A cell has `from`, `to` and `guess`. A good picture has 0 `overlaps`. A
file with an error gives no picture: `pictures` is empty, and the diagnostics
say what to fix.

### `suggest`

```json
{
  "lenses": [
    { "lens": "flow", "missing": [], "question": "What depends on what.", "state": "drawn" },
    { "lens": "sequence", "missing": [ "story" ], "question": "Who calls whom, in what order.", "state": "missing" },
    ...
  ]
}
```

`lenses` holds one entry for each lens on the language card, in the order of
the card. Each entry is the line that `horsegirl suggest --json` prints.
`state` is `drawn` when `show <lens>` draws a picture, `missing` when the lens
needs a fact that the file does not state, and `not-drawn` when this version
does not draw the lens. `missing` names each fact the lens needs: `links`,
`story`, `focus` or `owner`. `suggest` reads the facts that parse, so it answers for a file with an
error too.

### `query`

```json
{ "source": "Web app -> API\nAPI -> Orders\n", "question": "from \"Web app\"" }
```

```json
{
  "answer": "Web app -> API -> Orders",
  "diagnostics": [],
  "errors": 0,
  "notes": 0,
  "warnings": 0
}
```

`question` is one of the forms that `horsegirl query` reads: `paths A to B`,
`reaches X`, `from X` and `owners of S`. A name is written as a file writes it,
in double quotes when it holds the word `to` or a `"`. `answer` is the text
that `horsegirl query` prints, without the last line break. A path follows
links, never a `-x` rule, and holds no thing twice. An answer lists at most
100 paths. A file with an error gives no answer: `answer` is `null`, and the
diagnostics say what to fix.

## When a tool cannot run

A diagnostic is a result, not a failure. `isError` is `false` when the tool
ran, also when the file has errors.

`isError` is `true`, with the reason in one text block and no
`structuredContent`, when the tool cannot run:

- An argument is missing, such as `source`.
- `draw` or `describe` is given a clean file in which a `show` line names a
  lens that this version does not draw. The text names the lenses it draws.
- `fmt` is given a file with a name that needs quotes and holds a `"`. Such a
  file has no canonical form, and the text names the name.
- `query` is given a `question` that is none of the forms, or a name that is
  no thing or story. The text lists the forms, or names the closest name.

A call to a tool that does not exist is a JSON-RPC error with the code
`-32602`.
