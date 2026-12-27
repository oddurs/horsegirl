// The parts of the playground that need no browser: the source in the URL
// hash, the spans of a diagnostic in the editor, and the edits of a fix. The
// core in WebAssembly reads horsegirl source. The one exception is the lens
// tab, which splits a show line into words to replace its lens.
import type { Diagnostic, Edit, Position } from "horsegirl";
import { escapeHtml } from "./highlight.ts";

// The lenses that the core draws today, in the order of the language card.
export const lenses = [
  { value: "flow", label: "Flow" },
  { value: "sequence", label: "Sequence" },
  { value: "lanes", label: "Lanes" },
  { value: "matrix", label: "Matrix" },
  { value: "rings", label: "Rings" },
  { value: "seams", label: "Seams" },
  { value: "weight", label: "Weight" },
  { value: "storyline", label: "Storyline" },
] as const;

export const themes = [
  { value: "plain", label: "Plain" },
  { value: "rosette", label: "Rosette" },
  { value: "blueprint", label: "Blueprint" },
  { value: "ink", label: "Ink" },
] as const;

export type ThemeName = (typeof themes)[number]["value"];

// The hash of a source starts with this prefix. Every other hash is a link
// inside the page, such as the `#main` of the skip link, and holds no source.
const prefix = "#src=";

// encodeURIComponent keeps every character, so the hash gives back the source
// byte for byte, and a short source stays readable in the address bar.
export function encodeSource(source: string): string {
  return `${prefix}${encodeURIComponent(source)}`;
}

export type Decoded = { source: string } | { error: string } | null;

// null means the hash holds no source. A hash that is not percent-encoded
// UTF-8 gives an error the page shows, and the editor keeps what it has.
export function decodeHash(hash: string): Decoded {
  if (!hash.startsWith(prefix)) return null;
  try {
    return { source: decodeURIComponent(hash.slice(prefix.length)) };
  } catch (error) {
    if (!(error instanceof URIError)) throw error;
    return {
      error:
        "The address holds no source this page can read: it is not percent-encoded UTF-8. Edit the source to replace it.",
    };
  }
}

// The UTF-16 offset of a position of the core. Lines and columns start at 1,
// and a column counts Unicode scalar values, as docs/diagnostics.md states.
// A position past the end of its line or of the text stops there.
export function offsetOf(text: string, { line, column }: Position): number {
  let at = 0;
  for (let n = 1; n < line; n++) {
    const end = text.indexOf("\n", at);
    if (end < 0) return text.length;
    at = end + 1;
  }
  for (let c = 1; c < column && at < text.length && text[at] !== "\n"; c++) {
    at += (text.codePointAt(at) ?? 0) > 0xffff ? 2 : 1;
  }
  return at;
}

// Applies the edits of one fix. The edits of a fix do not overlap, so they go
// in from the last to the first and each keeps the offsets of the ones before.
export function applyEdits(text: string, edits: readonly Edit[]): string {
  const placed = edits
    .map((edit) => ({
      start: offsetOf(text, edit.span.start),
      end: offsetOf(text, edit.span.end),
      text: edit.text,
    }))
    .sort((a, b) => b.start - a.start);
  let out = text;
  for (const edit of placed) out = out.slice(0, edit.start) + edit.text + out.slice(edit.end);
  return out;
}

// The lenses that draw one story and so take `of <story>`.
const storyLenses: readonly string[] = ["sequence", "lanes", "storyline"];

// The lenses that draw around one thing and so take `from <thing>`.
const focusLenses: readonly string[] = ["rings"];

// The lenses that draw a box for each value of a fact and so take `by <key>`.
const keyLenses: readonly string[] = ["seams"];

// Every lens the parser of the core knows (`LENSES` in check.rs). A show
// line that starts `show <lens> of|from|by` is a show line whatever follows.
const knownLenses: readonly string[] = [
  "flow",
  "sequence",
  "lanes",
  "matrix",
  "rings",
  "seams",
  "weight",
  "storyline",
];

