// The typed API of the npm package horsegirl, over horsegirl.wasm.
// index.d.ts states the types. crates/horsegirl-wasm/src/lib.rs states the
// interface of the module: an input buffer, a command, an output buffer.

const encoder = new TextEncoder();
const decoder = new TextDecoder();

let exports = null;

/** Loads horsegirl.wasm. Call it once, before any other function. */
export async function init(wasm = new URL("./horsegirl.wasm", import.meta.url)) {
  if (exports) return;
  exports = (await instantiate(wasm)).exports;
}

async function instantiate(wasm) {
  if (wasm instanceof WebAssembly.Module) return WebAssembly.instantiate(wasm, {});
  if (wasm instanceof ArrayBuffer || ArrayBuffer.isView(wasm)) {
    return (await WebAssembly.instantiate(wasm, {})).instance;
  }
  if (typeof Response !== "undefined" && wasm instanceof Response) {
    return (await WebAssembly.instantiateStreaming(wasm, {})).instance;
  }
  const url = wasm instanceof URL ? wasm : new URL(String(wasm));
  // Node's fetch reads no file: URL, so Node reads the file itself.
  if (url.protocol === "file:") {
    const { readFile } = await import("node:fs/promises");
    return (await WebAssembly.instantiate(await readFile(url), {})).instance;
  }
  return (await WebAssembly.instantiateStreaming(fetch(url), {})).instance;
}

// Writes the strings one after the other into the input buffer and runs
// `command` with the byte length of each string but the last.
function call(command, strings) {
  if (!exports) throw new Error("horsegirl: call and await init() before any other function");
  const bytes = strings.map((s) => encoder.encode(s));
  const total = bytes.reduce((sum, b) => sum + b.length, 0);
  let at = exports.input(total);
  for (const b of bytes) {
    // input() can grow the memory, which detaches an older view of it.
    new Uint8Array(exports.memory.buffer, at, b.length).set(b);
    at += b.length;
  }
  const length = exports[command](...bytes.slice(0, -1).map((b) => b.length));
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

/** The pictures of `source`, one SVG for each `show` line. */
export function draw(source, options) {
  return pictures("draw", source, options);
}

/** What each picture of `source` shows, and its faults. */
export function describe(source, options) {
  return pictures("describe", source, options);
}
