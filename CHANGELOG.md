# Changelog

This file follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and
the project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- A part that states no `owner` takes the `owner` of the nearest group around
  it that states one. The `owner` that a part states itself wins, and an owner
  from a `load` table is an owner of its own. No other fact passes. Every lens,
  `where`, `query` and `describe` read the same owner, so colours and lanes of
  a file with an owned group can change (ADR-288). In the library,
  `Model::inherit_owners` is new.
- The one-page language card (`horsegirl spec`) stays unchanged when
  `storyline` is added; `suggest` and `docs/lenses.md` name `storyline`
  (ADR-272).
- `describe` counts the crossings of two tracks as crossings.

### Added

- The playground keeps the shape of the picture while one types, and a
  Re-layout button draws it anew. In the npm package, `redraw` draws from the
  places of its last pictures and `forget` drops them. In the library,
  `picture::Picture` has a `seed`.
- An SVG picture of a flow holds the places of its things, in a `<metadata>`
  element with the id `horsegirl-seed`. `draw` reads the seed of the file that
  it replaces, so a small edit moves few things. `--seed SVG` on `draw`,
  `describe` and `diff` names another picture, `--fresh` reads none, and the
  MCP tools `draw` and `describe` take `seed`. A seed that cannot be used gives
  `N0900`. The output of `draw` is now a function of the source, the options and
  the seed: the same three give the same bytes, and a second `draw` with no
  edit changes no byte. A tool that removes `<metadata>`, such as SVGO, removes
  the seed. In the library, `picture::pictures_seeded`, `picture::diffs_seeded`,
  `picture::Wanted`, `lens::NamedSeed::read` and
  `lens::Lens::takes_seed` are new.
- `show weight` draws each thing as a box whose area is in proportion to the
  number of its fact `size`, or of the fact that `show weight { area: K }`
  names, with the nested solver. A group is the sum of its parts. `check`
  gives `E0301` when nothing states the number, `W0310` for each thing that
  the picture leaves out, `N0302` for each box too small for its name and
  `W0311` for numbers too far apart to draw in proportion. `describe` reads
  the picture back, and `--json` and the MCP `describe` tool add `weight`. The
  language card stays unchanged (ADR-296). In the library, `lens::WEIGHT`,
  `lens::weight`, `Channel::Area`, `Solver::Nested`, `Need::Size`,
  `scene::Scene::area`, `scene::Area`, `describe::WeightRead` and `describe::WeightBox` are
  new.
- A storyline that keeps an earlier picture keeps the order of the lines in
  each step that the picture had, so a step added to or removed from a story
  moves no line in the other steps. A step is found again by its two things
  and its label. Of steps that are the same in all three, one added or removed
  before the others can move their lines. In the library, `lens::draw_in` returns and takes a seed for a
  storyline, `NamedSeed::slots` and `lens::StepKey` are new, and `layout::storyline::order_from`
  and `place_orders` are new. `horsegirl diff` passes the seed, so a
  storyline diff keeps the order of the earlier picture. `draw` and the
  playground pass none.
- `show storyline of S` draws a track for each thing that a step of the story
  names, and an arrow with a numbered label for each step, with the storyline
  solver. `describe` reads it back as its steps, its tracks from top to bottom
  and the crossings of two tracks: `--json` and the MCP `describe` tool add
  `tracks` to `story`, and the npm type `StoryRead` adds `tracks`. `suggest`
  lists `storyline`. `draw --to text` gives `E0302` for it, and `draw --to
  mermaid` gives `E0601`. The playground has a Storyline tab. In the library,
  `lens::STORYLINE`, `Field::Closeness`, `Solver::Storyline` and
  `describe::StoryRead::tracks` are new.
- `show matrix` draws a faint guide on both sides of each row and each column,
  through the names too. The SVG draws each guide as a `path` with the class
  `guide`, and the scene JSON has one shape of the role `guide` for each. In
  the library, `Role::Guide` and `Placement::guides` are new.
- `show matrix` draws a cross in the cell of each `-x` rule. A guess is an open
  square or a cross with an open centre, so it reads apart from a firm link. The read-back of a
  matrix lists the rules and ends a guess in `?`: `describe --json` and the MCP
  `describe` tool add `rules` to `matrix` and `guess` to each cell. In the
  library, `Role::Rule`, `Placement::rules`, `MatrixRead::rules` and
  `MatrixMark::guess` are new.
- `horsegirl diff BEFORE AFTER` draws one picture of what changed between two
  versions of a file, through each lens that AFTER shows. What AFTER adds has
  the accent colour and what it removes is dotted. A flow keeps the places
  that BEFORE has. The read-back in the `desc` of the SVG lists what was
  added, removed and changed, and `--read-back` prints it. In the library,
  `picture::diffs`, `picture::Version`, `diff::union`, `diff::Union`,
  `diff::Changes`, `diff::Named`, `diff::Change`, `Shape::change`,
  `Scene::changes`, `Description::changes`, `NamedSeed::keep` and
  `Diagnostic::to_json_in` are new.
- `show matrix` draws a row and a column for each thing in model order and
  a mark in the cell of each link, with the grid solver (`layout::grid`).
  A group is a row and a column like any other thing, so a link between a
  group and its part gives no `W0110` when every `show` line picks a lens
  that draws it. A file with no link gives `E0301`. `describe` reads a matrix picture back
  as its order of rows and columns and each marked cell: `--json` and the
  MCP `describe` tool add `matrix`, with `order` and `marks`, and the npm
  types add `MatrixRead` and `MatrixMark`. `suggest` lists `matrix` as
  drawn. `draw --to text` gives `E0302` for it, and `draw --to mermaid`
  gives `E0601`. The playground has a Matrix tab. In the library,
  `lens::MATRIX`, `Channel::Mark`, `Field::To`, `Field::From`,
  `Field::Link`, `Solver::Grid`, `describe::MatrixRead` and
  `describe::MatrixMark` are new.
- `horsegirl import cargo [--root DIR] [--into FILE] [--check] [MANIFEST]`
  imports the dependency graph of a Cargo workspace as cited facts inside a
  marked `cargo` region (`# import cargo begin: ...` to `# import cargo end`).
  It runs `cargo metadata --format-version 1 --no-deps --offline` with
  `RUSTUP_AUTO_INSTALL=0`, reads each member manifest inside the root with the
  rules of `verify`, writes normal, `dev` and `build` path dependencies
  between members in canonical `fmt` form with line citations, and preserves
  every byte outside the region. `--check` verifies that `--into FILE` matches
  the import and exits 1 on drift. In the library, `horsegirl_core::import`
  (`cargo`, `Workspace`, `Member`, `Dependency`, `DependencyKind`, `Imported`,
  `begin_marker`, `end_marker`, `splice_region`, `RegionError`,
  `first_diff_line`) is new.
