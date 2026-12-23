// The packed package, in Node, against the native command.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { before, test } from "node:test";
import { pathToFileURL } from "node:url";
import { consumer, horsegirl, load, root, sha256 } from "./setup.mjs";

let hg;
let dir;

before(async () => {
  dir = consumer("node");
  hg = await load(dir);
  await hg.init();
});

const checkout = "examples/checkout.horse";
const read = (path) => readFileSync(join(root, path), "utf8");

test("the packed tarball draws examples/checkout.horse as the command does", () => {
  const native = horsegirl(["draw", "-o", "-", checkout]);
  assert.equal(native.status, 0, native.stderr);
  const { diagnostics, pictures } = hg.draw(read(checkout), { title: "checkout" });
  assert.deepEqual(
    diagnostics.filter((d) => d.severity === "error"),
    [],
  );
  assert.equal(pictures.length, 1);
  assert.equal(pictures[0].label, "flow");
  assert.match(pictures[0].svg, /^<svg /);
  assert.equal(sha256(pictures[0].svg), sha256(native.stdout));
});

test("the packed tarball draws examples/checkout.horse as text as the command does", () => {
  for (const chars of ["ascii", "boxes"]) {
    const native = horsegirl(["draw", "--to", "text", "--chars", chars, "-o", "-", checkout]);
    assert.equal(native.status, 0, native.stderr);
    const { diagnostics, pictures } = hg.draw(read(checkout), { format: "text", chars });
    assert.deepEqual(diagnostics, []);
    assert.equal(pictures.length, 1);
    assert.equal(pictures[0].label, "flow");
    assert.ok(pictures[0].text.length > 0);
    assert.equal(pictures[0].text, native.stdout, chars);
  }
  // The defaults are the command's: ascii, 100 columns.
  const native = horsegirl(["draw", "--to", "text", "-o", "-", checkout]);
  assert.equal(hg.draw(read(checkout), { format: "text" }).pictures[0].text, native.stdout);
});

test("a text picture wider than its width gives E0306 and no picture, as the command does", () => {
  const native = horsegirl(["draw", "--to", "text", "--width", "30", "-o", "-", checkout]);
  assert.equal(native.status, 1);
  const { diagnostics, pictures } = hg.draw(read(checkout), { format: "text", width: 30 });
  assert.deepEqual(pictures, []);
  assert.deepEqual(
    diagnostics.map((d) => d.code),
    ["E0306"],
  );
  assert.match(diagnostics[0].message, /columns wide, and the limit is 30/);
  assert.ok(native.stderr.includes(diagnostics[0].message), native.stderr);
});

test("draw refuses a format, a character set or a width it does not know", () => {
  assert.throws(() => hg.draw("A -> B\n", { format: "png" }), /horsegirl: `png` is not a format/);
  assert.throws(() => hg.draw("A -> B\n", { format: "text", chars: "dots" }), /`dots`/);
  assert.throws(() => hg.draw("A -> B\n", { format: "text", width: 0 }), /`0`/);
});

test("every corpus file gives the SVG of the command, or no picture when the command gives none", () => {
  const dir = "corpus/horse";
  const files = readdirSync(join(root, dir)).filter((name) => name.endsWith(".horse"));
  assert.ok(files.length > 200, `only ${files.length} corpus files`);
  let drawn = 0;
  for (const name of files) {
    const path = `${dir}/${name}`;
    const native = horsegirl(["draw", "-o", "-", path]);
    const { diagnostics, pictures } = hg.draw(read(path), { title: basename(name, ".horse") });
    if (native.status === 0) {
      assert.equal(pictures.length, 1, path);
      assert.equal(sha256(pictures[0].svg), sha256(native.stdout), path);
      drawn += 1;
    } else {
      assert.equal(native.status, 1, `${path}: ${native.stderr}`);
      assert.deepEqual(pictures, [], path);
      assert.ok(
        diagnostics.some((d) => d.severity === "error"),
        path,
      );
    }
  }
  // Most of the corpus draws, so the equality above is not vacuous.
  assert.ok(drawn > 200, `only ${drawn} of ${files.length} corpus files drew`);
});

test("check gives the JSON lines of check --json", () => {
  for (const path of [checkout, "corpus/horse/0142.horse"]) {
    const native = horsegirl(["check", "--json", path]);
    const lines = hg.check(read(path)).map((d) => `${JSON.stringify(d)}\n`);
    assert.equal(lines.join(""), native.stdout, path);
  }
});

test("the package reads no table: a load line is E0800 or E0801, and a thickness has no number", () => {
  const found = hg.check("load data/calls.csv\nA -> B\nshow flow { thickness: calls }\n");
  assert.deepEqual(
    found.map((d) => d.code),
    ["E0800", "W0801"],
  );
  assert.match(found[0].message, /and this host reads no files\./);
  assert.match(found[1].message, /^No link states a number for `calls`/);
  const outside = hg.check("load ../calls.csv\nA -> B\n");
  assert.deepEqual(
    outside.map((d) => d.code),
    ["E0801"],
  );
});

