# horsegirl

An agent-first diagram language: state the facts once, choose a lens.

This package is the horsegirl core, built to WebAssembly. It checks, fixes,
draws and describes a horsegirl file in a browser or in Node, and gives the
same bytes as the `horsegirl` command. The module imports nothing: no file, no
network and no clock.

```js
import { init, check, fix, draw, describe } from "horsegirl";

await init();
const { diagnostics, pictures } = draw("Web app -> API\nAPI -> Postgres\n", { title: "checkout" });
console.log(pictures[0].svg);
```

- `init(wasm?)` loads `horsegirl.wasm`. Await it once, before any other
  function. By default it loads the file beside the module. Pass a URL, the
  bytes, a `Response` or a `WebAssembly.Module` to load it from elsewhere.
- `check(source)` gives every diagnostic: its code, its place, what to do next
  and, where one exists, the exact fix.
- `fix(source)` applies every safe fix and gives `{ text, applied, diagnostics }`.
- `draw(source, { title, theme })` gives `{ diagnostics, pictures }`, with one
  `{ label, svg }` for each `show` line. A source with an error has no picture.
- `draw(source, { format: "text", chars, width })` gives `{ diagnostics, pictures }`
  with one `{ label, text }` for each `show` line: the flow drawn on character
  cells, the same bytes as `horsegirl draw --to text`. `chars` is `ascii` (the
  default) or `boxes`. `width` is the most columns, 100 by default. A picture
  wider than `width` gives `E0306` in `diagnostics` and no picture.
- `redraw(source, { title, theme })` is `draw` for a source that changes while
  a person types. Each picture starts from the places of the last one, so a
  thing moves only where the change needs the room. The places have these
  limits:
  - A picture does not shrink when you delete things. `forget()` drops the
    places, and the next call draws anew.
  - One store serves the whole module. Two editors on one page share it, and it
    matches places by the label of a picture. Call `forget()` when the source
    becomes another file.
  - A trap drops the places with the instance.
- `describe(source, { title, theme })` gives the read-back of each picture as
  an object and as text.

A call throws an `Error` that starts with `horsegirl:` when the module traps,
for example when a source needs more memory than WebAssembly gives. The error
keeps the trap as its `cause`. The package then makes a new instance of the
module, so the next call works.

The themes are `plain` (the default), `rosette`, `blueprint` and `ink`.

The language, the diagnostics and the command line are documented at
<https://github.com/oddurs/horsegirl>. Licensed under MIT or Apache-2.0, at
your option.