- The nested solver, `layout::nested`, places a tree of groups and weighted
  leaves as a squarified treemap. Each group reserves room for its title and
  padding, and the frame grows to hold that room. Every leaf area stays within
  0.0001 percent of its part of the total weight while the largest weight is
  at most 1e12 times the smallest. Beyond that ratio, a leaf still gets a box,
  but its area can be far off. `Layout::error` states the worst error of each
  layout.
  In the library, `layout::nested::Item`, `layout::nested::Options`,
  `layout::nested::Layout` and `layout::nested::layout` are new. No lens
  draws a treemap yet.
- The storyline solver, `layout::storyline`, places one story as a line for
  each thing from left to right, with the two lines of each step 10 px
  apart (SPIKE-84). A beam search of width 16 chooses the order of the lines
  in each step, and is never worse than greedy. Each line stays within 30 px
  of its packed height. The scene has a new role, `track`: the line of a
  thing across a storyline, with its points in the JSON and the class
  `track` in the SVG. The overlap detector reports a label that touches a
  track as the new kind `LabelOnTrack`. Two tracks can cross. In the
  library, `Role::Track`, `scene::Track` and `Placement::tracks` are new.
  No lens draws a storyline yet.
- `show seams by owner` draws a box for each owner and a line from one owner
  to another for the links between their things, with the radial solver.
  Every box stands on one ring. A box of more things is larger. A line has
  the number of its links as its label and is as wide as that number, with
  the `thickness` of `show flow`: the line of the most links is 6 px wide.
  A thing goes in the box of its `owner`, its own or the one of its group,
  and a thing with no owner goes in the box `no owner`. A group is drawn only when it has a link of its own.
  `by` names another key, as in `show seams by team`, and `show seams`
  alone groups by `owner`. A link inside one owner is not drawn.
  `describe` reads the picture back as each owner with its things and each
  seam with its links: `--json` and the MCP `describe` tool add `seams`,
  with `by`, `owners` and `seams`, and the npm types add `SeamsRead`. A
  picture whose drawn things state fewer than two values of the key gives
  the new error `E0309`, which names the things that state none. A key
  within two edits of a key of the file, a value of a key and a thing after
  `of`, `from` or `by`, and a line with no `by` in a file of one key each
  get a suggested fix. A `where` clause that leaves one value gets the
  error on the clause. `draw --to text` gives `E0302` for it. `W0107` says
  that a seams picture counts the lone thing in its box. `suggest` lists
  `seams` as drawn, and MCP `suggest` can name the need `owner`. A link
  between a group and its part gives no `W0110` when a seams picture draws
  it. The scene of a seams picture has `by` and binds `thickness` to the
  fact `links` of each line; each box has the fact `things`. Every other
  picture keeps its bytes. The npm package, which reads no table, still
  reads a whole number of a fact, so it draws the same widths. The
  playground has a Seams tab, and the lens tabs keep the `of`, `from` or
  `by` clause when the new lens takes what it names. A lens tab no longer
  refuses a lens whose facts the file lacks: the Sequence and the Lanes
  tab in a file with no story switch, and the list shows `E0301`. Benchmark task 099
  now states the owner of the nurse station and the monitor, so its
  checker draws seams (ADR-279). In the library, `lens::SEAMS`,
  `lens::THINGS`, `lens::LINKS`, `lens::seams_drawn`,
  `lens::seams_values`, `Need::Owner`, `Channel::Thing`, `Channel::Size`,
  `Channel::Thickness`, `Field::Owned`, `Field::Crossing`,
  `Lens::grouped_by`, `Scene::by` and `describe::SeamsRead` are new,
  `Lens::missing` and `lens::missing_of` take the name after `of`, `from`
  or `by`, and the argument of `lens::draw_in` is that name.
- `show rings from T` draws the things around the thing `T`, with the radial
  solver: `T` at the centre, and each thing on the ring of its hops from
  `T`, where a link counts in either direction. A thing that no path
  reaches is not drawn, and each thing takes the colour of its `owner`.
  `describe` reads the picture back as the focus and the things of each
  ring: `--json` and the MCP `describe` tool add `rings`, with `focus` and
  `hops`. The types of the npm package `horsegirl` add `rings` and the
  missing `story` to `Description`, and `step` to `Handoff`. A line with
  no `from`, a name that is no thing, or a focus that the `where` clause
  leaves out gives the new error `E0307`. Its suggested fix names the
  closest thing within two edits; a name further from every thing gets the
  list of things. `draw --to text` gives `E0302` for it. `suggest` lists
  `rings` as drawn, and MCP `suggest` can name the need `focus`. A link
  between a group and its part gives no `W0110` when a rings picture draws
  it. The playground has a Rings tab: when the line names no thing, the
  tab adds the thing with the most links, says so and selects the name. In
  the library, `lens::RINGS`, `Solver::Radial`, `Need::Focus`,
  `Channel::Radius`, `Field::Hops`, `Scene::focus` and
  `describe::RingsRead` are new, and `lens::draw_in` takes the focus.
- `load <path>` adds the columns of a CSV table as facts (ADR-277). A row
  names a thing in its first cell, or a link when the first two headers are
  `from` and `to`. A fact that the file states wins. `show flow { thickness:
  calls }` draws each link as wide as its number for `calls`: the largest is
  6 px, the others in proportion, none thinner than 1 px, and a folded link
  carries the sum. The card gains two lines for them. Every command that
  checks a file (`check`, `fix`, `add`, `draw`, `describe`, `query` and
  `verify`) reads each table from the repository root as `verify` does, so
  they agree, and each but `add` takes `--root DIR`. New codes: `E0308` (a
  channel that this version cannot bind), `E0800` (a table that cannot be
  read), `E0801` (a path outside the root), `E0802` (a file that is not a
  CSV table), `W0800` (rows that name no thing or no link, one warning for
  each table), `W0801` (a thickness field that is no number), `W0802` (a
  bare name that starts with `load` and a path), `W0803` (a table that is not
  UTF-8) and `W0804` (rows that name one thing twice). A name such as
  `"load x.csv"` keeps its quotes in `fmt`, the fixes and `convert`, and
  `fmt` writes any thing whose name starts with `show` or `story` in quotes. The
  MCP server and the WebAssembly package read no file, so each `load` line
  there is `E0800`. A text picture and a Mermaid block draw every link one
  width. The scene JSON has `"thickness"` when a picture binds it, and a link
  shape lists the facts of its table. In the library, `data`,
  `picture::pictures_with`, `picture::texts_with`, `scene::Scene::thickness`,
  `model::Load`, `model::Binding`, `Show::dials`, `Model::loads` and
  `Link::facts` are new.
