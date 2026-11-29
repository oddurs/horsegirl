// `horsegirl draw --to mermaid` writes text that Mermaid itself parses. The
// pinned mermaid package is a dev dependency of the site, for this test only.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { test } from "node:test";
import { binaryPath, root } from "../lib/gallery.ts";

// Mermaid cleans each label with DOMPurify, which needs a browser DOM, and
// Node has none. A parse checks the syntax, not the cleaned text, so the test
// gives the module instance that mermaid imports a cleaner that keeps the
// text as it is. The path is the one mermaid resolves, so it is the same
// instance.
const fromMermaid = createRequire(import.meta.resolve("mermaid"));
const purify = fromMermaid.resolve("dompurify").replace(/purify\.cjs\.js$/, "purify.es.mjs");
const { default: DOMPurify } = await import(purify);
DOMPurify.addHook = () => {};
DOMPurify.removeHook = () => {};
DOMPurify.sanitize = (text: unknown) => String(text);
const { default: mermaid } = await import("mermaid");

function toMermaid(args: string[], input = ""): string {
  return execFileSync(binaryPath(), ["draw", "--to", "mermaid", "-o", "-", ...args], {
    encoding: "utf8",
    input,
    stdio: ["pipe", "pipe", "pipe"],
  });
}

test("the reference file passes mermaid.parse as a flowchart", async () => {
  const text = toMermaid([join(root, "examples", "checkout.horse")]);
  assert.match(text, /^flowchart LR\n/);
  assert.deepEqual(await mermaid.parse(text), { diagramType: "flowchart-v2", config: {} });
});

test("the story of the reference file passes mermaid.parse as a sequence", async () => {
  const source = readFileSync(join(root, "examples", "checkout.horse"), "utf8");
  const text = toMermaid([], source.replace("show flow", "show sequence of checkout"));
  assert.match(text, /^sequenceDiagram\n/);
  const parsed = await mermaid.parse(text);
  assert.equal(parsed?.diagramType, "sequence");
});

test("every file of corpus/horse passes mermaid.parse", async () => {
  const dir = join(root, "corpus", "horse");
  const files = readdirSync(dir).filter((name) => name.endsWith(".horse"));
  assert.equal(files.length, 239);
  for (const file of files.sort()) {
    const text = toMermaid([join(dir, file)]);
    await assert.doesNotReject(mermaid.parse(text), file);
  }
});

test("a parse error is caught", async () => {
  await assert.rejects(mermaid.parse("flowchart LR\n  n1 -->\n"));
});