type Token = {
  kind: "space" | "word" | "quoted" | "unclosed" | "mark" | "arrow" | "cross" | "comment";
  text: string;
};

// A Mermaid arrow with no horsegirl form, which the core lexes as an arrow
// (`foreign` in syntax/lexer.rs). The core asks for a name before it too; the
// playground does not, so it skips a few more lines than the core.
const foreignArrow = /^(?:<-+>|={2,}>|~{3,}|-{3,}|-{2,}[xo])$/;

// One line as the lexer of the core splits it (`token` in syntax/lexer.rs). A
// quote starts a quoted name only at the start of a token, so `5"2` is one
// word. The lexer reads every Unicode blank as a space (`is_space`). `\s` of
// JavaScript holds each of them and U+FEFF, but not U+0085, so every pattern
// here adds U+0085 to `\s`.
function lexLine(line: string): Token[] {
  const tokens: Token[] = [];
  let at = 0;
  while (at < line.length) {
    const rest = line.slice(at);
    let token: Token;
    const space = /^[\s\u0085]+/.exec(rest)?.[0];
    const arrow = /^-+>/.exec(rest)?.[0];
    if (space !== undefined) token = { kind: "space", text: space };
    else if (rest[0] === "#" && tokens.every((t) => t.kind === "space"))
      token = { kind: "comment", text: rest };
    else if (rest[0] === '"') {
      const close = rest.indexOf('"', 1);
      token =
        close < 0
          ? { kind: "unclosed", text: rest }
          : { kind: "quoted", text: rest.slice(0, close + 1) };
    } else if (/^[,:{}@]/.test(rest)) token = { kind: "mark", text: rest.slice(0, 1) };
    else if (arrow !== undefined) token = { kind: "arrow", text: arrow };
    else {
      const text = /^(?:(?!-+>)[^\s\u0085,:{}@])+/.exec(rest)?.[0] ?? rest.slice(0, 1);
      const kind = text === "-x" ? "cross" : foreignArrow.test(text) ? "arrow" : "word";
      token = { kind, text };
    }
    tokens.push(token);
    at += token.text.length;
  }
  return tokens;
}

// Whether the parser of the core reads a line outside braces as a show line
// (`is_show_line` in syntax/parser.rs). The words `show <lens> of|from|by`
// make one. Otherwise an arrow, a cross, a comma, a colon or a brace makes
// the line a fact or a link, such as `show time: 8pm` or `show room -> Lobby`.
// The core ends the test at a `}`; the playground skips such a line instead.
function isShowLine(tokens: readonly Token[]): boolean {
  const t = tokens[0]?.kind === "space" ? tokens.slice(1) : tokens;
  if (t[0]?.kind !== "word" || t[0].text !== "show") return false;
  if (t[1] !== undefined && t[1].kind !== "space") return false;
  const lens = t[2]?.kind === "word" && knownLenses.includes(t[2].text);
  const join = t[4]?.kind === "word" && ["of", "from", "by"].includes(t[4].text);
  if (lens && t[3]?.kind === "space" && join) return true;
  return !t.some(
    (token) =>
      token.kind === "arrow" ||
      token.kind === "cross" ||
      (token.kind === "mark" && token.text !== "@"),
  );
}

// The number of `{` less the number of `}` on a line, outside quotes.
function braces(tokens: readonly Token[]): number {
  let depth = 0;
  for (const token of tokens) {
    if (token.kind === "mark" && token.text === "{") depth++;
    if (token.kind === "mark" && token.text === "}") depth--;
  }
  return depth;
}