- `horsegirl verify FILE` reads the file that each citation `@ path:line` of
  a link or a rule names, and reports each citation that no longer holds.
  `E0700`: the file is gone or moved, and the message names the old path.
  `E0701`: the path leads outside the repository root (an absolute path, a
  `..` part or a symbolic link out of it), and verify reads nothing there.
  `E0702`: the line is past the end of the file, or is line 0. `E0703`: the
  line names neither end of the link or rule, with case and every character
  that is not a letter or a digit left out. `E0702` and `E0703` carry a
  suggested fix that cites the nearest line that names both ends, when one
  does. A fanned line gives one `E0700`, `E0701` or `E0702` for its
  citation. Only a regular file of at most 8 MiB is read. The root is
  `--root DIR`, a folder, or else the nearest folder above FILE that holds
  `.git`. Each error of `check` comes first, and the command exits 1
  when it reports an error. The MCP server has no `verify` tool yet. In the
  library, `verify::verify`, `verify::Found`, `model::Evidence`, and
  `Link::evidence` and `Rule::evidence` are new.
- A guess draws dashed in every lens: an SVG link that is a guess has the
  classes `link guess` and `stroke-dasharray:3 3`, and its scene JSON shape
  has `"guess": true`. A link with a citation, or with no mark, draws solid.
  A picture with no guess keeps its bytes. The text backend draws a guess as
  it draws any link. In the library, `scene::Shape::guess` is new.

- The grid solver places a model as a matrix: a row and a column for each
  thing in model order, the name of each thing at the head of its row and of
  its column, and a mark in the cell of each link. The scene has the new role
  `mark`, and the SVG draws a mark as a square `rect` with the class `mark`.
  The overlap detector holds a mark to the rules of the box of a thing. No
  lens draws with the solver yet: the matrix lens will.

### Changed

- The `E0412` typo fix is suggested, not safe, so `horsegirl fix` and the MCP
  `fix` tool no longer apply it. Two names one edit apart are often two
  things: on the Mermaid corpus, 9 of the 15 merges that the safe fix made
  joined two different things, such as `APP` and `API`. `check` still gives
  the error and the fix. Apply the fix only when the two names mean one
  thing. A file with such a typo now exits 1 after `fix`.

### Fixed

- The GitHub Action draws a directory whose name starts with `-`. A file name
  that an upload refuses, such as `a:b.horse`, is now an error that names the
  file.
- A picture that keeps earlier places, such as a picture of `diff`, no longer
  sends a link through a group because a new bend of the link took a place
  across the group from its start.
- `A -. yes .-> B`, Mermaid's dotted arrow with a label, gave no diagnostic.
  The lexer reads `.->` as the end of a name and the arrow `->`, so the line
  states a link from a thing named `A -. yes .`. The line now gets `W0112`,
  which names that thing, and a suggested fix that writes `A -> B: yes`. A
  line with a second label, as in `A -. yes .-> B: no`, gets the warning
  with no fix. The marks can touch the label, as in `A -.yes.-> B`, and the
  line keeps the warning after `fmt` writes it as `A -. yes . -> B`. An
  error on a line in any of these forms has no safe fix, so `fix` never
  keeps the label in a name. A name
  that only holds `-.`, as in `x -.y -> B`, gets no warning.

## [0.2.0] - 2026-11-30

### Added

- The benchmark scores the read-back. 86 tasks state an intent in the words
  of `describe`, and the fourth score "Read-back matches the intent" counts
  the answers whose first picture meets it. Ten seeds in `bench/tasks` are
  wrong diagrams that check with no error, and the report counts "Seeded
  wrong diagrams caught" and "Correct diagrams passed" from the read-back
  alone. A run is labelled with `--name`, records only the scored part of
  each reply, and never prints its command. `bench/runs/m1`, `bench/runs/m2`
  and `bench/runs/m3` hold the runs of three models.
- `show lanes of S` draws the story `S` in lanes: a band for each `owner`,
  from top to bottom in the order that the story first meets it, and a box
  for each step, so every step runs to the right. Each step label starts
  with its number, as in `1. POST /checkout`. Steps that leave one box leave
  at heights of their own, so no two steps share a line. A thing of the
  story with no `owner` goes in the lane `no owner`, and the new warning
  `W0221` names it. `describe` reads lanes back as the steps, the owners and
  each handoff with its step: `--json` and the MCP `describe` tool add
  `story.lanes`, and a handoff in a picture of a story has `step`.
  `show lanes` in a file with no story gives `E0301`, a `show lanes` line
  with no `of` gives `E0303`, and `draw --to text` gives `E0302`. A link
  between a group and its part gives no `W0110` when every `show` line picks
  `sequence` or `lanes`. `suggest` lists `lanes` as drawn. A step keeps its
  number in the story when a `where` clause drops an earlier step, in lanes
  and in a sequence. In the library, `lens::LANES`, `lens::no_value`,
  `Lens::pins_steps` and `model::Step::number` are new.
- A `show lanes` picture wider than 2400 px gives the note `N0301`. The note
  names the story and its width, says to split the story and names the last
  step of the longest start that fits in one picture. In the library,
  `lens::LANES_WIDTH` is new.
- The MCP `draw` tool takes `format` `text`, with `chars` and `width`, and
  returns the same text as `horsegirl draw --to text`. Each picture and the
  result have a `text` field, and `svg` is `null` when `format` is `text`.
  The npm package draws text too: `draw(source, { format: "text", chars,
  width })` gives `{ label, text }` for each picture. A picture wider than
  `width` gives `E0306` as a diagnostic and no picture.
- `show sequence of S` draws the story `S` as a sequence. Each thing that a
  step names has a column, a box at the top and a lifeline, in the order of
  the file. Each step is an arrow on its own row. A step `B -> A` after an
  open `A -> B` is a reply: a dashed arrow with the classes `link reply`, and
  the pair gives an activation bar on `B`. `describe` reads a sequence back as
  its story: the steps, the things in column order and the replies, and
  `--json` and the MCP `describe` tool add `story`. The scene JSON has
  `story`. `show sequence` in a file with no story, or of a story with no
  step, gives `E0301`. A `where` clause that keeps no step of the story gives
  `E0304`. A link between a group and its part gives no `W0110` when every
  `show` line picks `sequence`, because the sequence draws it. A
  `show sequence` line with no `of` gives `E0303`, with a fix that adds the
  first story. `draw --to text` gives `E0302` for a sequence. In the library,
  `lens::SEQUENCE`, `Channel::Y`, `Field::Thing`, `Field::Step`,
  `Solver::Sequence`, `Lens::draws_cells`, `Scene::story` and
  `describe::StoryRead` are new.

- `horsegirl draw --to text` draws the flow as text for a terminal, a commit
  message or a code comment. The ranks run from top to bottom on character
  cells, so the reference file is 42 columns wide. The picture is ASCII, and
  `--chars boxes` draws it with box-drawing characters. `--width N` sets the
  most columns, 100 when absent; a wider picture gives the new error `E0306`,
  which names its width and the limit, and no picture. A wide character
  takes two columns, and a control character in a name is written as U+FFFD.
  The file goes beside the source with the extension `.txt`. In the library, `terminal::draw` draws
  a scene in cells, `lens::draw_in` and `lens::bind_in` take a
  `scene::Unit` (px or cells), `scene::build_in` builds a scene in either,
  and `picture::texts` gives the text pictures of a file.
