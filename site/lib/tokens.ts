// Reads the token files, so the /design page and the tests show the values the
// site uses and cannot drift from them.
import { readFileSync } from "node:fs";
import { join } from "node:path";

export type Tokens = Map<string, string>;

// The build and the tests both run in site/.
const dir = join(process.cwd(), "system", "tokens");

export function readTokenFile(name: "primitives" | "semantic"): string {
  return readFileSync(join(dir, `${name}.css`), "utf8");
}

// The custom properties declared directly in `block`, in source order.
export function parseVars(block: string): Tokens {
  const out: Tokens = new Map();
  const bare = block.replace(/\/\*[\s\S]*?\*\//g, "");
  for (const [, name, value] of bare.matchAll(/--([\w-]+)\s*:\s*([^;]+);/g)) {
    out.set(name as string, (value as string).replace(/\s+/g, " ").trim());
  }
  return out;
}

// The body of the first rule that starts with `selector` at or after `from`.
export function ruleBody(css: string, selector: string, from = 0): string {
  const at = css.indexOf(selector, from);
  if (at === -1) throw new Error(`no rule ${JSON.stringify(selector)}`);
  const open = css.indexOf("{", at);
  let depth = 0;
  for (let i = open; i < css.length; i++) {
    if (css[i] === "{") depth++;
    if (css[i] === "}" && --depth === 0) return css.slice(open + 1, i);
  }
  throw new Error(`${selector} is not closed`);
}

export function primitives(): Tokens {
  return parseVars(ruleBody(readTokenFile("primitives"), ":root"));
}

// The semantic tokens in light, and the ones the dark block redefines.
export function semantic(): { light: Tokens; dark: Tokens } {
  const css = readTokenFile("semantic");
  const light = parseVars(ruleBody(css, ":root"));
  const media = ruleBody(css, "@media (prefers-color-scheme: dark)");
  const dark = parseVars(ruleBody(media, ":root"));
  return { light, dark };
}

// `var(--pink-600)` names `pink-600`; anything else names nothing.
export function reference(value: string): string | null {
  return value.match(/^var\(--([\w-]+)\)$/)?.[1] ?? null;
}

// Follows references until a raw value.
export function resolve(value: string, ...layers: Tokens[]): string {
  let current = value;
  for (let hops = 0; hops < 8; hops++) {
    const name = reference(current);
    if (name === null) return current;
    const next = layers.map((layer) => layer.get(name)).find((v) => v !== undefined);
    if (next === undefined) throw new Error(`--${name} is not defined`);
    current = next;
  }
  throw new Error(`${value} does not resolve`);
}

// The ramps of the primitive palette, by hue, in the order of the file.
export function ramps(tokens: Tokens): Map<string, [string, string][]> {
  const out = new Map<string, [string, string][]>();
  for (const [name, value] of tokens) {
    const hue = name.match(/^(pink|gray|green|amber|red|blue)-\d+$/)?.[1];
    if (!hue) continue;
    out.set(hue, [...(out.get(hue) ?? []), [name, value]]);
  }
  return out;
}

// WCAG 2 contrast of two #rrggbb colours.
export function contrast(a: string, b: string): number {
  const lum = (hex: string) => {
    const [r, g, bl] = [1, 3, 5].map((i) => {
      const c = Number.parseInt(hex.slice(i, i + 2), 16) / 255;
      return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    }) as [number, number, number];
    return 0.2126 * r + 0.7152 * g + 0.0722 * bl;
  };
  const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
}