// The source with the lens of its first show line set to `lens`, or with a
// line `show <lens>` added at the end, and the number of that line. Every
// other clause of the line stays, because each clause works with each lens.
// The `of`, `from` or `by` clause stays only when the new lens takes what
// it names: a story, a thing or a key. The core reads the three keywords as
// one clause, so the lens of the line says what the name is, whatever its
// keyword: `show rings by X` names a thing. A story lens with no story then
// gets one from the fix of E0303, and a lens with no focus gets one from
// the fix of E0307. A seams lens with no `by` draws a box for each owner,
// so it needs no fix. `text` is null when the playground cannot change the
// line and keep what it says.
export function withLens(source: string, lens: string): { text: string | null; line: number } {
  const lines = source.split("\n");
  let depth = 0;
  for (const [at, line] of lines.entries()) {
    const tokens = lexLine(line);
    if (depth <= 0 && isShowLine(tokens)) {
      const shown = showWithLens(tokens, lens);
      if (shown === null) return { text: null, line: at + 1 };
      lines[at] = shown;
      return { text: lines.join("\n"), line: at + 1 };
    }
    depth += braces(tokens);
  }
  const body = source.replace(/\s+$/, "");
  const text = `${body}${body === "" ? "" : "\n\n"}show ${lens}\n`;
  return { text, line: text.split("\n").length - 1 };
}

// The fix that the lens tab takes after `withLens` sets the lens on `line`.
// A story lens with no `of` takes the safe fix of E0303, which names the
// story. A focus lens with no `from` takes the fix of E0307 that adds
// `from` and the thing with the most links: it is only suggested, so
// `focus` names the thing and where it starts in the text, and the page says
// so and selects it. The tab never takes the fix that replaces a name the
// writer typed; the diagnostic keeps it for the writer to apply.
export type LensFix = { edits: readonly Edit[]; focus: { name: string; at: number } | null };

export function lensFix(
  text: string,
  diagnostics: readonly Diagnostic[],
  line: number,
): LensFix | null {
  for (const d of diagnostics) {
    if (d.span.start.line !== line || d.fix === null) continue;
    if (d.code === "E0303" && d.fix.confidence === "safe")
      return { edits: d.fix.edits, focus: null };
    const [edit] = d.fix.edits;
    const lead = " from ";
    const adds =
      d.code === "E0307" &&
      d.fix.edits.length === 1 &&
      edit !== undefined &&
      offsetOf(text, edit.span.start) === offsetOf(text, edit.span.end) &&
      edit.text.startsWith(lead);
    if (adds && edit) {
      const at = offsetOf(text, edit.span.start) + lead.length;
      return { edits: d.fix.edits, focus: { name: edit.text.slice(lead.length), at } };
    }
  }
  return null;
}

type Kind = "arg" | "depth" | "where";

// Whether the lens `name` takes a name after `of`, `from` or `by`.
function knownArg(name: string | null): boolean {
  return [...storyLenses, ...focusLenses, ...keyLenses].includes(name ?? "");
}

function unblank(word: string): string {
  return word.replace(/^[\s\u0085]+|[\s\u0085]+$/g, "");
}