- `horsegirl convert` reads a Mermaid `sequenceDiagram` into one story. Each
  message is a step, in order, and the file ends with `show sequence of` the
  story. A participant is a thing, a note is a `note` fact, a `box` is a group
  and `title` names the story. A block such as `alt` or `loop` keeps its steps
  and gives the new warning `W0603`. A lost message (`-x`) becomes a step with
  `->` and gives `W0601`. Before, a sequence diagram gave `E0600`. `draw`
  draws a converted sequence diagram as SVG and with `--to mermaid`.
- `horsegirl convert` writes the lines of a Mermaid label after the first as a
  `note` fact on the thing, as in `api { note: "django :8000" }`. Before, it
  dropped them.
- A GitHub Action at the root of the repository checks every `.horse` and
  `.mmd` file and uploads the SVG pictures as the artifact
  `horsegirl-pictures`. A workflow uses it with
  `uses: oddurs/horsegirl@v0.2.0`. Each error and warning becomes an
  annotation on its line, and a file with an error fails the job. Two files
  that give one picture path fail the job. The inputs `path`, `version`, `horsegirl` and `artifact`
  choose the directory, the release, a binary built before and the artifact
  name. `docs/action.md` states the action.
- `E0303` names a `show` line whose story does not exist, as in `show sequence of
  nothing`, and lists the stories of the file.
- The scene holds a story. `scene::Role` has three new roles: `lifeline`,
  `activation` and `lane`. `Shape::step` names the step of a story that a
  link, its label, an activation bar or a lanes box draws, and whether the
  step is a reply. `Placement` gains `story`, `steps`, `lifelines`,
  `activations`, `lanes` and `occurrences`, so a link that repeats in a story
  draws once for each step. `Scene::to_json` writes `"step"` and `"reply"` on a
  shape with a step. The SVG backend draws a lifeline as a dashed line with
  the class `lifeline`, a bar as a box with the class `activation`, and a lane
  as a band with the class `lane` behind every other shape. A reply has the
  classes `link reply`, and each shape of a step has `data-step="<n>"`. The
  overlap detector reports two lanes that share room as `Boxes` and a
  lifeline across the box of another thing as `LinkOnThing`. A link through a
  lane is no collision. A flow sets none of the new fields, and its JSON keeps
  its bytes. Its SVG keeps every byte but the marker id, which changes once
  because the id is now a hash of the drawn SVG. No lens draws a story yet.
- `horsegirl_core::layout::sequence::place` places one story as a sequence:
  a head box and a lifeline for each thing of the story, in the order of the
  model, and an arrow for each step, in the order of the story. A step
  `B -> A` that answers the open call `A -> B` is a reply, and the pair gives
  an activation bar on `B`. A step from a thing to itself is a loop right of
  its lifeline. A label stands above its arrow in a gap between two lifelines,
  and never lies across a lifeline or a bar: a column moves right until the
  gap next to it holds the label. No lens draws with it yet.
- `horsegirl draw --to mermaid` writes a Mermaid block for a host that renders
  Mermaid and not horsegirl, such as a README on GitHub. The flow lens becomes a
  `flowchart LR`, and `show sequence of S` becomes a `sequenceDiagram`. Each
  thing has the id `n1` to `nN` and its name as the label. A group becomes a
  `subgraph`, and a link that is a guess becomes `-.->`. The file goes beside
  the source with the extension `.mmd`. A `-x` rule, a fact, a citation and an
  `at depth` or `where` clause have no Mermaid form: each gives the new warning
  `W0602`, which names its line. A lens with no Mermaid form gives the new error
  `E0601`.
  `horsegirl_core::mermaid::blocks` writes the blocks.
- `horsegirl mcp` serves nine tools: `fmt`, `add`, `describe`, `suggest` and
  `query` join `spec`, `check`, `fix` and `draw`. Each takes the text of a file,
  so `fmt` and `add` return the new text. `add` returns a refusal as a result,
  with `isError` false. `describe`, `suggest` and `query` return the fields that
  their `--json` or text output prints. `docs/mcp.md` states each shape, and
  `crates/horsegirl/tests/golden/tools.json` holds the schemas.
- `horsegirl query QUESTION [FILE]` answers four questions: `paths A to B`,
  `reaches X`, `from X` and `owners of S`. A path follows links, never a `-x`
  rule, and holds no thing twice. `reaches` starts each path at a thing that
  no link reaches. `owners of S` lists the owners of a story in step order. A
  question that is none of the forms exits 2 and lists them.
  `horsegirl_core::query` holds the questions and their answers.
- `horsegirl suggest [--json] [FILE]` prints one line for each lens on the
  language card: `drawn`, `needs` the facts it lacks, or `not drawn by this
  version`. `sequence` and `lanes` need a story, and the line says to add
  `story <name> { ... }`. A new `lens::Need::Story` names that fact.
- `horsegirl convert` reads a Mermaid `flowchart` or `graph` and writes
  horsegirl. A node label becomes a name, two nodes that share a label stay
  two things, a subgraph becomes a group, and a name that needs quotes gets
  them. `<-->` becomes two links, and a link label in pipes becomes the label.
  `---`, `--x` and `--o` become `->` with the new warning `W0601`, and `~~~`
  becomes no link with the same warning. A line that convert does not
  understand gives the new warning `W0600`. A file that is no flowchart gives
  the new error `E0600` and exits 1. `draw` reads a `.mmd` file, or any file
  with `--from mermaid`, through the same converter. The reader is
  `horsegirl_core::mermaid`, so the WebAssembly build can use it.
- A first line `graph TD`, `flowchart LR` or `graph` alone, with any direction
  (`TD`, `TB`, `BT`, `LR`, `RL`), is a Mermaid header. It gives `N0101` with a safe
  fix that removes the line, and no `W0107`. The same words on a later line, or in
  quotes, still name a thing.
- A `show` line takes its clauses in any order, each at most once:
  `show <lens> [of <name>] [at depth <n>] [where <field> is <value>]`. `fmt`
  writes them in that order. A clause written twice, a word that starts no
  clause and a clause with a missing part are `E0008`. A bare name on the line
  ends before a word that starts a clause the line does not have yet. The
  language card holds the line.
- `at depth <n>` draws `n` levels of things, and a group at level `n` is one
  box. `show flow at depth 1` draws each top-level group as one box. A new
  error, `E0305`, names `at depth 0`, with a suggested fix that writes 1.
- A picture draws at most 60 boxes, `lens::BUDGET`. A picture with more folds
  the largest groups into one box each until it fits, inner groups before the
  group around them, and the new note `N0300`
  names each folded group and each open group. Before, `draw` drew every box.
  `lens::draw` takes the depth as a new argument, and `lens::folds` and
  `lens::fold` say and make the folds.
- `where <field> is <value>` selects what a picture draws: the things that
  state the fact `<field>: <value>`, and the links among them. The new error
  `E0304` names a field or a value that no thing states, and lists the fields
  or the values of the file. `Show::select` holds the fact and the spans of
  the field and the value, and `lens::select` and `lens::shown` make the
  selection. `Model::keys` and `Model::values` list the facts of a file.
