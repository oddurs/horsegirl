// The typed API of the npm package horsegirl, over horsegirl.wasm.
// index.d.ts states the types. crates/horsegirl-wasm/src/lib.rs states the
// interface of the module: an input buffer, a command, an output buffer.

const encoder = new TextEncoder();
const decoder = new TextDecoder();

// The compiled module is kept so that a new instance can replace one that
// trapped.
let module = null;
let exports = null;

/** Loads horsegirl.wasm. Call it once, before any other function. */
export async function init(wasm = new URL("./horsegirl.wasm", import.meta.url)) {
  if (exports) return;
  module = await compile(wasm);
  exports = (await WebAssembly.instantiate(module, {})).exports;
}

async function compile(wasm) {
  if (wasm instanceof WebAssembly.Module) return wasm;
  if (wasm instanceof ArrayBuffer || ArrayBuffer.isView(wasm)) return WebAssembly.compile(wasm);
  if (typeof Response !== "undefined" && wasm instanceof Response) {
    return WebAssembly.compileStreaming(wasm);
  }
  const url = wasm instanceof URL ? wasm : new URL(String(wasm));
  // Node's fetch reads no file: URL, so Node reads the file itself.
  if (url.protocol === "file:") {
    const { readFile } = await import("node:fs/promises");
    return WebAssembly.compile(await readFile(url));
  }
  return WebAssembly.compileStreaming(fetch(url));
}

// Writes the strings one after the other into the input buffer and runs
// `command` with the byte length of each string but the last.
function call(command, strings) {
  if (!exports) throw new Error("horsegirl: call and await init() before any other function");
  const bytes = strings.map((s) => encoder.encode(s));
  const total = bytes.reduce((sum, b) => sum + b.length, 0);
  let length;
  try {
    let at = exports.input(total);
    for (const b of bytes) {
      // input() can grow the memory, which detaches an older view of it.
      new Uint8Array(exports.memory.buffer, at, b.length).set(b);
      at += b.length;
    }
    length = exports[command](...bytes.slice(0, -1).map((b) => b.length));
  } catch (error) {
    // A trap stops the module in the middle of a call. A buffer stays
    // borrowed and the allocator can be half way through a change, so every
    // later call to that instance traps too. A new instance has new memory.
    exports = new WebAssembly.Instance(module, {}).exports;
    throw new Error(
      `horsegirl: ${command} stopped with ${error}. The source can need more memory than ` +
        "WebAssembly gives. The module is loaded again, so the next call works.",
      { cause: error },
    );
  }
  const answer = new Uint8Array(exports.memory.buffer, exports.output(), length);
  return JSON.parse(decoder.decode(answer));
}

/** Every diagnostic of `source`, as `horsegirl check --json` gives them. */
export function check(source) {
  return call("check", [source]);
}

/** `source` with every safe fix applied, and the diagnostics that are left. */
export function fix(source) {
  return call("fix", [source]);
}

function pictures(command, source, { title = "diagram", theme = "plain" } = {}) {
  const answer = call(command, [title, theme, source]);
  if (answer.error) throw new Error(`horsegirl: ${answer.error}`);
  return answer;
}

/** The pictures of `source`, one SVG for each `show` line, or one text with `format: "text"`. */
export function draw(source, options = {}) {
  if (options.format === undefined || options.format === "svg") {
    return pictures("draw", source, options);
  }
  if (options.format !== "text") {
    throw new Error(
      `horsegirl: \`${options.format}\` is not a format. The formats are: svg, text.`,
    );
  }
  // The width goes in as digits, so call() keeps one shape for every command.
  const { chars = "ascii", width = 100 } = options;
  const answer = call("text_picture", [chars, String(width), source]);
  if (answer.error) throw new Error(`horsegirl: ${answer.error}`);
  return answer;
}

/** What each picture of `source` shows, and its faults. */
export function describe(source, options) {
  return pictures("describe", source, options);
}

/**
 * The pictures of `draw` in SVG, each laid out from the places of the last
 * picture of `redraw` with its label. A thing moves only where a change needs
 * the room. The module keeps the places until `forget()`.
 */
export function redraw(source, options) {
  return pictures("redraw", source, options);
}

/** Drops the places that `redraw` keeps, so that the next one starts anew. */
export function forget() {
  exports?.forget();
}