// One show line with its lens word replaced, or null when the line holds a
// token that is not a word, a quoted name or a blank. The words are the
// tokens of the lexer, each with the blank before it, so a keyword inside
// quotes does not start a clause. The clauses are found as the parser of the
// core finds them (`ends_show_text` in syntax/parser.rs): the first word of a
// name or a value never starts a clause, and in a bare name a keyword starts
// a clause only when the line has not had a clause of its kind. `of`, `from`
// and `by` are one kind.
function showWithLens(tokens: readonly Token[], lens: string): string | null {
  const start = tokens.findIndex((token) => token.kind === "word");
  const head = tokens
    .slice(0, start + 1)
    .map((token) => token.text)
    .join("");
  const words: string[] = [];
  let blank = "";
  for (const token of tokens.slice(start + 1)) {
    if (token.kind === "space") blank += token.text;
    else if (token.kind === "word" || token.kind === "quoted") {
      words.push(blank + token.text);
      blank = "";
    } else return null;
  }
  if (blank !== "") words.push(blank);
  const bare = (k: number) => {
    const word = words[k];
    return word === undefined || /^[\s\u0085]*"/.test(word) ? null : unblank(word);
  };
  const isArg = (w: string | null) => w === "of" || w === "from" || w === "by";
  const kindAt = (k: number): Kind | null => {
    const w = bare(k);
    if (isArg(w)) return "arg";
    if (w === "where") return "where";
    return w === "at" && bare(k + 1) === "depth" ? "depth" : null;
  };
  // A clause is its keyword and its parts. A part is one word, or the words
  // of one bare name.
  const clauses: { kind: Kind | null; keyword: string | null; parts: string[][] }[] = [];
  const seen = new Set<Kind>();
  // What the parser reads next: a clause keyword, the first word of a name,
  // more words of a bare name, `depth` and its number, or the `is` after a
  // quoted field.
  let next: "clause" | "first" | "more" | "depth" | "number" | "is" = "clause";
  // The name that is being read is the field of a `where` clause.
  let field = false;
  const first = bare(0) !== null && bare(0) !== "" && kindAt(0) === null ? 1 : 0;
  for (let k = first; k < words.length; k++) {
    const word = words[k] ?? "";
    const w = bare(k);
    const kind = kindAt(k);
    const last = clauses[clauses.length - 1];
    if (
      last === undefined ||
      (kind !== null && (next === "clause" || (next === "more" && !seen.has(kind))))
    ) {
      clauses.push({ kind, keyword: w, parts: [[word]] });
      if (kind === null) continue;
      seen.add(kind);
      field = kind === "where";
      next = kind === "depth" ? "depth" : "first";
    } else if (next === "more" && !(field && w === "is")) {
      last.parts[last.parts.length - 1]?.push(word);
    } else {
      last.parts.push([word]);
      if (next === "depth") next = "number";
      else if (next === "number") next = "clause";
      else if (next === "first") next = w === null ? (field ? "is" : "clause") : "more";
      else if (field && w === "is") {
        field = false;
        next = "first";
      }
    }
  }
  // A story name is no thing, a thing is no story, and neither is a key.
  // The lens of the line says what its name is; a line of another lens,
  // such as flow, says it with its keyword.
  const names = (name: string | null, keyword: string | null) =>
    storyLenses.includes(name ?? "") || (!knownArg(name) && keyword === "of")
      ? "story"
      : focusLenses.includes(name ?? "") || (!knownArg(name) && keyword === "from")
        ? "thing"
        : keyLenses.includes(name ?? "") || (!knownArg(name) && keyword === "by")
          ? "key"
          : null;
  const was = first === 1 ? bare(0) : null;
  const kept = clauses.filter(
    ({ kind, keyword }) => kind !== "arg" || names(was, keyword) === names(lens, null),
  );
  // With no `of`, `from` or `by` clause left, such a word in a bare name
  // would start one, so the name goes in quotes to keep what it names.
  const argLeft = kept.some((clause) => clause.kind === "arg");
  // The core folds each run of blanks in a bare name to one space, so the
  // quoted name joins its words with one space. A name with a quote in it
  // cannot be quoted, and the line then stays as it is.
  let quotable = true;
  const write = (part: string[]) => {
    const text = part.join("");
    if (argLeft || part.length < 2 || !part.slice(1).some((word) => isArg(unblank(word))))
      return text;
    const names = part.map(unblank).filter((word) => word !== "");
    if (names.some((word) => word.includes('"'))) quotable = false;
    const lead = /^[\s\u0085]*/.exec(text)?.[0] ?? "";
    const trail = /[\s\u0085]*$/.exec(text)?.[0] ?? "";
    return `${lead}"${names.join(" ")}"${trail}`;
  };
  const written = `${head} ${lens}${kept.map((clause) => clause.parts.map(write).join("")).join("")}`;
  return quotable ? written : null;
}