- `W0112` names a Mermaid arrow that horsegirl has no form for: `<->`, `<-->`,
  `-.->`, `==>`, `---`, `--x`, `--o` and `~~~`. Each reads as a link, as `-->`
  does, and the message says what to write. The suggested fix writes two links
  for `<->` and `<-->`, and `->` for `-.->` and `==>`, with a label in pipes
  after the target moved to a label. A line with no arrowhead has no fix, and
  `--x` is never a `-x` rule. `fmt` keeps these arrows as written.
- `horsegirl fmt --write FILE` replaces the file with its canonical form. It
  writes only when the text changes, and it leaves a file with an error as it
  was and exits 1. It needs a file and cannot join `--check`.
- `horsegirl describe [--json] [FILE]` reads a picture back as text: the count
  of things, groups and links, the deepest path, the busiest thing, each
  handoff between two owners, the drawn size, and the number of overlaps and
  crossings. `--json` prints one object for each picture.
  `horsegirl_core::describe` holds the read-back, and
  `horsegirl_core::overlap::crossings` counts the points two links cross at.
- `horsegirl draw --theme THEME` draws in `plain` (the default), `rosette`,
  `blueprint`, `ink`, or a theme file: a JSON object of tokens and a font.
  A theme changes the `style` element only, so no shape moves.
  `docs/theme.md` lists each theme and states the file.
- `horsegirl theme check THEME` measures a theme in both modes: text contrast
  of at least 4.5:1, and a CIEDE2000 distance of at least 10 between each
  pair of owner colours under typical vision, deuteranopia, protanopia and
  tritanopia. It prints each measure that fails and exits 1.
- The library adds `theme::Theme`, `theme::check`, `theme::contrast` and
  `svg::draw_with`, which draws in a theme.
- `horsegirl add FILE FACT` appends a fact to a file in canonical form and
  changes no byte before it. It fixes the fact first, so `A -> B -> C` adds
  `A -> B` and `B -> C`. It skips a statement that the file makes already and
  prints the line where the file states it. It exits 1, and leaves the file as
  it is, when the file or the fact has an error, or when the fact gives a key a
  second value. `horsegirl_core::add::add` is the same operation on a string.
- The npm package `horsegirl`: the core built to WebAssembly, with a typed
  API of `init`, `check`, `fix`, `draw` and `describe`. It gives the same
  bytes as the command. A call that traps throws, and the next call works.
  `scripts/wasm-package` builds and packs it, and fails
  when `horsegirl.wasm` and `index.js` pass 262,144 B after `gzip -9`. Only a
  manual release run of the owner publishes it.
- The library adds `picture::pictures`, the pictures of a file that the
  command, the MCP server and the package share, and
  `diagnostic::json_string`.
- A story keeps its links in order. `Model.stories` holds each story at the
  top level with its name, its span and its steps. A step is a link, the
  label of its line and the span of its line. A link written twice in one
  story is two steps and one link. A line with a list expands left to right,
  the sources outside and the targets inside.
- `E0012`: a story inside a story, or inside the braces of a group. It is no
  story, and its links are plain links.
- `E0013`: two stories with one name. The message names both lines.
- `W0012`: a line in a story that is not a link, such as `A { owner: X }`. It
  is no step. A fact on a thing stays a fact, and a bare `key: value` states
  nothing.
- The language card gains the line "A story holds links only, at the top
  level."

### Changed

- `describe` and the corpus gate now count a step label that lies across a
  lifeline, or shares room with an activation bar, as an overlap. In the
  library, `overlap::Kind::LabelOnLifeline` is new.
- A link label in every lens, flow included, now avoids a place where a
  level line of another link goes on from an end of the label at its height.
  Some flow labels and paths move.
- `LabelOffLink` reads the label of a step as on its link when the label
  box, grown by `LABEL_CUT` on each side, meets the link, so a label above
  its arrow or beside its loop is on it. A flow label is still on its link
  only when its centre is.
- The `desc` of each SVG holds the text of `describe`, on several lines, in
  place of the count of things, groups and links alone. The `title` stays the
  file stem.
- `W0010` is no longer given. It stays in the catalogue, and no other mistake
  takes the code.
- `horsegirl_core::layout::layout` takes `Options`: a `Direction` and a
  `Spacing`. `Options::PIXELS` gives the SVG layout, with the same positions
  as before. `Options::CELLS` ranks top to bottom on a grid of character
  cells, with every position a whole number. The px constants `NODE_GAP`,
  `BEND_GAP`, `RANK_GAP`, `GROUP_PAD`, `GROUP_TITLE` and `LABEL_CLEAR` are
  now the fields of `Spacing::PIXELS`.
- The `N0101` fix for a Mermaid label after `--` or between pipes, as in
  `A -- p --> B` and `A -->|q| C`, is a suggested fix. The safe fix changed
  the model: horsegirl reads the label as part of a name, and the fix gave
  the line a label. `fix` leaves such a line as written, and the note says
  what horsegirl reads.

### Removed

- `theme::var`. `Theme::var` gives the same value for any theme.

### Fixed

- `E0412` leaves alone two names whose one edit changes, adds, removes or
  swaps digits of any script, such as `Block0` and `Block2` or `BB0_state` and
  `BB2_state`. Its
  safe fix merged them, so `fix` on `corpus/flowcharts/0012.mmd` lost three
  blocks and drew two loops.
- An error on a line that holds a Mermaid label, in pipes or after `--`,
  has no safe fix. The fix kept the label in a name: `L -- ok --> C{Classifier}`
  became `L -- ok --> "C{Classifier}"`, and `fix` made the thing `L -- ok`.
  The error now says that the line holds a Mermaid label and names the form
  `A -> B: label`.
- `W0221` for one thing now reads "this thing ... states" and "It goes", and
  its example copies an owner that the file states. A thing with the owner
  `no owner` keeps its own lane: the things with no owner go in the lane
  `no owner stated`, and `describe` reads the handoffs between them. The
  `things` count of `describe` counts each thing once in a lanes picture.
- On `draw --to text`, the name of a group no longer lies across a line
  that enters a box of its first rank off the middle, where the layout moves
  the line clear of a label on the join of two links. A box with two links in
  and a labelled one keeps room for such a line. 10 files of the corpus of
  240 draw differently, and together they are 19 columns wider.
- The parser reads a long line in linear time when the line cannot be read
  and holds braces, as in `A @b {x} A @b {x}`, and when a link names many
  braces, as in `A -> B/{x}B/{x}`. Each `{` once read its line again: 0.6 s
  for 60 KB in a debug build, and 26 s for `A -> ` and 60 KB of `B/{x}`.
- `draw --to mermaid` writes the `participant` lines of a sequence in the
  order of the columns of the SVG, which is the order of the things in the
  file, and no longer in the order that the story first names them.
  `docs/lenses.md` states that `at depth` has no effect on a sequence and
  that `from` and `by` name a story as `of` does.
