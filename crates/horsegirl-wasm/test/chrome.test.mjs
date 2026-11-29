// The packed package in headless Chrome: a page imports it by name, draws
// examples/checkout.horse and writes the SHA-256 of the SVG into the page.
// Then it makes the module trap and checks that the next call works.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { accessSync, constants, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { delimiter, extname, join, normalize } from "node:path";
import { test } from "node:test";
import { consumer, horsegirl, root, sha256 } from "./setup.mjs";

// Chrome is optional outside CI, as every optional tool of scripts/task is.
function findChrome() {
  if (process.env.CHROME) return process.env.CHROME;
  const names = ["google-chrome-stable", "google-chrome", "chromium", "chromium-browser"];
  for (const dir of (process.env.PATH ?? "").split(delimiter)) {
    for (const name of names) {
      try {
        accessSync(join(dir, name), constants.X_OK);
        return join(dir, name);
      } catch {}
    }
  }
  if (process.env.CI) throw new Error("Chrome is required in CI; set CHROME to its path");
  return null;
}

const chrome = findChrome();

const page = `<!doctype html>
<meta charset="utf-8">
<script type="importmap">{"imports":{"horsegirl":"/node_modules/horsegirl/index.js"}}</script>
<pre id="out">pending</pre>
<script type="module">
import { init, check, draw } from "horsegirl";
const out = document.getElementById("out");
try {
  await init();
  const source = await (await fetch("/checkout.horse")).text();
  const { pictures } = draw(source, { title: "checkout" });
  const bytes = new TextEncoder().encode(pictures[0].svg);
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
  const hex = Array.from(digest, (b) => b.toString(16).padStart(2, "0")).join("");
  let trap = "none";
  try {
    check("A -> \\n".repeat(100000));
  } catch (error) {
    trap = error.cause.constructor.name;
  }
  out.textContent = "sha256:" + hex + " trap:" + trap + " after:" + JSON.stringify(check("A -> B\\n"));
} catch (error) {
  out.textContent = "error:" + error;
}
</script>
`;

const types = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".wasm": "application/wasm",
  ".horse": "text/plain",
};

// Serves the scratch project, the page and the example on a free port.
async function serve(dir) {
  writeFileSync(join(dir, "index.html"), page);
  const files = { "/checkout.horse": join(root, "examples/checkout.horse") };
  const server = createServer((req, res) => {
    const path = normalize(new URL(req.url, "http://localhost").pathname);
    const file = files[path] ?? join(dir, path === "/" ? "index.html" : path);
    try {
      const body = readFileSync(file);
      res
        .writeHead(200, { "content-type": types[extname(file)] ?? "application/octet-stream" })
        .end(body);
    } catch {
      res.writeHead(404).end();
    }
  });
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  return { url: `http://127.0.0.1:${server.address().port}/`, close: () => server.close() };
}

// Loads `url` in headless Chrome and returns the page after its scripts ran.
function dumpDom(url) {
  const profile = mkdtempSync(join(root, "target/npm/chrome-"));
  // --no-sandbox: the runner's AppArmor policy blocks Chrome's sandbox, and
  // the browser loads only the page this test wrote.
  const args = [
    "--headless=new",
    "--no-sandbox",
    "--disable-gpu",
    // 16 MiB of memory for the module, so that a source of 600 kB traps.
    "--js-flags=--wasm-max-mem-pages=256",
    "--no-first-run",
    `--user-data-dir=${profile}`,
    "--virtual-time-budget=30000",
    "--dump-dom",
    url,
  ];
  return new Promise((done, fail) => {
    const proc = spawn(chrome, args);
    let stdout = "";
    let stderr = "";
    proc.stdout.on("data", (chunk) => {
      stdout += chunk;
    });
    proc.stderr.on("data", (chunk) => {
      stderr += chunk;
    });
    proc.on("error", fail);
    proc.on("exit", (code) => {
      rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
      if (code === 0) done(stdout);
      else fail(new Error(`Chrome exited with ${code}:\n${stderr}`));
    });
  });
}

test("headless Chrome draws examples/checkout.horse as the command does, and recovers from a trap", {
  skip: chrome ? false : "Chrome not found; CI runs this test",
  timeout: 120_000,
}, async () => {
  const native = horsegirl(["draw", "-o", "-", "examples/checkout.horse"]);
  assert.equal(native.status, 0, native.stderr);
  const server = await serve(consumer("chrome"));
  try {
    const dom = await dumpDom(server.url);
    const found = dom.match(/<pre id="out">([^<]*)<\/pre>/);
    assert.ok(found, dom);
    assert.equal(found[1], `sha256:${sha256(native.stdout)} trap:RuntimeError after:[]`);
  } finally {
    server.close();
  }
});