// The package reads no table, so the core leaves out the float reader. The
// seams lens counts the links of each line in a whole number, and the line
// must still be as wide as the command draws it.
test("the packed tarball draws seams with the line widths of the command", () => {
  const source = read(checkout).replace("show flow", "show seams by owner");
  const path = join(dir, "seams.horse");
  writeFileSync(path, source);
  const native = horsegirl(["draw", "-o", "-", path]);
  assert.equal(native.status, 0, native.stderr);
  const { diagnostics, pictures } = hg.draw(source, { title: "seams" });
  assert.deepEqual(
    diagnostics.filter((d) => d.severity === "error"),
    [],
  );
  const widths = (svg) => [...svg.matchAll(/stroke-width="([^"]+)"/g)].map((m) => m[1]);
  assert.deepEqual(widths(pictures[0].svg), ["6", "6", "3", "3", "3", "3"]);
  assert.equal(sha256(pictures[0].svg), sha256(native.stdout));
});

test("fix applies the safe fixes as fix does", () => {
  const source = "Web app -> API@v2\n";
  const native = horsegirl(["fix", "--json"], source);
  const fixed = hg.fix(source);
  assert.equal(fixed.text, native.stdout);
  assert.equal(fixed.applied, 1);
  assert.equal(fixed.diagnostics.map((d) => `${JSON.stringify(d)}\n`).join(""), native.stderr);
});

test("describe gives the read-back of describe and describe --json", () => {
  const source = read(checkout);
  const [picture] = hg.describe(source).pictures;
  const json = horsegirl(["describe", "--json", checkout]).stdout;
  assert.equal(
    `{"picture":"${picture.label}",${JSON.stringify(picture.description).slice(1)}\n`,
    json,
  );
  assert.equal(`${picture.text}\n`, horsegirl(["describe", checkout]).stdout);
});

test("a theme gives the SVG of draw --theme", () => {
  const native = horsegirl(["draw", "--theme", "ink", "-o", "-", checkout]);
  const [picture] = hg.draw(read(checkout), { title: "checkout", theme: "ink" }).pictures;
  assert.equal(sha256(picture.svg), sha256(native.stdout));
});

test("an unknown theme throws and names the themes", () => {
  assert.throws(
    () => hg.draw("A -> B\n", { theme: "neon" }),
    /`neon` is not a theme\. The themes are: plain, rosette, blueprint, ink\./,
  );
});

test("a source larger than the first memory grows the memory and still draws", () => {
  const comments = "# a comment that makes the source large\n".repeat(100_000);
  const memory = hg.draw("A -> B\n").pictures[0].svg;
  const { pictures } = hg.draw(`${comments}A -> B\n`);
  assert.ok(comments.length >= 4_000_000);
  assert.equal(pictures[0].svg, memory);
});

test("redraw keeps the places of its last picture until forget", () => {
  const before = read(checkout);
  const after = `${before}Events -> Web app\nPayments -> Mobile app\n`;
  const svg = (answer) => answer.pictures[0].svg;
  hg.forget();
  assert.equal(svg(hg.redraw(before)), svg(hg.draw(before)));
  assert.notEqual(svg(hg.redraw(after)), svg(hg.draw(after)));
  hg.forget();
  assert.equal(svg(hg.redraw(after)), svg(hg.draw(after)));
});

test("a call that traps throws, and the next call works", () => {
  // V8 caps the memory of the module at 16 MiB, so a source of 600 kB runs
  // out of memory in a few milliseconds instead of at 2 GiB.
  const script = `
    const hg = await import(${JSON.stringify(pathToFileURL(join(dir, "api.mjs")).href)});
    await hg.init();
    try {
      hg.check("A -> \\n".repeat(100000));
      console.log("no trap");
    } catch (error) {
      console.log(error.message);
      console.log(error.cause.constructor.name);
    }
    console.log(JSON.stringify(hg.check("A -> B\\n")));
    console.log(hg.draw("A -> B\\n").pictures.length);
  `;
  const run = spawnSync(
    process.execPath,
    ["--wasm-max-mem-pages=256", "--input-type=module", "--eval", script],
    { encoding: "utf8" },
  );
  assert.equal(run.status, 0, run.stderr);
  const [message, cause, checked, drawn] = run.stdout.trim().split("\n");
  assert.match(message, /^horsegirl: check stopped with RuntimeError: unreachable\. /);
  assert.match(message, /The module is loaded again, so the next call works\.$/);
  assert.equal(cause, "RuntimeError");
  assert.equal(checked, "[]");
  assert.equal(drawn, "1");
});