- `W0110` is off in a file whose `show` lines all pick `sequence` or `lanes`
  only for a link that is a step of a story that a line names. A link that
  is no step gets the warning again. `E0304` writes a `where` value in
  quotes when the file needs them. The `E0303` fix for a `show` line with
  no `of` names the first story that has a step. `E0303` writes the story
  names as a file writes them after `of`.
- The SVG of a fan of 400 labelled links out of one thing and 400 into another
  stays under twice the size of the same fan with no label at 12 px. The layout
  now gives each label a line of its own, and a test holds the size.
- A Mermaid line such as `A -- yes: no --> B` or `A -- x@y --> B` gives the error
  `E0011` with no fix. Before, `check --fix` wrote `"A -- yes: no" -> B`, a thing
  named after the label.
- `horsegirl convert` and `horsegirl draw` no longer write over their input
  through a hard link. `-o` now compares the device and inode of the two files
  on Unix, and exits 2 with "would overwrite". Other platforms still compare
  paths only.
- Inside a story, the safe fix for `Sensors: wind -> Hub` quotes the name, as in
  `"Sensors: wind" -> Hub`. It used to quote the value, which made a fact in
  place of a link. Outside a story the fix is as it was.
- The fix for `W0111` is suggested and no longer safe. `horsegirl fix` used to
  turn `A -> Archive?`, a firm link to a thing named `Archive?`, into a guess
  to `Archive`. That changed what the line means. Now `fix` leaves the line as
  it is, and `check` still gives `W0111` with the fix for an agent to choose.
- `horsegirl convert` reads six more kinds of Mermaid input. `A--text-->B` is
  one link with the label `text`, not two links through a thing named `text`;
  four files of `corpus/horse` change. A file may start with a byte order mark.
  `flowchart-elk` is a flowchart header. A line that fails after a link that
  wraps from the line before gives W0600 for that line alone, and the facts of
  the line before stay. `A@{` with no `}` on its line gives W0600 for that
  line, where before the lines up to the next `}` were lost. A subgraph that
  would hold itself, directly or through another, gives W0600 for its line,
  where before the file that convert wrote failed `check` with E0420.
- `horsegirl check` is fast on a file of deeply nested groups. A file of 200
  nested groups took four seconds, and takes less than a tenth of one now.
- Two pictures inline on one HTML page each draw their own arrow heads. Every
  SVG used the marker id `hg-head`, so the second picture drew the marker of the
  first, and a dark picture beside a light one had arrow heads that vanished.
  The id is now `hg-head-` and a hash of the drawn SVG, so the same input still
  gives the same bytes, and a new field of the scene does not change the id.
  The same scene in two themes gets two ids.
- `horsegirl convert` puts a node that two subgraphs name in the one whose `end`
  comes first, as Mermaid does. Before, the first subgraph to open held it, so
  an inner subgraph could lose its nodes to the one around it. It also writes
  an edge that Mermaid draws twice with the same label as one line, because
  horsegirl states a link once. Five files of `corpus/horse` change.
- A link to a group whose things other links put on both sides of the other
  end, as in `Orders -> Audit`, `Audit -> Payments` and `Audit -> Services`
  with `Services { Orders, Payments }`, ends on the top or the bottom border of
  the group box. Before, the arrow ended inside the box. A link from such a
  group starts on the border in the same way, on an upright line of its own, so
  no part of it lies on another link. Its label stays on the part of the line
  outside the box. When a label on a short upright line has no place that
  another line does not cross or that another link does not share, the tracks
  beside it stand further apart.
- The SVG of a fan of 400 labelled links out of one thing and 400 into another
  is 363,408 bytes, not 2.2 MB. A label on a line that many links share no
  longer cuts the line of each of them. A test holds the size at 400,000 bytes
  or less.
- `fmt` and the `N0101` fix keep the quotes on a name that holds a Mermaid
  arrow word such as `==>`, `---`, `~~~`, `--x` or `--o`, as in
  `"x ==> y" -> B`. Before, they removed the quotes, and check then refused
  the line with E0010. A word such as `---|q` holds an arrow too, because the
  reader ends the arrow at the `|`.
- `fmt` keeps the quotes on a name or a label that ends in `;`, as in
  `A -> "b;"`. Before, `fmt` wrote `A -> b;`, which reads as `b`.
- `horsegirl draw -o` refuses a path that names the input file in another
  spelling, such as `./shop.horse`. Before, it replaced the input.
- An arrow after a group, as in `Services { Orders } -> Postgres`, gives an E0001
  message that says a link cannot hold a group and to write the group on its own
  line. Before, the message said only that it could not read the arrow.
- A link label sits on a part of the line that only its own link uses. In
  `examples/checkout.horse`, `charge` sat on the line that
  `API gateway -> Payments` and `Orders -> Payments` share before `Payments`.
  `API gateway -> Payments` now arrives at `Payments` at its own height. The
  overlap detector reports a label on a shared line as `LabelOnSharedLine`, so
  `describe` counts it as an overlap.
- A link whose label has no part of its line of its own, because it shares the
  upright line of the other links from its thing and its arrival with other
  links into its end, takes an upright line of its own just past that shared
  line. Its label sits there. Before, the labels of `Catalog -> Event bus` and
  `Inventory -> Event bus` in a labelled `10-platform` sat on the lines of the
  other links from `Catalog` and `Inventory`. The corridor of such a link is
  wider.
- `horsegirl draw` and the MCP `draw` tool draw each `show` line, not only the
  first. The command writes `<stem>-<lens>.svg` for each line, and `-o` names a
  directory. The MCP result adds `pictures`, one entry with a `label` and an
  `svg` for each line. `svg` stays the first picture. `E0302` now names any
  `show` line that this version cannot draw.
- The N0101 fix for a Mermaid label writes the label after the target. `A -->|yes| B` and
  `A -- yes --> B` become `A -> B: yes`. Before, the fix kept `|yes| B` or `A -- yes` as the
  name of a thing. A label that holds a brace gets an E0004 error with a suggested fix and
  no safe one. A chain such as `A -->|yes| B --> C` gets no fix for E0010, so the fix cannot
  split it into a line that names `|yes| B`.
- A new error, E0011, names a Mermaid label that the fix cannot move after the target,
  as in `A -->|a| B, C`, `A -->|a| B: no` and `A -- yes, no --> B`. In 0.1.0 these lines
  got the N0101 note and a safe fix that made a thing named after the label. Now
  `horsegirl check` exits 1 on them, and they get no fix.

## [0.1.0] - 2026-11-27

### Changed

- The SVG keeps a margin of 16 px on each side. Its view box starts at
  `-16 -16` and grows by 32 in each direction, so no border touches the edge
  of the picture. The page rectangle covers the margin. The value is
  `theme::MARGIN`, and `svg::draw_with_margin` takes another size. The
  margin was 1 px before. `docs/theme.md` states it.

