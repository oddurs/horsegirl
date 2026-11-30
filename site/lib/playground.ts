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
const storyLenses: readonly string[] = ["sequence", "lanes"];

// The source with the lens of its first show line set to `lens`, or with a
// line `show <lens>` added at the end, and the number of that line. Every
// other clause of the line stays, because each clause works with each lens.
// The `of`, `from` or `by` clause stays only when the new lens takes it. A
// story lens with no story then gets one from the fix of E0303.
export function withLens(source: string, lens: string): { text: string; line: number } {
  const lines = source.split("\n");
  const at = lines.findIndex((line) => /^[\s\u0085]*show(?:[\s\u0085]|$)/.test(line));
  if (at >= 0) {
    lines[at] = showWithLens(lines[at] ?? "", lens);
    return { text: lines.join("\n"), line: at + 1 };
  }
  const body = source.replace(/\s+$/, "");
  const text = `${body}${body === "" ? "" : "\n\n"}show ${lens}\n`;
  return { text, line: text.split("\n").length - 1 };
}

type Kind = "arg" | "depth" | "where";

// The lexer of the core reads every Unicode blank as a space (`is_space` in
// syntax/lexer.rs). `\s` of JavaScript holds each of them and U+FEFF, but not
// U+0085, so every pattern here adds U+0085 to `\s`.
function unblank(word: string): string {
  return word.replace(/^[\s\u0085]+|[\s\u0085]+$/g, "");
}

// One show line with its lens word replaced. The line is split into words as
// the lexer splits it, each with the blank before it, so a keyword inside
// quotes does not start a clause. The clauses are found as the parser of the
// core finds them (`ends_show_text` in syntax/parser.rs): the first word of a
// name or a value never starts a clause, and in a bare name a keyword starts
// a clause only when the line has not had a clause of its kind. `of`, `from`
// and `by` are one kind.
function showWithLens(line: string, lens: string): string {
  const head = /^[\s\u0085]*show/.exec(line)?.[0] ?? "";
  const words =
    line.slice(head.length).match(/[\s\u0085]*(?:"[^"]*"?|[^\s\u0085"]+)|[\s\u0085]+$/g) ?? [];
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
  const story = storyLenses.includes(lens);
  const kept = clauses.filter(({ kind, keyword }) => kind !== "arg" || (story && keyword === "of"));
  // With no `of`, `from` or `by` clause left, such a word in a bare name
  // would start one, so the name goes in quotes to keep what it names.
  const argLeft = kept.some((clause) => clause.kind === "arg");
  const write = (part: string[]) => {
    const text = part.join("");
    if (argLeft || part.length < 2 || !part.slice(1).some((word) => isArg(unblank(word))))
      return text;
    const blank = /^[\s\u0085]*/.exec(text)?.[0] ?? "";
    const name = text.slice(blank.length).replace(/[\s\u0085]+$/, "");
    return `${blank}"${name}"${text.slice(blank.length + name.length)}`;
  };
  return `${head} ${lens}${kept.map((clause) => clause.parts.map(write).join("")).join("")}`;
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
