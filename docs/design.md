# Design

This document states what horsegirl is and the decisions already made. The
backlog in `cairn/items` holds the plan. `docs/concept/index.html` is the
concept page: a prototype with a toy editor, every proposed picture, and the
visual system for the website. Open it in a browser.

## The idea

Write what is true. Choose how to look.

A horsegirl file states facts about a system: things, the links between them,
what is inside what, and who owns what. A lens turns those facts into a picture.
The same file draws as a flow, a sequence, lanes, a matrix, and more. No other
diagram language separates the two.

The first users are agents. An agent writes the file, the tool checks it and
names each fix, the tool reads the picture back as text, and a person looks only
at the end.

## The language

The whole language is the card in `crates/horsegirl-core/src/spec.txt`. `examples/checkout.horse` is
the reference file that the tests and the documents use.

1. A name is a thing. Names can have spaces. A thing exists when it is first
   mentioned.
2. An arrow is a link. Commas fan out. Words after the colon label the link.
   `-x` is a link that must not exist. A final `?` marks a guess.
3. Braces hold what is inside (`Services { Orders, Payments }`) and what is
   known (`Payments { owner: Commerce }`).
4. A story is links in the order they happen.
5. A `show` line picks a lens.

A fact can cite its evidence: `Orders -> Postgres: save  @ src/repo.ts:17`.
A guess draws dashed in every lens, and every other link draws solid.
A file can load facts from a CSV table: `load data/calls.csv`. A `show` line
binds a channel to a fact in braces: `show flow { thickness: calls }`.

## Lenses

A lens binds a field to a channel. That is the whole mechanism.

| Lens | Dials | Solver |
| --- | --- | --- |
| flow | `x: depth`, `inside: group`, `colour: owner` | layered |
| sequence | `x: thing`, `y: step` | sequence |
| lanes | `x: step`, `y: owner` | layered, with ranks and lanes pinned |
| matrix | `x: to`, `y: from` | grid |
| rings | `radius: hops from focus` | radial |
| seams | `thing: owner`, `size: things owned`, `thickness: crossing links` | radial |
| weight | `inside: group`, `area: size` | nested |
| storyline | `x: step`, `y: closeness` | storyline |

Six solvers serve every lens: layered, sequence, grid, nested, radial,
storyline. Lanes is the layered solver with the rank of each box and the
order of the lanes fixed by the lens (SPIKE-186).

## The pipeline

```
source -> parse -> model -> lens -> layout -> scene -> backend
```

- **parse**: a lossless tree that recovers after a bad line.
- **model**: things, links, groups, facts, stories, rules.
- **lens**: binds fields to channels and picks a solver.
- **layout**: places and routes. It takes earlier positions as an input, so a
  small edit moves few nodes.
- **scene**: positioned shapes. It is the only thing a backend reads.
- **backend**: SVG, text, and later a web viewer.

The core is one Rust library with no I/O. It compiles to a native binary and to
WebAssembly, and gives the same bytes in each.

## The seed

An SVG picture of a flow holds where its things are, in a `<metadata>` element
with the id `horsegirl-seed` (SPIKE-75). The next `draw` starts from those
places. So the output is a function of three inputs: the source, the options
and the seed. The same three give the same bytes, and a picture drawn from its
own seed is that picture again.

- `draw` reads the seed of the file that it replaces, or of `--seed`.
  `--fresh` reads none. `describe` and `diff` take `--seed` and look for no
  file.
- A seed only sets where the solver starts, so a file still places nothing by
  hand. A seed that cannot be used gives the note `N0900`.
- A text picture and a Mermaid block hold no seed.
- The GitHub Action draws each file with no seed.
- Two branches that redraw one SVG conflict. `draw` with the merged source over
  either side gives a picture, and `--fresh` starts again.

## What the tool gives an agent

| Command | Returns |
| --- | --- |
| `spec` | The one-page language card |
| `check` | Every diagnostic, each with a code, a span and a fix |
| `fix` | The file with every safe fix applied |
| `describe` | The picture as text, with its size and overlap count |
| `suggest` | The lenses these facts support |
| `query` | Paths and owners |
| `draw` | SVG or text |
| `convert` | A Mermaid flowchart or sequence diagram as a horsegirl file |
| `import` | Cited facts from another source, such as a Cargo workspace |
| `verify` | Each citation whose file is gone or whose line no longer names the fact |

`spec`, `check`, `fix`, `fmt`, `add`, `draw`, `describe`, `suggest` and `query`
are also MCP tools. `convert`, `import`, `verify` and `theme` are not.

## Decisions

Each decision is an item of type `decision`. List them with
`cairn list --view decisions`.

- The first users are agents.
- Names have spaces and no separate ids.
- The core is Rust, compiled to native and to WebAssembly.
- Diagrams are plain by default, and colour follows meaning. The language has
  no syntax to paint one box.

## What horsegirl will not do

- Let a file place a thing by hand. A lens decides position.
- Have variables or logic. A file of facts is not a program.
- Run a server.