### Added

- The flow lens draws a link that starts or ends at a group, as in
  `API gateway -> Services`. The link meets the border of the group box and
  enters no box inside it, and the group ranks as one unit for the link.
  `horsegirl_core::layout::Graph` names each end of a link as an `End`: a
  node or a group.
- `W0110`: a link between a group and itself or a thing inside it. The flow
  lens leaves such a link out.
- `W0111`: a link or a rule that ends in a bare name with a `?` against it, as
  in `A -> Archive?`. The line states a firm link to `Archive?`. The safe fix
  adds the space and makes the link a guess. A name that the file also writes
  with its `?` elsewhere, as in `Archive? -> Store`, gives no warning. `fmt`
  and `corpus/convert.py` keep the quotes on a name that ends in `?`.
- `horsegirl mcp` serves the tools `spec`, `check`, `fix` and `draw` over MCP
  on standard input and standard output. Each tool takes the whole text of a
  file. `check`, `fix` and `draw` return `structuredContent` with an
  `outputSchema`, and a diagnostic has the shape of the `--json` line.
  `horsegirl mcp --config` prints the entry for the configuration of a client.
  `docs/mcp.md` states each shape. The tool schemas are committed in
  `crates/horsegirl/tests/golden/tools.json`, and a test holds the server to
  them for clients of `2025-11-25` and of `2026-07-28`.
- A version tag publishes static binaries for Linux and macOS on x86_64 and
  aarch64, with `SHA256SUMS` and a build attestation. `install.sh` installs
  the binary to `~/.local/bin` and refuses an archive whose checksum does not
  match.
- The first benchmark, in `bench/` and the `horsegirl-bench` crate: 100 tasks,
  each a description of a system and a checker. `horsegirl-bench run` asks a
  model through any command, and `horsegirl-bench score` scores recorded
  replies with no network. The report gives validity on the first try, after
  one `fix`, and against the checker, and the diagnostics hit most often.
  `horsegirl_core::check::fix_all` applies every safe fix as `horsegirl fix`
  does.
- `docs/quickstart.md` and `docs/reference.md`: the way to a first picture
  and the five rules, each command and each code. A test holds every
  example of both pages to a golden case.
- `horsegirl check [--json] [FILE]` prints every diagnostic of a file, as text
  or as one JSON object per line. `horsegirl fix [--json] [FILE]` applies every
  safe fix in place, changes no other byte, and prints what is left.
  `horsegirl draw [--to svg] [-o OUT] [--json] [FILE]` writes the picture
  beside the file or to `OUT`, and refuses a file with an error. Each command
  exits 0 when the file has no error, 1 when it has one, and 2 for a usage
  mistake. `horsegirl_core::diagnostic::apply_safe` makes the safe fixes.
- `horsegirl fmt` prints the errors of a file in the text form of a diagnostic.
- `E0010`: a link with a second arrow, as in `A -> B -> C`. It was `E0001`
  with no fix. The fix writes `A -> B` and `B -> C` on two lines with the same
  indent. The fix is safe when the line ends at the last name. When the line
  ends in a label, a `?` or a citation, the fix gives that end to each link and
  is suggested, because the parser cannot know which link it belongs to.
- `E0420`: a name in braces that the model does not place in their group. A
  thing in a second group names the group that holds it. A group placed
  inside itself, and a part in the braces after several names, each say why.
  Before, the model dropped the placement with no diagnostic. The suggested
  fix removes the name when the line names other things and says nothing
  else. It is never safe, because only the writer knows whether the two
  mentions mean one thing.
- `W0108`: a name that ends in `/` followed by braces that hold one bare name,
  as in `GET /users/{id}`. The parser reads a group; the warning suggests
  writing the whole text in double quotes.
- `W0109`: a label that holds an arrow, a name and a colon, as in
  `A -> B: pay -> C: ship`. The parser reads one link with a long label; the
  warning suggests writing the second link on its own line. A label with an
  arrow and no colon after it, and a label in double quotes, give no warning.
- `horsegirl fmt [--check] [FILE]` and `horsegirl_core::format::format` print a
  file in one canonical form: one statement on each line, one space around an
  arrow, the facts of a statement in the order of their keys, and quotes only
  on a name that needs them (ADR-119). Comments stay. `--check` exits 1 when
  the file would change. A file with an error has no canonical form, so `fmt`
  names each error and exits 1. A bare name that needs quotes and holds a `"`
  has no canonical form either: `fmt` names it and exits 1, and
  `horsegirl_core::format::unquotable_name` gives it.
- `horsegirl_core::syntax::parse` reads a file into a lossless tree: names,
  links with `->`, rules with `-x`, braces with parts and facts, `show` lines,
  a final `?`, a citation after `@`, and names and values in double quotes. A
  line that starts with `#` is a comment. A line that it cannot read gives one
  error with a code from `E0001` to `E0009`, and the other lines still parse.
  A `story` block parses and gives the warning `W0010`: stories arrive in v0.2.
- `horsegirl_core::diagnostic` prints a diagnostic as text, with the source
  line and a mark under the span, and as one JSON object on one line.
  `docs/diagnostics.md` states the JSON shape and lists every code. A fix has a
  confidence, `safe` or `suggested`, a description and one or more edits.
- `horsegirl_core::check::check` gives every diagnostic for a file: the
  parser's and five checks on the model. `E0412`: a name written once that is
  one edit from a name written more often, with a safe fix that writes the
  other name; when two or more such names are one edit away, the message names
  each and there is no fix. `E0412` leaves sibling names alone: names that differ only in a final number, one-letter word or version such as `v2` (`Service A`, `Service B`, `Billing v1`, `Billing v2`), and two names shorter than three characters. `W0107`: a thing that no link and no rule names. `E0500`: a link
  that breaks a `-x` rule. `N0200`: a guess. `E0300`: a `show` line with an
  unknown lens; the message lists the lenses, and a lens one edit from a known
  lens gets a safe fix.
- `horsegirl_core::svg::draw` draws a scene as one SVG document with a `title`
  and a `desc`, no script and no external resource. Each colour and the font
  is a CSS variable with a fallback. The fallbacks are the plain theme, in
  light and dark mode: twelve colour tokens (`--hg-ink`, `--hg-paper`,
  `--hg-line`, `--hg-muted`, `--hg-accent`, `--hg-accent-ink`, `--hg-c0` to
  `--hg-c3`, `--hg-s2` and `--hg-s3`) and `--hg-font`. `docs/theme.md` lists
  them. A page that holds the SVG inline sets them to restyle it, or sets
  `--hg-scheme` to `light` or `dark`. Each shape has the class of its role
  (`thing`, `group`, `link`, `label`) and one class for each fact, such as
  `owner-commerce`. When the scene names a colour fact, as the flow lens names
  `owner`, a thing with that fact also has `slot-1`, `slot-2` or `slot-3`,
  the palette slot of its value. Each label has `textLength` set to its
  measured width and `lengthAdjust="spacingAndGlyphs"`, so a face other than
  the measured one draws the label at the same width. A label with a
  character outside the metrics table has neither attribute and keeps its
  natural width.
