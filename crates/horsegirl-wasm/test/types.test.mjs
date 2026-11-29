// index.d.ts, as a TypeScript user of the packed package sees it. The site
// already installs TypeScript, so this test borrows its compiler.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { consumer, root } from "./setup.mjs";

const tsc = join(root, "site/node_modules/.bin/tsc");
if (!existsSync(tsc) && process.env.CI) throw new Error(`TypeScript is required in CI at ${tsc}`);

const use = `import { init, check, fix, draw, describe, type Diagnostic, type ThemeName } from "horsegirl";
await init();
const diagnostics: Diagnostic[] = check("A -> B\\n");
const text: string = fix("A\\n").text;
const theme: ThemeName = "ink";
const svg: string = draw("A -> B\\n", { title: "x", theme }).pictures[0].svg;
const things: number = describe("A -> B\\n").pictures[0].description.things;
const art: string = draw("A -> B\\n", { format: "text", chars: "boxes", width: 80 }).pictures[0].text;
// @ts-expect-error A text picture has no svg.
draw("A -> B\\n", { format: "text" }).pictures[0].svg;
// @ts-expect-error A theme is one of the four names.
draw("A\\n", { theme: "neon" });
// @ts-expect-error check takes the source, not a path.
check(new URL("file:///a.horse"));
console.log(diagnostics, text, svg, things, art);
`;

const config = {
  compilerOptions: {
    strict: true,
    module: "nodenext",
    moduleResolution: "nodenext",
    target: "es2022",
    lib: ["es2022", "dom"],
    noEmit: true,
  },
  files: ["use.ts"],
};

test("index.d.ts types the API, strictly", {
  skip: existsSync(tsc) ? false : "TypeScript of the site not installed; CI runs this test",
}, () => {
  const dir = consumer("types");
  writeFileSync(join(dir, "use.ts"), use);
  writeFileSync(join(dir, "tsconfig.json"), JSON.stringify(config));
  const run = spawnSync(tsc, ["-p", dir], { encoding: "utf8" });
  assert.equal(run.status, 0, run.stdout + run.stderr);
});