// A picture label is the lens, with -2 after it for a second show line.
export function lensOf(label: string): string {
  return label.replace(/-\d+$/, "");
}

const rank = { note: 1, warning: 2, error: 3 } as const;
const names = ["", "note", "warning", "error"] as const;

// The text of the editor with each diagnostic's span in a span of its
// severity, for the layer under the editor that draws the wavy lines. An empty
// span marks the character after it, or the one before at the end of a line,
// so that it can be seen.
export function markDiagnostics(text: string, diagnostics: readonly Diagnostic[]): string {
  const level = new Uint8Array(text.length + 1);
  for (const d of diagnostics) {
    let start = offsetOf(text, d.span.start);
    let end = offsetOf(text, d.span.end);
    if (end <= start) {
      if (start < text.length && text[start] !== "\n") end = start + 1;
      else if (start > 0 && text[start - 1] !== "\n") start -= 1;
      else end = start + 1;
    }
    for (let i = start; i < end; i++) level[i] = Math.max(level[i] ?? 0, rank[d.severity]);
  }
  let out = "";
  let i = 0;
  while (i < text.length) {
    const here = level[i] ?? 0;
    let j = i + 1;
    while (j < text.length && level[j] === here) j++;
    const part = escapeHtml(text.slice(i, j));
    out += here === 0 ? part : `<span class="${names[here]}">${part}</span>`;
    i = j;
  }
  // An empty last line still has a height in the textarea, and none in a <pre>.
  return `${out}\n`;
}

// The worst severity on each line, for the marks in the gutter.
export function lineSeverities(diagnostics: readonly Diagnostic[]): Map<number, string> {
  const worst = new Map<number, string>();
  for (const d of diagnostics) {
    const now = worst.get(d.span.start.line) as keyof typeof rank | undefined;
    if (!now || rank[d.severity] > rank[now]) worst.set(d.span.start.line, d.severity);
  }
  return worst;
}

// One line for the top of the check panel, as the command line counts.
export function summary(diagnostics: readonly Diagnostic[]): string {
  const count = (severity: Diagnostic["severity"]) =>
    diagnostics.filter((d) => d.severity === severity).length;
  const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? "" : "s"}`;
  return [
    plural(count("error"), "error"),
    plural(count("warning"), "warning"),
    plural(count("note"), "note"),
  ].join(" · ");
}

const entities: Record<string, string> = {
  "&lt;": "<",
  "&gt;": ">",
  "&quot;": '"',
  "&apos;": "'",
  "&amp;": "&",
};

// The read-back of a picture: the text of its <desc>, as `horsegirl describe`
// prints it. describe() would lay the picture out again, without the places
// that redraw() keeps, and could give another size.
export function readBackOf(svg: string): string {
  const desc = /<desc>([\s\S]*?)<\/desc>/.exec(svg)?.[1] ?? "";
  return desc.replace(/&(lt|gt|quot|apos|amp);/g, (all) => entities[all] ?? all);
}

// A name as a line of horsegirl writes it: quoted when a bare name would be
// read as something else. null when no line can write it.
export function nameInSource(name: string): string | null {
  const bare = !/[,:{}@"]|^#|-+>|(^| )-x( |$)|\?$|^(story|show) /.test(name);
  if (bare) return name;
  return name.includes('"') ? null : `"${name}"`;
}

// The source with one more line at its end.
export function addLine(source: string, line: string): string {
  const body = source.replace(/\s+$/, "");
  return body === "" ? `${line}\n` : `${body}\n${line}\n`;
}

// The names of the things of a flow picture, from the places that its SVG
// holds: one `node <rank> <centre> <name>` line each.
export function namesOf(svg: string): string[] {
  return [...svg.matchAll(/^node \S+ \S+ (.+)$/gm)].map(([, name]) =>
    (name as string).replace(/&(lt|gt|quot|apos|amp);/g, (all) => entities[all] ?? all),
  );
}