- The parser reads habits from Mermaid and says what it changed with the note
  `N0101`. It reads `-->` as `->`, a final `;` at the end of a line, double
  quotes around a name that does not need them, and a space before the colon
  of a label. Each note carries a safe fix. A quoted name stays quoted when a
  bare name would join the next character, as in `"a-"->B`.
- `horsegirl_core::overlap::overlaps` reads a scene and gives each collision
  in it: two boxes that overlap, a link that crosses the box of a thing, a
  link that passes through a group that holds neither of its ends, a link that
  crosses the border of its own group more than once, two links with no end
  in common that lie on each other, a label on the box of another thing, a
  label across the border of a group, a link label that is not on its link,
  and two labels that overlap.
- The flow lens. `horsegirl_core::lens::FLOW` declares it as data: the
  question it answers, its dials (`x: depth`, `inside: group`,
  `colour: owner`), the facts it needs and its solver. `lens::draw` reads the
  dials, places the model with the layered layout and gives the scene.
  `docs/lenses.md` lists each lens with its dials, from the same data.
- The error `E0301`: a `show` line picks a lens that needs facts the file does
  not state. `show flow` in a file with no link gives it, because there is
  nothing to order.
- `Scene::colour` names the fact whose value picks the palette slot of a
  thing, and the scene JSON holds it as `"colour"`. The flow lens sets it to
  `owner`.

### Changed

- The flow lens keeps 11 px, not 6 px, between a link label and each end of
  its corridor. The 8 px arrow head no longer covers the end of the label.
  A corridor with no label keeps its width.
- `W0107` no longer warns about a thing inside a group that a link or a rule
  names, at any depth. The picture draws such a thing inside a box that the
  link reaches. A thing in a group that nothing names still gives `W0107`. A link that `W0110` reports does not reach the parts of its group.
- No line of a link passes through the label of another link. The layout
  puts a label where no line of another link between the same two ranks
  comes within 3 px of it, and out of the name band and the borders of the
  groups there. A label can stand on a line that its link shares with
  another link, such as the line that two links from one thing leave on, and
  the SVG backend then stops both lines at the label. The overlap detector
  reports a link across the label of another link as `LinkOnLabel`.
- A link line stops 3 px before the label of its own link and goes on after
  it, so the line no longer runs through the text. The SVG backend draws a
  link as a `<path>` in place of a `<polyline>`, with one `M` for each part
  of the line. The label keeps its place and its colour.
- Two link labels between the same two ranks no longer cover each other. A
  label that would cover another moves along its upright line, or onto a
  level line of its link, and the room between the two ranks grows when the
  label needs it. A picture with no label does not change.
- A label keeps its white space. The style rule for `.label` sets
  `white-space: pre`, so the drawn text has the width that the measure counts
  and `textLength` no longer stretches a label with leading, trailing or
  repeated spaces.
- A `{` in the label or the value of a bad line is a mark of that line, so
  the lines after it are read as their own facts. Before, `A -> B: uses
  {braces` held the rest of the file in its error. Such a `{` still opens a
  block when it closes on its line or ends the line. A `{` with a part after
  it, as in `A -> B: x { C`, is a mark, so the `}` on a later line gives
  `E0003`. A `{` in any other place of a bad line opens a block, as in
  `G@x { A` and `G@x, H { A`.
- A group that nests past 64 levels gives one `E0007`, and the parser reads
  the group to its own `}`. Each `}` after it closes the group it belongs to,
  so 70 nested groups give no `E0003`.
- The note `W0010` comes only for a story line that reads to its end. In
  `story s {} x` the line is an error, and it gives no note.
- An unclosed double quote in a citation path (`A -> B @ "src/a.rs:3`) gives
  `E0005` and no `Cite` node. A path that holds an unpaired double quote is no
  citation.
- The language card states the comment form: a line that starts with `#` is a
  comment (ADR-130). The parser reads comments as before.
- A missing name at the end of a line (`E0006`) has an empty span at the end of
  the line, and not the line break.
- `A -> B:` and `A -> B: ?` give `E0006`: a link with a colon needs a label.
  Before, the parser accepted both with no diagnostic.
- When two fixes of one parse overlap, the outer one keeps its fix and the
  inner one has none, so a tool can apply every fix of one run.
- `E0004` corrects a text in one step in more places. `Sensors: wind, B -> Hub`
  gets the quotes, as `A, Sensors: wind -> Hub` does. A value runs on past a
  comma until a fact follows, so `note: GET /users/{id}, list` gets one fix
  for the whole value. The name after an arrow gets the fix that the name
  before one gets: `A -> GET /users/{id}`.
- Braces in a name that needs quotes are characters of the name only when
  they hold one word and no space, as in `{id}`, and an arrow is on the line.
  Other braces are a group, so `G{ A, B } -> C` and
  `Services { Orders } -> Postgres` give `E0001` at the arrow. The rule holds
  for a name with a colon too: `a: b{c} -> D` gets `"a: b{c}" -> D`. On a line
  with no arrow, all braces after a name are a group, so
  `Team@x{ A }` and `Team@x {A}` get the quotes around `Team@x` only. Before,
  the fix put such a group inside the quotes and lost its parts.
- A bare name, value or label can hold a double quote, as in `x"y" -> A`.
  A text in double quotes cannot hold one. So a text that holds a double
  quote and also a character that needs quotes, as in `x"y"@z -> A` or
  `say "hi" {x}`, gives `E0004` with no fix. The message says that a text in
  double quotes cannot hold a double quote, and no longer says to add quotes.
- `horsegirl_core::text::measure` gives the width and height of a label in
  pixels, in Arial metrics, from a table bundled in the core. It gives the same
  result on Linux, macOS and in WebAssembly. A character outside the table
  measures as one em.
- `horsegirl_core::layout::layout` places the boxes and the groups of a flow
  in ranks from left to right. A link goes to a higher rank, and the link that
  closes a loop is the one that turns. Two boxes of one rank are at least
  24 px apart, and a group box holds its own boxes and no other. It takes an
  earlier picture as a seed and does not read it yet.
- The layout routes each link as a path at right angles. A path leaves the
  right side of a box, turns only between two ranks, and enters the left side
  of the next box, so it crosses no box of a thing. A link out of a group
  crosses the border of the group once. A path can still pass through a group
  that holds neither end of its link. A link from a thing to itself is a
  loop at the right side of its box. `Graph::labels` gives the size of the
  label of each link, and the layout gives the centre of each label on its
  path, with a gap between two ranks that is wide enough for the label. A
  label that would lie across the border of a group, or on the band that
  holds the name of the group, moves along its upright line to 3 px from that
  border or that band. When the line has more than one such height, the
  label takes one outside every group that holds neither end of its link.
  The paths are in `Layout::paths` and the labels in `Layout::labels`.
