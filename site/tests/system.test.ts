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

// Every TypeScript source of the site that renders: pages, patterns, the system.
function sources(dir: string): string[] {
  return readdirSync(join(site, dir), { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return sources(path);
    return /\.tsx?$/.test(entry.name) ? [path] : [];
  });
}
const code = ["app", "components", "system"].flatMap(sources);

// The hues of the primitive palette, read from the file, so a new ramp is
// covered the day it is added.
const hues = [
  ...new Set(
    [...prim]
      .filter(([, value]) => value.startsWith("#"))
      .flatMap(([name]) => name.match(/^([a-z]+)-\d+$/)?.[1] ?? []),
  ),
];
const primitiveColour = new RegExp(`--(${hues.join("|")})-\\d+`);

// The CSS named colours, less transparent and currentColor.
const named = new RegExp(
  `(?<![-\\w])(${"aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue blueviolet brown burlywood cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson cyan darkblue darkcyan darkgoldenrod darkgray darkgreen darkgrey darkkhaki darkmagenta darkolivegreen darkorange darkorchid darkred darksalmon darkseagreen darkslateblue darkslategray darkslategrey darkturquoise darkviolet deeppink deepskyblue dimgray dimgrey dodgerblue firebrick floralwhite forestgreen fuchsia gainsboro ghostwhite gold goldenrod gray green greenyellow grey honeydew hotpink indianred indigo ivory khaki lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral lightcyan lightgoldenrodyellow lightgray lightgreen lightgrey lightpink lightsalmon lightseagreen lightskyblue lightslategray lightslategrey lightsteelblue lightyellow lime limegreen linen magenta maroon mediumaquamarine mediumblue mediumorchid mediumpurple mediumseagreen mediumslateblue mediumspringgreen mediumturquoise mediumvioletred midnightblue mintcream mistyrose moccasin navajowhite navy oldlace olive olivedrab orange orangered orchid palegoldenrod palegreen paleturquoise palevioletred papayawhip peachpuff peru pink plum powderblue purple rebeccapurple red rosybrown royalblue saddlebrown salmon sandybrown seagreen seashell sienna silver skyblue slateblue slategray slategrey snow springgreen steelblue tan teal thistle tomato turquoise violet wheat white whitesmoke yellow yellowgreen".split(" ").join("|")})(?![-\\w])`,
  "i",
);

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
  for (const sheet of sheets) {
    const css = read(sheet);
    // Only declarations: a selector or a class name may say "pink".
    const values = [...css.matchAll(/:\s*([^;{}]+);/g)].map((m) => m[1]).join("\n");
    assert.doesNotMatch(css, /#[0-9a-f]{3,8}\b/i, `${sheet} holds a hex colour`);
    assert.doesNotMatch(
      css,
      /\b(rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(/i,
      `${sheet} holds a colour function`,
    );
    assert.doesNotMatch(values, named, `${sheet} names a colour`);
    assert.doesNotMatch(css, primitiveColour, `${sheet} reads a primitive colour`);
  }
});

test("no source sets a raw colour or reads a primitive colour by name", () => {
  assert.ok(code.length > 10, `found only ${code.length} sources`);
  for (const file of code) {
    const text = readFileSync(join(site, file), "utf8");
    assert.doesNotMatch(text, /(?<![\w&])#[0-9a-f]{3,8}\b(?![-\w])/i, `${file} holds a hex colour`);
    assert.doesNotMatch(text, primitiveColour, `${file} reads a primitive colour`);
    assert.doesNotMatch(
      text,
      /\b(rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(/i,
      `${file} holds a colour function`,
    );
    // Copy may say "pink"; a colour is the value of a property or an attribute.
    const values = [
      ...text.matchAll(
        /\b(?:fill|stroke|color|background(?:Color)?|borderColor|stopColor)\s*[=:]\s*["'`{]*([^"'`},;]+)/g,
      ),
    ].map((m) => m[1] ?? "");
    for (const value of values) assert.doesNotMatch(value, named, `${file} names a colour`);
  }
});

// A page lays itself out; its type and colour come from the system, so a page
// module sets neither.
test("no page module sets type or colour", () => {
  for (const sheet of sheets.filter((s) => s.startsWith("app"))) {
    assert.doesNotMatch(
      read(sheet),
      /(?:^|[;{\s])(font|font-size|font-family|font-weight|color|background(-color)?|border(-[a-z]+)?-color)\s*:|--color-/,
      `${sheet} sets type or colour`,
    );
  }
});

test("the system and the patterns set a font size, a family or a colour only from tokens", () => {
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

test("the favicon draws the same mark as the footer", () => {
  const icon = readFileSync(join(site, "app", "icon.svg"), "utf8");
  assert.match(icon, new RegExp(`viewBox="${mark.viewBox}"`));
  for (const points of mark.tails) assert.ok(icon.includes(`points="${points}"`), points);
  assert.ok(icon.includes(`d="${mark.links}"`), "the links differ");
  for (const c of [mark.disc, mark.ring, ...mark.nodes]) {
    assert.ok(icon.includes(`cx="${c.cx}" cy="${c.cy}" r="${c.r}"`), JSON.stringify(c));
  }
  // A favicon cannot read the page's variables, so it holds the light values
  // of the tokens the footer uses.
  const hex = (name: string) => resolve(`var(--${name})`, light, prim);
  const fills = [...icon.matchAll(/(?:fill|stroke)="(#[0-9a-f]{6})"/gi)].map((m) => m[1]);
  assert.deepEqual(
    [...new Set(fills)].sort(),
    [hex("color-accent-hover"), hex("color-accent"), hex("color-on-accent")].sort(),
  );
});

test("the stylesheets list covers each module the pages import", () => {
  const listed = new Set(sheets.map((s) => relative(".", s)));
  for (const want of ["app/docs/docs.module.css", "components/playground.module.css"]) {
    assert.ok(listed.has(want), `${want} is not checked`);
  }
});
