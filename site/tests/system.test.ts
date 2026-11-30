import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { test } from "node:test";
import { mark } from "../lib/mark.ts";
import {
  contrast,
  primitives,
  readTokenFile,
  reference,
  resolve,
  semantic,
} from "../lib/tokens.ts";

const site = process.cwd();
const prim = primitives();
const { light, dark } = semantic();
const darkFull = new Map([...light, ...dark]);

// Every stylesheet of the site outside the token files.
function stylesheets(dir: string): string[] {
  return readdirSync(join(site, dir), { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return path === join("system", "tokens") ? [] : stylesheets(path);
    return entry.name.endsWith(".css") ? [path] : [];
  });
}
const sheets = ["app", "components", "system"].flatMap(stylesheets);
const read = (path: string) =>
  readFileSync(join(site, path), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");

test("each semantic colour names a primitive, in light and in dark", () => {
  for (const [scheme, tokens] of [
    ["light", light],
    ["dark", dark],
  ] as const) {
    for (const [name, value] of tokens) {
      if (!name.startsWith("color-")) continue;
      const target = reference(value);
      assert.ok(target && prim.has(target), `--${name} in ${scheme} is ${value}, not a primitive`);
    }
  }
});

test("the dark block redefines only tokens that light defines", () => {
  for (const name of dark.keys()) assert.ok(light.has(name), `--${name} is dark only`);
});

test("no stylesheet outside the tokens holds a raw colour or a primitive colour", () => {
  assert.ok(sheets.length > 5, `found only ${sheets.length} stylesheets`);
  const named =
    /:\s*[^;]*\b(white|black|red|green|blue|pink|gray|grey|orange|yellow|purple)\b(?![-\w])/;
  for (const sheet of sheets) {
    const css = read(sheet);
    assert.doesNotMatch(css, /#[0-9a-f]{3,8}\b/i, `${sheet} holds a hex colour`);
    assert.doesNotMatch(css, /\b(rgb|hsl|oklch)a?\(/i, `${sheet} holds a colour function`);
    assert.doesNotMatch(css, named, `${sheet} names a colour`);
    assert.doesNotMatch(
      css,
      /var\(--(pink|gray|green|amber|red|blue)-\d+/,
      `${sheet} reads a primitive colour`,
    );
  }
});

test("no page or pattern sets a font size, a family or a colour outside the tokens", () => {
  const own = /(?:^|[;{\s])(font-size|font-family|color)\s*:\s*([^;]+);/g;
  for (const sheet of sheets) {
    // An @font-face names the family it defines, which is not a use of one.
    const css = read(sheet).replace(/@font-face\s*{[^}]*}/g, "");
    for (const [, property, value] of css.matchAll(own)) {
      assert.match(
        (value as string).trim(),
        /^(var\(--[\w-]+\)|inherit|transparent|clamp\(var\(--[\w-]+\), \d+vw, var\(--[\w-]+\)\))$/,
        `${sheet}: ${property}: ${value}`,
      );
    }
  }
});

// The pairs that carry text or mark a control, on every surface they meet.
const text: [string, string[]][] = [
  ["color-text", ["color-bg", "color-surface", "color-surface-muted", "color-code-bg"]],
  ["color-text-muted", ["color-bg", "color-surface", "color-surface-muted", "color-code-bg"]],
  ["color-accent-text", ["color-bg", "color-surface", "color-accent-subtle"]],
  ["color-on-accent", ["color-accent", "color-accent-hover"]],
  ["color-danger", ["color-surface", "color-danger-subtle", "color-code-bg"]],
  ["color-warning", ["color-surface", "color-warning-subtle", "color-code-bg"]],
  ["color-success", ["color-surface", "color-success-subtle", "color-code-bg"]],
  ["color-code-keyword", ["color-code-bg"]],
  ["color-code-key", ["color-code-bg"]],
  ["color-code-arrow", ["color-code-bg"]],
  ["color-code-quiet", ["color-code-bg"]],
  ["color-code-text", ["color-code-bg"]],
];
const edges: [string, string[]][] = [
  ["color-border-control", ["color-bg", "color-surface", "color-surface-muted"]],
  ["color-focus", ["color-bg", "color-surface", "color-surface-muted", "color-code-bg"]],
  ["color-accent", ["color-bg", "color-surface"]],
];

for (const [scheme, tokens] of [
  ["light", light],
  ["dark", darkFull],
] as const) {
  const hex = (name: string) => resolve(`var(--${name})`, tokens, prim);
  test(`text reaches 4.5:1 and edges 3:1 in ${scheme}`, () => {
    for (const [pairs, least] of [
      [text, 4.5],
      [edges, 3],
    ] as const) {
      for (const [fg, grounds] of pairs) {
        for (const bg of grounds) {
          const ratio = contrast(hex(fg), hex(bg));
          assert.ok(ratio >= least, `--${fg} on --${bg} in ${scheme}: ${ratio.toFixed(2)}:1`);
        }
      }
    }
  });
}

test("the families are Inter and JetBrains Mono, served from the site with their licences", () => {
  const base = readFileSync(join(site, "system", "base.css"), "utf8");
  const stacks = readTokenFile("primitives");
  for (const [family, licence] of [
    ["Inter", "inter"],
    ["JetBrains Mono", "jetbrains-mono"],
  ] as const) {
    assert.match(stacks, new RegExp(`--font-\\w+: "${family}"`), `no stack starts with ${family}`);
    const face = base.match(
      new RegExp(`@font-face\\s*{[^}]*font-family:\\s*"${family}"[^}]*url\\("([^"]+)"\\)`),
    );
    assert.ok(face, `no @font-face for ${family}`);
    assert.ok(existsSync(join(site, "system", face[1] as string)), `${face[1]} is missing`);
    assert.ok(existsSync(join(site, "public", "licenses", `${licence}-OFL.txt`)), licence);
  }
  assert.doesNotMatch(base, /url\(\s*["']?(https?:)?\/\//, "a face loads from another origin");
  const all = sheets.map(read).join("\n") + stacks;
  assert.doesNotMatch(all, /Bricolage|Instrument Sans/, "an old family is still named");
});

test("the favicon draws the same mark as the header", () => {
  const icon = readFileSync(join(site, "app", "icon.svg"), "utf8");
  assert.match(icon, new RegExp(`viewBox="${mark.viewBox}"`));
  for (const points of mark.tails) assert.ok(icon.includes(`points="${points}"`), points);
  assert.ok(icon.includes(`d="${mark.links}"`), "the links differ");
  for (const c of [mark.disc, mark.ring, ...mark.nodes]) {
    assert.ok(icon.includes(`cx="${c.cx}" cy="${c.cy}" r="${c.r}"`), JSON.stringify(c));
  }
});

test("the stylesheets list covers each module the pages import", () => {
  const listed = new Set(sheets.map((s) => relative(".", s)));
  for (const want of ["app/home.module.css", "components/playground.module.css"]) {
    assert.ok(listed.has(want), `${want} is not checked`);
  }
});
