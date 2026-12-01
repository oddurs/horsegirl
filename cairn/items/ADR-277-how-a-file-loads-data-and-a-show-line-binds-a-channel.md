---
id: 277
uid: 37ad8603-6499-4e62-91e6-e6ac886e60af
title: How a file loads data and a show line binds a channel
type: decision
status: done
milestone: v0.3
created: 2026-12-01
updated: 2026-12-01
closed_at: 2026-12-01
priority: p1
risk: medium
surface: language
area: language
effort: s
related:
- 86
---

## Context

Item 86 adds two pieces of syntax. `load <file.csv>` adds facts from a table in another file. `show flow { thickness: calls }` binds a channel of a picture to a numeric fact. Item 87 (the nested solver) and LENS-88 (`show weight { area: lines }`) build on both. Each changes the language card, so `docs/conventions.md` requires a decision.

The core does no I/O. `verify` (item 77, ADR-258) already reads files from a repository root through the host, and refuses an absolute path, a `..` part and a symbolic link out of the root.

## Options and tradeoffs

How a `show` line binds a channel:

- Braces after the lens: `show flow { thickness: calls }`. Rule 3 of the card already says that braces hold facts, and `docs/design.md` writes dials as `channel: field`. A thing named `show flow` with braces stops being a thing.
- A clause: `show flow with thickness calls`. It fits ADR-190, but each channel adds a word that the card must teach.

How a row of a table meets the model:

- By the first column, a name of a thing. A table whose first two headers are `from` and `to` names a link. One reader serves `thickness` (links) and `area` (things).
- By a column that the `load` line names. More syntax, and nothing asks for it yet.

What `load` reads:

- CSV only: a header row, then one row on each line, with commas between cells and double quotes around a cell that holds a comma. A cell cannot hold a line break.
- JSON or YAML too. Each needs a reader and a way to name a row.

Where the files come from:

- The host reads each path with the rules of `verify`: from the repository root, never an absolute path, a `..` part or a symbolic link out of it. The core gets a map from path to text.
- The folder of the file. Paths change when the file moves.

## Decision

Decided under the owner's delegation for milestone v0.3:

- `load <path>` is a line at the top level: `load`, one path and nothing else. The path holds a `.` or a `/`, so `load balancer` stays a thing. A path with a space is written in double quotes.
- A row joins by name. When the first two headers are `from` and `to`, the row names a link from its first cell to its second. Otherwise the first cell names a thing. Each other column is a fact, keyed by its header. An empty cell states no fact.
- A fact that the file states wins over a fact from a table, and an earlier table wins over a later one. Rows that name no thing or no link, or have an empty first cell, give one `W0800` for each table, which counts them and names the first three: an 8 MB table must not give half a million lines. A row that names a thing or a link of an earlier row gives `W0804`, and the earlier row wins.
- A bare name that starts with `load` and a path (`load a.csv, b.csv`, `load x.csv @ ...`, `load x.csv extra`, `load x.csv { ... }`, `G { load x.csv }`) stays a thing and gives the warning `W0802`, which states the right form. A warning, not an error, because the line still means what it meant before item 86. A name in double quotes gives none. `fmt`, the N0101 fix and `convert` keep the quotes of a name that would read as a `load` line, as they do for `show` and `story`.
- `load` reads CSV only. A file that is not a table is `E0802`: a name that does not end in `.csv`, lines that end in a carriage return alone, no header, a header of one column, an empty header or one header twice, a row with more cells than the header, or a quote that does not close. A table with bytes that are not UTF-8 reads on, with the warning `W0803`, because the rows that hold no such byte still join. A file that cannot be read is `E0800`, and a path that leaves the root is `E0801`. Paths follow ADR-258: `--root DIR`, or the nearest folder above the file that holds `.git`, or else the folder of the file.
- A `show` line can end in braces that bind a channel to a field: `show flow { thickness: calls }`. The braces hold `channel: field` pairs with commas between them, as the braces of a thing hold facts. `fmt` writes them last on the line.
- This version binds one channel, `thickness`, on `show flow` only. Another channel, or `thickness` on another lens, is `E0308`. A link draws as wide as its number, in proportion to the largest number of the picture: the largest is 6 px wide, and no link is thinner than 1 px. A link with no number for the field draws 1 px wide. When no link states a number for the field, or a link states a value that is no number, the warning `W0801` names them.
- A link folded into a group carries the sum of the numbers of the links it stands for, in full `f64` precision. A value that is no number is left out of the sum, and a sum past `f64::MAX` stays at `f64::MAX`. The width divides before it multiplies, so it is never infinite.
- Braces on a `show` line are dials only when a space comes before the `{`, or the `{` follows the lens straight away, and a word, or a quoted text, and a colon follow it, as in `{ thickness: calls }`. Braces with no `key:` hold the parts of a thing named `show flow`, as in `show flow { A, B }`. Braces glued to a word are characters of a name, so `show rings from GET /users/{id:int}` gives `E0004`, as it did before item 86. A quoted key counts, so the quotes that N0101 removes change no meaning.
- `check` alone, the library function, reads no table. Every command line command that checks a file reads the tables (`check`, `fix`, `add`, `draw`, `describe`, `query`, `verify`), so all give the same diagnostics, and each but `add` takes `--root DIR`. The MCP server and the WebAssembly package read no file, so each `load` line there is `E0800`. A text picture and a Mermaid block draw every link one width.
- The card gains two lines (197 words of 200):
  `show flow { thickness: calls } draws links as wide as their number.` under the `show` line, and
  `load calls.csv adds its columns as facts, by name or by from,to.` under the citation line.

Why: braces reuse a rule that agents already follow, and they read as the dial notation of the design. One reader with two join keys serves both the weight lens and thickness. The `verify` root keeps one rule for every file that horsegirl reads.

Evidence:

- The recorded runs score the same bytes before and after item 86 (`horsegirl-bench score`): m1 91/91/82 and 71 of 86, m2 95/95/92 and 79 of 86, m3 100/100/98 and 85 of 86, hand 7/10/8 and 8 of 86, and `show-clauses` and `story` unchanged. No recorded reply has a `load` line or braces after a lens.
- `crates/horsegirl-core/tests/data.rs` and the `load` module of `crates/horsegirl/tests/cli.rs` hold each rule above.

Consequences:

- `show flow { ... }` with `word:` in the braces is no longer a thing named `show flow`.
- `fmt` and `suggest` read no table. A library caller that uses `check::check` instead of `data::check` gets `E0304` for a `where` clause on a field that only a table states.
- `show flow{thickness: calls}` binds as `show flow { thickness: calls }` does, so `fmt`, which adds the space, keeps the meaning.
- An agent through MCP cannot draw a file that loads a table. Item 278 gives the tables to MCP and WebAssembly as text.
- The card has 3 words left before 200. The next syntax needs a shorter card or a decision to grow it.

## Revisit when

A benchmark run shows agents writing a dial as a clause, or a table needs a join column other than the first.

## Acceptance criteria

- [x] The choice, its evidence and its consequences are recorded.

## Result

load <path> reads a CSV table from the repository root (verify rules) and joins rows to things by the first cell, or to links by from,to; show flow { thickness: field } draws links in proportion to the number, 6 px for the largest, 1 px floor. Codes E0308, E0800-E0802, W0800, W0801. Card +2 lines, 197 words. Recorded runs score the same bytes.
